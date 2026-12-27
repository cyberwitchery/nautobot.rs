//! load balancer endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.load_balancers().virtual_servers().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    LoadBalancersApi {
        certificate_profiles: CertificateProfilesApi = "load-balancers/certificate-profiles/", "certificate profiles", CertificateProfile;
        health_check_monitors: HealthCheckMonitorsApi = "load-balancers/health-check-monitors/", "health check monitors", HealthCheckMonitor;
        load_balancer_pool_member_certificate_profile_assignments: LoadBalancerPoolMemberCertificateProfileAssignmentsApi = "load-balancers/load-balancer-pool-member-certificate-profile-assignments/", "load balancer pool member certificate profile assignments", LoadBalancerPoolMemberCertificateProfileAssignment;
        load_balancer_pool_members: LoadBalancerPoolMembersApi = "load-balancers/load-balancer-pool-members/", "load balancer pool members", LoadBalancerPoolMember;
        load_balancer_pools: LoadBalancerPoolsApi = "load-balancers/load-balancer-pools/", "load balancer pools", LoadBalancerPool;
        virtual_server_certificate_profile_assignments: VirtualServerCertificateProfileAssignmentsApi = "load-balancers/virtual-server-certificate-profile-assignments/", "virtual server certificate profile assignments", VirtualServerCertificateProfileAssignment;
        virtual_servers: VirtualServersApi = "load-balancers/virtual-servers/", "virtual servers", VirtualServer;
    }
}

/// api for load balancer endpoints.
#[derive(Clone)]
pub struct LoadBalancersApi {
    client: Client,
}

impl LoadBalancersApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}
