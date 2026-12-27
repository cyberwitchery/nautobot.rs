//! vpn endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.vpn().vpn_tunnels().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::resource::resources;

resources! {
    VpnApi {
        vpn_phase_1_policies: VpnPhase1PoliciesApi = "vpn/vpn-phase-1-policies/", "vpn phase 1 policies", VpnPhase1Policy;
        vpn_phase_2_policies: VpnPhase2PoliciesApi = "vpn/vpn-phase-2-policies/", "vpn phase 2 policies", VpnPhase2Policy;
        vpn_profile_phase_1_policy_assignments: VpnProfilePhase1PolicyAssignmentsApi = "vpn/vpn-profile-phase-1-policy-assignments/", "vpn profile phase 1 policy assignments", VpnProfilePhase1PolicyAssignment;
        vpn_profile_phase_2_policy_assignments: VpnProfilePhase2PolicyAssignmentsApi = "vpn/vpn-profile-phase-2-policy-assignments/", "vpn profile phase 2 policy assignments", VpnProfilePhase2PolicyAssignment;
        vpn_profiles: VpnProfilesApi = "vpn/vpn-profiles/", "vpn profiles", VpnProfile;
        vpn_terminations: VpnTerminationsApi = "vpn/vpn-terminations/", "vpn terminations", VpnTermination;
        vpn_tunnel_endpoints: VpnTunnelEndpointsApi = "vpn/vpn-tunnel-endpoints/", "vpn tunnel endpoints", VpnTunnelEndpoint;
        vpn_tunnels: VpnTunnelsApi = "vpn/vpn-tunnels/", "vpn tunnels", VpnTunnel;
        vpns: VpnsApi = "vpn/vpns/", "vpns", Vpn;
    }
}

/// api for vpn endpoints.
#[derive(Clone)]
pub struct VpnApi {
    client: Client,
}

impl VpnApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }
}
