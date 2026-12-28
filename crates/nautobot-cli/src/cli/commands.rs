use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use std::ffi::OsString;
use std::path::PathBuf;

use super::output::OutputFormat;
use crate::RequestHeader;

const RESOURCE_HELP: &str =
    "resources: <RESOURCE> list|get|create|update|patch|delete (see `nautobot-cli resources`)";

#[derive(Parser)]
#[command(name = "nautobot-cli")]
#[command(about = "cli client for the nautobot api", long_about = None)]
pub(crate) struct Cli {
    /// Nautobot instance URL (overrides config file)
    #[arg(short, long, env = "NAUTOBOT_URL")]
    pub(crate) url: Option<String>,

    /// API token (overrides config file)
    #[arg(short, long, env = "NAUTOBOT_TOKEN")]
    pub(crate) token: Option<String>,

    /// config profile to use (default: "default")
    #[arg(short, long, default_value = "default")]
    pub(crate) profile: String,

    /// output format (json, yaml, table)
    #[arg(long, value_enum)]
    pub(crate) output: Option<OutputFormat>,

    /// select a field from the response (dot path)
    #[arg(long)]
    pub(crate) select: Option<String>,

    /// columns to show in table output (comma-separated)
    #[arg(long, value_delimiter = ',')]
    pub(crate) columns: Option<Vec<String>>,

    /// maximum columns in table output (default: 6)
    #[arg(long, default_value = "6")]
    pub(crate) max_columns: usize,

    /// print the request and skip write operations
    #[arg(long)]
    pub(crate) dry_run: bool,

    #[command(subcommand)]
    pub(crate) command: Commands,
}

/// Parses the arguments, including the `<RESOURCE> <ACTION>` of a generic resource command.
pub(crate) fn parse_cli<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = Cli::try_parse_from(args)?;
    if let Some((app, args)) = cli.command.resource_args() {
        ResourceCommand::try_parse_for(app, args)?;
    }
    Ok(cli)
}

#[derive(Subcommand)]
pub(crate) enum ConfigAction {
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
pub(crate) enum Commands {
    /// manage configuration profiles
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// list resources by group (or all resources)
    Resources {
        /// resource group name (dcim, ipam, circuits, cloud, tenancy, extras, users, virtualization, vpn, wireless, load-balancers, data-validation)
        group: Option<String>,
    },
    /// DCIM resources (devices, racks, interfaces, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Dcim(DcimCommand),
    /// IPAM resources (prefixes, addresses, vlans, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Ipam(IpamCommand),
    /// Circuits resources (providers, circuits, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Circuits(CircuitsCommand),
    /// Cloud resources (accounts, networks, services, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Cloud(CloudCommand),
    /// Tenancy resources (tenants, contacts, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Tenancy(TenancyCommand),
    /// Extras resources (tags, jobs, custom fields, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Extras(ExtrasCommand),
    /// Core endpoints (jinja template rendering)
    #[command(subcommand)]
    Core(CoreCommand),
    /// Users resources (users, groups, tokens, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Users(UsersCommand),
    /// Virtualization resources (clusters, vms, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Virtualization(VirtualizationCommand),
    /// VPN resources (profiles, tunnels, policies, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Vpn(VpnCommand),
    /// Wireless resources (profiles, networks, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    Wireless(WirelessCommand),
    /// Load balancer resources (virtual servers, pools, ...)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    LoadBalancers(LoadBalancersCommand),
    /// Data validation resources (rules, compliance results)
    #[command(subcommand, after_help = RESOURCE_HELP)]
    DataValidation(DataValidationCommand),
    /// UI endpoints (jinja template rendering)
    #[command(subcommand)]
    Ui(UiCommand),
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

impl Commands {
    /// The app and the unparsed `<RESOURCE> <ACTION>` arguments of a generic resource command.
    pub(crate) fn resource_args(&self) -> Option<(&'static str, &[String])> {
        match self {
            Commands::Dcim(DcimCommand::Resource(args)) => Some(("dcim", args)),
            Commands::Ipam(IpamCommand::Resource(args)) => Some(("ipam", args)),
            Commands::Circuits(CircuitsCommand::Resource(args)) => Some(("circuits", args)),
            Commands::Cloud(CloudCommand::Resource(args)) => Some(("cloud", args)),
            Commands::Tenancy(TenancyCommand::Resource(args)) => Some(("tenancy", args)),
            Commands::Extras(ExtrasCommand::Resource(args)) => Some(("extras", args)),
            Commands::Users(UsersCommand::Resource(args)) => Some(("users", args)),
            Commands::Virtualization(VirtualizationCommand::Resource(args)) => {
                Some(("virtualization", args))
            }
            Commands::Vpn(VpnCommand::Resource(args)) => Some(("vpn", args)),
            Commands::Wireless(WirelessCommand::Resource(args)) => Some(("wireless", args)),
            Commands::LoadBalancers(LoadBalancersCommand::Resource(args)) => {
                Some(("load-balancers", args))
            }
            Commands::DataValidation(DataValidationCommand::Resource(args)) => {
                Some(("data-validation", args))
            }
            _ => None,
        }
    }
}

/// an action on one of the app's resources
#[derive(Parser, Debug)]
#[command(no_binary_name = true)]
pub(crate) struct ResourceCommand {
    /// resource name (`nautobot-cli resources <APP>` lists them)
    pub(crate) resource: String,
    #[command(subcommand)]
    pub(crate) action: ResourceAction,
}

impl ResourceCommand {
    pub(crate) fn try_parse_for(app: &str, args: &[String]) -> Result<Self, clap::Error> {
        let mut command = Self::command().bin_name(format!("nautobot-cli {app}"));
        let matches = command.try_get_matches_from_mut(args)?;
        Self::from_arg_matches(&matches).map_err(|err| err.format(&mut command))
    }
}

#[derive(Subcommand)]
pub(crate) enum DcimCommand {
    /// find the device connected to a peer device/interface
    GetConnectedDevice {
        /// peer device name
        #[arg(long)]
        peer_device: String,
        /// peer interface name
        #[arg(long)]
        peer_interface: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// fetch napalm data for a device
    GetDeviceNapalm { id: String },
    /// list cable paths for a front port
    ListFrontPortPaths {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// list cable paths for a rear port
    ListRearPortPaths {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// list the elevation units of a rack
    ListRackElevation {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// list related object counts for a location and its descendants
    ListLocationStats {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// trace a console port
    TraceConsolePort { id: String },
    /// trace a console server port
    TraceConsoleServerPort { id: String },
    /// trace an interface
    TraceInterface { id: String },
    /// trace a power feed
    TracePowerFeed { id: String },
    /// trace a power outlet
    TracePowerOutlet { id: String },
    /// trace a power port
    TracePowerPort { id: String },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum IpamCommand {
    /// list available IPs in a prefix
    ListAvailableIpsInPrefix {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// create IPs from the available IPs in a prefix
    AllocateIpsInPrefix {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available prefixes in a prefix
    ListAvailablePrefixesInPrefix {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// create prefixes from the available prefixes in a prefix
    AllocatePrefixesInPrefix {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list available VLAN IDs in a VLAN group
    ListAvailableVlansInGroup {
        id: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// create VLANs from the available VLANs in a VLAN group
    AllocateVlansInGroup {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum CircuitsCommand {
    /// trace a circuit termination
    TraceCircuitTermination { id: String },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum CloudCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum TenancyCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum ExtrasCommand {
    /// list the condition presets this installation offers
    ListConditionPresets,
    /// sync a git repository
    SyncGitRepository { id: String },
    /// run a saved graphql query
    RunGraphqlQuery {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// fetch the logs of a job result
    ListJobResultLogs { id: String },
    /// run a job by id
    RunJob {
        id: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// run a job by name
    RunJobByName {
        name: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// fetch a job by name
    GetJobByName { name: String },
    /// list the notes of a job by name
    ListJobNotesByName {
        name: String,
        #[command(flatten)]
        query: QueryArgs,
    },
    /// add a note to a job by name
    CreateJobNoteByName {
        name: String,
        #[command(flatten)]
        input: JsonInput,
    },
    /// list the variables of a job by id
    ListJobVariables { id: String },
    /// list the variables of a job by name
    ListJobVariablesByName { name: String },
    /// approve a scheduled job
    ApproveScheduledJob { id: String },
    /// deny a scheduled job
    DenyScheduledJob { id: String },
    /// dry-run a scheduled job
    DryRunScheduledJob { id: String },
    /// check that a secret's value is accessible
    CheckSecret { id: String },
    /// list the members of a dynamic group
    ListDynamicGroupMembers { id: String },
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum CoreCommand {
    /// render a jinja template
    RenderJinjaTemplate {
        #[command(flatten)]
        input: JsonInput,
    },
}

#[derive(Subcommand)]
pub(crate) enum UsersCommand {
    /// fetch current user config
    GetConfig,
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum VirtualizationCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum VpnCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum WirelessCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum LoadBalancersCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum DataValidationCommand {
    #[command(external_subcommand)]
    Resource(Vec<String>),
}

#[derive(Subcommand)]
pub(crate) enum UiCommand {
    /// render a jinja template through the ui endpoint
    RenderJinjaTemplate {
        #[command(flatten)]
        input: JsonInput,
    },
}

#[derive(Subcommand, Debug)]
pub(crate) enum ResourceAction {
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
pub(crate) struct QueryArgs {
    /// query string parameters (repeatable key=value)
    #[arg(long = "query")]
    pub(crate) query: Vec<String>,
}

#[derive(Args, Debug)]
pub(crate) struct JsonInput {
    /// JSON payload string
    #[arg(long, required_unless_present = "file")]
    pub(crate) json: Option<String>,
    /// JSON payload file path
    #[arg(long, required_unless_present = "json")]
    pub(crate) file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub(crate) struct JsonInputOptional {
    /// JSON payload string
    #[arg(long)]
    pub(crate) json: Option<String>,
    /// JSON payload file path
    #[arg(long)]
    pub(crate) file: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub(crate) struct GraphqlInput {
    /// GraphQL query string
    #[arg(long, required_unless_present = "query_file")]
    pub(crate) query: Option<String>,
    /// GraphQL query file path
    #[arg(long, required_unless_present = "query")]
    pub(crate) query_file: Option<PathBuf>,
    /// JSON variables payload
    #[arg(long)]
    pub(crate) vars: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::resources::{
        CIRCUITS_RESOURCES, CLOUD_RESOURCES, DATA_VALIDATION_RESOURCES, DCIM_RESOURCES,
        EXTRAS_RESOURCES, IPAM_RESOURCES, LOAD_BALANCERS_RESOURCES, TENANCY_RESOURCES,
        USERS_RESOURCES, VIRTUALIZATION_RESOURCES, VPN_RESOURCES, WIRELESS_RESOURCES,
        find_resource_path, resource_name,
    };
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        parse_cli(["nautobot-cli"].iter().chain(args))
    }

    fn resource(args: &[&str]) -> (&'static str, ResourceCommand) {
        let cli = parse(args).unwrap();
        let (app, args) = cli.command.resource_args().expect("a resource command");
        (app, ResourceCommand::try_parse_for(app, args).unwrap())
    }

    #[test]
    fn command_tree_passes_clap_debug_asserts() {
        Cli::command().debug_assert();
    }

    const APPS: [(&str, &[&str]); 12] = [
        ("dcim", DCIM_RESOURCES),
        ("ipam", IPAM_RESOURCES),
        ("circuits", CIRCUITS_RESOURCES),
        ("cloud", CLOUD_RESOURCES),
        ("tenancy", TENANCY_RESOURCES),
        ("extras", EXTRAS_RESOURCES),
        ("users", USERS_RESOURCES),
        ("virtualization", VIRTUALIZATION_RESOURCES),
        ("vpn", VPN_RESOURCES),
        ("wireless", WIRELESS_RESOURCES),
        ("load-balancers", LOAD_BALANCERS_RESOURCES),
        ("data-validation", DATA_VALIDATION_RESOURCES),
    ];

    #[test]
    fn every_table_resource_parses_as_a_resource_command() {
        for (app, table) in APPS {
            for &path in table {
                let name = resource_name(path);
                let (parsed_app, list) = resource(&[app, name, "list"]);
                assert_eq!(parsed_app, app, "{app} {name}");
                assert_eq!(find_resource_path(table, &list.resource), Some(path));
                assert!(
                    matches!(&list.action, ResourceAction::List { query } if query.is_empty()),
                    "{app} {name} list"
                );
                let (_, get) = resource(&[app, name, "get", "1"]);
                assert_eq!(find_resource_path(table, &get.resource), Some(path));
                assert!(
                    matches!(&get.action, ResourceAction::Get { id } if id == "1"),
                    "{app} {name} get 1"
                );
            }
        }
    }

    #[test]
    fn resource_actions_keep_their_arguments() {
        let (_, list) = resource(&[
            "dcim",
            "devices",
            "list",
            "--query",
            "name=leaf-1",
            "--query",
            "limit=5",
        ]);
        assert!(matches!(
            list.action,
            ResourceAction::List { query } if query == ["name=leaf-1", "limit=5"]
        ));
        let (_, create) = resource(&["ipam", "prefixes", "create", "--file", "prefix.json"]);
        assert!(matches!(
            create.action,
            ResourceAction::Create { input } if input.file.is_some() && input.json.is_none()
        ));
    }

    #[test]
    fn resource_command_errors_are_parse_errors() {
        for (args, kind) in [
            (
                &["dcim", "devices", "get"][..],
                ErrorKind::MissingRequiredArgument,
            ),
            (&["ipam", "prefixes"], ErrorKind::MissingSubcommand),
            (&["ipam", "prefixes", "fetch"], ErrorKind::InvalidSubcommand),
            (&["ipam", "prefixes", "--help"], ErrorKind::DisplayHelp),
            (
                &["extras", "run-job-by-name", "job"],
                ErrorKind::MissingRequiredArgument,
            ),
            (&["core", "prefixes", "list"], ErrorKind::InvalidSubcommand),
            (
                &[
                    "connected-device",
                    "--peer-device",
                    "sw1",
                    "--peer-interface",
                    "eth0",
                ],
                ErrorKind::InvalidSubcommand,
            ),
            (&["users-config"], ErrorKind::InvalidSubcommand),
        ] {
            let err = parse(args)
                .err()
                .unwrap_or_else(|| panic!("{args:?} parsed"));
            assert_eq!(err.kind(), kind, "{args:?}");
        }
    }

    fn guide_commands(guide: &str) -> Vec<&str> {
        let mut in_shell = false;
        guide
            .lines()
            .map(str::trim)
            .filter(|line| {
                if let Some(lang) = line.strip_prefix("```") {
                    in_shell = matches!(lang, "bash" | "sh" | "shell");
                    return false;
                }
                in_shell && line.starts_with("nautobot-cli ")
            })
            .collect()
    }

    fn shell_words(line: &str) -> Vec<String> {
        let mut words = Vec::new();
        let mut word = None::<String>;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                ' ' | '\t' => words.extend(word.take()),
                '\\' => {
                    let next = chars
                        .next()
                        .unwrap_or_else(|| panic!("continued line: {line}"));
                    word.get_or_insert_default().push(next);
                }
                '\'' | '"' => {
                    let word = word.get_or_insert_default();
                    loop {
                        match chars.next() {
                            Some(next) if next == c => break,
                            Some('\\')
                                if c == '"' && matches!(chars.peek(), Some('"' | '\\' | '$')) =>
                            {
                                word.extend(chars.next())
                            }
                            Some(next) => word.push(next),
                            None => panic!("unterminated {c}: {line}"),
                        }
                    }
                }
                _ => word.get_or_insert_default().push(c),
            }
        }
        words.extend(word);
        words
    }

    #[test]
    fn shell_words_honour_quotes_and_escapes() {
        assert_eq!(
            shell_words(r#"a  --json '{"x": 1}' --q "b c" d\ e "\"f\"" ''"#),
            [
                "a",
                "--json",
                r#"{"x": 1}"#,
                "--q",
                "b c",
                "d e",
                r#""f""#,
                ""
            ]
        );
    }

    fn unknown_resource(words: &[String]) -> Option<String> {
        let cli = Cli::try_parse_from(words).ok()?;
        let (app, args) = cli.command.resource_args()?;
        let (_, table) = APPS
            .iter()
            .find(|(name, _)| *name == app)
            .expect("every resource app is in APPS");
        let resource = &args[0];
        find_resource_path(table, resource)
            .is_none()
            .then(|| format!("no {app} resource {resource}"))
    }

    #[test]
    fn every_command_in_the_cli_guide_parses() {
        let commands = guide_commands(include_str!("../../docs/cli.md"));
        assert!(!commands.is_empty());
        let failures: Vec<String> = commands
            .iter()
            .filter_map(|line| {
                let words = shell_words(line);
                let failure = match parse_cli(&words) {
                    // a `--help` example stops at clap's DisplayHelp error by design
                    Err(err) if err.kind() != ErrorKind::DisplayHelp => Some(err.to_string()),
                    _ => unknown_resource(&words),
                };
                failure.map(|failure| format!("{line}\n{failure}"))
            })
            .collect();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
