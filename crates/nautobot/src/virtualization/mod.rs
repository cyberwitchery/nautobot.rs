//! virtualization endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.virtualization().cluster_groups().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    VirtualizationApi {
        cluster_groups: ClusterGroupsApi = "virtualization/cluster-groups/", "cluster groups", ClusterGroup;
        cluster_types: ClusterTypesApi = "virtualization/cluster-types/", "cluster types", ClusterType;
        clusters: ClustersApi = "virtualization/clusters/", "clusters", Cluster;
        interfaces: InterfacesApi = "virtualization/interfaces/", "interfaces", VmInterface;
        virtual_machines: VirtualMachinesApi = "virtualization/virtual-machines/", "virtual machines", VirtualMachine;
    }
}

/// api for virtualization endpoints.
#[derive(Clone)]
pub struct VirtualizationApi {
    client: Client,
}

impl VirtualizationApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientConfig, Resource};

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
    fn virtualization_accessors_return_expected_paths() {
        let api = VirtualizationApi::new(test_client());

        assert_path(api.cluster_groups(), "virtualization/cluster-groups/");
        assert_path(api.cluster_types(), "virtualization/cluster-types/");
        assert_path(api.clusters(), "virtualization/clusters/");
        assert_path(api.interfaces(), "virtualization/interfaces/");
        assert_path(api.virtual_machines(), "virtualization/virtual-machines/");
    }
}
