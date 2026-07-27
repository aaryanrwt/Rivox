# Changelog

All notable changes to Rivox will be documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [1.0.0] - 2026-07-27

### Added
- **Native Ecosystem Adapters**: Full delegation integration for Python (`uv`), Rust (`cargo`), and Node.js (`pnpm`).
- **Unified Build DAG**: Multigraph construction merging subgraphs with user-declared cross-ecosystem build edges (`rivox.toml`).
- **Content-Addressed Storage (CAS)**:
  - Subtree-based Merkle key derivation (`sha256(ecosystem:package:version:merkle_deps:arch)`).
  - Merkleized directory manifest storage (`TreeManifest`) and file blob deduplication with 2-level directory fanout.
  - REAPI v2 gRPC client readiness (`build.bazel.remote.execution.v2`).
- **OS Sandboxing Isolation Engine**:
  - Linux unprivileged user, mount, and network namespace isolation (`CLONE_NEWNS`, `CLONE_NEWNET`).
  - macOS `sandbox-exec` engine with dynamic Seatbelt (`.sb`) policy generation.
- **Supply-Chain Provenance Suite**:
  - in-toto `.link` statement metadata generation.
  - SLSA Build Level 2 provenance statements.
  - SPDX 2.3 JSON SBOM with `SOURCE_DATE_EPOCH` / zero-timestamp deterministic formatting (RFC 8785).
  - Sigstore OIDC keyless signing integration with Rekor transparency log registration.
- **Equivalence Conformance Suite**: Automated testing harness verifying 100% resolution parity against raw native tools.
- **CLI Commands**: `rivox build`, `rivox cache`, `rivox verify`, `rivox completions`.
