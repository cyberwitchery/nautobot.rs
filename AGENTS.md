# agents

guidance for automated agents working in this repo.

## project overview
- `nautobot` is a rust client for the nautobot rest api.
- workspace:
  - `crates/nautobot`: public client crate.
  - `crates/nautobot-openapi`: generated bindings. avoid manual edits.
  - `crates/nautobot-cli`: cli for manual testing.
  - `scripts/`: schema fetch + codegen helpers.

## workspace layout
- root `Cargo.toml`: workspace definition.
- `crates/nautobot/src/`:
  - `lib.rs`: module tree and re-exports.
  - `client.rs`: http client + request handling.
  - `config.rs`: base url, token, timeouts, retries, prebuilt http client, client-builder callback, http hooks.
  - `hooks.rs`: `HttpHooks` trait for request/response lifecycle observation.
  - `error.rs`: error types.
  - `pagination.rs`: `Page<T>` + `Paginator<T>`.
  - `query.rs`: query builder.
  - `resource.rs`: generic crud `Resource<T>`, `BulkUpdate`, `BulkDelete`.
  - `object_types.rs`: every model with the rest route that serves it.
  - `status.rs`, `graphql.rs`, `metrics.rs`: status, graphql and metrics endpoints.
  - `circuits/`, `cloud/`, `core/`, `dcim/`, `extras/`, `ipam/`, `tenancy/`, `ui/`, `users/`, `virtualization/`, `wireless/`: one api module per app.
- `crates/nautobot-openapi/src/`: generated api bindings.
- `crates/nautobot-cli/src/`:
  - `main.rs`: entrypoint, the `ApiClient` trait over the client, token resolution.
  - `config.rs`: config file profiles.
  - `cli/`: the clap command tree (`commands.rs`), command dispatch (`dispatch.rs`), config and resource handlers (`handlers.rs`), per-app resource tables (`resources.rs`), output formatting (`output.rs`) and input helpers (`util.rs`).
- `crates/nautobot-cli/docs/cli.md`: cli guide. a test in `commands.rs` parses every `nautobot-cli` line in its bash blocks.

## local dev commands
- build: `cargo build`
- tests: `cargo test`
- lint: `cargo clippy --all-targets --all-features`
- format: `cargo fmt --all`
- assurance: `./scripts/run_assurance.sh`
- static analysis: `./scripts/run_static.sh`

## code generation workflow

generated bindings live under `crates/nautobot-openapi`. do not hand-edit.

before running codegen, confirm with the user that nautobot is running.

once nautobot is running locally:
1. fetch schema:
   ```bash
   ./scripts/fetch_schema.sh http://localhost:8000
   ```
2. generate code:
   ```bash
   ./scripts/generate.sh
   ```
3. validate:
   ```bash
   cargo test
   ```

## agent checklist
- confirm nautobot is running and reachable.
- do not start nautobot containers; the user manages that.
- ask for the base url if not `http://localhost:8000`.
- confirm `NAUTOBOT_TOKEN` is set before smoke tests.

## api wrapper patterns

when adding a new endpoint wrapper in `crates/nautobot/src/<app>/`:
- provide `list`, `paginate`, `get`, `create`, `patch`, `delete`.
- use `QueryBuilder` for filters; accept `Option<QueryBuilder>` in list/paginate.
- return `Page<T>` for list and `Result<T>` for single-item endpoints.
- keep signatures consistent.
- update `mod.rs` to export the api type and request/response structs.
- note: `Resource::paginate` returns `Result<Paginator<T>>`.
- a special endpoint (any method beyond crud) gets a cli command: a variant of the app's enum in `crates/nautobot-cli/src/cli/commands.rs` named like the method (`DcimCommand::TraceInterface` is `nautobot-cli dcim trace-interface`); dispatch it in `cli/dispatch.rs` and add a row to that module's request table test.

## documentation expectations
- add rustdoc for public apis and examples.
- update `README.md` and `CHANGELOG.md` for user-visible changes.
- update `crates/nautobot/docs/client.md` for client behavior changes.

## testing guidance
- add unit tests for new helper logic.
- prefer lightweight tests in `crates/nautobot/src/*`.
- avoid network calls unless explicitly requested.
- smoke tests live in `crates/nautobot/tests/smoke_local.rs` and are ignored by default.

## ground rules
- run tests before reporting a feature complete.
- call out coverage added or updated.
- if tests cannot be run, explain why.

## safety and conventions
- avoid breaking changes without discussion.
- keep client configuration validation strict.
- surface http status and response body on errors.
- keep ascii-only content unless a file already uses unicode.

## useful references
- `README.md`
- `CONTRIBUTING.md`
- `scripts/README.md`

## current behavior notes
- `Client::openapi_config()` returns `Result<Configuration>` and propagates reqwest builder errors.
- `QueryBuilder` serializes as repeated key/value pairs for use with `serde_urlencoded`.
- static analysis: `scripts/run_static.sh` sets `CARGO_HOME`, runs clippy with `--no-deps` and runs miri with isolation disabled.
- `.cargo/audit.toml` is tracked; other `.cargo` content is ignored.
