#![doc = include_str!("../docs/cli.md")]

mod cli;
mod config;

use clap::{Args, Parser, Subcommand};
use cli::{
    CIRCUITS_RESOURCES, CLOUD_RESOURCES, DCIM_RESOURCES, EXTRAS_RESOURCES, IPAM_RESOURCES,
    OutputConfig, OutputFormat, TENANCY_RESOURCES, USERS_RESOURCES, VIRTUALIZATION_RESOURCES,
    WIRELESS_RESOURCES, append_query, build_schema_path, handle_config_command,
    handle_resource_group, load_graphql_query, load_graphql_vars, load_json_optional,
    normalize_api_path, print_dry_run, print_output, print_resources, request_raw_with_context,
    wrap_request_error,
};
use config::{ConfigError, Profile, load_config};
use nautobot::{Client, ClientConfig};
use reqwest::{
    Method,
    header::{HeaderMap, HeaderName, HeaderValue},
};
use serde_json::Value;
use std::path::PathBuf;
use std::str::FromStr;
use std::time::Duration;

#[async_trait::async_trait]
trait ApiClient {
    async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
    async fn graphql(
        &self,
        query: &str,
        variables: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
    async fn status(&self) -> Result<Value, Box<dyn std::error::Error>>;
    async fn object_types(&self) -> Result<Value, Box<dyn std::error::Error>>;
    async fn metrics(&self) -> Result<Value, Box<dyn std::error::Error>>;
    async fn schema(
        &self,
        format: Option<&str>,
        lang: Option<&str>,
    ) -> Result<Value, Box<dyn std::error::Error>>;
}

struct NautobotApiClient {
    inner: Client,
}

#[async_trait::async_trait]
impl ApiClient for NautobotApiClient {
    async fn request_raw(
        &self,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(self.inner.request_raw(method, path, body).await?)
    }

    async fn graphql(
        &self,
        query: &str,
        variables: Option<&Value>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let data = self
            .inner
            .graphql()
            .query(query, variables.cloned())
            .await?;
        Ok(data)
    }

    async fn status(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let status = self.inner.status().status().await?;
        Ok(serde_json::to_value(status)?)
    }

    async fn object_types(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let types = self.inner.object_types().await?;
        Ok(types
            .iter()
            .map(|ty| serde_json::json!({"name": ty.name(), "route": ty.route()}))
            .collect())
    }

    async fn metrics(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let metrics = self.inner.metrics().metrics().await?;
        Ok(Value::String(metrics))
    }

    async fn schema(
        &self,
        format: Option<&str>,
        lang: Option<&str>,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        if lang.is_some() {
            return Err("schema lang is not supported by nautobot".into());
        }
        match format.unwrap_or("json") {
            "json" => Ok(self.inner.core().get_swagger_json().await?),
            "yaml" => Ok(Value::String(self.inner.core().get_swagger_yaml().await?)),
            other => Err(format!("unsupported schema format: {other}").into()),
        }
    }
}

#[derive(Clone, Debug)]
struct RequestHeader {
    name: HeaderName,
    value: HeaderValue,
}

impl FromStr for RequestHeader {
    type Err = String;

    fn from_str(header: &str) -> Result<Self, Self::Err> {
        let (name, value) = header
            .split_once(':')
            .ok_or_else(|| "header must use NAME: VALUE syntax".to_string())?;
        let name = HeaderName::from_str(name.trim())
            .map_err(|err| format!("invalid header name: {err}"))?;
        let value = HeaderValue::from_str(value.trim())
            .map_err(|err| format!("invalid value for header '{name}': {err}"))?;
        Ok(Self { name, value })
    }
}

#[derive(Parser)]
#[command(name = "nautobot-cli")]
#[command(about = "cli client for the nautobot api", long_about = None)]
struct Cli {
    /// Nautobot instance URL (overrides config file)
    #[arg(short, long, env = "NAUTOBOT_URL")]
    url: Option<String>,

    /// API token (overrides config file)
    #[arg(short, long, env = "NAUTOBOT_TOKEN")]
    token: Option<String>,

    /// config profile to use (default: "default")
    #[arg(short, long, default_value = "default")]
    profile: String,

    /// output format (json, yaml, table)
    #[arg(long, value_enum)]
    output: Option<OutputFormat>,

    /// select a field from the response (dot path)
    #[arg(long)]
    select: Option<String>,

    /// columns to show in table output (comma-separated)
    #[arg(long, value_delimiter = ',')]
    columns: Option<Vec<String>>,

    /// maximum columns in table output (default: 6)
    #[arg(long, default_value = "6")]
    max_columns: usize,

    /// print the request and skip write operations
    #[arg(long)]
    dry_run: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum ConfigAction {
    /// show the resolved configuration for a profile
    Show,
    /// list all available profiles
    List,
    /// validate a profile configuration
    Validate,
    /// show the config file path
    Path,
}

#[derive(Subcommand)]
enum Commands {
    /// manage configuration profiles
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// list resources by group (or all resources)
    Resources {
        /// resource group name (dcim, ipam, circuits, cloud, tenancy, extras, users, virtualization, wireless)
        group: Option<String>,
    },
    /// DCIM resources (devices, racks, interfaces, ...)
    Dcim {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// IPAM resources (prefixes, addresses, vlans, ...)
    Ipam {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Circuits resources (providers, circuits, ...)
    Circuits {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Cloud resources (accounts, networks, services, ...)
    Cloud {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Tenancy resources (tenants, contacts, ...)
    Tenancy {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Extras resources (tags, jobs, custom fields, ...)
    Extras {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Users resources (users, groups, tokens, ...)
    Users {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Virtualization resources (clusters, vms, ...)
    Virtualization {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// Wireless resources (profiles, networks, ...)
    Wireless {
        resource: String,
        #[command(subcommand)]
        action: ResourceAction,
    },
    /// fetch current user config
    UsersConfig,
    /// fetch Nautobot status
    Status,
    /// list every model with the route that serves it
    Types,
    /// fetch OpenAPI schema
    Schema {
        /// schema format (json, yaml)
        #[arg(long)]
        format: Option<String>,
    },
    /// run a read-only graphql query
    Graphql {
        #[command(flatten)]
        input: GraphqlInput,
    },
    /// find a device connected to a peer device/interface
    ConnectedDevice {
        /// peer device name
        #[arg(long)]
        peer_device: String,
        /// peer interface name
        #[arg(long)]
        peer_interface: String,
    },
    /// fetch Prometheus metrics
    Metrics,
    /// make a raw API request (covers all endpoints)
    Raw {
        /// HTTP method (GET, POST, PATCH, PUT, DELETE)
        #[arg(long)]
        method: String,
        /// API path, e.g. "dcim/devices/"
        #[arg(long)]
        path: String,
        /// query string parameters (repeatable key=value)
        #[arg(long = "query")]
        query: Vec<String>,
        /// request header (repeatable NAME: VALUE)
        #[arg(short = 'H', long = "header", value_name = "NAME: VALUE")]
        headers: Vec<RequestHeader>,
        #[command(flatten)]
        input: JsonInputOptional,
    },
}

#[derive(Subcommand)]
enum ResourceAction {
    /// list resources
    List {
        /// query string parameters (repeatable key=value)
        #[arg(long = "query")]
        query: Vec<String>,
    },
    /// get a resource by id (UUID string)
    Get { id: String },
    /// create a resource
    Create {
        #[command(flatten)]
        input: JsonInput,
    },
    /// update a resource (PUT)
    Update {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// patch a resource
    Patch {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// delete a resource
    Delete { id: String },
}

#[derive(Args, Debug)]
struct JsonInput {
    /// JSON payload string
    #[arg(long, required_unless_present = "file")]
    json: Option<String>,
    /// JSON payload file path
    #[arg(long, required_unless_present = "json")]
    file: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct JsonInputOptional {
    /// JSON payload string
    #[arg(long)]
    json: Option<String>,
    /// JSON payload file path
    #[arg(long)]
    file: Option<PathBuf>,
}

#[derive(Args, Debug)]
struct GraphqlInput {
    /// GraphQL query string
    #[arg(long, required_unless_present = "query_file")]
    query: Option<String>,
    /// GraphQL query file path
    #[arg(long, required_unless_present = "query")]
    query_file: Option<PathBuf>,
    /// JSON variables payload
    #[arg(long)]
    vars: Option<String>,
}

fn resolve_token(
    cli_token: Option<String>,
    profile: &Profile,
) -> Result<Option<String>, ConfigError> {
    match cli_token.filter(|t| !t.is_empty()) {
        Some(token) => Ok(Some(token)),
        None => profile.resolve_token(),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let config_file = match load_config() {
        Ok(cf) => cf,
        Err(e) => {
            eprintln!("warning: {e}");
            None
        }
    };

    // handle config commands first (no API access needed)
    if let Commands::Config { action } = &cli.command {
        return handle_config_command(action, &cli.profile, config_file.as_ref());
    }

    let mut profile = Profile::default();
    if let Some(ref cf) = config_file {
        if let Some(p) = cf.get_profile(&cli.profile) {
            profile = p.clone();
        } else if cli.profile != "default" {
            return Err(format!("profile '{}' not found in config file", cli.profile).into());
        }
    }

    // CLI args override config
    if cli.url.is_some() {
        profile.url = cli.url.clone();
    }
    if cli.output.is_some() {
        profile.output = cli.output.map(|o| format!("{:?}", o).to_lowercase());
    }

    let url = profile
        .url
        .clone()
        .ok_or("url not specified (use --url, NAUTOBOT_URL, or config file)")?;
    let token = resolve_token(cli.token.clone(), &profile)?.ok_or(
        "token not specified (use --token, NAUTOBOT_TOKEN, token_env, or token_command in config)",
    )?;

    let mut client_config = ClientConfig::new(&url, &token);
    if let Some(timeout) = profile.timeout {
        client_config = client_config.with_timeout(Duration::from_secs(timeout));
    }
    if let Some(retries) = profile.retries {
        client_config = client_config.with_max_retries(retries);
    }
    if let Some(ssl_verify) = profile.ssl_verify {
        client_config = client_config.with_ssl_verification(ssl_verify);
    }
    if let Commands::Raw { headers, .. } = &cli.command {
        let mut header_map = HeaderMap::new();
        for header in headers {
            header_map.append(header.name.clone(), header.value.clone());
        }
        client_config = client_config.with_headers(header_map);
    }

    let client = Client::new(client_config)?;
    let api = NautobotApiClient { inner: client };

    let output_format = cli.output.unwrap_or_else(|| {
        profile
            .output
            .as_deref()
            .and_then(|s| match s {
                "json" => Some(OutputFormat::Json),
                "yaml" => Some(OutputFormat::Yaml),
                "table" => Some(OutputFormat::Table),
                _ => None,
            })
            .unwrap_or(OutputFormat::Json)
    });

    let output = OutputConfig {
        format: output_format,
        select: cli.select.clone(),
        columns: cli.columns.clone(),
        max_columns: cli.max_columns,
        dry_run: cli.dry_run,
    };

    match cli.command {
        Commands::Config { .. } => unreachable!(), // handled above
        Commands::Resources { group } => {
            print_resources(group.as_deref());
        }
        Commands::Dcim { resource, action } => {
            handle_resource_group(&api, &output, "dcim", DCIM_RESOURCES, &resource, action).await?;
        }
        Commands::Ipam { resource, action } => {
            handle_resource_group(&api, &output, "ipam", IPAM_RESOURCES, &resource, action).await?;
        }
        Commands::Circuits { resource, action } => {
            handle_resource_group(
                &api,
                &output,
                "circuits",
                CIRCUITS_RESOURCES,
                &resource,
                action,
            )
            .await?;
        }
        Commands::Cloud { resource, action } => {
            handle_resource_group(&api, &output, "cloud", CLOUD_RESOURCES, &resource, action)
                .await?;
        }
        Commands::Tenancy { resource, action } => {
            handle_resource_group(
                &api,
                &output,
                "tenancy",
                TENANCY_RESOURCES,
                &resource,
                action,
            )
            .await?;
        }
        Commands::Extras { resource, action } => {
            handle_resource_group(&api, &output, "extras", EXTRAS_RESOURCES, &resource, action)
                .await?;
        }
        Commands::Users { resource, action } => {
            handle_resource_group(&api, &output, "users", USERS_RESOURCES, &resource, action)
                .await?;
        }
        Commands::Virtualization { resource, action } => {
            handle_resource_group(
                &api,
                &output,
                "virtualization",
                VIRTUALIZATION_RESOURCES,
                &resource,
                action,
            )
            .await?;
        }
        Commands::Wireless { resource, action } => {
            handle_resource_group(
                &api,
                &output,
                "wireless",
                WIRELESS_RESOURCES,
                &resource,
                action,
            )
            .await?;
        }
        Commands::UsersConfig => {
            let response =
                request_raw_with_context(&api, Method::GET, "users/config/", None).await?;
            print_output(&response, &output)?;
        }
        Commands::Status => {
            let value = api
                .status()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "status/", err))?;
            print_output(&value, &output)?;
        }
        Commands::Types => {
            let value = api
                .object_types()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "swagger.json", err))?;
            print_output(&value, &output)?;
        }
        Commands::Schema { format } => {
            let schema_path = build_schema_path(format.as_deref())?;
            let value = api
                .schema(format.as_deref(), None)
                .await
                .map_err(|err| wrap_request_error(Method::GET, &schema_path, err))?;
            print_output(&value, &output)?;
        }
        Commands::Graphql { input } => {
            let query = load_graphql_query(&input)?;
            let vars = load_graphql_vars(&input)?;
            let response = api
                .graphql(&query, vars.as_ref())
                .await
                .map_err(|err| wrap_request_error(Method::POST, "graphql/", err))?;
            print_output(&response, &output)?;
        }
        Commands::ConnectedDevice {
            peer_device,
            peer_interface,
        } => {
            let path = append_query(
                "dcim/connected-device/",
                &[
                    format!("peer_device={}", peer_device),
                    format!("peer_interface={}", peer_interface),
                ],
            )?;
            let response = request_raw_with_context(&api, Method::GET, &path, None).await?;
            print_output(&response, &output)?;
        }
        Commands::Metrics => {
            let value = api
                .metrics()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "metrics/", err))?;
            print_output(&value, &output)?;
        }
        Commands::Raw {
            method,
            path,
            query,
            headers: _,
            input,
        } => {
            let method = Method::from_bytes(method.as_bytes())?;
            let body: Option<Value> = load_json_optional(&input)?;
            let path = normalize_api_path(&path);
            let full_path = append_query(&path, &query)?;
            if output.dry_run && method != Method::GET {
                print_dry_run(method, &full_path, None, body.as_ref())?;
            } else {
                let response =
                    request_raw_with_context(&api, method, &full_path, body.as_ref()).await?;
                print_output(&response, &output)?;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cli::test_util::output_config;
    use cli::{format_output, handle_resource_action};
    use serde_json::json;
    use std::error::Error;

    fn parse_args(args: &[&str]) -> Cli {
        Cli::parse_from(args)
    }

    fn base_args() -> Vec<&'static str> {
        vec![
            "nautobot-cli",
            "--url",
            "http://localhost:8000",
            "--token",
            "token",
        ]
    }

    fn env_api_client() -> Result<Option<NautobotApiClient>, Box<dyn Error>> {
        let token = match std::env::var("NAUTOBOT_TOKEN") {
            Ok(token) => token,
            Err(_) => return Ok(None),
        };
        let url =
            std::env::var("NAUTOBOT_URL").unwrap_or_else(|_| "http://localhost:8080".to_string());
        let mut config = ClientConfig::new(url, token).with_max_retries(0);
        if std::env::var("NAUTOBOT_INSECURE").as_deref() == Ok("1") {
            config = config.with_ssl_verification(false);
        }
        let client = Client::new(config)?;
        Ok(Some(NautobotApiClient { inner: client }))
    }

    #[test]
    fn non_empty_cli_token_beats_profile_token_command_and_token_env() {
        let ran =
            std::env::temp_dir().join(format!("nautobot-cli-token-command-{}", std::process::id()));
        let command = Profile {
            token_command: Some(format!("touch '{}'", ran.display())),
            ..Default::default()
        };
        let env = Profile {
            token_env: Some("PATH".to_string()),
            ..Default::default()
        };
        let flag = parse_args(&["nautobot-cli", "--token", "flag-token", "status"]).token;
        let nautobot_token = Some("env-token".to_string());
        for profile in [&command, &env] {
            for cli_token in [&flag, &nautobot_token] {
                assert_eq!(
                    resolve_token(cli_token.clone(), profile).unwrap(),
                    *cli_token
                );
            }
        }
        assert!(!ran.exists());
        let echo = Profile {
            token_command: Some("echo command-token".to_string()),
            ..Default::default()
        };
        let empty_flag = parse_args(&["nautobot-cli", "--token", "", "status"]).token;
        for cli_token in [None, empty_flag, Some(String::new())] {
            assert_eq!(
                resolve_token(cli_token.clone(), &echo).unwrap().as_deref(),
                Some("command-token")
            );
            assert_eq!(
                resolve_token(cli_token, &env).unwrap(),
                std::env::var("PATH").ok()
            );
        }
    }

    #[test]
    fn parse_resources_command_with_group() {
        let mut args = base_args();
        args.extend(["resources", "dcim"]);
        let cli = parse_args(&args);
        match cli.command {
            Commands::Resources { group } => {
                assert_eq!(group.as_deref(), Some("dcim"));
            }
            _ => panic!("expected resources command"),
        }
    }

    #[test]
    fn parse_dcim_list_command_with_query() {
        let mut args = base_args();
        args.extend([
            "dcim",
            "devices",
            "list",
            "--query",
            "name=leaf-1",
            "--query",
            "limit=5",
        ]);
        let cli = parse_args(&args);
        match cli.command {
            Commands::Dcim { resource, action } => {
                assert_eq!(resource, "devices");
                match action {
                    ResourceAction::List { query } => {
                        assert_eq!(query, vec!["name=leaf-1", "limit=5"]);
                    }
                    _ => panic!("expected list action"),
                }
            }
            _ => panic!("expected dcim command"),
        }
    }

    #[test]
    fn parse_raw_command_with_json() {
        let mut args = base_args();
        args.extend([
            "raw",
            "--method",
            "POST",
            "--path",
            "api/dcim/sites/",
            "--query",
            "name=dc1",
            "--json",
            r#"{"name":"dc1"}"#,
        ]);
        let cli = parse_args(&args);
        match cli.command {
            Commands::Raw {
                method,
                path,
                query,
                headers,
                input,
            } => {
                assert_eq!(method, "POST");
                assert_eq!(path, "api/dcim/sites/");
                assert_eq!(query, vec!["name=dc1"]);
                assert!(headers.is_empty());
                assert!(input.json.is_some());
                assert!(input.file.is_none());
            }
            _ => panic!("expected raw command"),
        }
    }

    #[test]
    fn parse_raw_command_with_headers() {
        let mut args = base_args();
        args.extend([
            "raw",
            "--method",
            "GET",
            "--path",
            "dcim/devices/",
            "-H",
            "X-Session-Key: session-key",
            "--header",
            "X-Trace-Id: trace-id",
        ]);

        let cli = Cli::try_parse_from(&args).unwrap();
        match cli.command {
            Commands::Raw { headers, .. } => {
                assert_eq!(headers.len(), 2);
                assert_eq!(headers[0].name.as_str(), "x-session-key");
                assert_eq!(headers[0].value, "session-key");
                assert_eq!(headers[1].name.as_str(), "x-trace-id");
                assert_eq!(headers[1].value, "trace-id");
            }
            _ => panic!("expected raw command"),
        }
    }

    #[test]
    fn parse_raw_header_preserves_colons_in_value() {
        let header = RequestHeader::from_str("X-Callback: https://example.com:8443/path").unwrap();

        assert_eq!(header.name.as_str(), "x-callback");
        assert_eq!(header.value, "https://example.com:8443/path");
    }

    #[test]
    fn parse_raw_header_rejects_invalid_syntax() {
        assert!(RequestHeader::from_str("X-Session-Key").is_err());
        assert!(RequestHeader::from_str("invalid name: value").is_err());
        assert!(RequestHeader::from_str("X-Session-Key: value\nother").is_err());
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_status() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_status");
            return Ok(());
        };
        let _ = api.status().await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_list_devices() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_list_devices");
            return Ok(());
        };
        handle_resource_action(
            &api,
            &output_config(),
            "dcim/devices/",
            ResourceAction::List {
                query: vec!["limit=1".to_string()],
            },
        )
        .await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_output_formats() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_output_formats");
            return Ok(());
        };
        let status = api.status().await?;
        for format in [OutputFormat::Json, OutputFormat::Yaml, OutputFormat::Table] {
            let output = OutputConfig {
                format,
                select: None,
                columns: None,
                max_columns: 6,
                dry_run: false,
            };
            let rendered = format_output(&status, &output)?;
            assert!(
                !rendered.trim().is_empty(),
                "expected output for {format:?}"
            );
        }
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_select_output() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_select_output");
            return Ok(());
        };
        let status = api.status().await?;
        let output = OutputConfig {
            format: OutputFormat::Json,
            select: Some("nautobot-version".to_string()),
            columns: None,
            max_columns: 6,
            dry_run: false,
        };
        let rendered = format_output(&status, &output)?;
        assert!(!rendered.trim().is_empty());
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_users_config() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_users_config");
            return Ok(());
        };
        let _ = api.request_raw(Method::GET, "users/config/", None).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_raw_tag_roundtrip() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_raw_tag_roundtrip");
            return Ok(());
        };

        let name = format!(
            "cli-raw-tag-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        );
        let body = json!({
            "name": name,
            "slug": name,
            "color": "9e9e9e",
            "content_types": ["dcim.device"],
        });
        let created = api
            .request_raw(Method::POST, "extras/tags/", Some(&body))
            .await?;
        let tag_id = created
            .get("id")
            .and_then(|value| value.as_str())
            .ok_or("missing tag id")?;
        let path = format!("extras/tags/{}/", tag_id);
        let _ = api.request_raw(Method::DELETE, &path, None).await?;
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn smoke_resource_crud_tag() -> Result<(), Box<dyn Error>> {
        let Some(api) = env_api_client()? else {
            eprintln!("NAUTOBOT_TOKEN not set; skipping smoke_resource_crud_tag");
            return Ok(());
        };

        let name = format!(
            "cli-resource-tag-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        );
        let create = JsonInput {
            json: Some(format!(
                r#"{{"name":"{0}","slug":"{0}","color":"9e9e9e","content_types":["dcim.device"]}}"#,
                name
            )),
            file: None,
        };
        handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Create { input: create },
        )
        .await?;

        let list_path = format!("extras/tags/?name={}", name);
        let list = api.request_raw(Method::GET, &list_path, None).await?;
        let tag_id = list
            .get("results")
            .and_then(|value| value.as_array())
            .and_then(|results| results.first())
            .and_then(|value| value.get("id"))
            .and_then(|value| value.as_str())
            .ok_or("missing tag id")?
            .to_string();

        let update = JsonInput {
            json: Some(format!(
                r#"{{"name":"{0}-updated","slug":"{0}-updated","color":"2196f3","content_types":["dcim.device"]}}"#,
                name
            )),
            file: None,
        };
        handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Update {
                id: tag_id.clone(),
                input: update,
            },
        )
        .await?;

        let patch = JsonInput {
            json: Some(r#"{"description":"cli smoke test"}"#.to_string()),
            file: None,
        };
        handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Patch {
                id: tag_id.clone(),
                input: patch,
            },
        )
        .await?;

        handle_resource_action(
            &api,
            &output_config(),
            "extras/tags/",
            ResourceAction::Delete { id: tag_id },
        )
        .await?;
        Ok(())
    }

    #[test]
    fn parse_config_commands() {
        // (args, profile, expected action)
        let cases: [(&[&str], &str, &str); 4] = [
            (&["config", "path"], "default", "path"),
            (&["config", "list"], "default", "list"),
            (&["--profile", "prod", "config", "show"], "prod", "show"),
            (&["config", "validate"], "default", "validate"),
        ];
        for (args, profile, expected) in cases {
            let cli = Cli::parse_from(std::iter::once(&"nautobot-cli").chain(args));
            assert_eq!(cli.profile, profile, "{args:?}");
            let action = match cli.command {
                Commands::Config { action } => action,
                _ => panic!("expected config command for {args:?}"),
            };
            let action = match action {
                ConfigAction::Path => "path",
                ConfigAction::List => "list",
                ConfigAction::Show => "show",
                ConfigAction::Validate => "validate",
            };
            assert_eq!(action, expected, "{args:?}");
        }
    }

    #[test]
    fn parse_columns_flag() {
        let mut args = base_args();
        args.extend(["--columns", "id,name,status", "dcim", "devices", "list"]);
        let cli = Cli::parse_from(args);
        assert_eq!(
            cli.columns,
            Some(vec![
                "id".to_string(),
                "name".to_string(),
                "status".to_string()
            ])
        );
    }

    #[test]
    fn parse_max_columns() {
        let cases: [(&[&str], usize); 2] = [
            (&["--max-columns", "10", "dcim", "devices", "list"], 10),
            (&["dcim", "devices", "list"], 6),
        ];
        for (extra, expected) in cases {
            let mut args = base_args();
            args.extend(extra);
            let cli = Cli::parse_from(args);
            assert_eq!(cli.max_columns, expected, "{extra:?}");
        }
    }

    #[test]
    fn parse_profile() {
        let cases: [(&[&str], &str); 2] = [
            (&["--profile", "prod", "status"], "prod"),
            (&["status"], "default"),
        ];
        for (extra, expected) in cases {
            let mut args = base_args();
            args.extend(extra);
            let cli = Cli::parse_from(args);
            assert_eq!(cli.profile, expected, "{extra:?}");
        }
    }
}
