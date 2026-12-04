# Context Evidence Kit

**5 tools. One install. One Rust executable.**

Track context provenance, select source material, validate generated outputs and inspect evidence changes.

Every subcommand calls its Rust library in-process. No child tool binaries or shell dispatch are required. The original standalone binaries, examples, tests and license notices remain available under `crates/`.

## Install the review branch

Until the initial implementation PR is merged:

```bash
cargo install --git https://github.com/nicholas-ruest/context-evidence-kit \
  --branch feat/combined-cli --locked context-evidence-kit
context-evidence-kit --help
```

From a checkout:

```bash
cargo install --path . --locked
context-evidence-kit context-braid --help
```

After merge, the Git install command can omit `--branch feat/combined-cli`. The pinned and tested toolchain is Rust 1.100.1. Existing component MSRV declarations are retained, but this integration does not independently certify every older toolchain.

## Commands

| Command | Responsibility and original usage |
|---|---|
| `context-evidence-kit context-braid` | [Conflict-preserving append-only context ledgers for multi-agent teams](crates/context-braid/README.md) |
| `context-evidence-kit source-skim` | [Deterministic, provenance-preserving context manifests under a token budget](crates/source-skim/README.md) |
| `context-evidence-kit predicate-receipt` | [Deterministic JSON policy checks with tamper-evident admission receipts](crates/predicate-receipt/README.md) |
| `context-evidence-kit influence-cut` | [Plan bounded repair of provenance-linked agent state after an input is revoked](crates/influence-cut/README.md) |
| `context-evidence-kit spanstamp` | [Durable, content-addressed review anchors for Markdown](crates/spanstamp/README.md) |

Append `--help` to any subcommand. All original flags, defaults, input formats, output formats and verdict exit codes are retained. Root `--version` reports the kit version; a tool's `--version` reports its component version. Files are resolved relative to the caller's working directory.

Original documentation shows standalone invocations. Replace the leading tool name with `context-evidence-kit <tool-name>` and run examples from that tool's directory, or adjust example paths to `crates/<tool-name>/examples/`. Standalone development remains possible using `cargo run -p <tool-name> -- <arguments>`.

## Scope

Evidence receipts establish checks on the supplied material, not the truth of the underlying claims. Each command keeps its own schema; context ledgers, Markdown anchors and revocation plans are not interchangeable.

There is no universal pipeline or shared result schema in this release. Review each command's schema before joining inputs and outputs. New cross-tool workflows can be added without changing the standalone domain algorithms.

## Architecture

Each component exports `cli::command()` and `cli::run_matches()`. The root executable combines the Clap schemas and dispatches parsed arguments directly to the matching adapter. The standalone executable calls that same adapter. Existing process exit behavior is returned as Rust exit codes, preserving command results without terminating a library caller.

The domain libraries are copied from the immutable revisions in [docs/sources.json](docs/sources.json), with only the CLI module export added. Release optimization settings are centralized at the workspace root. Deprecated binary lookup helpers in upstream CLI tests are modernized without weakening their assertions.

## Verify

```bash
bash scripts/check.sh
cargo build --release --locked -p context-evidence-kit
```

The suite includes original unit and standalone CLI tests, equivalent scenarios through the combined executable, help for every subcommand and unknown-command rejection. Tests exercise actual outputs and failure paths, not just argument parsing. The GitHub Actions workflow runs the same checks and builds a Linux executable artifact. See [validation](docs/validation.md) for local results.

## Provenance and rollback

Original repositories remain unchanged. Adoption can be reversed by reinstalling the original standalone tools; no service, database or data migration is introduced. This manually requested consolidation creates no schedules, agents or deployments.

MIT licensed integration; original MIT and dual MIT/Apache-2.0 notices are preserved per component. See [source revisions](docs/sources.json) and each crate's license files.
