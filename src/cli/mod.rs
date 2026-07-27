pub mod build;
pub mod cache;
pub mod verify;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(
    name = "rivox",
    author = "Aaryan Rawat <aaryan28rwt@gmail.com>",
    version = "1.0.0",
    about = "Universal polyglot build coordination layer for Python, Rust, and Node",
    long_about = "Rivox coordinates native ecosystem resolvers (uv, cargo, pnpm) to construct a unified DAG, manage content-addressed build caches, and emit supply-chain provenance."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Verbose output logging
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Coordinate and execute build across declared monorepo ecosystems
    Build(build::BuildArgs),

    /// Manage and inspect Content-Addressed Storage (CAS) cache
    Cache(cache::CacheArgs),

    /// Verify rivox.lock hashes, native lockfile parity, and provenance signatures
    Verify(verify::VerifyArgs),

    /// Generate shell completion scripts (bash, zsh, fish, powershell, elvish)
    Completions {
        /// Target shell
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
#[allow(clippy::enum_variant_names)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    Elvish,
}
