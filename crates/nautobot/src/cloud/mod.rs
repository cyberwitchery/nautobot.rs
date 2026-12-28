//! cloud endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.cloud().cloud_accounts().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    CloudApi {
        cloud_accounts: CloudAccountsApi = "cloud/cloud-accounts/", "cloud accounts", CloudAccount;
        cloud_network_prefix_assignments: CloudNetworkPrefixAssignmentsApi = "cloud/cloud-network-prefix-assignments/", "cloud network prefix assignments", CloudNetworkPrefixAssignment;
        cloud_networks: CloudNetworksApi = "cloud/cloud-networks/", "cloud networks", CloudNetwork;
        cloud_resource_types: CloudResourceTypesApi = "cloud/cloud-resource-types/", "cloud resource types", CloudResourceType;
        cloud_service_network_assignments: CloudServiceNetworkAssignmentsApi = "cloud/cloud-service-network-assignments/", "cloud service network assignments", CloudServiceNetworkAssignment;
        cloud_services: CloudServicesApi = "cloud/cloud-services/", "cloud services", CloudService;
    }
}

/// api for cloud endpoints.
#[derive(Clone)]
pub struct CloudApi {
    client: Client,
}

impl CloudApi {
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
    async fn cloud_assignment_resources_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = CloudApi::new(client);
        let list_response = json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/cloud/cloud-network-prefix-assignments/");
            then.status(200).json_body(list_response.clone());
        });

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/cloud/cloud-service-network-assignments/");
            then.status(200).json_body(list_response.clone());
        });

        let network_prefix = api
            .cloud_network_prefix_assignments()
            .list(None)
            .await
            .unwrap();
        assert!(network_prefix.results.is_empty());

        let service_network = api
            .cloud_service_network_assignments()
            .list(None)
            .await
            .unwrap();
        assert!(service_network.results.is_empty());
    }
}
