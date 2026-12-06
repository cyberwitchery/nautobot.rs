# developer docs

this section covers contributor workflows and local validation steps.

## build and test

```bash
cargo build
cargo test
```

## lint and format

```bash
cargo clippy --all-targets --all-features
cargo fmt --all
```

## docs build

```bash
RUSTDOCFLAGS="--cfg docsrs" cargo doc --workspace --all-features --no-deps
```

open locally:

- `target/doc/nautobot/index.html`
- `target/doc/nautobot_cli/index.html`
- `target/doc/nautobot_openapi/index.html`

## scripts

- assurance: `./scripts/run_assurance.sh`
- static analysis: `./scripts/run_static.sh`

## local nautobot

see `docs/local-nautobot.md`.

## release

1. bump the version in one commit:
   - `[workspace.package]` and the `nautobot-openapi` entry of `[workspace.dependencies]` in `Cargo.toml`
   - the `nautobot` dependency in `crates/nautobot-cli/Cargo.toml`
   - `CHANGELOG.md`: add `## [X.Y.Z] - YYYY-MM-DD` under `## [unreleased]`, and its compare link at the bottom
   - `docs/compat.md`: add a row for the version with the `main` row's pin, and keep the `main` row
   - `Cargo.lock`
   - when `X.Y` changes, the install snippets in `README.md`, `crates/nautobot/README.md` and
     `crates/nautobot/docs/client.md`, in both forms: `nautobot = "X.Y"` and
     `nautobot = { version = "X.Y", features = ["tracing"] }` (`rg -F '"<old X.Y>"' -g '*.md' .` lists them)
2. run `./scripts/release_local.sh` (needs `rg` and `cargo-llvm-cov`; `SKIP_COVERAGE=1` skips coverage).
   it stops if `docs/compat.md` lacks either row, then runs fmt, clippy, tests and coverage,
   builds in release mode and packages the three crates.
3. push a `vX.Y.Z` tag. `.github/workflows/release.yml` generates an sbom for each crate,
   then runs two jobs: `attest` attests provenance and the sboms, and `publish` builds the
   docs, runs the tests, attaches the sboms to the github release, and publishes
   `nautobot-openapi`, `nautobot` and `nautobot-cli` in that order. publishing needs the
   `CARGO_REGISTRY_TOKEN` repository secret.
