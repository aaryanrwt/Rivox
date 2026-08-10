use rivox::adapters::EcosystemAdapter;
use rivox::adapters::go::GoAdapter;
use rivox::adapters::python::PythonAdapter;
use rivox::cache::local::LocalCas;
use rivox::cache::reapi::ReapiClient;
use rivox::conformance::suite::ConformanceSuite;
use rivox::graph::GraphNode;
use rivox::graph::builder::UnifiedGraph;
use rivox::graph::scheduler::Scheduler;
use rivox::provenance::sigstore::sign_and_register_rekor;
use sha2::Digest;
use std::fs;
use tempfile::tempdir;

#[test]
fn test_python_conformance_equivalence() {
    let _adapter = PythonAdapter;
    let nodes1 = vec![GraphNode {
        ecosystem: "python".to_string(),
        package_name: "torch".to_string(),
        resolved_version: "2.1.0".to_string(),
        content_hash: "sha256:1234".to_string(),
        platform_markers: None,
        lock_ref: "uv.lock".to_string(),
    }];
    let nodes2 = nodes1.clone();

    assert!(ConformanceSuite::verify_equivalence(&nodes1, &nodes2).is_ok());
}

#[test]
fn test_go_adapter_lockfile_parse() {
    let dir = tempdir().unwrap();
    let lock_path = dir.path().join("go.sum");
    let content = "github.com/gin-gonic/gin v1.9.1 h1:4AAgXAIGfrXH3vXWyzBdp1pCMRamkpDQM3vSOAQDA38=\ngithub.com/gin-gonic/gin v1.9.1/go.mod h1:h4dYUFRTXIZoSlKGbyKj0nZzF7w0B+1K1J4F3vSOAQDA38=\n";
    fs::write(&lock_path, content).unwrap();

    let adapter = GoAdapter;
    let nodes = adapter.parse_lockfile(&lock_path).unwrap();
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].package_name, "github.com/gin-gonic/gin");
    assert_eq!(nodes[0].resolved_version, "v1.9.1");
}

#[test]
fn test_cas_prune_and_integrity() {
    let cas = LocalCas::new().unwrap();
    let dir = tempdir().unwrap();
    let test_file = dir.path().join("test.txt");
    fs::write(&test_file, "rivox content addressing").unwrap();

    let hash = "sha256:7798934526d11a7c413e1fb64c483d3126f58204689b142750faec899b821ee5";
    assert!(cas.store_file(hash, &test_file).is_ok());
    assert!(cas.has_blob(hash));

    let _pruned = cas.prune(30).unwrap();
}

#[tokio::test]
async fn test_reapi_client_validation() {
    let client = ReapiClient::new("http://localhost:8980".to_string());
    let blob = b"hello reapi".to_vec();
    let hash = format!("sha256:{}", hex::encode(sha2::Sha256::digest(&blob)));

    let result = client.upload_blobs(vec![(hash, blob)]).await;
    assert!(result.is_ok());
}

#[test]
fn test_scheduler_wavefront_levels() {
    let mut graph = UnifiedGraph::new();
    let node1 = GraphNode {
        ecosystem: "python".to_string(),
        package_name: "base".to_string(),
        resolved_version: "1.0".to_string(),
        content_hash: "sha256:1".to_string(),
        platform_markers: None,
        lock_ref: "uv.lock".to_string(),
    };
    let node2 = GraphNode {
        ecosystem: "rust".to_string(),
        package_name: "ext".to_string(),
        resolved_version: "0.1".to_string(),
        content_hash: "sha256:2".to_string(),
        platform_markers: None,
        lock_ref: "Cargo.lock".to_string(),
    };
    graph.add_nodes(vec![node1, node2]);

    let wavefronts = Scheduler::plan_wavefronts(&graph).unwrap();
    assert!(!wavefronts.is_empty());
}

#[test]
fn test_sigstore_rekor_attestation() {
    let statement = serde_json::json!({
        "buildType": "https://rivox.dev/attestations/v1",
        "subject": [{"name": "rivox-binary", "digest": {"sha256": "123456"}}]
    });

    let rekor_ref = sign_and_register_rekor(&statement).unwrap();
    assert!(rekor_ref.is_some());
    assert!(rekor_ref.unwrap().starts_with("rekor:"));
}
