# nautobot.rs

rust client for the nautobot rest api.

## structure

- `crates/nautobot-openapi`: low-level generated bindings from the nautobot openapi spec.
- `crates/nautobot`: ergonomic rust client with typed helpers for every rest collection.
- `crates/nautobot-cli`: cli tool for interacting with nautobot.

## install

add to `Cargo.toml`:

```toml
[dependencies]
nautobot = "0.13"
tokio = { version = "1.0", features = ["full"] }
```

## version compatibility

CI is pinned to Nautobot 3.3.2. see [`docs/compat.md`](docs/compat.md) for release compatibility.

## quick start

```rust
use nautobot::{Client, ClientConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ClientConfig::new("https://nautobot.example.com", "your-token");
    let client = Client::new(config)?;

    // list devices
    let devices = client.dcim().devices().list(None).await?;
    println!("found {} devices", devices.count);

    Ok(())
}
```

## examples

### ergonomic helpers

with `client` from the quick start:

```rust
// ipam: list available ips in a prefix
let available_ips = client.ipam().list_available_ips_in_prefix("prefix-uuid", None).await?;
println!("available ips: {}", available_ips.count);

// dcim: trace an interface path
let trace = client.dcim().trace_interface("interface-uuid").await?;
println!("traced interface: {}", trace.name);

// extras: run a job
use nautobot::extras::JobInputRequest;
let response = client.extras().run_job("job-uuid", &JobInputRequest::new()).await?;

// any model by name, e.g. the target of a generic reference
let types = client.object_types().await?;
let interfaces = types.resource::<serde_json::Value>("virtualization.vminterface");
```

### cli

```bash
# set environment variables
export NAUTOBOT_URL=https://nautobot.example.com
export NAUTOBOT_TOKEN=your-token

# check status
cargo run -p nautobot-cli -- status

# list devices
cargo run -p nautobot-cli -- dcim devices list

# get a specific device by uuid
cargo run -p nautobot-cli -- dcim devices get <uuid>

# create a resource from json
cargo run -p nautobot-cli -- extras tags create --json '{"name":"test","content_types":["dcim.device"]}'
```

## features

- **every rest endpoint** of the pinned nautobot version via the generated `nautobot-openapi` bindings
- **ergonomic typed helpers** for every collection: dcim, ipam, extras, circuits, cloud, vpn, load balancers, and more
- **special endpoints**: trace, available-ips, job execution, git sync, etc.
- **pagination**: `Paginator` fetches one page per `next_page()` call, or every page with `collect_all()`
- **configurable retry logic** and timeout handling
- **tracing**: optional `tracing` feature for request lifecycle instrumentation
- **hooks**: `HttpHooks` trait for observing and mutating requests/responses
- **cli tool** for quick api interactions