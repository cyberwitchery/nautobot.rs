//! users endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.users().groups().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::Result;
use crate::resource::resources;
use serde_json::Value;

resources! {
    UsersApi {
        groups: GroupsApi = "users/groups/", "groups", Group;
        permissions: PermissionsApi = "users/permissions/", "permissions", ObjectPermission;
        tokens: TokensApi = "users/tokens/", "tokens", Token;
        users: UsersResource = "users/users/", "users", User;
    }
}

/// api for users endpoints.
#[derive(Clone)]
pub struct UsersApi {
    client: Client,
}

impl UsersApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// fetch user configuration settings.
    pub async fn get_config(&self) -> Result<Value> {
        self.client.get("users/config/").await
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
    fn users_accessors_return_expected_paths() {
        let api = UsersApi::new(test_client());

        assert_path(api.groups(), "users/groups/");
        assert_path(api.permissions(), "users/permissions/");
        assert_path(api.tokens(), "users/tokens/");
        assert_path(api.users(), "users/users/");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn users_config_hits_expected_path() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = UsersApi::new(client);

        server.mock(|when, then| {
            when.method(GET).path("/api/users/config/");
            then.status(200).json_body(json!({ "theme": "light" }));
        });

        let value = api.get_config().await.unwrap();
        assert_eq!(value.get("theme"), Some(&json!("light")));
    }
}
