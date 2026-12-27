//! dcim endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.dcim().cables().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::pagination::Page;
use crate::query::QueryBuilder;
use crate::resource::resources;
use serde::Serialize;

/// CablePath model.
pub type CablePath = crate::models::CablePath;
/// DeviceNapalm model.
pub type DeviceNapalm = crate::models::DeviceNapalm;
/// Stats model (location statistics).
pub type Stats = crate::models::Stats;
/// RackUnit model.
pub type RackUnit = crate::models::RackUnit;

#[derive(Serialize)]
struct ConnectedDeviceQuery<'a> {
    peer_device: &'a str,
    peer_interface: &'a str,
    #[serde(flatten)]
    extra: Option<QueryBuilder>,
}

resources! {
    DcimApi {
        cable_types: CableTypesApi = "dcim/cable-types/", "cable types", CableType;
        cables_to_cable_terminations: CablesToCableTerminationsApi = "dcim/cables-to-cable-terminations/", "cables to cable terminations", CableToCableTermination;
        cables: CablesApi = "dcim/cables/", "cables", Cable;
        console_connections: ConsoleConnectionsApi = "dcim/console-connections/", "console connections", ConsolePort as _;
        console_port_templates: ConsolePortTemplatesApi = "dcim/console-port-templates/", "console port templates", ConsolePortTemplate;
        console_ports: ConsolePortsApi = "dcim/console-ports/", "console ports", ConsolePort;
        console_server_port_templates: ConsoleServerPortTemplatesApi = "dcim/console-server-port-templates/", "console server port templates", ConsoleServerPortTemplate;
        console_server_ports: ConsoleServerPortsApi = "dcim/console-server-ports/", "console server ports", ConsoleServerPort;
        controller_managed_device_groups: ControllerManagedDeviceGroupsApi = "dcim/controller-managed-device-groups/", "controller managed device groups", ControllerManagedDeviceGroup;
        controllers: ControllersApi = "dcim/controllers/", "controllers", Controller;
        device_bay_templates: DeviceBayTemplatesApi = "dcim/device-bay-templates/", "device bay templates", DeviceBayTemplate;
        device_bays: DeviceBaysApi = "dcim/device-bays/", "device bays", DeviceBay;
        device_cluster_assignments: DeviceClusterAssignmentsApi = "dcim/device-cluster-assignments/", "device cluster assignments", DeviceClusterAssignment;
        device_families: DeviceFamiliesApi = "dcim/device-families/", "device families", DeviceFamily;
        device_redundancy_groups: DeviceRedundancyGroupsApi = "dcim/device-redundancy-groups/", "device redundancy groups", DeviceRedundancyGroup;
        device_types_to_software_image_files: DeviceTypesToSoftwareImageFilesApi = "dcim/device-types-to-software-image-files/", "device types to software image files", DeviceTypeToSoftwareImageFile;
        device_types: DeviceTypesApi = "dcim/device-types/", "device types", DeviceType;
        devices: DevicesApi = "dcim/devices/", "devices", Device;
        front_port_templates: FrontPortTemplatesApi = "dcim/front-port-templates/", "front port templates", FrontPortTemplate;
        front_ports: FrontPortsApi = "dcim/front-ports/", "front ports", FrontPort;
        interface_connections: InterfaceConnectionsApi = "dcim/interface-connections/", "interface connections", InterfaceConnection;
        interface_redundancy_group_associations: InterfaceRedundancyGroupAssociationsApi = "dcim/interface-redundancy-group-associations/", "interface redundancy group associations", InterfaceRedundancyGroupAssociation;
        interface_redundancy_groups: InterfaceRedundancyGroupsApi = "dcim/interface-redundancy-groups/", "interface redundancy groups", InterfaceRedundancyGroup;
        interface_templates: InterfaceTemplatesApi = "dcim/interface-templates/", "interface templates", InterfaceTemplate;
        interface_vdc_assignments: InterfaceVdcAssignmentsApi = "dcim/interface-vdc-assignments/", "interface vdc assignments", InterfaceVdcAssignment;
        interfaces: InterfacesApi = "dcim/interfaces/", "interfaces", Interface;
        inventory_items: InventoryItemsApi = "dcim/inventory-items/", "inventory items", InventoryItem;
        location_types: LocationTypesApi = "dcim/location-types/", "location types", LocationType;
        locations: LocationsApi = "dcim/locations/", "locations", Location;
        manufacturers: ManufacturersApi = "dcim/manufacturers/", "manufacturers", Manufacturer;
        module_bay_templates: ModuleBayTemplatesApi = "dcim/module-bay-templates/", "module bay templates", ModuleBayTemplate;
        module_bays: ModuleBaysApi = "dcim/module-bays/", "module bays", ModuleBay;
        module_families: ModuleFamiliesApi = "dcim/module-families/", "module families", ModuleFamily;
        module_types: ModuleTypesApi = "dcim/module-types/", "module types", ModuleType;
        modules: ModulesApi = "dcim/modules/", "modules", Module;
        platforms: PlatformsApi = "dcim/platforms/", "platforms", Platform;
        power_connections: PowerConnectionsApi = "dcim/power-connections/", "power connections", PowerPort as _;
        power_feeds: PowerFeedsApi = "dcim/power-feeds/", "power feeds", PowerFeed;
        power_outlet_templates: PowerOutletTemplatesApi = "dcim/power-outlet-templates/", "power outlet templates", PowerOutletTemplate;
        power_outlets: PowerOutletsApi = "dcim/power-outlets/", "power outlets", PowerOutlet;
        power_panels: PowerPanelsApi = "dcim/power-panels/", "power panels", PowerPanel;
        power_port_templates: PowerPortTemplatesApi = "dcim/power-port-templates/", "power port templates", PowerPortTemplate;
        power_ports: PowerPortsApi = "dcim/power-ports/", "power ports", PowerPort;
        rack_groups: RackGroupsApi = "dcim/rack-groups/", "rack groups", RackGroup;
        rack_reservations: RackReservationsApi = "dcim/rack-reservations/", "rack reservations", RackReservation;
        racks: RacksApi = "dcim/racks/", "racks", Rack;
        rear_port_templates: RearPortTemplatesApi = "dcim/rear-port-templates/", "rear port templates", RearPortTemplate;
        rear_ports: RearPortsApi = "dcim/rear-ports/", "rear ports", RearPort;
        software_image_files: SoftwareImageFilesApi = "dcim/software-image-files/", "software image files", SoftwareImageFile;
        software_versions: SoftwareVersionsApi = "dcim/software-versions/", "software versions", SoftwareVersion;
        virtual_chassis: VirtualChassisApi = "dcim/virtual-chassis/", "virtual chassis", VirtualChassis;
        virtual_device_contexts: VirtualDeviceContextsApi = "dcim/virtual-device-contexts/", "virtual device contexts", VirtualDeviceContext;
    }
}

/// api for dcim endpoints.
#[derive(Clone)]
pub struct DcimApi {
    client: Client,
}

impl DcimApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// returns the device connected to a peer device/interface pair.
    pub async fn get_connected_device(
        &self,
        peer_device: &str,
        peer_interface: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Vec<crate::models::Device>> {
        let params = ConnectedDeviceQuery {
            peer_device,
            peer_interface,
            extra: query,
        };
        self.client
            .get_with_params("dcim/connected-device/", &params)
            .await
    }

    /// fetch napalm data for a device by id.
    pub async fn get_device_napalm(&self, id: &str) -> Result<DeviceNapalm> {
        self.client
            .get(&format!("dcim/devices/{}/napalm/", id))
            .await
    }

    /// list cable paths for a front port by id.
    pub async fn list_front_port_paths(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<CablePath>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("dcim/front-ports/{}/paths/", id), &query)
            .await
    }

    /// list cable paths for a rear port by id.
    pub async fn list_rear_port_paths(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<CablePath>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("dcim/rear-ports/{}/paths/", id), &query)
            .await
    }

    /// fetch the rack elevation units for a rack by id.
    pub async fn list_rack_elevation(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<RackUnit>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("dcim/racks/{}/elevation/", id), &query)
            .await
    }

    /// trace a console port path by id.
    pub async fn trace_console_port(&self, id: &str) -> Result<crate::models::ConsolePort> {
        self.client
            .get(&format!("dcim/console-ports/{}/trace/", id))
            .await
    }

    /// trace a console server port path by id.
    pub async fn trace_console_server_port(
        &self,
        id: &str,
    ) -> Result<crate::models::ConsoleServerPort> {
        self.client
            .get(&format!("dcim/console-server-ports/{}/trace/", id))
            .await
    }

    /// trace an interface path by id.
    pub async fn trace_interface(&self, id: &str) -> Result<crate::models::Interface> {
        self.client
            .get(&format!("dcim/interfaces/{}/trace/", id))
            .await
    }

    /// retrieve statistics for counts of related models associated to a location and its descendants.
    pub async fn list_location_stats(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<Stats>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("dcim/locations/{}/stats/", id), &query)
            .await
    }

    /// trace a power feed path by id.
    pub async fn trace_power_feed(&self, id: &str) -> Result<crate::models::PowerFeed> {
        self.client
            .get(&format!("dcim/power-feeds/{}/trace/", id))
            .await
    }

    /// trace a power outlet path by id.
    pub async fn trace_power_outlet(&self, id: &str) -> Result<crate::models::PowerOutlet> {
        self.client
            .get(&format!("dcim/power-outlets/{}/trace/", id))
            .await
    }

    /// trace a power port path by id.
    pub async fn trace_power_port(&self, id: &str) -> Result<crate::models::PowerPort> {
        self.client
            .get(&format!("dcim/power-ports/{}/trace/", id))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientConfig, Resource};
    use httpmock::{Method::GET, MockServer};
    use serde_json::json;

    fn test_client() -> Client {
        let config = ClientConfig::new("https://nautobot.example.com", "token");
        Client::new(config).unwrap()
    }

    fn assert_path<T>(resource: Resource<T>, expected: &str)
    where
        T: serde::de::DeserializeOwned,
    {
        let paginator = resource.paginate(None).unwrap();
        assert_eq!(paginator.next_url(), Some(expected));
    }

    #[test]
    fn dcim_accessors_return_expected_paths() {
        let api = DcimApi::new(test_client());

        assert_path(api.cables(), "dcim/cables/");
        assert_path(api.console_connections(), "dcim/console-connections/");
        assert_path(api.console_port_templates(), "dcim/console-port-templates/");
        assert_path(api.console_ports(), "dcim/console-ports/");
        assert_path(
            api.console_server_port_templates(),
            "dcim/console-server-port-templates/",
        );
        assert_path(api.console_server_ports(), "dcim/console-server-ports/");
        assert_path(
            api.controller_managed_device_groups(),
            "dcim/controller-managed-device-groups/",
        );
        assert_path(api.controllers(), "dcim/controllers/");
        assert_path(api.device_bay_templates(), "dcim/device-bay-templates/");
        assert_path(api.device_bays(), "dcim/device-bays/");
        assert_path(api.device_families(), "dcim/device-families/");
        assert_path(
            api.device_redundancy_groups(),
            "dcim/device-redundancy-groups/",
        );
        assert_path(
            api.device_types_to_software_image_files(),
            "dcim/device-types-to-software-image-files/",
        );
        assert_path(api.device_types(), "dcim/device-types/");
        assert_path(api.devices(), "dcim/devices/");
        assert_path(api.front_port_templates(), "dcim/front-port-templates/");
        assert_path(api.front_ports(), "dcim/front-ports/");
        assert_path(api.interface_connections(), "dcim/interface-connections/");
        assert_path(
            api.interface_redundancy_group_associations(),
            "dcim/interface-redundancy-group-associations/",
        );
        assert_path(
            api.interface_redundancy_groups(),
            "dcim/interface-redundancy-groups/",
        );
        assert_path(api.interface_templates(), "dcim/interface-templates/");
        assert_path(
            api.interface_vdc_assignments(),
            "dcim/interface-vdc-assignments/",
        );
        assert_path(api.interfaces(), "dcim/interfaces/");
        assert_path(api.inventory_items(), "dcim/inventory-items/");
        assert_path(api.location_types(), "dcim/location-types/");
        assert_path(api.locations(), "dcim/locations/");
        assert_path(api.manufacturers(), "dcim/manufacturers/");
        assert_path(api.module_bay_templates(), "dcim/module-bay-templates/");
        assert_path(api.module_bays(), "dcim/module-bays/");
        assert_path(api.module_families(), "dcim/module-families/");
        assert_path(api.module_types(), "dcim/module-types/");
        assert_path(api.modules(), "dcim/modules/");
        assert_path(api.platforms(), "dcim/platforms/");
        assert_path(api.power_connections(), "dcim/power-connections/");
        assert_path(api.power_feeds(), "dcim/power-feeds/");
        assert_path(api.power_outlet_templates(), "dcim/power-outlet-templates/");
        assert_path(api.power_outlets(), "dcim/power-outlets/");
        assert_path(api.power_panels(), "dcim/power-panels/");
        assert_path(api.power_port_templates(), "dcim/power-port-templates/");
        assert_path(api.power_ports(), "dcim/power-ports/");
        assert_path(api.rack_groups(), "dcim/rack-groups/");
        assert_path(api.rack_reservations(), "dcim/rack-reservations/");
        assert_path(api.racks(), "dcim/racks/");
        assert_path(api.rear_port_templates(), "dcim/rear-port-templates/");
        assert_path(api.rear_ports(), "dcim/rear-ports/");
        assert_path(api.software_image_files(), "dcim/software-image-files/");
        assert_path(api.software_versions(), "dcim/software-versions/");
        assert_path(api.virtual_chassis(), "dcim/virtual-chassis/");
        assert_path(
            api.virtual_device_contexts(),
            "dcim/virtual-device-contexts/",
        );
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn dcim_connected_device_and_traces_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = DcimApi::new(client);

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/connected-device/")
                .query_param("peer_device", "dev1")
                .query_param("peer_interface", "eth0");
            then.status(200).json_body(json!([]));
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/console-ports/1/trace/");
            then.status(200).json_body(json!({"name": "console-1"}));
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/console-server-ports/1/trace/");
            then.status(200).json_body(json!({"name": "cs-1"}));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/interfaces/1/trace/");
            then.status(200).json_body(json!({
                "name": "eth0",
                "type": {},
                "status": {}
            }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/power-feeds/1/trace/");
            then.status(200).json_body(json!({
                "name": "feed-1",
                "power_panel": {},
                "status": {}
            }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/power-outlets/1/trace/");
            then.status(200).json_body(json!({"name": "outlet-1"}));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/power-ports/1/trace/");
            then.status(200).json_body(json!({"name": "port-1"}));
        });

        let connected = api
            .get_connected_device("dev1", "eth0", None)
            .await
            .unwrap();
        assert!(connected.is_empty());

        let _ = api.trace_console_port("1").await.unwrap();
        let _ = api.trace_console_server_port("1").await.unwrap();
        let _ = api.trace_interface("1").await.unwrap();
        let _ = api.trace_power_feed("1").await.unwrap();
        let _ = api.trace_power_outlet("1").await.unwrap();
        let _ = api.trace_power_port("1").await.unwrap();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn dcim_assignment_resources_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = DcimApi::new(client);
        let list_response = json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/controller-managed-device-groups/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/device-types-to-software-image-files/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/interface-redundancy-group-associations/");
            then.status(200).json_body(list_response.clone());
        });

        let controller_groups = api
            .controller_managed_device_groups()
            .list(None)
            .await
            .unwrap();
        assert!(controller_groups.results.is_empty());

        let device_types_to_software = api
            .device_types_to_software_image_files()
            .list(None)
            .await
            .unwrap();
        assert!(device_types_to_software.results.is_empty());

        let interface_associations = api
            .interface_redundancy_group_associations()
            .list(None)
            .await
            .unwrap();
        assert!(interface_associations.results.is_empty());
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn dcim_special_endpoints_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = DcimApi::new(client);
        let list_response = json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/1/napalm/");
            then.status(200).json_body(json!({ "method": {} }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/front-ports/1/paths/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/rear-ports/1/paths/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/racks/1/elevation/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/locations/1/stats/");
            then.status(200).json_body(json!({
                "count": 1,
                "next": null,
                "previous": null,
                "results": [
                    {
                        "title": "Devices",
                        "count": 5,
                        "ui_url": "https://nautobot.example.com/dcim/devices/?location=1",
                        "api_url": "https://nautobot.example.com/api/dcim/devices/?location=1"
                    }
                ]
            }));
        });

        let napalm = api.get_device_napalm("1").await.unwrap();
        assert!(napalm.method.is_empty());

        let front_paths = api.list_front_port_paths("1", None).await.unwrap();
        assert!(front_paths.results.is_empty());

        let rear_paths = api.list_rear_port_paths("1", None).await.unwrap();
        assert!(rear_paths.results.is_empty());

        let elevation = api.list_rack_elevation("1", None).await.unwrap();
        assert!(elevation.results.is_empty());

        let stats = api.list_location_stats("1", None).await.unwrap();
        assert_eq!(stats.count, 1);
        assert_eq!(stats.results[0].title, "Devices");
        assert_eq!(stats.results[0].count, 5);
    }
}
