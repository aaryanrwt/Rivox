# Rivox CLI Reference

Complete reference manual for all commands, flags, and options in Rivox v1.0.0.

---

## Global Options

```bash
rivox [OPTIONS] <COMMAND>
```

- `-v, --verbose`: Enable verbose log output across commands.
- `-h, --help`: Print help information.
- `-V, --version`: Print version information (`rivox 1.0.0`).

---

## Subcommands

### 1. `rivox build`
Coordinates lockfiles, constructs the unified multigraph, runs sandboxed builds, updates local CAS, and writes `rivox.lock`.

```bash
rivox build [OPTIONS]
```

#### Options:
- `-t, --target <TARGET>`: Target service path or name to build.
- `--frozen`: Enforce lockfiles to be up to date without permitting native tool updates.
- `--offline`: Operate in offline mode without fetching external network resources.
- `-m, --manifest-path <PATH>`: Path to root manifest (defaults to `rivox.toml`).
- `--no-sandbox`: Skip OS sandbox process isolation during build steps.
- `--dry-run`: Perform graph resolution and print execution plan without side-effects.

#### Example:
```bash
rivox build --frozen --offline
```

---

### 2. `rivox cache`
Inspect, clean, or export Content-Addressed Storage (CAS) objects.

```bash
rivox cache <SUBCOMMAND>
```

#### Subcommands:
- `status`: Display local CAS directory path and storage stats.
- `prune [--days <DAYS>]`: Clean unreferenced artifacts older than specified days (default: 30).
- `export --destination <DEST>`: Export local CAS blobs to an archive or remote bundle.

#### Example:
```bash
rivox cache status
rivox cache prune --days 14
```

---

### 3. `rivox verify`
Validate `rivox.lock` content hashes against live ecosystem lockfiles and check Sigstore provenance signatures.

```bash
rivox verify [OPTIONS]
```

#### Options:
- `-m, --manifest-path <PATH>`: Path to manifest (default: `rivox.toml`).
- `-l, --lockfile-path <PATH>`: Path to lockfile (default: `rivox.lock`).
- `--check-signatures`: Verify Sigstore Rekor transparency signatures (default: `true`).

#### Example:
```bash
rivox verify
```

---

### 4. `rivox completions`
Generate shell completion scripts.

```bash
rivox completions <SHELL>
```

#### Supported Shells: `bash`, `zsh`, `fish`, `powershell`, `elvish`

#### Example:
```bash
rivox completions zsh > ~/.zsh/completion/_rivox
```
