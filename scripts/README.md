# nautobot api generation scripts

scripts for generating the nautobot openapi client.

## workflow

### 1. start nautobot

use the official nautobot-docker setup or similar. nautobot-docker-compose serves on 8080,
not the scripts' 8000 default: see [`docs/local-nautobot.md`](../docs/local-nautobot.md).

wait until nautobot is ready.

### 2. regenerate bindings

```bash
./scripts/regen.sh http://localhost:8000
```

this fetches the schema, generates bindings, verifies the build, and checks idempotency.

alternatively, run the steps individually:

```bash
./scripts/fetch_schema.sh http://localhost:8000  # writes scripts/openapi-schema.json
./scripts/generate.sh                             # writes crates/nautobot-openapi/src/
```

the generated code is committed so users do not need java/npm/docker to build.

the generator uses a pinned image by default:
`openapitools/openapi-generator-cli:v6.6.0`.

override with:

```bash
OPENAPI_GENERATOR_VERSION=v6.6.0 ./scripts/generate.sh
OPENAPI_GENERATOR_IMAGE=openapitools/openapi-generator-cli:v6.6.0 ./scripts/generate.sh
```

notes about the generator:
- uses workspace version as `packageVersion`
- passes `useSingleRequestParameter=true`, so each parameterised function takes one
  `<Operation>Params` struct instead of positional parameters. the structs derive
  `Default`, so callers spread `..Default::default()` and survive upstream filter
  additions
- normalizes the schema first with `scripts/normalize_schema.py`, see
  [schema normalization](#schema-normalization)
- injects crate-level allow attributes in `crates/nautobot-openapi/src/lib.rs`
- normalizes the reqwest dependency in the generated `Cargo.toml`: `^0.13`, default
  features off, features `json`, `multipart`, `rustls` and `query`

## schema normalization

`scripts/normalize_schema.py` rewrites `scripts/openapi-schema.json` into
`scripts/openapi-schema.normalized.json` (gitignored), which is what the generator reads.

first, across `components.schemas`:

- `hoist_shadowing_choices`: an inline `{value, label}` choice object whose generated model
  file would overwrite a schema's (`model_file` mirrors the generator's file naming) moves
  into its own `<Schema>_<prop>_choice` schema, e.g. `Cable.type` becomes `CableTypeChoice`
  instead of replacing `CableType`
- `correct_mistyped_properties`: `ApprovalWorkflowStageResponse.user` becomes the short
  reference nautobot sends instead of a whole `User`, and `IPAddressRange.size` a double,
  because an ipv6 range can hold more addresses than an integer type fits

then on every object in the document, in this order, before descending into it (the
`oneOf` rules collapse shapes the generator would emit as empty structs):

- `drop_readonly_required`: read-only properties leave `required`, so their generated
  fields are `Option`s
- `drop_integer_enums`: an integer schema whose `enum` holds only integers loses `enum`
  and `x-spec-enum-id`, so it is generated as a plain integer
- `simplify_oneof_strings`: a `oneOf` whose branches are all strings becomes a plain string
- `integer_content_type_ids`: the id of a reference named `*content_type` becomes an integer,
  since content types are the references without a uuid
- `collapse_oneof_uuid_or_integer`: a `oneOf` of a uuid string and an integer, the id of a
  nested reference, becomes the uuid
- `collapse_oneof_blank_enum`: a `oneOf` of a string enum `$ref` and `BlankEnum` becomes
  that enum inline, with `""` added
- `collapse_oneof_null_enum`: a `oneOf` of an integer enum `$ref` and `NullEnum` becomes a
  nullable integer
- `flatten_nested_arrays`: an array of arrays becomes an array of the inner items

and on the object's own keys:

- `enum` values `"---------"` become `"none"`
- `sanitize_doc_text` rewrites `description`, `summary` and `title` strings for rustdoc:
  `<a href="url">text</a>` becomes `text (<url>)`, a literal `<id>` becomes `{id}`, and bare
  `http(s)://` urls are wrapped in `<…>`, with trailing punctuation kept outside

## update for a new nautobot version

1. update the nautobot-docker image tag
2. run fetch + generate
3. update workspace version
4. run `cargo test`
5. update `CHANGELOG.md`
6. commit

## manual schema download

```bash
curl -fsSL https://nautobot.example.com/api/schema/?format=json \
  -H "Authorization: Token YOUR_TOKEN" \
  -o scripts/openapi-schema.json
```

## generator options

we use openapi generator with the `rust` generator and set `packageName`,
`packageVersion` and `useSingleRequestParameter`. to customize further, edit the
`--additional-properties` line in `scripts/generate.sh`.

see https://openapi-generator.tech/docs/generators/rust

## environment variables

| variable | default | description |
|----------|---------|-------------|
| `NAUTOBOT_URL` | `http://localhost:8000` | nautobot instance url |
| `NAUTOBOT_TOKEN` | (none) | api token for authenticated schema access |
| `OPENAPI_GENERATOR_VERSION` | `v6.6.0` | openapi-generator docker tag |
| `OPENAPI_GENERATOR_IMAGE` | `openapitools/openapi-generator-cli:${VERSION}` | full docker image |
| `SKIP_IDEMPOTENCY` | (unset) | set to `1` to skip idempotency check in regen.sh |

## local release script

run the local release checklist with:

```bash
./scripts/release_local.sh
```

set `SKIP_COVERAGE=1` to skip coverage.

notes:
- `nautobot-openapi` must be published before `nautobot`
- the script packages `nautobot` with `--no-verify` because the dependency is not on crates.io yet

## local assurance script

run the local assurance checks with:

```bash
./scripts/run_assurance.sh
```

this runs:
- `cargo doc --workspace --all-features --no-deps`
- `cargo llvm-cov --workspace --all-features --ignore-filename-regex 'crates/nautobot-openapi' --fail-under-lines 75`
- `./scripts/run_smoke.sh`
- `./scripts/run_cli_smoke.sh`

requirements:
- `cargo-llvm-cov` installed
- `NAUTOBOT_TOKEN` set for smoke tests

## local static analysis script

run the static checks with:

```bash
./scripts/run_static.sh
```

this runs:
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo audit`
- `cargo +nightly miri test`

requirements:
- `cargo-audit` installed
- `miri` component installed
- nightly toolchain available for miri
