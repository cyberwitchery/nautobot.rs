# nautobot-cli

cli for the nautobot api. covers status checks, resource operations, and a raw mode for any endpoint.

## install

from this repo:

```bash
cargo install --path crates/nautobot-cli
```

## quickstart

```bash
nautobot-cli --url https://nautobot.example.com --token $TOKEN status
```

`--url`, `--token`, `--profile`, `--output`, `--select`, `--columns`, `--max-columns` and `--dry-run` are global (`nautobot-cli [OPTIONS] <COMMAND>`) and must come before the subcommand; every other flag (`--query`, `--json`, `--file` and the rest) belongs to the subcommand and comes after it.

## configuration

### config file

create `~/.config/nautobot-cli/config.toml` (or `~/Library/Application Support/nautobot-cli/config.toml` on macos):

```toml
[default]
url = "https://nautobot.example.com"
token_env = "NAUTOBOT_TOKEN"

[prod]
url = "https://nautobot.prod.example.com"
token_command = "pass show nautobot/prod-token"
timeout = 60
ssl_verify = true
output = "table"
```

### profile options

| option | description |
|--------|-------------|
| `url` | nautobot instance url |
| `token` | plain token (not recommended) |
| `token_env` | environment variable containing token |
| `token_command` | command to execute to get token |
| `timeout` | request timeout in seconds |
| `retries` | max retry attempts |
| `ssl_verify` | whether to verify ssl certificates |
| `output` | default output format (json, yaml, table) |

### token priority

token is resolved in this order:
1. `token_command` - execute shell command
2. `token_env` - read from environment variable
3. `token` - plain token string

### using profiles

```bash
# use default profile
nautobot-cli status

# use named profile
nautobot-cli --profile prod dcim devices list

# override profile settings
nautobot-cli --profile prod --url https://other.nautobot.com status
```

### config commands

```bash
# show config file path
nautobot-cli config path

# list available profiles
nautobot-cli config list

# show profile configuration
nautobot-cli --profile prod config show

# validate profile
nautobot-cli --profile prod config validate
```

## auth

via config file (recommended), or:

cli flags:
- `--url`
- `--token`

environment variables:
- `NAUTOBOT_URL`
- `NAUTOBOT_TOKEN`

priority: cli flags > environment variables > config file

## resources

resources live under their app: `dcim`, `ipam`, `circuits`, `cloud`, `tenancy`, `extras`, `users`, `virtualization`, `vpn`, `wireless`, `load-balancers` and `data-validation`. list them:

```bash
nautobot-cli resources
nautobot-cli resources dcim
nautobot-cli resources cloud
```

## common commands

a resource command is `<app> <resource> <action>`, where the action is `list`, `get`, `create`, `update`, `patch` or `delete`.

list:

```bash
nautobot-cli dcim devices list
nautobot-cli ipam prefixes list
nautobot-cli dcim devices list --query name=leaf-1 --query limit=5
nautobot-cli cloud cloud-accounts list
nautobot-cli load-balancers virtual-servers list
```

get by id:

```bash
nautobot-cli dcim devices get <uuid>
```

create:

```bash
nautobot-cli extras tags create --json '{"name":"test","content_types":["dcim.device"]}'
nautobot-cli ipam prefixes create --file prefix.json
```

update (put) or patch:

```bash
nautobot-cli dcim devices update <uuid> --file device.json
nautobot-cli dcim devices patch <uuid> --json '{"serial":"abc123"}'
```

delete:

```bash
nautobot-cli dcim devices delete <uuid>
```

## status, types and schema

```bash
nautobot-cli status
nautobot-cli types
nautobot-cli schema
nautobot-cli schema --format yaml
```

`types` lists every model with the api route that serves it. `schema` fetches the openapi schema as json, or as yaml with `--format yaml`.

## graphql

nautobot's graphql api is read-only. pass the query inline or from a file, and variables as a json object:

```bash
nautobot-cli graphql --query '{ devices { name } }'
nautobot-cli graphql --query-file ./query.graphql --vars '{"limit":5}'
```

## metrics

```bash
nautobot-cli metrics
```

this requests `/api/metrics/`, which nautobot 3.3.2 does not serve, so it gets a 404. nautobot serves prometheus metrics only at the root `/metrics/`, and only with `NAUTOBOT_METRICS_ENABLED`; `raw` cannot return them either, since it parses every response as json.

## special endpoints

endpoints beyond crud are subcommands of their app, named after the library method that calls them (`nautobot-cli <app> --help` lists them). every other word after the app is a resource name. commands that send a request body take `--json` or `--file`; list commands take repeatable `--query key=value`; writes honour `--dry-run`.

```bash
# circuits
nautobot-cli circuits trace-circuit-termination <uuid>

# core and ui
nautobot-cli core render-jinja-template --json '{"template_code":"{{ 1 + 1 }}","context":{}}'
nautobot-cli ui render-jinja-template --json '{"template_code":"{{ 1 + 1 }}","context":{}}'

# dcim
nautobot-cli dcim get-connected-device --peer-device leaf-1 --peer-interface eth0
nautobot-cli dcim get-device-napalm <uuid>
nautobot-cli dcim list-front-port-paths <uuid>
nautobot-cli dcim list-rear-port-paths <uuid>
nautobot-cli dcim list-rack-elevation <uuid> --query face=front
nautobot-cli dcim list-location-stats <uuid>
nautobot-cli dcim trace-interface <uuid>
nautobot-cli dcim trace-console-port <uuid>
nautobot-cli dcim trace-console-server-port <uuid>
nautobot-cli dcim trace-power-port <uuid>
nautobot-cli dcim trace-power-outlet <uuid>
nautobot-cli dcim trace-power-feed <uuid>

# extras
nautobot-cli extras list-condition-presets
nautobot-cli extras sync-git-repository <uuid>
nautobot-cli extras run-graphql-query <uuid> --json '{"variables":{}}'
nautobot-cli extras list-job-result-logs <uuid>
nautobot-cli extras run-job <uuid> --json '{"data":{}}'
nautobot-cli extras run-job-by-name <name> --json '{"data":{}}'
nautobot-cli extras get-job-by-name <name>
nautobot-cli extras list-job-notes-by-name <name>
nautobot-cli extras create-job-note-by-name <name> --json '{"note":"ran by hand"}'
nautobot-cli extras list-job-variables <uuid>
nautobot-cli extras list-job-variables-by-name <name>
nautobot-cli extras approve-scheduled-job <uuid>
nautobot-cli extras deny-scheduled-job <uuid>
nautobot-cli extras dry-run-scheduled-job <uuid>
nautobot-cli extras check-secret <uuid>
nautobot-cli extras list-dynamic-group-members <uuid>

# ipam
nautobot-cli ipam list-available-ips-in-prefix <uuid>
nautobot-cli ipam allocate-ips-in-prefix <uuid> --json '[{"status":"<status uuid>"}]'
nautobot-cli ipam list-available-prefixes-in-prefix <uuid>
nautobot-cli ipam allocate-prefixes-in-prefix <uuid> --json '{"prefix_length":28,"status":"<status uuid>"}'
nautobot-cli ipam list-available-vlans-in-group <uuid>
nautobot-cli ipam allocate-vlans-in-group <uuid> --json '[{"name":"v100","status":"<status uuid>"}]'

# users
nautobot-cli users get-config
```

file proxy downloads return a file rather than json, so they have no command; use the library's `download_file_proxy`.

## output formats

```bash
nautobot-cli --output json status
nautobot-cli --output yaml status
nautobot-cli --output table status
```

select a field with a dot path:

```bash
nautobot-cli --select nautobot-version status
nautobot-cli --select results.name dcim devices list
```

### table output options

control which columns are shown:

```bash
# explicit columns
nautobot-cli --output table --columns id,name,status dcim devices list

# limit auto-selected columns (default: 6)
nautobot-cli --output table --max-columns 10 dcim devices list
```

over a list of plain values (e.g. `--select results.id`), a single `--columns` name heads the column, whether or not any rows came back. two or more names, or a list that mixes plain values with objects or nested lists, fall back to a single `value` column.

## dry run

print the request for write operations without sending them:

```bash
nautobot-cli --dry-run raw --method POST --path ipam/vrfs/ --json '{"name":"blue"}'
```

## raw requests

use `raw` for any endpoint:

```bash
nautobot-cli raw --method GET --path dcim/devices/ --query "name=leaf-1" --query "limit=5"
nautobot-cli raw --method POST --path ipam/vrfs/ --json '{"name":"blue","rd":"65000:100"}'
nautobot-cli raw --method GET --path dcim/devices/ --header "Accept: application/json; version=3.2"
```

notes:
- `--path` is api-relative, e.g. `dcim/devices/`
- a leading `api/` is stripped if present
- repeat `--query key=value` for multiple params
- repeat `-H "name: value"` or `--header "name: value"` for multiple request headers

## help

```bash
nautobot-cli --help
nautobot-cli config --help
nautobot-cli dcim --help
```
