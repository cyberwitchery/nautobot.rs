# contributing

short, practical notes for working on this repo.

## local dev commands

```bash
cargo build
cargo test
cargo clippy --all-targets --all-features
cargo fmt --all
```

msrv: rust 1.91+

first builds on a new machine or fresh checkout are slow because the dependency cache is cold.

## docs build

```bash
RUSTDOCFLAGS="--cfg docsrs" cargo doc --workspace --all-features --no-deps
```

open `target/doc/nautobot/index.html` for the main library docs.

## local smoke tests

manual smoke tests live under `crates/nautobot/tests/smoke_local.rs` and hit a live nautobot.

they are ignored by default. run with:

```bash
NAUTOBOT_TOKEN=... NAUTOBOT_URL=http://localhost:8000 cargo test -p nautobot --test smoke_local -- --ignored
```

## coverage

we use `cargo llvm-cov`.

install:

```bash
cargo install cargo-llvm-cov
```

run:

```bash
cargo llvm-cov --workspace --all-features --ignore-filename-regex 'crates/nautobot-openapi'
```

generate lcov (for ci or tooling):

```bash
cargo llvm-cov --workspace --all-features --ignore-filename-regex 'crates/nautobot-openapi' --lcov --output-path lcov.info
```

ci enforces a minimum line coverage of 75% while excluding generated code.

## documentation

- add rustdoc for public apis
- include examples for new features
- update `README.md` and `CHANGELOG.md` for user-visible changes

## api design principles

1. ergonomics
2. type safety
3. consistency
4. stability

## releasing

see the release section of [`docs/dev.md`](docs/dev.md#release).

## issue reporting

use https://github.com/cyberwitchery/nautobot.rs/issues
