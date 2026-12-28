# changelog

## [unreleased]

### client
- every collection of nautobot 3.3 has a typed accessor. new are `Client::vpn()`, `Client::load_balancers()` and `Client::data_validation()`, approval workflows with their stages and definitions, archived job logs, job results and object changes (`extras`), cable types, cables to cable terminations and device cluster assignments (`dcim`), and ip address ranges (`ipam`). `RESOURCE_PATHS` on each api lists its paths
- `extras().list_condition_presets()` lists the condition presets, which nautobot serves without pages
- references to a content type have an integer id, as nautobot sends it. reading a data compliance record, or a device or virtual machine whose local config context data has an owner, failed before. breaking: the type of `local_config_context_data_owner_content_type` changes
- the user of an approval workflow stage response is a short reference, and the size of an ip address range is an `f64`, since an ipv6 range can hold more addresses than an integer type fits

### cli
- the same collections are resources: `vpn`, `load-balancers` and `data-validation` are new groups, and `extras approval-workflows`, `dcim cable-types`, `ipam ip-address-ranges` and the others are listed by `resources`
- `extras list-condition-presets`

### ci
- bump integration CI from Nautobot 3.3.0 to 3.3.2 (closes #121)

### openapi
- regenerate bindings from Nautobot 3.3.2. its schema only lists the job result states in another order, so there are no api changes

## [0.13.0] - 2026-12-28

### ci
- bump integration CI from Nautobot 3.2.8 to 3.3.0 (closes #93)

### openapi
- regenerate bindings from Nautobot 3.3.0, which adds archived job results, job logs and object changes (`/extras/archived-*`), condition presets, and weight and depth units on device and module types
- **breaking:** the nested `{id, object_type, url}` reference that requests take for related objects is renamed from `BulkWritableCableRequestStatus` (and `BulkWritableIpAddressRangeRequestNamespace`) to `ArchivedJobLogEntryJobResult`, e.g. `IpAllocationRequest::new(ArchivedJobLogEntryJobResult::new())`. the generator names a shared inline type after the first schema that uses it, and 3.3's archived schemas come first
- **breaking:** for the same reason `JobResultStatus` is now `ArchivedJobResultStatus`, `ObjectChangeAction` is `ArchivedObjectChangeAction`, and `RackOuterUnit` is `DeviceTypeDepthUnit`
- **breaking:** nautobot renamed `ModuleTypeRequest` and `PatchedModuleTypeRequest` to `WritableModuleTypeRequest` and `PatchedWritableModuleTypeRequest` (which gain `weight` and `weight_unit`), and `OuterUnitEnum` to `RackDimensionUnitChoices`
- **breaking:** approval workflow stage requests no longer have `state`, and approval workflow requests no longer have `current_state`, since nautobot 3.3 makes both read-only
- **breaking:** on the device type list, `depth` is now the filter on a device type's physical depth (`Option<Vec<i32>>`); nautobot 3.3's schema has no nesting depth parameter there. elsewhere the nesting `depth` allows at most 5 (was 10)

## [0.12.0] - 2026-12-05

### client
- `QueryBuilder::build` is deprecated; it returns the builder unchanged (refs #85)
- concurrent first calls to `Client::object_types` share one fetch of the schema and content types instead of each fetching both (fixes #85)
- **breaking:** special endpoints are named verb first and match netbox.rs, e.g. `interface_trace` -> `trace_interface`, `prefix_available_ips` -> `list_available_ips_in_prefix`, `allocate_prefix_ips` -> `allocate_ips_in_prefix`, `connected_device` -> `get_connected_device`, `job_run` -> `run_job`, `scheduled_job_approve` -> `approve_scheduled_job`, `swagger_json` -> `get_swagger_json`, `UsersApi::config` -> `UsersApi::get_config` (fixes #82)
- **breaking:** `Resource::new`, `Paginator::new`, the http verbs on `Client` (`get`, `get_with_params`, `post`, `put`, `patch`, `delete`, `delete_with_body`) and the `hooks` module are crate-private, as in netbox.rs. use the new `Client::resource(path)` (or `Resource::dynamic`) for an endpoint without an accessor, `Client::request_raw` for any other request, and `nautobot::HttpHooks` for hooks (fixes #82)

### cli
- `raw` accepts repeatable `-H`/`--header "name: value"` request headers (refs #84)
- table output over a list of plain values with `--columns` (e.g. `--select results.id --columns id`) prints the values instead of only the header line. a single name heads the column; two or more names, a blank name, or a list that mixes plain values with objects or nested lists fall back to `value` (refs #84)
- every special endpoint except file proxy downloads has a command under its app, named like the library method: `dcim trace-interface ID`, `ipam allocate-ips-in-prefix ID --json ...`, `extras run-job-by-name NAME --json ...`, `extras approve-scheduled-job ID`, and `core`/`ui render-jinja-template --json ...` (fixes #84)
- **breaking:** `connected-device` is now `dcim get-connected-device` and `users-config` is now `users get-config` (fixes #84)

### openapi
- **breaking:** request models (`*Request`, `Patched*Request`) no longer derive `Deserialize`; they are only sent. `nautobot-openapi` builds in about half the time

## [0.11.0] - 2026-11-13

### client
- `BulkUpdate` and `BulkDelete` ids are strings: nautobot identifies objects by uuid, and the `u64` they took could not address any object. `new` takes anything `Into<String>`

### cli
- `--token` and `NAUTOBOT_TOKEN` take precedence over a profile's `token_command` and `token_env`, as documented. the profile's token command no longer runs when either is set. an empty `--token` or `NAUTOBOT_TOKEN` counts as unset and falls back to the profile (fixes #83)

### fixed
- `Paginator::collect_all()` and `LimitedPaginator::collect_all()` no longer preallocate from the `count` the server reports, so a page claiming a huge count can't make them panic with a capacity overflow
- `Paginator` no longer follows an absolute `next` link outside `/api/` by requesting `<base>/api/https://…`: the page that carried the link is still returned, and the following call returns a `Pagination` error
- `Resource::paginate` with a query keeps the path's trailing slash, requesting `dcim/devices/?…` instead of `dcim/devices?…` (fixes #81)

### ci
- bump integration CI from Nautobot 3.2.7 to 3.2.8 (refs #78)

### openapi
- regenerate bindings from Nautobot 3.2.8
- **breaking:** `protocol` on `VirtualServer`, `VirtualServerRequest` and `BulkWritableVirtualServerRequest` is `Option<Protocol>`, since nautobot no longer requires it. the `new` constructors of the two request types no longer take it
- **breaking:** `ObjectChange.change_context` is `Option<ChangeContextEnum>` (`web`, `job`, `job-hook`, `orm`, `unknown`) instead of `Option<String>`
- add the `is_multi_connector` filter to `DcimCableTypesListParams`. `JobStatusEnum` variants are reordered

## [0.10.0] - 2026-11-01

### client
- add `Client::object_types()`: every content type as `app_label.model`, with the rest route that serves it, read from the openapi schema (nautobot reports none per model). `ObjectTypes` has `get`, `resource::<T>`, `for_url` and `iter`; the first call fetches, later calls on the client or its clones reuse it
- `Resource::new` takes an owned path as well as a `&'static str`

### cli
- add `types`: every model with the route that serves it

### fixed
- `Paginator` follows the absolute `next` link nautobot sends, so `collect_all()` and `next_page()` past the first page read the next page instead of failing with a 404

### ci
- bump integration CI from Nautobot 3.2.6 to 3.2.7 (refs #66)

### openapi
- regenerate bindings from Nautobot 3.2.7; endpoints, filter types, model fields and enum values are unchanged. `JobStatusEnum` variants are reordered
- **breaking:** the `id` of nested references (`status`, `role`, `location`, `device_type`, ... on every model) is a `uuid::Uuid`. it was generated as an empty struct that failed to deserialize any id, so typed reads of objects with a foreign key failed, e.g. listing devices, and a reference set on a write model serialized as `{"id":{}}`. `ApprovalWorkflowApprovalWorkflowDefinitionId` is removed
- **breaking:** blank-able choice fields (`duplex`, `cancel_type`, `mode`, `face`, `provided_contents`, ...) are per-model enums with an `Empty` variant for `""`, e.g. `interface_template::Duplex`; `type` fields get `RHashType`. they were generated as empty structs that failed to deserialize any value, e.g. reading a job result or an interface template. the 35 wrapper types such as `JobResultCancelType`, `BulkWritableInterfaceTemplateRequestDuplex` and `Model8021QMode` are removed, and the virtual server constructors take `Protocol`
- **breaking:** `breaker_pole_count` on the writable power feed requests is an `i32`. `PatchedWritablePowerFeedRequestBreakerPoleCount` is removed
- **breaking:** the `type` of `Cable` is a `CableTypeChoice`, and `CableType` is the cable type model (`name`, `manufacturer`, `polarity_method`, ...). the `{value, label}` choice object was generated under the same name and overwrote the model, so reading cable types decoded every one as `CableType { value: None, label: None }` without an error. `cable_type::Value` and `cable_type::Label` move to `cable_type_choice`

## [0.9.1] - 2026-10-14

### cli
- release binaries are built against rustls 0.23.46, which fixes RUSTSEC-2026-0346, 0347, 0348 and 0349

## [0.9.0] - 2026-10-14

### cli
- yaml output uses serde-saphyr instead of the deprecated serde_yaml, dropping the unmaintained unsafe-libyaml (RUSTSEC-2024-0449). strings are now double-quoted, and yaml 1.1 words like `yes` are quoted

### ci
- bump integration CI from Nautobot 3.2.5 to 3.2.6 (closes #58)

### openapi
- regenerate bindings from Nautobot 3.2.6
- **breaking:** vpn profile phase 1 and phase 2 policy assignments drop `custom_fields` and `relationships` (and `notes_url` on the read models), since upstream no longer serves them
- **breaking:** `vpn_vpn_tunnel_endpoints_list` loses the `source_ipaddress__isnull` and `source_ipaddress__n` filters

## [0.8.0] - 2026-09-21

### ci
- bump integration CI from Nautobot 3.2.4 to 3.2.5 (closes #55)

### openapi
- regenerate bindings from Nautobot 3.2.5. the rest api is unchanged: same paths, same models, and the 3.2.5 security fixes do not reach the public schema. only `JobStatusEnum` moves, and its variants are reordered rather than changed
- **breaking:** generated api functions take one params struct instead of positional parameters: `dcim_devices_list(&config, DcimDevicesListParams { asset_tag: Some(vec![..]), ..Default::default() })`. all 1675 parameterised functions are affected. the structs derive `Default`, so a caller that spreads it keeps compiling when upstream adds a filter (closes #53)

### scripts
- `generate.sh` passes `useSingleRequestParameter=true` to the generator
- `release_local.sh` refuses to start when `docs/compat.md` has no row for the version being released or has lost its `main` row, the guard netbox.rs added after 0.7.0 shipped without a row. nautobot.rs 0.6.0 shipped without one for want of the same check
- `generate.sh` deletes the generator's `.travis.yml` and `git_push.sh` after generating, instead of leaving them for the next regen to re-add

## [0.7.0] - 2026-09-12

### ci
- bump integration CI from Nautobot 3.2.2 to 3.2.4 (closes #48)

### openapi
- regenerate bindings from Nautobot 3.2.4; saved views gain a set-default endpoint (`extras_saved_views_set_default_create` and `extras_saved_views_set_default_destroy`)
- **breaking:** saved-view `owner` is no longer a required request field. `SavedView::new`, `SavedViewRequest::new` and `BulkWritableSavedViewRequest::new` drop the parameter, `SavedView::owner` becomes `Option<Box<SavedViewOwner>>` (was `Box<BulkWritableSavedViewRequestOwner>`), and the two request models drop the field entirely
- **breaking:** `dcim_cables_to_cable_terminations_list`, `load_balancers_load_balancer_pool_member_certificate_profile_assignments_list` and `load_balancers_virtual_server_certificate_profile_assignments_list` gain a `q` search filter. it is a positional parameter, so existing callers pass `None`

### docs
- `docs/compat.md` gains the 0.6.0 row the release did not add, and the `main` row moves to 3.2.4

## [0.6.0] - 2026-09-06

### changed
- `nautobot-cli --help` now describes the binary as `cli client for the nautobot api` instead of `CLI tool for testing Nautobot API client` (closes #42)

### openapi
- regenerate bindings from Nautobot 3.2.2 (new endpoints: ip-address-ranges, cable-types, cables-to-cable-terminations, job-result cancellation; removed: approval-workflow-stage-responses)
- cable writes reshaped upstream: `WritableCableRequest::new` takes only `status`, the four termination fields are now optional, and `cable_type`/`terminations` are new
- renames to expect at the call site: interface `mode` is `Model8021QMode`, computed-field writes use `WritableComputedFieldRequest`, and the shared `status`/`namespace` types are `BulkWritableCableRequestStatus`/`BulkWritableIpAddressRangeRequestNamespace`

### ci
- bump integration CI from Nautobot 3.1.6 to 3.2.2 (closes #40)

### docs
- `docs/compat.md` covers every tagged release; 0.5.0 was missing and the pre-0.3.1 releases now have their own row

## [0.5.0] - 2026-08-07

### changed
- **breaking:** regenerate the `nautobot-openapi` bindings against nautobot 3.1.6; ci integration pin and the compat table updated to 3.1.6. two public items moved with the schema: the `128gfc-sfp28` interface-type variant is renamed `Variant128gfcQsfp28` (was `Variant128gfcSfp28`), and `protocol` on the interface-redundancy-group request models is now `Option<_>` rather than required, so a `match` on the first or a struct literal for the second needs updating

### fixed
- `DELETE` requests now retry on transient errors (429 rate-limited, 500+ server errors) with exponential backoff, like the other methods (previously the `should_retry` guard rejected them, so the surrounding `retry_loop` never actually retried a delete)
- `generate.sh` normalizes the generated crate's reqwest to the workspace `0.13` (`rustls`/`query`) instead of a stale `0.12`/`rustls-tls`, which was pulling a duplicate reqwest into the dependency graph and breaking the build on regen

## [0.4.3] - 2026-07-05

### fixed
- graphql queries now go through the shared `retry_loop`/`execute_request` path, gaining retry-on-429, exponential backoff, hook callbacks, and tracing (previously called `http_client().post().send()` directly)

### changed
- extract CLI subcommand handlers from monolithic `main.rs` into `cli/` module directory (`handlers.rs`, `resources.rs`, `output.rs`, `util.rs`)
- `Client::retry_loop` and `Client::should_retry` accept an `idempotent` flag to allow retrying non-GET requests (used by graphql)

## [0.4.2] - 2026-06-18

### fixed
- cap retry backoff at 30 seconds via `RETRY_MAX_BACKOFF` (previously grew unbounded at high attempt counts)
- `openapi_config` now builds its HTTP client with `User-Agent` and `Content-Type` default headers (previously only forwarded `extra_headers`). `Authorization` is omitted from default headers because the generated openapi code adds it per-request via `api_key`, avoiding a duplicate header.
- `LimitedPaginator::collect_all` no longer over-allocates: capacity is capped at `max_pages * page_size` instead of the total `count` across all pages
- replace leftover NetBox references with Nautobot in comments and strings

### changed
- bump `reqwest` from 0.12 to 0.13 (the `rustls-tls` feature is renamed to `rustls`, and `RequestBuilder::query` now requires the `query` feature — both handled internally)
- extract `delete_inner` helper to deduplicate `delete`/`delete_with_body` (mirrors netbox.rs)
- `Paginator::collect_all` pre-allocates the result `Vec` using `page.count` from the first page

### openapi
- update schema baseline and generated bindings from Nautobot 3.1.2 to 3.1.4 (no structural changes — only version strings in comments and user-agent)

### ci
- bump integration CI from Nautobot 3.1.2 to 3.1.3 (closes #18)
- bump integration CI from Nautobot 3.1.3 to 3.1.4 (closes #30)
- split integration into parallel smoke and golden jobs, and drop the 'big' runner across all workflows
- add Dependabot version-update config (grouped weekly)

## [0.4.1] - 2026-05-31

### build
- gate per-tag API modules (`dcim_api`, `ipam_api`, `vpn_api`, etc.) behind `#[cfg(not(docsrs))]` so docs.rs skips compiling them. The high-level `nautobot` client only uses `apis::configuration` (plus re-exports `apis`), so users on crates.io see no change; only `docs.rs/nautobot-openapi/` loses the per-tag pages. Mirrors the netbox.rs 0.5.3 fix.
- added `crates/nautobot-openapi/build.rs` that translates docs.rs's `DOCS_RS=1` env into `cfg(docsrs)`.
- `scripts/generate.sh` post-processing keeps the gates on subsequent regenerations.

### openapi
- regenerate bindings from Nautobot 3.1.2 (removes `image_height`/`image_width` from image-attachment request bodies, `current_head` from git-repository request bodies)

### ci
- bump integration CI from Nautobot 3.1.0 to 3.1.1 (closes #12)
- bump integration CI from Nautobot 3.1.1 to 3.1.2, update OpenAPI schema baseline (closes #14)

## [0.4.0] - 2026-04-26

### workspace
- bump MSRV from 1.85 to 1.91 (`floor_char_boundary` requires ≥1.82)

### cli
- print a warning to stderr when the config file exists but cannot be parsed, instead of silently ignoring the error
- fix `compact_json` panic on multi-byte UTF-8: use `floor_char_boundary` instead of raw byte offset for truncation

### openapi
- regenerate bindings from Nautobot 3.1.0 (new models: approval workflows, data validation, load balancers, VPN; removed: `BulkWritableCableRequestStatus`, `ScheduledJobApprovedByUser`)
- remove autogenerated markdown docs from openapi crate
- allow `clippy::all` on generated code to prevent CI failures from generator quirks

### ci
- bump integration CI from Nautobot 2.4.27 to 3.1.0 (closes #1)
- update OpenAPI schema baseline to Nautobot 3.1.0
- add live OpenAPI schema artifact upload to integration workflow
- re-enable oasdiff breaking-change check (baseline now matches CI version)

## [0.3.1] - 2026-02-21

### cli
- fix table output: render explicit `--columns` headers even when the result set is empty

### client
- add `DcimApi::location_stats()` to retrieve statistics for a location and its descendants
- add `on_error` hook test exercising the transport-failure path in `execute_request`

### openapi
- regenerate bindings from Nautobot 2.4.27; new models: `Stats`, `PaginatedStatsList`, `DuplexEnum`, `InterfaceDuplex`, `BulkWritableInterfaceTemplateRequestDuplex`; new endpoints: `dcim/locations/{id}/stats/`, scheduled-job delete operations

### ci
- add GitHub Actions integration workflow with pinned Nautobot 2.4.27 service container running smoke + golden tests
- add OpenAPI schema breaking-change detection via oasdiff in integration workflow
- add weekly upstream drift detection (`upstream-check.yml`) with automatic issue creation on new upstream releases
- add `docs/compat.md` compatibility matrix mapping client releases to tested Nautobot versions

### examples
- add `examples/hooks.rs` demonstrating `HttpHooks` (header injection, response timing, error reporting)

### docs
- update `AGENTS.md` to document `config.rs` new fields and `hooks.rs`

## [0.3.0] - 2026-02-20

### release
- add release SBOM generation and upload (CycloneDX)

### client
- add optional `tracing` feature for request lifecycle instrumentation (URL build, send/response timing, retries, and error classification)
- add configurable HTTP extension points: injected prebuilt reqwest client, client-builder callback, and request/response hooks (`HttpHooks`)
- add `query_typed<T>` on `GraphqlApi` to deserialize graphql `data` into a typed struct directly

### tests
- add golden output test harness for CLI (`cargo test -p nautobot-cli --test golden`)

## [0.2.0] - 2026-01-25

### features
- **config file support**: added `~/.config/nautobot-cli/config.toml` with named profiles
- **token sources**: three-tier token resolution (token_command > token_env > token)
- **config subcommand**: `nautobot-cli config {path,list,show,validate}` for profile management
- **`--profile` flag**: select configuration profile (default: "default")
- **`--columns` flag**: explicit column selection for table output (comma-separated)
- **`--max-columns` flag**: limit auto-selected columns in table output (default: 6)
- cli now at feature parity with netbox-cli for configuration and table output

### changes
- `--url` and `--token` are now optional when using config file or environment variables
- `--output` format can be set in config file profile

## [0.1.1] - 2026-01-23

### features
- exposed `Resource::new`, `Paginator::new`, and generic `Client` request methods (`get`, `post`, `put`, `patch`, `delete`) to allow generic/dynamic API adapters (like `alembic`).

## [0.1.0] - 2026-01-23

### documentation
- aligned documentation style with `netbox.rs` (lowercase, code-heavy)
- added comprehensive `README.md` for `nautobot` and `nautobot-cli` crates
- added functional examples in `crates/nautobot/examples/` (`status`, `raw_request`, `graphql_query`)
- updated cli documentation to reflect full resource coverage

### features
- full cli support for standard api operations

## [0.0.1] - 2026-01-22

### initial release
- initial project setup mirroring netbox.rs
- client library with comprehensive structure
- cli with initial set of commands
- openapi generation infrastructure

[0.13.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.9.1...v0.10.0
[0.9.1]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.4.3...v0.5.0
[0.4.3]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/cyberwitchery/nautobot.rs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/cyberwitchery/nautobot.rs/releases/tag/v0.2.0
[0.1.1]: https://github.com/cyberwitchery/nautobot.rs/releases/tag/v0.1.1
[0.1.0]: https://github.com/cyberwitchery/nautobot.rs/releases/tag/v0.1.0
[0.0.1]: https://github.com/cyberwitchery/nautobot.rs/releases/tag/v0.0.1
