//! circuits endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.circuits().circuit_terminations().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;

resources! {
    CircuitsApi {
        circuit_terminations: CircuitTerminationsApi = "circuits/circuit-terminations/", "circuit terminations", CircuitTermination;
        circuit_types: CircuitTypesApi = "circuits/circuit-types/", "circuit types", CircuitType;
        circuits: CircuitsResource = "circuits/circuits/", "circuits", Circuit;
        provider_networks: ProviderNetworksApi = "circuits/provider-networks/", "provider networks", ProviderNetwork;
        providers: ProvidersApi = "circuits/providers/", "providers", Provider;
    }
}

/// api for circuits endpoints.
#[derive(Clone)]
pub struct CircuitsApi {
    client: Client,
}

impl CircuitsApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// trace a circuit termination path by id.
    pub async fn trace_circuit_termination(
        &self,
        id: &str,
    ) -> Result<crate::models::CircuitTermination> {
        self.client
            .get(&format!("circuits/circuit-terminations/{}/trace/", id))
            .await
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
    async fn circuits_trace_hits_expected_path() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = CircuitsApi::new(client);

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/circuits/circuit-terminations/1/trace/");
            then.status(200)
                .json_body(json!({"term_side": "A", "circuit": {}}));
        });

        let _ = api.trace_circuit_termination("1").await.unwrap();
    }
}
