use reqwest::Method;
use serde_json::{Value, json};

use super::commands::{
    CircuitsCommand, CloudCommand, Commands, CoreCommand, DataValidationCommand, DcimCommand,
    ExtrasCommand, IpamCommand, JsonInput, LoadBalancersCommand, ResourceCommand, TenancyCommand,
    UiCommand, UsersCommand, VirtualizationCommand, VpnCommand, WirelessCommand,
};
use super::handlers::handle_resource_group;
use super::output::{OutputConfig, print_dry_run, print_output};
use super::resources::{
    CIRCUITS_RESOURCES, CLOUD_RESOURCES, DATA_VALIDATION_RESOURCES, DCIM_RESOURCES,
    EXTRAS_RESOURCES, IPAM_RESOURCES, LOAD_BALANCERS_RESOURCES, TENANCY_RESOURCES, USERS_RESOURCES,
    VIRTUALIZATION_RESOURCES, VPN_RESOURCES, WIRELESS_RESOURCES, print_resources,
};
use super::util::{
    append_query, build_schema_path, load_graphql_query, load_graphql_vars, load_json,
    load_json_optional, normalize_api_path, request_raw_with_context, wrap_request_error,
};
use crate::ApiClient;

type DispatchResult = Result<(), Box<dyn std::error::Error>>;
type Request = (Method, String, Option<Value>);

fn get(path: String, query: &[String]) -> Result<Request, Box<dyn std::error::Error>> {
    Ok((Method::GET, append_query(&path, query)?, None))
}

fn post(path: String, input: &JsonInput) -> Result<Request, Box<dyn std::error::Error>> {
    Ok((Method::POST, path, Some(load_json(input)?)))
}

fn post_empty(path: String) -> Request {
    (Method::POST, path, Some(json!({})))
}

async fn send(
    client: &impl ApiClient,
    output: &OutputConfig,
    (method, path, body): Request,
) -> DispatchResult {
    if output.dry_run && method != Method::GET {
        return print_dry_run(method, &path, None, body.as_ref());
    }
    let response = request_raw_with_context(client, method, &path, body.as_ref()).await?;
    print_output(&response, output)
}

async fn resource(
    client: &impl ApiClient,
    output: &OutputConfig,
    app: &str,
    table: &[&'static str],
    args: &[String],
) -> DispatchResult {
    let ResourceCommand { resource, action } = ResourceCommand::try_parse_for(app, args)?;
    handle_resource_group(client, output, app, table, &resource, action).await
}

/// Runs every command except `config`, which needs no client.
pub(crate) async fn dispatch(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: Commands,
) -> DispatchResult {
    match command {
        Commands::Config { .. } => unreachable!("config commands run before client setup"),
        Commands::Resources { group } => print_resources(group.as_deref()),
        Commands::Dcim(command) => dcim(client, output, command).await?,
        Commands::Ipam(command) => ipam(client, output, command).await?,
        Commands::Circuits(command) => circuits(client, output, command).await?,
        Commands::Extras(command) => extras(client, output, command).await?,
        Commands::Users(command) => users(client, output, command).await?,
        Commands::Core(CoreCommand::RenderJinjaTemplate { input }) => {
            let request = post("core/render-jinja-template/".to_string(), &input)?;
            send(client, output, request).await?
        }
        Commands::Ui(UiCommand::RenderJinjaTemplate { input }) => {
            let request = post("ui/core/render-jinja-template/".to_string(), &input)?;
            send(client, output, request).await?
        }
        Commands::Cloud(CloudCommand::Resource(args)) => {
            resource(client, output, "cloud", CLOUD_RESOURCES, &args).await?
        }
        Commands::Tenancy(TenancyCommand::Resource(args)) => {
            resource(client, output, "tenancy", TENANCY_RESOURCES, &args).await?
        }
        Commands::Virtualization(VirtualizationCommand::Resource(args)) => {
            let table = VIRTUALIZATION_RESOURCES;
            resource(client, output, "virtualization", table, &args).await?
        }
        Commands::Vpn(VpnCommand::Resource(args)) => {
            resource(client, output, "vpn", VPN_RESOURCES, &args).await?
        }
        Commands::Wireless(WirelessCommand::Resource(args)) => {
            resource(client, output, "wireless", WIRELESS_RESOURCES, &args).await?
        }
        Commands::LoadBalancers(LoadBalancersCommand::Resource(args)) => {
            let table = LOAD_BALANCERS_RESOURCES;
            resource(client, output, "load-balancers", table, &args).await?
        }
        Commands::DataValidation(DataValidationCommand::Resource(args)) => {
            let table = DATA_VALIDATION_RESOURCES;
            resource(client, output, "data-validation", table, &args).await?
        }
        Commands::Status => {
            let value = client
                .status()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "status/", err))?;
            print_output(&value, output)?;
        }
        Commands::Types => {
            let value = client
                .object_types()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "swagger.json", err))?;
            print_output(&value, output)?;
        }
        Commands::Schema { format } => {
            let schema_path = build_schema_path(format.as_deref())?;
            let value = client
                .schema(format.as_deref(), None)
                .await
                .map_err(|err| wrap_request_error(Method::GET, &schema_path, err))?;
            print_output(&value, output)?;
        }
        Commands::Graphql { input } => {
            let query = load_graphql_query(&input)?;
            let vars = load_graphql_vars(&input)?;
            let response = client
                .graphql(&query, vars.as_ref())
                .await
                .map_err(|err| wrap_request_error(Method::POST, "graphql/", err))?;
            print_output(&response, output)?;
        }
        Commands::Metrics => {
            let value = client
                .metrics()
                .await
                .map_err(|err| wrap_request_error(Method::GET, "metrics/", err))?;
            print_output(&value, output)?;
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
                    request_raw_with_context(client, method, &full_path, body.as_ref()).await?;
                print_output(&response, output)?;
            }
        }
    }

    Ok(())
}

async fn dcim(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: DcimCommand,
) -> DispatchResult {
    let request = match command {
        DcimCommand::GetConnectedDevice {
            peer_device,
            peer_interface,
            query,
        } => {
            let mut params = vec![
                format!("peer_device={}", peer_device),
                format!("peer_interface={}", peer_interface),
            ];
            params.extend(query.query);
            get("dcim/connected-device/".to_string(), &params)?
        }
        DcimCommand::GetDeviceNapalm { id } => get(format!("dcim/devices/{}/napalm/", id), &[])?,
        DcimCommand::ListFrontPortPaths { id, query } => {
            get(format!("dcim/front-ports/{}/paths/", id), &query.query)?
        }
        DcimCommand::ListRearPortPaths { id, query } => {
            get(format!("dcim/rear-ports/{}/paths/", id), &query.query)?
        }
        DcimCommand::ListRackElevation { id, query } => {
            get(format!("dcim/racks/{}/elevation/", id), &query.query)?
        }
        DcimCommand::ListLocationStats { id, query } => {
            get(format!("dcim/locations/{}/stats/", id), &query.query)?
        }
        DcimCommand::TraceConsolePort { id } => {
            get(format!("dcim/console-ports/{}/trace/", id), &[])?
        }
        DcimCommand::TraceConsoleServerPort { id } => {
            get(format!("dcim/console-server-ports/{}/trace/", id), &[])?
        }
        DcimCommand::TraceInterface { id } => get(format!("dcim/interfaces/{}/trace/", id), &[])?,
        DcimCommand::TracePowerFeed { id } => get(format!("dcim/power-feeds/{}/trace/", id), &[])?,
        DcimCommand::TracePowerOutlet { id } => {
            get(format!("dcim/power-outlets/{}/trace/", id), &[])?
        }
        DcimCommand::TracePowerPort { id } => get(format!("dcim/power-ports/{}/trace/", id), &[])?,
        DcimCommand::Resource(args) => {
            return resource(client, output, "dcim", DCIM_RESOURCES, &args).await;
        }
    };
    send(client, output, request).await
}

async fn ipam(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: IpamCommand,
) -> DispatchResult {
    let request = match command {
        IpamCommand::ListAvailableIpsInPrefix { id, query } => {
            get(format!("ipam/prefixes/{}/available-ips/", id), &query.query)?
        }
        IpamCommand::AllocateIpsInPrefix { id, input } => {
            post(format!("ipam/prefixes/{}/available-ips/", id), &input)?
        }
        IpamCommand::ListAvailablePrefixesInPrefix { id, query } => get(
            format!("ipam/prefixes/{}/available-prefixes/", id),
            &query.query,
        )?,
        IpamCommand::AllocatePrefixesInPrefix { id, input } => {
            post(format!("ipam/prefixes/{}/available-prefixes/", id), &input)?
        }
        IpamCommand::ListAvailableVlansInGroup { id, query } => get(
            format!("ipam/vlan-groups/{}/available-vlans/", id),
            &query.query,
        )?,
        IpamCommand::AllocateVlansInGroup { id, input } => {
            post(format!("ipam/vlan-groups/{}/available-vlans/", id), &input)?
        }
        IpamCommand::Resource(args) => {
            return resource(client, output, "ipam", IPAM_RESOURCES, &args).await;
        }
    };
    send(client, output, request).await
}

async fn circuits(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: CircuitsCommand,
) -> DispatchResult {
    let request = match command {
        CircuitsCommand::TraceCircuitTermination { id } => {
            get(format!("circuits/circuit-terminations/{}/trace/", id), &[])?
        }
        CircuitsCommand::Resource(args) => {
            return resource(client, output, "circuits", CIRCUITS_RESOURCES, &args).await;
        }
    };
    send(client, output, request).await
}

async fn extras(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: ExtrasCommand,
) -> DispatchResult {
    let request = match command {
        ExtrasCommand::ListConditionPresets => get("extras/condition-presets/".to_string(), &[])?,
        ExtrasCommand::SyncGitRepository { id } => {
            post_empty(format!("extras/git-repositories/{}/sync/", id))
        }
        ExtrasCommand::RunGraphqlQuery { id, input } => {
            post(format!("extras/graphql-queries/{}/run/", id), &input)?
        }
        ExtrasCommand::ListJobResultLogs { id } => {
            get(format!("extras/job-results/{}/logs/", id), &[])?
        }
        ExtrasCommand::RunJob { id, input } => post(format!("extras/jobs/{}/run/", id), &input)?,
        ExtrasCommand::RunJobByName { name, input } => {
            post(format!("extras/jobs/{}/run/", name), &input)?
        }
        ExtrasCommand::GetJobByName { name } => get(format!("extras/jobs/{}/", name), &[])?,
        ExtrasCommand::ListJobNotesByName { name, query } => {
            get(format!("extras/jobs/{}/notes/", name), &query.query)?
        }
        ExtrasCommand::CreateJobNoteByName { name, input } => {
            post(format!("extras/jobs/{}/notes/", name), &input)?
        }
        ExtrasCommand::ListJobVariables { id } => {
            get(format!("extras/jobs/{}/variables/", id), &[])?
        }
        ExtrasCommand::ListJobVariablesByName { name } => {
            get(format!("extras/jobs/{}/variables/", name), &[])?
        }
        ExtrasCommand::ApproveScheduledJob { id } => {
            post_empty(format!("extras/scheduled-jobs/{}/approve/", id))
        }
        ExtrasCommand::DenyScheduledJob { id } => {
            post_empty(format!("extras/scheduled-jobs/{}/deny/", id))
        }
        ExtrasCommand::DryRunScheduledJob { id } => {
            post_empty(format!("extras/scheduled-jobs/{}/dry-run/", id))
        }
        ExtrasCommand::CheckSecret { id } => get(format!("extras/secrets/{}/check/", id), &[])?,
        ExtrasCommand::ListDynamicGroupMembers { id } => {
            get(format!("extras/dynamic-groups/{}/members/", id), &[])?
        }
        ExtrasCommand::Resource(args) => {
            return resource(client, output, "extras", EXTRAS_RESOURCES, &args).await;
        }
    };
    send(client, output, request).await
}

async fn users(
    client: &impl ApiClient,
    output: &OutputConfig,
    command: UsersCommand,
) -> DispatchResult {
    match command {
        UsersCommand::GetConfig => {
            let request = get("users/config/".to_string(), &[])?;
            send(client, output, request).await
        }
        UsersCommand::Resource(args) => {
            resource(client, output, "users", USERS_RESOURCES, &args).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::commands::parse_cli;
    use crate::cli::test_util::*;

    async fn run(
        args: &str,
        dry_run: bool,
    ) -> Result<Vec<RecordedCall>, Box<dyn std::error::Error>> {
        let cli = parse_cli(std::iter::once("nautobot-cli").chain(args.split_whitespace()))?;
        let client = FakeApiClient::new(json!({"ok": true}));
        let mut output = output_config();
        output.dry_run = dry_run;
        dispatch(&client, &output, cli.command).await?;
        Ok(client.calls())
    }

    #[tokio::test]
    async fn commands_send_their_requests_and_writes_honour_dry_run() {
        let body = Some(json!({"name": "x"}));
        let empty = Some(json!({}));
        let cases = vec![
            (
                "circuits trace-circuit-termination c1",
                Method::GET,
                "circuits/circuit-terminations/c1/trace/",
                None,
            ),
            (
                r#"core render-jinja-template --json {"name":"x"}"#,
                Method::POST,
                "core/render-jinja-template/",
                body.clone(),
            ),
            (
                "dcim get-connected-device --peer-device sw1 --peer-interface eth0",
                Method::GET,
                "dcim/connected-device/?peer_device=sw1&peer_interface=eth0",
                None,
            ),
            (
                "dcim get-connected-device --peer-device sw1 --peer-interface eth0 --query depth=1",
                Method::GET,
                "dcim/connected-device/?peer_device=sw1&peer_interface=eth0&depth=1",
                None,
            ),
            (
                "dcim get-device-napalm d1",
                Method::GET,
                "dcim/devices/d1/napalm/",
                None,
            ),
            (
                "dcim list-front-port-paths f1",
                Method::GET,
                "dcim/front-ports/f1/paths/",
                None,
            ),
            (
                "dcim list-rear-port-paths r1 --query limit=5",
                Method::GET,
                "dcim/rear-ports/r1/paths/?limit=5",
                None,
            ),
            (
                "dcim list-rack-elevation k1 --query face=front",
                Method::GET,
                "dcim/racks/k1/elevation/?face=front",
                None,
            ),
            (
                "dcim list-location-stats l1",
                Method::GET,
                "dcim/locations/l1/stats/",
                None,
            ),
            (
                "dcim trace-console-port p1",
                Method::GET,
                "dcim/console-ports/p1/trace/",
                None,
            ),
            (
                "dcim trace-console-server-port p2",
                Method::GET,
                "dcim/console-server-ports/p2/trace/",
                None,
            ),
            (
                "dcim trace-interface i1",
                Method::GET,
                "dcim/interfaces/i1/trace/",
                None,
            ),
            (
                "dcim trace-power-feed p3",
                Method::GET,
                "dcim/power-feeds/p3/trace/",
                None,
            ),
            (
                "dcim trace-power-outlet p4",
                Method::GET,
                "dcim/power-outlets/p4/trace/",
                None,
            ),
            (
                "dcim trace-power-port p5",
                Method::GET,
                "dcim/power-ports/p5/trace/",
                None,
            ),
            (
                "extras list-condition-presets",
                Method::GET,
                "extras/condition-presets/",
                None,
            ),
            (
                "extras sync-git-repository g1",
                Method::POST,
                "extras/git-repositories/g1/sync/",
                empty.clone(),
            ),
            (
                r#"extras run-graphql-query q1 --json {"name":"x"}"#,
                Method::POST,
                "extras/graphql-queries/q1/run/",
                body.clone(),
            ),
            (
                "extras list-job-result-logs r1",
                Method::GET,
                "extras/job-results/r1/logs/",
                None,
            ),
            (
                r#"extras run-job j1 --json {"name":"x"}"#,
                Method::POST,
                "extras/jobs/j1/run/",
                body.clone(),
            ),
            (
                r#"extras run-job-by-name my.Job --json {"name":"x"}"#,
                Method::POST,
                "extras/jobs/my.Job/run/",
                body.clone(),
            ),
            (
                "extras get-job-by-name my.Job",
                Method::GET,
                "extras/jobs/my.Job/",
                None,
            ),
            (
                "extras list-job-notes-by-name my.Job --query limit=1",
                Method::GET,
                "extras/jobs/my.Job/notes/?limit=1",
                None,
            ),
            (
                r#"extras create-job-note-by-name my.Job --json {"name":"x"}"#,
                Method::POST,
                "extras/jobs/my.Job/notes/",
                body.clone(),
            ),
            (
                "extras list-job-variables j1",
                Method::GET,
                "extras/jobs/j1/variables/",
                None,
            ),
            (
                "extras list-job-variables-by-name my.Job",
                Method::GET,
                "extras/jobs/my.Job/variables/",
                None,
            ),
            (
                "extras approve-scheduled-job s1",
                Method::POST,
                "extras/scheduled-jobs/s1/approve/",
                empty.clone(),
            ),
            (
                "extras deny-scheduled-job s1",
                Method::POST,
                "extras/scheduled-jobs/s1/deny/",
                empty.clone(),
            ),
            (
                "extras dry-run-scheduled-job s1",
                Method::POST,
                "extras/scheduled-jobs/s1/dry-run/",
                empty.clone(),
            ),
            (
                "extras check-secret x1",
                Method::GET,
                "extras/secrets/x1/check/",
                None,
            ),
            (
                "extras list-dynamic-group-members g2",
                Method::GET,
                "extras/dynamic-groups/g2/members/",
                None,
            ),
            (
                "ipam list-available-ips-in-prefix p1",
                Method::GET,
                "ipam/prefixes/p1/available-ips/",
                None,
            ),
            (
                r#"ipam allocate-ips-in-prefix p1 --json {"name":"x"}"#,
                Method::POST,
                "ipam/prefixes/p1/available-ips/",
                body.clone(),
            ),
            (
                "ipam list-available-prefixes-in-prefix p1 --query limit=2",
                Method::GET,
                "ipam/prefixes/p1/available-prefixes/?limit=2",
                None,
            ),
            (
                r#"ipam allocate-prefixes-in-prefix p1 --json {"name":"x"}"#,
                Method::POST,
                "ipam/prefixes/p1/available-prefixes/",
                body.clone(),
            ),
            (
                "ipam list-available-vlans-in-group v1",
                Method::GET,
                "ipam/vlan-groups/v1/available-vlans/",
                None,
            ),
            (
                r#"ipam allocate-vlans-in-group v1 --json {"name":"x"}"#,
                Method::POST,
                "ipam/vlan-groups/v1/available-vlans/",
                body.clone(),
            ),
            (
                r#"ui render-jinja-template --json {"name":"x"}"#,
                Method::POST,
                "ui/core/render-jinja-template/",
                body.clone(),
            ),
            ("users get-config", Method::GET, "users/config/", None),
            ("dcim devices get d1", Method::GET, "dcim/devices/d1/", None),
            (
                "tenancy tenants list --query name=a",
                Method::GET,
                "tenancy/tenants/?name=a",
                None,
            ),
            (
                "vpn vpn-tunnels list",
                Method::GET,
                "vpn/vpn-tunnels/",
                None,
            ),
            (
                "load-balancers virtual-servers list",
                Method::GET,
                "load-balancers/virtual-servers/",
                None,
            ),
            (
                "data-validation regex-rules list",
                Method::GET,
                "data-validation/regex-rules/",
                None,
            ),
            (
                r#"extras tags create --json {"name":"x"}"#,
                Method::POST,
                "extras/tags/",
                body.clone(),
            ),
            (
                "ipam prefixes delete p1",
                Method::DELETE,
                "ipam/prefixes/p1/",
                None,
            ),
            (
                r#"raw --method POST --path api/dcim/locations/ --query name=dc1 --json {"name":"x"}"#,
                Method::POST,
                "dcim/locations/?name=dc1",
                body.clone(),
            ),
        ];
        for (args, method, path, body) in cases {
            let expected = RecordedCall {
                method: method.clone(),
                path: path.to_string(),
                body,
            };
            assert_eq!(run(args, false).await.unwrap(), [expected], "{args}");
            if method != Method::GET {
                assert!(
                    run(args, true).await.unwrap().is_empty(),
                    "{args} --dry-run"
                );
            }
        }
    }

    #[tokio::test]
    async fn unknown_resource_errors_before_any_request() {
        let err = run("ipam not-a-resource list", false).await.unwrap_err();
        assert!(
            err.to_string()
                .contains("unknown ipam resource 'not-a-resource'")
        );
    }
}
