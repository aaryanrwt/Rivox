use rivox::adapters::python::PythonAdapter;
use rivox::conformance::suite::ConformanceSuite;

#[test]
fn test_python_conformance_equivalence() {
    let _adapter = PythonAdapter;
    let nodes1 = vec![rivox::graph::GraphNode {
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
