# client library

this crate provides a typed, ergonomic client for the nautobot rest api.

## install

```toml
[dependencies]
nautobot = "0.13"
tokio = { version = "1.0", features = ["full"] }
```

optional tracing instrumentation:

```toml
[dependencies]
nautobot = { version = "0.13", features = ["tracing"] }
tokio = { version = "1.0", features = ["full"] }
tracing-subscriber = "0.3"
```

tiny runtime setup example:

```rust,ignore
use nautobot::{Client, ClientConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter("nautobot=trace")
        .init();

    let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
    let _ = client.status().status().await?;
    Ok(())
}
```

## create a client

```rust,no_run
use nautobot::{Client, ClientConfig};

fn example() -> Result<(), Box<dyn std::error::Error>> {
    let config = ClientConfig::new("https://nautobot.example.com", "token");
    let _client = Client::new(config)?;
    Ok(())
}
```

## auth and config

```rust,no_run
use std::time::Duration;
use nautobot::ClientConfig;
use reqwest::header::{HeaderName, HeaderValue};

fn example() {
    let _config = ClientConfig::new("https://nautobot.example.com", "token")
        .with_timeout(Duration::from_secs(60))
        .with_max_retries(5)
        .with_ssl_verification(false)
        .with_header(
            HeaderName::from_static("x-nautobot-client"),
            HeaderValue::from_static("custom"),
        );
}
```

## retries

a request that times out, fails to connect, or gets a 429 or 5xx is retried up to
`with_max_retries(n)` times (default 3). only `GET` and `DELETE` requests and
`graphql().query`/`query_typed` are retried; `POST`, `PUT` and `PATCH` are sent once,
including `extras().run_graphql_query()`. `extras().download_file_proxy()` sends its request
directly and is never retried. the first retry waits 200ms, each further one twice as long,
plus up to 25% jitter (at most 500ms), capped at 30s.

## http customization hooks

for cross-cutting behavior, you can inject a prebuilt `reqwest::Client`,
customize the internal client builder, and attach request/response hooks.

```rust,no_run
use nautobot::{Client, ClientConfig, HttpHooks};
use reqwest::{Method, Request, StatusCode};
use std::time::Duration;

struct MetricsHook;

impl HttpHooks for MetricsHook {
    fn on_request(&self, _method: &Method, _path: &str, request: &mut Request) -> nautobot::Result<()> {
        request
            .headers_mut()
            .insert("x-client-hook", "enabled".parse().expect("valid header value"));
        Ok(())
    }

    fn on_response(&self, method: &Method, path: &str, status: StatusCode, duration: Duration) {
        println!("{method} {path} -> {status} in {duration:?}");
    }
}

fn example() -> Result<(), Box<dyn std::error::Error>> {
    let prebuilt = reqwest::Client::builder()
        .pool_max_idle_per_host(4)
        .build()?;

    let config = ClientConfig::new("https://nautobot.example.com", "token")
        .with_http_client(prebuilt)
        .with_http_hooks(MetricsHook);

    let _client = Client::new(config)?;
    Ok(())
}
```

precedence and behavior:
- `with_http_client(...)` takes precedence over `with_http_client_builder(...)`.
- hooks run for all client-driven HTTP requests (`Resource<T>`, special endpoint helpers, and `request_raw`), except `extras().download_file_proxy()`.
- hooks are additive with tracing; they can be used independently or together.

safety notes:
- avoid logging or exporting authentication tokens, cookies, or full sensitive payloads from hooks.
- prefer additive mutations (headers/metadata) over replacing request method/url/body unexpectedly.
- keep hook logic lightweight; slow hooks directly add latency to every request.

## http client access

```rust,no_run
use nautobot::{Client, ClientConfig};

fn example() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
    let http = client.http_client();
    let _ = http;
    Ok(())
}
```

## list and filter

```rust,no_run
use nautobot::{Client, ClientConfig, QueryBuilder};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
let query = QueryBuilder::new()
    .filter("status", "active")
    .limit(50)
    .order_by("name");

let page = client.dcim().devices().list(Some(query)).await?;
println!("{}", page.count);
# Ok(())
# }
```

## paginate

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
let mut paginator = client.dcim().devices().paginate(None)?;
while let Some(page) = paginator.next_page().await? {
    for device in page.results {
        let display = device.display.as_deref().unwrap_or("<unknown>");
        println!("{display}");
    }
}
# Ok(())
# }
```

`next_page()` follows each page's `next` link against the client's base url: only the
path after `/api/` and the query are kept, so the host and scheme nautobot puts in the
link are ignored. an absolute `next` link outside `/api/` fails the following `next_page()`
with `Error::Pagination`; a relative one is followed as is.

note: for local dev instances with self-signed certs, call `with_ssl_verification(false)` in your config.

## dynamic resources

every collection of the pinned nautobot version has a typed accessor on its app, e.g. `client.vpn().vpn_tunnels()`.
`resource` takes the path of any other one, such as an installed app's, and returns json.

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
let resource = client.resource("ipam/vrfs/");
let page = resource.list(None).await?;
println!("{}", page.count);
# Ok(())
# }
```

## object types

`object_types()` lists every model nautobot knows, with the route that serves it, so a
model name resolves to a resource and an object url to its model.

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
let types = client.object_types().await?;
if let Some(interfaces) = types.resource::<serde_json::Value>("dcim.interface") {
    let page = interfaces.list(None).await?;
    println!("{}", page.count);
}
let ty = types.for_url(
    "https://nautobot.example.com/api/dcim/interfaces/3fa85f64-5717-4562-b3fc-2c963f66afa6/",
);
println!("{:?}", ty.and_then(|ty| ty.route()));
# Ok(())
# }
```

## create, update, delete

nautobot uses uuid strings for all resource ids, not integers.

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

// get a device by UUID
let device = client.dcim().devices().get("device-uuid-here").await?;
println!("Device: {}", device.display.as_deref().unwrap_or("<unknown>"));

// create a tag (note: content_types is required in Nautobot)
use nautobot::models::TagRequest;
let tag = TagRequest::new(vec!["dcim.device".to_string()], "my-tag".to_string());
let created = client.extras().tags().create(&tag).await?;

// delete by UUID (id is a UUID)
let tag_id = created.id.expect("tag should have id").to_string();
client.extras().tags().delete(&tag_id).await?;
# Ok(())
# }
```

## error handling

```rust,no_run
use nautobot::{Client, ClientConfig, Error};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
// example of raw request error handling
match client.request_raw(reqwest::Method::GET, "invalid/", None).await {
    Ok(_) => println!("success"),
    Err(Error::ApiError { status, .. }) if status == 404 => {
        println!("not found");
    }
    Err(e) if e.is_auth_error() => {
        println!("auth failed: {}", e);
    }
    Err(e) => {
        println!("error: {}", e);
    }
}
# Ok(())
# }
```

## raw api access

use this when you need an endpoint not yet wrapped by the high-level client.

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

// access raw JSON API
let value = client.request_raw(reqwest::Method::GET, "dcim/devices/", None).await?;
println!("{}", value);
# Ok(())
# }
```

## special endpoints

nautobot provides ergonomic helpers for special endpoints beyond basic CRUD:

### ipam allocation

```rust,no_run
use nautobot::{Client, ClientConfig};
use nautobot::ipam::{IpAllocationRequest, PrefixLengthRequest};
use nautobot::models::ArchivedJobLogEntryJobResult;

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

// list available IPs in a prefix
let available = client.ipam().list_available_ips_in_prefix("prefix-uuid", None).await?;
println!("Available IPs: {}", available.count);

// allocate an IP from a prefix
let status = ArchivedJobLogEntryJobResult::new();
let request = IpAllocationRequest::new(status);
let allocated = client.ipam().allocate_ips_in_prefix("prefix-uuid", &[request]).await?;
# Ok(())
# }
```

### dcim tracing

```rust,no_run
use nautobot::{Client, ClientConfig};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

// trace an interface path
let trace = client.dcim().trace_interface("interface-uuid").await?;

// trace a power port
let power_trace = client.dcim().trace_power_port("power-port-uuid").await?;
# Ok(())
# }
```

### graphql

`query` returns the response's `data` as json and `query_typed` deserializes it. a
response with `errors` fails with `Error::ApiError`.

```rust,no_run
use nautobot::{Client, ClientConfig};
use serde::Deserialize;

#[derive(Deserialize)]
struct Devices {
    devices: Vec<Device>,
}

#[derive(Deserialize)]
struct Device {
    name: Option<String>,
}

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

let data = client.graphql().query("{ devices { name } }", None).await?;
println!("{data}");

let variables = serde_json::json!({ "name": ["edge-1"] });
let devices: Devices = client
    .graphql()
    .query_typed(
        "query ($name: [String]) { devices(name: $name) { name } }",
        Some(variables),
    )
    .await?;
for device in devices.devices {
    println!("{}", device.name.unwrap_or_default());
}
# Ok(())
# }
```

### ui

```rust,no_run
use nautobot::{Client, ClientConfig};
use nautobot::ui::RenderJinjaRequest;

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

let request = RenderJinjaRequest::new("{{ 1 + 1 }}".to_string());
let rendered = client.ui().render_jinja_template(&request).await?;
println!("{}", rendered.rendered_template.unwrap_or_default());
# Ok(())
# }
```

### metrics

`client.metrics().metrics()` requests `/api/metrics/`, which nautobot 3.3.0 does not serve, so it fails with a 404. nautobot serves prometheus metrics only at the root `/metrics/`, and only with `NAUTOBOT_METRICS_ENABLED`.

### extras jobs

```rust,no_run
use nautobot::{Client, ClientConfig};
use nautobot::extras::JobInputRequest;

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;

// run a job by UUID
let response = client.extras().run_job("job-uuid", &JobInputRequest::new()).await?;

// run a job by name
let response = client.extras().run_job_by_name("my-job", &JobInputRequest::new()).await?;

// approve a scheduled job
let approved = client.extras().approve_scheduled_job("scheduled-job-uuid").await?;
# Ok(())
# }
```
