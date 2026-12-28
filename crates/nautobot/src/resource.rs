//! generic api resource wrapper for standard nautobot crud endpoints.

use crate::Client;
use crate::error::Result;
use crate::pagination::{Page, Paginator};
use crate::query::QueryBuilder;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::borrow::Cow;

/// generic resource wrapper for list/get/create/update/patch/delete operations.
#[derive(Clone)]
pub struct Resource<T> {
    client: Client,
    path: Cow<'static, str>,
    _marker: std::marker::PhantomData<T>,
}

/// bulk update wrapper that includes an id with the update payload.
#[derive(Debug, Clone, Serialize)]
pub struct BulkUpdate<T> {
    /// resource id (UUID string).
    pub id: String,
    /// update payload to serialize alongside the id.
    #[serde(flatten)]
    pub data: T,
}

impl<T> BulkUpdate<T> {
    /// create a new bulk update entry.
    pub fn new(id: impl Into<String>, data: T) -> Self {
        Self {
            id: id.into(),
            data,
        }
    }
}

/// bulk delete wrapper that includes the id to delete.
#[derive(Debug, Clone, Serialize)]
pub struct BulkDelete {
    /// resource id (UUID string).
    pub id: String,
}

impl BulkDelete {
    /// create a new bulk delete entry.
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

impl<T> Resource<T>
where
    T: DeserializeOwned,
{
    /// create a new resource wrapper for a given api path.
    pub(crate) fn new(client: Client, path: impl Into<Cow<'static, str>>) -> Self {
        Self {
            client,
            path: path.into(),
            _marker: std::marker::PhantomData,
        }
    }

    /// create a resource with a dynamic path.
    pub fn dynamic(client: Client, path: impl Into<String>) -> Self {
        Self {
            client,
            path: Cow::Owned(path.into()),
            _marker: std::marker::PhantomData,
        }
    }

    /// list all resources for this endpoint.
    pub async fn list(&self, query: Option<QueryBuilder>) -> Result<Page<T>> {
        let query = query.unwrap_or_default();
        self.client.get_with_params(&self.path, &query).await
    }

    /// list notes for a resource by id.
    pub async fn notes(
        &self,
        id: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<crate::models::Note>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("{}{}/notes/", self.path, id), &query)
            .await
    }

    /// create a note for a resource by id.
    pub async fn create_note<B>(&self, id: &str, body: &B) -> Result<crate::models::Note>
    where
        B: Serialize,
    {
        self.client
            .post(&format!("{}{}/notes/", self.path, id), body)
            .await
    }

    /// get a paginator for iterating through all resources.
    pub fn paginate(&self, query: Option<QueryBuilder>) -> Result<Paginator<T>> {
        let path = if let Some(q) = query {
            let query_string = serde_urlencoded::to_string(&q)?;
            if query_string.is_empty() {
                self.path.to_string()
            } else {
                format!("{}?{}", self.path, query_string)
            }
        } else {
            self.path.to_string()
        };
        Ok(Paginator::new(self.client.clone(), path))
    }

    /// get a resource by id (UUID string).
    pub async fn get(&self, id: &str) -> Result<T> {
        self.client.get(&format!("{}{}/", self.path, id)).await
    }

    /// create a resource.
    pub async fn create<B>(&self, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client.post(&self.path, body).await
    }

    /// create resources in bulk.
    pub async fn bulk_create<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.post(&self.path, body).await
    }

    /// update a resource (full update).
    pub async fn update<B>(&self, id: &str, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client
            .put(&format!("{}{}/", self.path, id), body)
            .await
    }

    /// update resources in bulk (full update).
    pub async fn bulk_update<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.put(&self.path, body).await
    }

    /// partially update a resource.
    pub async fn patch<B>(&self, id: &str, body: &B) -> Result<T>
    where
        B: Serialize,
    {
        self.client
            .patch(&format!("{}{}/", self.path, id), body)
            .await
    }

    /// partially update resources in bulk.
    pub async fn bulk_patch<B>(&self, body: &[B]) -> Result<Vec<T>>
    where
        B: Serialize,
    {
        self.client.patch(&self.path, body).await
    }

    /// delete a resource.
    pub async fn delete(&self, id: &str) -> Result<()> {
        self.client.delete(&format!("{}{}/", self.path, id)).await
    }

    /// delete resources in bulk.
    pub async fn bulk_delete<B>(&self, body: &[B]) -> Result<()>
    where
        B: Serialize,
    {
        self.client.delete_with_body(&self.path, body).await
    }
}

/// `Api { accessor: Alias = "path", "nouns", Model; }` generates a `Model` alias, each `Alias` of
/// `Resource<crate::models::Model>` and its accessor on `Api`. `Model as _` leaves the `Model` alias out.
macro_rules! resources {
    ($api:ident {
        $($accessor:ident: $alias:ident = $path:literal, $noun:literal, $model:ident $(as $unnamed:tt)?;)*
    }) => {
        $($crate::resource::resources!(@model $model $($unnamed)?);)*

        $(
            #[doc = concat!("resource for ", $path, ".")]
            pub type $alias = $crate::resource::Resource<$crate::models::$model>;
        )*

        impl $api {
            /// paths of the resource accessors, in declaration order, relative to `/api/`.
            pub const RESOURCE_PATHS: &'static [&'static str] = &[$($path),*];

            #[cfg(test)]
            pub(crate) const RESOURCE_MODELS: &'static [(&'static str, &'static str)] =
                &[$(($path, stringify!($model))),*];

            $(
                #[doc = concat!("returns the ", $noun, " resource.")]
                pub fn $accessor(&self) -> $alias {
                    $crate::resource::Resource::new(self.client.clone(), $path)
                }
            )*
        }
    };
    (@model $model:ident) => {
        #[doc = concat!(stringify!($model), " model.")]
        pub type $model = $crate::models::$model;
    };
    (@model $model:ident _) => {};
}
pub(crate) use resources;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientConfig;
    use httpmock::Method::GET;
    use httpmock::{Method::DELETE, Method::PATCH, Method::POST, Method::PUT, MockServer};

    fn test_client() -> Client {
        let config = ClientConfig::new("https://nautobot.example.com", "token");
        Client::new(config).unwrap()
    }

    #[test]
    fn paginate_without_query_uses_base_path() {
        let resource: Resource<serde_json::Value> = Resource::new(test_client(), "dcim/devices/");
        let paginator = resource.paginate(None).unwrap();
        assert_eq!(paginator.next_url(), Some("dcim/devices/"));
    }

    #[test]
    fn paginate_with_query_encodes_path() {
        let resource: Resource<serde_json::Value> = Resource::new(test_client(), "dcim/devices/");
        let query = QueryBuilder::new().filter("status", "active").limit(10);
        let paginator = resource.paginate(Some(query)).unwrap();
        let actual = paginator.next_url().expect("expected paginator url");
        let (actual_path, actual_query) = actual.split_once('?').unwrap_or((actual, ""));
        assert_eq!(actual_path, "dcim/devices/");

        let mut actual_pairs: Vec<(String, String)> =
            url::form_urlencoded::parse(actual_query.as_bytes())
                .into_owned()
                .collect();
        actual_pairs.sort();
        assert_eq!(
            actual_pairs,
            vec![
                ("limit".to_string(), "10".to_string()),
                ("status".to_string(), "active".to_string()),
            ]
        );
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn resource_crud_calls_expected_paths() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let list_response = serde_json::json!({
            "count": 1,
            "next": null,
            "previous": null,
            "results": [{"id": 1}]
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/");
            then.status(200).json_body(list_response.clone());
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/1/");
            then.status(200).json_body(serde_json::json!({"id": 1}));
        });

        server.mock(|when, then| {
            when.method(POST).path("/api/dcim/devices/");
            then.status(201).json_body(serde_json::json!({"id": 2}));
        });

        server.mock(|when, then| {
            when.method(PUT).path("/api/dcim/devices/1/");
            then.status(200)
                .json_body(serde_json::json!({"id": 1, "updated": true}));
        });

        server.mock(|when, then| {
            when.method(PATCH).path("/api/dcim/devices/1/");
            then.status(200)
                .json_body(serde_json::json!({"id": 1, "patched": true}));
        });

        server.mock(|when, then| {
            when.method(DELETE).path("/api/dcim/devices/1/");
            then.status(204);
        });

        let page = resource.list(None).await.unwrap();
        assert_eq!(page.count, 1);
        assert_eq!(page.results[0]["id"], 1);

        let item = resource.get("1").await.unwrap();
        assert_eq!(item["id"], 1);

        let created = resource
            .create(&serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(created["id"], 2);

        let updated = resource
            .update("1", &serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(updated["updated"], true);

        let patched = resource
            .patch("1", &serde_json::json!({"name": "device"}))
            .await
            .unwrap();
        assert_eq!(patched["patched"], true);

        resource.delete("1").await.unwrap();
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn resource_notes_calls_expected_paths() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let list_response = serde_json::json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        server.mock(|when, then| {
            when.method(GET).path("/api/dcim/devices/1/notes/");
            then.status(200).json_body(list_response);
        });

        server.mock(|when, then| {
            when.method(POST)
                .path("/api/dcim/devices/1/notes/")
                .json_body(serde_json::json!({"note": "note"}));
            then.status(201).json_body(serde_json::json!({
                "assigned_object_type": "dcim.device",
                "assigned_object_id": "00000000-0000-0000-0000-000000000000",
                "note": "note"
            }));
        });

        let notes = resource.notes("1", None).await.unwrap();
        assert!(notes.results.is_empty());

        let note_request = crate::models::NoteInputRequest::new("note".to_string());
        let created = resource.create_note("1", &note_request).await.unwrap();
        assert_eq!(created.note, "note");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn resource_bulk_calls_expected_paths() {
        const A: &str = "3fa85f64-5717-4562-b3fc-2c963f66afa6";
        const B: &str = "9b2d6c1e-8f4a-4e3b-a5d7-0c1f2e3d4b5a";
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let bulk_response = serde_json::json!([{"id": A}, {"id": B}]);
        let changes_body = serde_json::json!([{"id": A, "name": "a"}, {"id": B, "name": "b"}]);

        server.mock(|when, then| {
            when.method(POST)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"name": "a"}, {"name": "b"}]));
            then.status(201).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(PUT)
                .path("/api/dcim/devices/")
                .json_body(changes_body.clone());
            then.status(200).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(PATCH)
                .path("/api/dcim/devices/")
                .json_body(changes_body.clone());
            then.status(200).json_body(bulk_response.clone());
        });

        server.mock(|when, then| {
            when.method(DELETE)
                .path("/api/dcim/devices/")
                .json_body(serde_json::json!([{"id": A}, {"id": B}]));
            then.status(204);
        });

        let created = resource
            .bulk_create(&[
                serde_json::json!({"name": "a"}),
                serde_json::json!({"name": "b"}),
            ])
            .await
            .unwrap();
        assert_eq!(created.len(), 2);

        let changes = [
            BulkUpdate::new(A, serde_json::json!({"name": "a"})),
            BulkUpdate::new(B, serde_json::json!({"name": "b"})),
        ];
        assert_eq!(serde_json::to_value(&changes).unwrap(), changes_body);

        let updated = resource.bulk_update(&changes).await.unwrap();
        assert_eq!(updated.len(), 2);

        let patched = resource.bulk_patch(&changes).await.unwrap();
        assert_eq!(patched.len(), 2);

        let deleted = resource
            .bulk_delete(&[BulkDelete::new(A), BulkDelete::new(B)])
            .await;
        assert!(deleted.is_ok());
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn list_with_query_encodes_parameters() {
        let server = MockServer::start();
        let base_url = server.base_url();
        let config = ClientConfig::new(&base_url, "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource: Resource<serde_json::Value> = Resource::new(client, "dcim/devices/");

        let list_response = serde_json::json!({
            "count": 0,
            "next": null,
            "previous": null,
            "results": []
        });

        let mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/dcim/devices/")
                .query_param("limit", "5");
            then.status(200).json_body(list_response);
        });

        let query = QueryBuilder::new().limit(5);
        let page = resource.list(Some(query)).await.unwrap();
        assert_eq!(page.count, 0);
        mock.assert();
    }

    #[test]
    fn dynamic_resource_accepts_owned_paths() {
        let resource: Resource<serde_json::Value> =
            Resource::dynamic(test_client(), "dcim/devices/".to_string());
        let paginator = resource.paginate(None).unwrap();
        assert_eq!(paginator.next_url(), Some("dcim/devices/"));
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn client_resource_reaches_arbitrary_path() {
        const ID: &str = "3fa85f64-5717-4562-b3fc-2c963f66afa6";
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let resource = client.resource("ipam/vrfs/");

        let list_mock = server.mock(|when, then| {
            when.method(GET).path("/api/ipam/vrfs/");
            then.status(200).json_body(serde_json::json!({
                "count": 1,
                "next": null,
                "previous": null,
                "results": [{ "id": ID, "name": "blue" }]
            }));
        });
        let get_mock = server.mock(|when, then| {
            when.method(GET)
                .path("/api/ipam/vrfs/3fa85f64-5717-4562-b3fc-2c963f66afa6/");
            then.status(200)
                .json_body(serde_json::json!({ "id": ID, "name": "blue" }));
        });

        let page = resource.list(None).await.unwrap();
        assert_eq!(page.count, 1);
        assert_eq!(page.results[0]["name"], "blue");
        let vrf = resource.get(ID).await.unwrap();
        assert_eq!(vrf["id"], ID);
        list_mock.assert();
        get_mock.assert();
    }

    #[test]
    fn typed_models_decode_nested_references_and_blank_choices() {
        use crate::models::cable_type_choice;
        use crate::models::interface_template::Duplex;
        use crate::models::job_result::CancelType;
        use crate::models::{
            ArchivedJobLogEntryJobResult, Cable, CableType, Device, InterfaceTemplate, JobResult,
        };

        const ID: &str = "3fa85f64-5717-4562-b3fc-2c963f66afa6";
        let reference = serde_json::json!({
            "id": ID,
            "object_type": "extras.status",
            "url": format!("https://nautobot.example.com/api/extras/statuses/{ID}/"),
        });

        let device: Device = serde_json::from_value(serde_json::json!({
            "status": reference,
            "role": reference,
            "location": reference,
            "device_type": reference,
        }))
        .unwrap();
        for nested in [
            &device.status,
            &device.role,
            &device.location,
            &device.device_type,
        ] {
            assert_eq!(nested.id.map(|id| id.to_string()).as_deref(), Some(ID));
        }

        for (raw, expected) in [
            ("", CancelType::Empty),
            ("terminated", CancelType::Terminated),
        ] {
            let result: JobResult =
                serde_json::from_value(serde_json::json!({"name": "job", "cancel_type": raw}))
                    .unwrap();
            assert_eq!(result.cancel_type, Some(expected));
        }

        for (raw, expected) in [("", Duplex::Empty), ("full", Duplex::Full)] {
            let template: InterfaceTemplate = serde_json::from_value(serde_json::json!({
                "name": "eth0",
                "type": {"value": "1000base-t", "label": "1000BASE-T (1GE)"},
                "duplex": raw,
            }))
            .unwrap();
            assert_eq!(template.duplex, Some(expected));
        }

        let cable_type: CableType = serde_json::from_value(serde_json::json!({
            "id": ID,
            "name": "MPO-12 to 6x LC",
            "manufacturer": reference,
            "a_connectors": 1,
            "b_connectors": 6,
            "total_lanes": 6,
            "polarity_method": "straight-through",
        }))
        .unwrap();
        assert_eq!(cable_type.name, "MPO-12 to 6x LC");
        let manufacturer = cable_type.manufacturer.flatten().and_then(|m| m.id);
        assert_eq!(manufacturer.map(|id| id.to_string()).as_deref(), Some(ID));

        let cable: Cable = serde_json::from_value(serde_json::json!({
            "status": reference,
            "type": {"value": "smf", "label": "Singlemode Fiber"},
        }))
        .unwrap();
        assert_eq!(
            cable.r#type.and_then(|choice| choice.value),
            Some(cable_type_choice::Value::Smf)
        );

        let mut status = ArchivedJobLogEntryJobResult::new();
        status.id = Some(ID.parse().unwrap());
        assert_eq!(
            serde_json::to_value(&status).unwrap(),
            serde_json::json!({"id": ID})
        );
    }
}
