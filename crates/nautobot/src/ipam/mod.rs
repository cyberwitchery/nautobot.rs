//! ipam endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.ipam().ip_address_to_interface().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::pagination::Page;
use crate::query::QueryBuilder;
use crate::resource::resources;

/// AvailableIp model.
pub type AvailableIp = crate::models::AvailableIp;
/// PrefixLengthRequest model.
pub type PrefixLengthRequest = crate::models::PrefixLengthRequest;
/// AvailablePrefix model.
pub type AvailablePrefix = crate::models::AvailablePrefix;
/// VlanAllocationRequest model.
pub type VlanAllocationRequest = crate::models::VlanAllocationRequest;
/// IpAllocationRequest model.
pub type IpAllocationRequest = crate::models::IpAllocationRequest;

resources! {
    IpamApi {
        ip_address_ranges: IpAddressRangesApi = "ipam/ip-address-ranges/", "ip address ranges", IpAddressRange;
        ip_address_to_interface: IpAddressToInterfaceApi = "ipam/ip-address-to-interface/", "ip address to interface", IpAddressToInterface;
        ip_addresses: IpAddressesApi = "ipam/ip-addresses/", "ip addresses", IpAddress;
        namespaces: NamespacesApi = "ipam/namespaces/", "namespaces", Namespace;
        prefix_location_assignments: PrefixLocationAssignmentsApi = "ipam/prefix-location-assignments/", "prefix location assignments", PrefixLocationAssignment;
        prefixes: PrefixesApi = "ipam/prefixes/", "prefixes", Prefix;
        rirs: RirsApi = "ipam/rirs/", "rirs", Rir;
        route_targets: RouteTargetsApi = "ipam/route-targets/", "route targets", RouteTarget;
        services: ServicesApi = "ipam/services/", "services", Service;
        vlan_groups: VlanGroupsApi = "ipam/vlan-groups/", "vlan groups", VlanGroup;
        vlan_location_assignments: VlanLocationAssignmentsApi = "ipam/vlan-location-assignments/", "vlan location assignments", VlanLocationAssignment;
        vlans: VlansApi = "ipam/vlans/", "vlans", Vlan;
        vrf_device_assignments: VrfDeviceAssignmentsApi = "ipam/vrf-device-assignments/", "vrf device assignments", VrfDeviceAssignment;
        vrf_prefix_assignments: VrfPrefixAssignmentsApi = "ipam/vrf-prefix-assignments/", "vrf prefix assignments", VrfPrefixAssignment;
        vrfs: VrfsApi = "ipam/vrfs/", "vrfs", Vrf;
    }
}

/// api for ipam endpoints.
#[derive(Clone)]
pub struct IpamApi {
    client: Client,
}

impl IpamApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// list available IPs for a prefix by id.
    pub async fn list_available_ips_in_prefix(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<AvailableIp>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("ipam/prefixes/{}/available-ips/", id), &query)
            .await
    }

    /// allocate IPs from a prefix by id.
    pub async fn allocate_ips_in_prefix(
        &self,
        id: &str,
        request: &[IpAllocationRequest],
    ) -> Result<Page<IpAddress>> {
        self.client
            .post(&format!("ipam/prefixes/{}/available-ips/", id), request)
            .await
    }

    /// list available prefixes for a prefix by id.
    pub async fn list_available_prefixes_in_prefix(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<AvailablePrefix>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("ipam/prefixes/{}/available-prefixes/", id), &query)
            .await
    }

    /// allocate prefixes from a parent prefix by id.
    pub async fn allocate_prefixes_in_prefix(
        &self,
        id: &str,
        request: &PrefixLengthRequest,
    ) -> Result<Page<Prefix>> {
        self.client
            .post(
                &format!("ipam/prefixes/{}/available-prefixes/", id),
                request,
            )
            .await
    }

    /// list available VLAN IDs for a VLAN group by id.
    pub async fn list_available_vlans_in_group(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<i32>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("ipam/vlan-groups/{}/available-vlans/", id), &query)
            .await
    }

    /// allocate VLANs from a VLAN group by id.
    pub async fn allocate_vlans_in_group(
        &self,
        id: &str,
        request: &[VlanAllocationRequest],
    ) -> Result<Page<Vlan>> {
        self.client
            .post(
                &format!("ipam/vlan-groups/{}/available-vlans/", id),
                request,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientConfig;
    use httpmock::{Method::GET, Method::POST, MockServer};
    use serde_json::json;

    /// a /64 holds 2^64 addresses, one more than a u64 fits.
    #[test]
    fn an_ip_address_range_over_a_whole_64_decodes() {
        let range: IpAddressRange = serde_json::from_str(
            r#"{
                "start_address": "2001:db8::/64",
                "end_address": "2001:db8::ffff:ffff:ffff:ffff/64",
                "size": 18446744073709551616,
                "status": {}
            }"#,
        )
        .unwrap();

        assert_eq!(range.size, Some(2f64.powi(64)));
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn ipam_available_resources_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = IpamApi::new(client);
        let list_response = json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/ipam/prefixes/1/available-ips/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/prefixes/1/available-prefixes/");
            then.status(200).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/vlan-groups/1/available-vlans/");
            then.status(200).json_body(list_response.clone());
        });

        server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/prefixes/1/available-ips/")
                .json_body(json!([{"status": {}}]));
            then.status(201).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/prefixes/1/available-prefixes/")
                .json_body(json!({"prefix_length": 29, "status": {}}));
            then.status(201).json_body(list_response.clone());
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/ipam/vlan-groups/1/available-vlans/")
                .json_body(json!([{"name": "vlan-1", "status": {}}]));
            then.status(201).json_body(list_response.clone());
        });

        let available_ips = api.list_available_ips_in_prefix("1", None).await.unwrap();
        assert!(available_ips.results.is_empty());

        let available_prefixes = api
            .list_available_prefixes_in_prefix("1", None)
            .await
            .unwrap();
        assert!(available_prefixes.results.is_empty());

        let available_vlans = api.list_available_vlans_in_group("1", None).await.unwrap();
        assert!(available_vlans.results.is_empty());

        let status = crate::models::ArchivedJobLogEntryJobResult::new();
        let ip_request = IpAllocationRequest::new(status.clone());
        let allocated_ips = api
            .allocate_ips_in_prefix("1", &[ip_request])
            .await
            .unwrap();
        assert!(allocated_ips.results.is_empty());

        let prefix_request = PrefixLengthRequest::new(29, status.clone());
        let allocated_prefixes = api
            .allocate_prefixes_in_prefix("1", &prefix_request)
            .await
            .unwrap();
        assert!(allocated_prefixes.results.is_empty());

        let vlan_request = VlanAllocationRequest::new("vlan-1".to_string(), status);
        let allocated_vlans = api
            .allocate_vlans_in_group("1", &[vlan_request])
            .await
            .unwrap();
        assert!(allocated_vlans.results.is_empty());
    }
}
