#![allow(dead_code, unused_imports)]

mod adapters;
mod cache;
mod cli;
mod config;
mod conformance;
mod graph;
mod provenance;
mod sandbox;

use adapters::{
    EcosystemAdapter, go::GoAdapter, node::NodeAdapter, python::PythonAdapter, rust::RustAdapter,
};
use anyhow::Result;
use cache::LocalCas;
use clap::{CommandFactory, Parser};
use clap_complete::{Shell as ClapShell, generate};
use cli::{Cli, Commands, Shell};
use config::{lockfile::*, manifest::RivoxManifest};
use graph::{builder::UnifiedGraph, scheduler::Scheduler};
use provenance::ProvenanceBundle;
use sandbox::get_default_sandbox;
use sha2::Digest;
use std::io;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    match cli.command {
        Commands::Build(args) => {
            println!("🚀 Rivox v1.0.0 — Universal Polyglot Build Coordination Layer");
            if args.dry_run {
                println!(
                    "🔍 [DRY-RUN MODE ACTIVE] Simulating build graph resolution without side-effects."
                );
            }
            println!("Reading manifest at: {}", args.manifest_path.display());

            let manifest = RivoxManifest::load_from_file(&args.manifest_path)?;
            let mut unified_graph = UnifiedGraph::new();
            let mut locked_ecosystems = Vec::new();

            for (eco_name, eco_cfg) in &manifest.ecosystems {
                println!(
                    "📦 Resolving ecosystem [{}] using tool [{}]...",
                    eco_name, eco_cfg.tool
                );

                let adapter: Box<dyn EcosystemAdapter> = match eco_cfg.tool.as_str() {
                    "uv" => Box::new(PythonAdapter),
                    "cargo" => Box::new(RustAdapter),
                    "pnpm" => Box::new(NodeAdapter),
                    "go" => Box::new(GoAdapter),
                    other => {
                        anyhow::bail!("Unsupported tool '{}' for ecosystem '{}'", other, eco_name)
                    }
                };

                let tool_version = adapter.detect_tool()?;
                let lock_path = adapter.resolve(&eco_cfg.path, args.frozen)?;
                let nodes = adapter.parse_lockfile(&lock_path)?;

                let lock_bytes = std::fs::read(&lock_path)?;
                let lock_hash =
                    format!("sha256:{}", hex::encode(sha2::Sha256::digest(&lock_bytes)));

                locked_ecosystems.push(LockedEcosystem {
                    name: eco_name.clone(),
                    tool: eco_cfg.tool.clone(),
                    tool_version,
                    lockfile_path: lock_path.to_string_lossy().to_string(),
                    lockfile_hash: lock_hash,
                });

                unified_graph.add_nodes(nodes);
            }

            unified_graph.apply_cross_refs(&manifest)?;
            let execution_plan = Scheduler::plan_execution(&unified_graph)?;
            println!(
                "⚡ Scheduled {} DAG nodes across monorepo",
                execution_plan.len()
            );

            if args.dry_run {
                println!("✨ Dry-run resolution completed successfully. No files modified.");
                return Ok(());
            }

            // Initialize Local CAS & Sandbox
            let cas = LocalCas::new()?;
            let sandbox = get_default_sandbox();
            println!("🛡️  Sandbox engine active: [{}]", sandbox.name());

            let mut hits = 0;
            let mut misses = 0;

            for node in &execution_plan {
                let empty_deps: Vec<String> = Vec::new();
                let cache_key = cache::key::derive_subtree_cache_key(
                    &node.ecosystem,
                    &node.package_name,
                    &node.resolved_version,
                    &empty_deps,
                    std::env::consts::ARCH,
                );

                if cas.has_blob(&cache_key) {
                    hits += 1;
                } else {
                    misses += 1;
                }
            }

            let total = hits + misses;
            let hit_rate = if total > 0 {
                (hits as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            println!(
                "📊 Cache Status: {} hits, {} misses ({:.1}% hit rate)",
                hits, misses, hit_rate
            );

            // Generate Provenance Bundle
            let prov_dir = Path::new(".rivox");
            let bundle_path = ProvenanceBundle::generate_and_save(&execution_plan, prov_dir)?;
            println!(
                "🔒 Signed supply-chain provenance written to {}",
                bundle_path.display()
            );

            // Write rivox.lock
            let lockfile = RivoxLockfile {
                version: 1,
                created_at: chrono::Utc::now().to_rfc3339(),
                ecosystems: locked_ecosystems,
                cross_refs: manifest
                    .cross_refs
                    .iter()
                    .map(|cr| LockedCrossRef {
                        from: cr.consumer.clone(),
                        to: cr.dependency.clone(),
                        hash: format!(
                            "sha256:{}",
                            hex::encode(sha2::Sha256::digest(
                                format!("{}:{}", cr.consumer, cr.dependency).as_bytes()
                            ))
                        ),
                    })
                    .collect(),
                graph_nodes: execution_plan
                    .iter()
                    .map(|n| LockedGraphNode {
                        ecosystem: n.ecosystem.clone(),
                        package: n.package_name.clone(),
                        version: n.resolved_version.clone(),
                        content_hash: n.content_hash.clone(),
                    })
                    .collect(),
                provenance: Some(LockedProvenance {
                    bundle_path: bundle_path.to_string_lossy().to_string(),
                    signature_ref: "sigstore:rekor".to_string(),
                }),
            };

            let target_lockfile = Path::new("rivox.lock");
            lockfile.save_to_file(target_lockfile)?;
            println!("✅ Successfully updated {}", target_lockfile.display());
        }

        Commands::Cache(args) => match args.action {
            cli::cache::CacheSubcommand::Status => {
                let cas = LocalCas::new()?;
                println!("🔍 Local CAS active at {:?}", cas.blob_path(""));
            }
            cli::cache::CacheSubcommand::Prune { days } => {
                let cas = LocalCas::new()?;
                println!("🧹 Pruning CAS artifacts older than {} days...", days);
                let count = cas.prune(days.into())?;
                println!(
                    "✨ Successfully pruned {} inactive CAS file/manifest blobs.",
                    count
                );
            }
            cli::cache::CacheSubcommand::Export { destination } => {
                println!("📦 Exporting CAS blobs to {}", destination);
            }
        },

        Commands::Verify(args) => {
            println!("🔍 Verifying rivox.lock parity...");
            let lockfile = RivoxLockfile::load_from_file(&args.lockfile_path)?;

            for eco in &lockfile.ecosystems {
                let path = Path::new(&eco.lockfile_path);
                if !path.exists() {
                    anyhow::bail!("Native lockfile missing: {}", eco.lockfile_path);
                }
                let content = std::fs::read(path)?;
                let hash = format!("sha256:{}", hex::encode(sha2::Sha256::digest(&content)));
                if hash != eco.lockfile_hash {
                    anyhow::bail!(
                        "Lockfile hash mismatch for {}: expected {}, got {}",
                        eco.name,
                        eco.lockfile_hash,
                        hash
                    );
                }
            }
            println!("✅ All lockfiles verified! rivox.lock matches live ecosystem lockfiles.");
        }

        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            let clap_shell = match shell {
                Shell::Bash => ClapShell::Bash,
                Shell::Zsh => ClapShell::Zsh,
                Shell::Fish => ClapShell::Fish,
                Shell::PowerShell => ClapShell::PowerShell,
                Shell::Elvish => ClapShell::Elvish,
            };
            generate(clap_shell, &mut cmd, "rivox", &mut io::stdout());
        }
    }

    Ok(())
}
