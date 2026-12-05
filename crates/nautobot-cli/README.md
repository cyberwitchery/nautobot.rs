# nautobot-cli

[![crates.io](https://img.shields.io/crates/v/nautobot-cli.svg)](https://crates.io/crates/nautobot-cli)

a command-line interface (cli) for interacting with [nautobot](https://nautobot.com/), built using the `nautobot` rust crate.

## install

from crates.io, or from a checkout of this repo:

```bash
cargo install nautobot-cli
cargo install --path crates/nautobot-cli
```

## configuration

the url and token come from, highest precedence first:

1. the `--url` and `--token` flags
2. the `NAUTOBOT_URL` and `NAUTOBOT_TOKEN` environment variables
3. a profile in `nautobot-cli/config.toml` under the platform config dir (`~/.config` on
   linux, `~/Library/Application Support` on macos), picked with `--profile` (default: `default`)

```bash
export NAUTOBOT_URL=https://nautobot.example.com
export NAUTOBOT_TOKEN=your-api-token
```

see [`docs/cli.md`](docs/cli.md) for the profile format.

## usage

the cli supports a variety of commands mapping to nautobot's api structure.

### general status

check the status of the nautobot instance:

```bash
nautobot-cli status
```

### resource management

most resources support `list`, `get`, `create`, `update`, and `delete` operations.

#### list resources

```bash
# list all devices
nautobot-cli dcim devices list

# list all locations
nautobot-cli dcim locations list
```

#### get a specific resource

retrieve a resource by its uuid:

```bash
nautobot-cli dcim devices get <device-uuid>
```

#### create a resource

create a new resource using a json payload:

```bash
nautobot-cli extras tags create --json '{"name": "production", "content_types": ["dcim.device"]}'
```

### help

to see all available commands and subcommands:

```bash
nautobot-cli --help
```