//! wireless endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.wireless().controller_managed_device_group_radio_profile_assignments().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    WirelessApi {
        controller_managed_device_group_radio_profile_assignments: ControllerManagedDeviceGroupRadioProfileAssignmentsApi = "wireless/controller-managed-device-group-radio-profile-assignments/", "controller managed device group radio profile assignments", ControllerManagedDeviceGroupRadioProfileAssignment;
        controller_managed_device_group_wireless_network_assignments: ControllerManagedDeviceGroupWirelessNetworkAssignmentsApi = "wireless/controller-managed-device-group-wireless-network-assignments/", "controller managed device group wireless network assignments", ControllerManagedDeviceGroupWirelessNetworkAssignment;
        radio_profiles: RadioProfilesApi = "wireless/radio-profiles/", "radio profiles", RadioProfile;
        supported_data_rates: SupportedDataRatesApi = "wireless/supported-data-rates/", "supported data rates", SupportedDataRate;
        wireless_networks: WirelessNetworksApi = "wireless/wireless-networks/", "wireless networks", WirelessNetwork;
    }
}

/// api for wireless endpoints.
#[derive(Clone)]
pub struct WirelessApi {
    client: Client,
}

impl WirelessApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientConfig;
    use httpmock::{Method::GET, MockServer};
    use serde_json::json;

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn wireless_controller_group_assignments_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = WirelessApi::new(client);
        let list_response = json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/wireless/controller-managed-device-group-radio-profile-assignments/");
            then.status(200).json_body(list_response.clone());
        });

        server.mock(|when, then| {
            when.method(GET).path(
                "/api/wireless/controller-managed-device-group-wireless-network-assignments/",
            );
            then.status(200).json_body(list_response.clone());
        });

        let radio_profiles = api
            .controller_managed_device_group_radio_profile_assignments()
            .list(None)
            .await
            .unwrap();
        assert!(radio_profiles.results.is_empty());

        let wireless_networks = api
            .controller_managed_device_group_wireless_network_assignments()
            .list(None)
            .await
            .unwrap();
        assert!(wireless_networks.results.is_empty());
    }
}
