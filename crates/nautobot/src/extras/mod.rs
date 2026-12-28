//! extras endpoints.
//!
//! basic usage:
//! ```no_run
//! # use nautobot::{Client, ClientConfig};
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! # let client = Client::new(ClientConfig::new("https://nautobot.example.com", "token"))?;
//! let items = client.extras().computed_fields().list(None).await?;
//! println!("{}", items.count);
//! # Ok(())
//! # }
//! ```

use crate::Client;
use crate::error::{Error, Result};
use crate::pagination::Page;
use crate::query::QueryBuilder;
use crate::resource::resources;

/// ConditionPreset model.
pub type ConditionPreset = crate::models::ConditionPreset;
/// GitRepositorySyncResponse model.
pub type GitRepositorySyncResponse = crate::models::GitRepositorySyncResponse;
/// GraphQlQueryInputRequest model.
pub type GraphQlQueryInputRequest = crate::models::GraphQlQueryInputRequest;
/// GraphQlQueryOutput model.
pub type GraphQlQueryOutput = crate::models::GraphQlQueryOutput;
/// JobInputRequest model.
pub type JobInputRequest = crate::models::JobInputRequest;
/// JobRunResponse model.
pub type JobRunResponse = crate::models::JobRunResponse;
/// JobVariable model.
pub type JobVariable = crate::models::JobVariable;
/// NoteInputRequest model.
pub type NoteInputRequest = crate::models::NoteInputRequest;
/// Secrets check response model.
pub type SecretsCheckResponse = crate::models::ExtrasSecretsCheckRetrieve200Response;

resources! {
    ExtrasApi {
        approval_workflow_definitions: ApprovalWorkflowDefinitionsApi = "extras/approval-workflow-definitions/", "approval workflow definitions", ApprovalWorkflowDefinition;
        approval_workflow_stage_definitions: ApprovalWorkflowStageDefinitionsApi = "extras/approval-workflow-stage-definitions/", "approval workflow stage definitions", ApprovalWorkflowStageDefinition;
        approval_workflow_stages: ApprovalWorkflowStagesApi = "extras/approval-workflow-stages/", "approval workflow stages", ApprovalWorkflowStage;
        approval_workflows: ApprovalWorkflowsApi = "extras/approval-workflows/", "approval workflows", ApprovalWorkflow;
        archived_job_logs: ArchivedJobLogsApi = "extras/archived-job-logs/", "archived job logs", ArchivedJobLogEntry;
        archived_job_results: ArchivedJobResultsApi = "extras/archived-job-results/", "archived job results", ArchivedJobResult;
        archived_object_changes: ArchivedObjectChangesApi = "extras/archived-object-changes/", "archived object changes", ArchivedObjectChange;
        computed_fields: ComputedFieldsApi = "extras/computed-fields/", "computed fields", ComputedField;
        config_context_schemas: ConfigContextSchemasApi = "extras/config-context-schemas/", "config context schemas", ConfigContextSchema;
        config_contexts: ConfigContextsApi = "extras/config-contexts/", "config contexts", ConfigContext;
        contact_associations: ContactAssociationsApi = "extras/contact-associations/", "contact associations", ContactAssociation;
        contacts: ContactsApi = "extras/contacts/", "contacts", Contact;
        content_types: ContentTypesApi = "extras/content-types/", "content types", ContentType;
        custom_field_choices: CustomFieldChoicesApi = "extras/custom-field-choices/", "custom field choices", CustomFieldChoice;
        custom_fields: CustomFieldsApi = "extras/custom-fields/", "custom fields", CustomField;
        custom_links: CustomLinksApi = "extras/custom-links/", "custom links", CustomLink;
        dynamic_group_memberships: DynamicGroupMembershipsApi = "extras/dynamic-group-memberships/", "dynamic group memberships", DynamicGroupMembership;
        dynamic_groups: DynamicGroupsApi = "extras/dynamic-groups/", "dynamic groups", DynamicGroup;
        export_templates: ExportTemplatesApi = "extras/export-templates/", "export templates", ExportTemplate;
        external_integrations: ExternalIntegrationsApi = "extras/external-integrations/", "external integrations", ExternalIntegration;
        file_proxies: FileProxiesApi = "extras/file-proxies/", "file proxies", FileProxy;
        git_repositories: GitRepositoriesApi = "extras/git-repositories/", "git repositories", GitRepository;
        graphql_queries: GraphqlQueriesApi = "extras/graphql-queries/", "graphql queries", GraphQlQuery;
        image_attachments: ImageAttachmentsApi = "extras/image-attachments/", "image attachments", ImageAttachment;
        job_buttons: JobButtonsApi = "extras/job-buttons/", "job buttons", JobButton;
        job_hooks: JobHooksApi = "extras/job-hooks/", "job hooks", JobHook;
        job_logs: JobLogsApi = "extras/job-logs/", "job logs", JobLogEntry;
        job_queue_assignments: JobQueueAssignmentsApi = "extras/job-queue-assignments/", "job queue assignments", JobQueueAssignment;
        job_queues: JobQueuesApi = "extras/job-queues/", "job queues", JobQueue;
        job_results: JobResultsApi = "extras/job-results/", "job results", JobResult;
        jobs: JobsApi = "extras/jobs/", "jobs", Job;
        metadata_choices: MetadataChoicesApi = "extras/metadata-choices/", "metadata choices", MetadataChoice;
        metadata_types: MetadataTypesApi = "extras/metadata-types/", "metadata types", MetadataType;
        notes: NotesApi = "extras/notes/", "notes", Note;
        object_changes: ObjectChangesApi = "extras/object-changes/", "object changes", ObjectChange;
        object_metadata: ObjectMetadataApi = "extras/object-metadata/", "object metadata", ObjectMetadata;
        relationship_associations: RelationshipAssociationsApi = "extras/relationship-associations/", "relationship associations", RelationshipAssociation;
        relationships: RelationshipsApi = "extras/relationships/", "relationships", Relationship;
        roles: RolesApi = "extras/roles/", "roles", Role;
        saved_views: SavedViewsApi = "extras/saved-views/", "saved views", SavedView;
        scheduled_jobs: ScheduledJobsApi = "extras/scheduled-jobs/", "scheduled jobs", ScheduledJob;
        secrets_groups_associations: SecretsGroupsAssociationsApi = "extras/secrets-groups-associations/", "secrets groups associations", SecretsGroupAssociation;
        secrets_groups: SecretsGroupsApi = "extras/secrets-groups/", "secrets groups", SecretsGroup;
        secrets: SecretsApi = "extras/secrets/", "secrets", Secret;
        static_group_associations: StaticGroupAssociationsApi = "extras/static-group-associations/", "static group associations", StaticGroupAssociation;
        statuses: StatusesApi = "extras/statuses/", "statuses", Status;
        tags: TagsApi = "extras/tags/", "tags", Tag;
        teams: TeamsApi = "extras/teams/", "teams", Team;
        user_saved_view_associations: UserSavedViewAssociationsApi = "extras/user-saved-view-associations/", "user saved view associations", UserSavedViewAssociation;
        webhooks: WebhooksApi = "extras/webhooks/", "webhooks", Webhook;
    }
}

/// api for extras endpoints.
#[derive(Clone)]
pub struct ExtrasApi {
    client: Client,
}

impl ExtrasApi {
    pub(crate) fn new(client: Client) -> Self {
        Self { client }
    }

    /// download a file proxy payload by id.
    pub async fn download_file_proxy(&self, id: &str) -> Result<Vec<u8>> {
        let url = self
            .client
            .config()
            .build_url(&format!("extras/file-proxies/{}/download/", id))?;
        let response = self.client.http_client().get(url).send().await?;
        let status = response.status();
        if status.is_success() {
            Ok(response.bytes().await.map_err(Error::from)?.to_vec())
        } else {
            let body = response.text().await.unwrap_or_default();
            Err(Error::from_response(status, body))
        }
    }

    /// list the condition presets this installation offers. they come as one list, without pages.
    pub async fn list_condition_presets(&self) -> Result<Vec<ConditionPreset>> {
        self.client.get("extras/condition-presets/").await
    }

    /// sync a git repository by id.
    pub async fn sync_git_repository(&self, id: &str) -> Result<GitRepositorySyncResponse> {
        self.client
            .post(
                &format!("extras/git-repositories/{}/sync/", id),
                &serde_json::json!({}),
            )
            .await
    }

    /// run a stored graphql query by id.
    pub async fn run_graphql_query(
        &self,
        id: &str,
        request: &GraphQlQueryInputRequest,
    ) -> Result<GraphQlQueryOutput> {
        self.client
            .post(&format!("extras/graphql-queries/{}/run/", id), request)
            .await
    }

    /// fetch job result logs by id.
    pub async fn list_job_result_logs(&self, id: &str) -> Result<JobResult> {
        self.client
            .get(&format!("extras/job-results/{}/logs/", id))
            .await
    }

    /// run a job by id.
    pub async fn run_job(&self, id: &str, request: &JobInputRequest) -> Result<JobRunResponse> {
        self.client
            .post(&format!("extras/jobs/{}/run/", id), request)
            .await
    }

    /// run a job by name.
    pub async fn run_job_by_name(
        &self,
        name: &str,
        request: &JobInputRequest,
    ) -> Result<JobRunResponse> {
        self.client
            .post(&format!("extras/jobs/{}/run/", name), request)
            .await
    }

    /// fetch a job by name.
    pub async fn get_job_by_name(&self, name: &str) -> Result<Job> {
        self.client.get(&format!("extras/jobs/{}/", name)).await
    }

    /// fetch job notes by name.
    pub async fn list_job_notes_by_name(
        &self,
        name: &str,
        query: Option<QueryBuilder>,
    ) -> Result<Page<Note>> {
        let query = query.unwrap_or_default();
        self.client
            .get_with_params(&format!("extras/jobs/{}/notes/", name), &query)
            .await
    }

    /// create a job note by name.
    pub async fn create_job_note_by_name(
        &self,
        name: &str,
        request: &NoteInputRequest,
    ) -> Result<Note> {
        self.client
            .post(&format!("extras/jobs/{}/notes/", name), request)
            .await
    }

    /// fetch job variables by id.
    pub async fn list_job_variables(
        &self,
        id: &str,
    ) -> Result<crate::models::PaginatedJobVariableList> {
        self.client
            .get(&format!("extras/jobs/{}/variables/", id))
            .await
    }

    /// fetch job variables by name.
    pub async fn list_job_variables_by_name(
        &self,
        name: &str,
    ) -> Result<crate::models::PaginatedJobVariableList> {
        self.client
            .get(&format!("extras/jobs/{}/variables/", name))
            .await
    }

    /// approve a scheduled job.
    pub async fn approve_scheduled_job(&self, id: &str) -> Result<ScheduledJob> {
        self.client
            .post(
                &format!("extras/scheduled-jobs/{}/approve/", id),
                &serde_json::json!({}),
            )
            .await
    }

    /// deny a scheduled job.
    pub async fn deny_scheduled_job(&self, id: &str) -> Result<ScheduledJob> {
        self.client
            .post(
                &format!("extras/scheduled-jobs/{}/deny/", id),
                &serde_json::json!({}),
            )
            .await
    }

    /// dry-run a scheduled job.
    pub async fn dry_run_scheduled_job(&self, id: &str) -> Result<JobResult> {
        self.client
            .post(
                &format!("extras/scheduled-jobs/{}/dry-run/", id),
                &serde_json::json!({}),
            )
            .await
    }

    /// check that a secret's value is accessible.
    pub async fn check_secret(&self, id: &str) -> Result<SecretsCheckResponse> {
        self.client
            .get(&format!("extras/secrets/{}/check/", id))
            .await
    }

    /// resolve a dynamic group membership snapshot.
    pub async fn list_dynamic_group_members(&self, id: &str) -> Result<DynamicGroup> {
        self.client
            .get(&format!("extras/dynamic-groups/{}/members/", id))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClientConfig, Resource};
    use httpmock::{Method::GET, Method::POST, MockServer};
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
    fn extras_accessors_return_expected_paths() {
        let api = ExtrasApi::new(test_client());

        assert_path(api.computed_fields(), "extras/computed-fields/");
        assert_path(
            api.config_context_schemas(),
            "extras/config-context-schemas/",
        );
        assert_path(api.config_contexts(), "extras/config-contexts/");
        assert_path(api.contact_associations(), "extras/contact-associations/");
        assert_path(api.contacts(), "extras/contacts/");
        assert_path(api.content_types(), "extras/content-types/");
        assert_path(api.custom_field_choices(), "extras/custom-field-choices/");
        assert_path(api.custom_fields(), "extras/custom-fields/");
        assert_path(api.custom_links(), "extras/custom-links/");
        assert_path(
            api.dynamic_group_memberships(),
            "extras/dynamic-group-memberships/",
        );
        assert_path(api.dynamic_groups(), "extras/dynamic-groups/");
        assert_path(api.export_templates(), "extras/export-templates/");
        assert_path(api.external_integrations(), "extras/external-integrations/");
        assert_path(api.file_proxies(), "extras/file-proxies/");
        assert_path(api.git_repositories(), "extras/git-repositories/");
        assert_path(api.graphql_queries(), "extras/graphql-queries/");
        assert_path(api.image_attachments(), "extras/image-attachments/");
        assert_path(api.job_buttons(), "extras/job-buttons/");
        assert_path(api.job_hooks(), "extras/job-hooks/");
        assert_path(api.job_logs(), "extras/job-logs/");
        assert_path(api.job_queue_assignments(), "extras/job-queue-assignments/");
        assert_path(api.job_queues(), "extras/job-queues/");
        assert_path(api.job_results(), "extras/job-results/");
        assert_path(api.jobs(), "extras/jobs/");
        assert_path(api.metadata_choices(), "extras/metadata-choices/");
        assert_path(api.metadata_types(), "extras/metadata-types/");
        assert_path(api.notes(), "extras/notes/");
        assert_path(api.object_changes(), "extras/object-changes/");
        assert_path(api.object_metadata(), "extras/object-metadata/");
        assert_path(
            api.relationship_associations(),
            "extras/relationship-associations/",
        );
        assert_path(api.relationships(), "extras/relationships/");
        assert_path(api.roles(), "extras/roles/");
        assert_path(api.saved_views(), "extras/saved-views/");
        assert_path(api.scheduled_jobs(), "extras/scheduled-jobs/");
        assert_path(
            api.secrets_groups_associations(),
            "extras/secrets-groups-associations/",
        );
        assert_path(api.secrets_groups(), "extras/secrets-groups/");
        assert_path(api.secrets(), "extras/secrets/");
        assert_path(
            api.static_group_associations(),
            "extras/static-group-associations/",
        );
        assert_path(api.statuses(), "extras/statuses/");
        assert_path(api.tags(), "extras/tags/");
        assert_path(api.teams(), "extras/teams/");
        assert_path(
            api.user_saved_view_associations(),
            "extras/user-saved-view-associations/",
        );
        assert_path(api.webhooks(), "extras/webhooks/");
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn condition_presets_are_a_plain_list() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let api = ExtrasApi::new(Client::new(config).unwrap());
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/condition-presets/");
            then.status(200).json_body(json!([
                { "preset": "field_equals", "label": "Field equals", "description": "", "parameters": [], "example": null }
            ]));
        });

        let presets = api.list_condition_presets().await.unwrap();
        assert_eq!(presets[0].preset.as_deref(), Some("field_equals"));
    }

    /// the response's user is a short reference, not a whole user.
    #[test]
    fn an_approval_workflow_stage_with_a_response_decodes() {
        let reference = |object_type: &str| {
            json!({
                "id": "1f0c4a2e-8d3b-4c5e-9f6a-7b8c9d0e1f2a",
                "object_type": object_type,
                "url": "https://nautobot.example.com/api/"
            })
        };
        let stage: ApprovalWorkflowStage = serde_json::from_value(json!({
            "approval_workflow": reference("extras.approvalworkflow"),
            "approval_workflow_stage_definition":
                reference("extras.approvalworkflowstagedefinition"),
            "responses": [{ "user": reference("users.user"), "comments": "ok" }]
        }))
        .unwrap();

        let user = stage.responses.unwrap().remove(0).user.unwrap().unwrap();
        assert_eq!(user.object_type.as_deref(), Some("users.user"));
    }

    #[cfg_attr(miri, ignore)]
    #[tokio::test]
    async fn extras_helpers_hit_expected_paths() {
        let server = MockServer::start();
        let config = ClientConfig::new(server.base_url(), "token").with_max_retries(0);
        let client = Client::new(config).unwrap();
        let api = ExtrasApi::new(client);

        server.mock(|when, then| {
            when.method(GET)
                .path("/api/extras/file-proxies/123/download/");
            then.status(200).body("blob");
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/git-repositories/123/sync/");
            then.status(200).json_body(json!({}));
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/graphql-queries/123/run/");
            then.status(200)
                .json_body(json!({ "data": { "ok": true } }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/job-results/123/logs/");
            then.status(200).json_body(json!({ "name": "job" }));
        });
        server.mock(|when, then| {
            when.method(POST).path("/api/extras/jobs/123/run/");
            then.status(200).json_body(json!({}));
        });
        server.mock(|when, then| {
            when.method(POST).path("/api/extras/jobs/my-job/run/");
            then.status(200).json_body(json!({}));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/jobs/my-job/");
            then.status(200).json_body(json!({
                "grouping": "group",
                "name": "my-job",
                "default_job_queue": {}
            }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/jobs/my-job/notes/");
            then.status(200)
                .json_body(json!({ "count": 0, "next": null, "previous": null, "results": [] }));
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/jobs/my-job/notes/")
                .json_body(json!({ "note": "note" }));
            then.status(201).json_body(json!({
                "assigned_object_type": "extras.job",
                "assigned_object_id": "00000000-0000-0000-0000-000000000000",
                "note": "note"
            }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/jobs/123/variables/");
            then.status(200)
                .json_body(json!({ "count": 0, "next": null, "previous": null, "results": [] }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/jobs/my-job/variables/");
            then.status(200)
                .json_body(json!({ "count": 0, "next": null, "previous": null, "results": [] }));
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/scheduled-jobs/123/approve/");
            then.status(200).json_body(json!({
                "name": "scheduled",
                "task": "task",
                "interval": "immediately",
                "start_time": "2024-01-01T00:00:00Z"
            }));
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/scheduled-jobs/123/deny/");
            then.status(200).json_body(json!({
                "name": "scheduled",
                "task": "task",
                "interval": "immediately",
                "start_time": "2024-01-01T00:00:00Z"
            }));
        });
        server.mock(|when, then| {
            when.method(POST)
                .path("/api/extras/scheduled-jobs/123/dry-run/");
            then.status(200).json_body(json!({ "name": "job" }));
        });
        server.mock(|when, then| {
            when.method(GET).path("/api/extras/secrets/123/check/");
            then.status(200)
                .json_body(json!({ "result": true, "message": "ok" }));
        });
        server.mock(|when, then| {
            when.method(GET)
                .path("/api/extras/dynamic-groups/123/members/");
            then.status(200)
                .json_body(json!({ "content_type": "dcim.device", "name": "group" }));
        });

        let blob = api.download_file_proxy("123").await.unwrap();
        assert_eq!(blob, b"blob".to_vec());

        let _ = api.sync_git_repository("123").await.unwrap();

        let gql = api
            .run_graphql_query("123", &GraphQlQueryInputRequest::new())
            .await
            .unwrap();
        assert_eq!(gql.data.unwrap().get("ok"), Some(&json!(true)));

        let logs = api.list_job_result_logs("123").await.unwrap();
        assert_eq!(logs.name, "job");

        let _ = api.run_job("123", &JobInputRequest::new()).await.unwrap();
        let _ = api
            .run_job_by_name("my-job", &JobInputRequest::new())
            .await
            .unwrap();
        let job = api.get_job_by_name("my-job").await.unwrap();
        assert_eq!(job.name, "my-job");
        let notes = api.list_job_notes_by_name("my-job", None).await.unwrap();
        assert!(notes.results.is_empty());
        let note = api
            .create_job_note_by_name("my-job", &NoteInputRequest::new("note".to_string()))
            .await
            .unwrap();
        assert_eq!(note.note, "note");

        let vars = api.list_job_variables("123").await.unwrap();
        assert_eq!(vars.count, 0);
        let vars = api.list_job_variables_by_name("my-job").await.unwrap();
        assert_eq!(vars.count, 0);

        let approved = api.approve_scheduled_job("123").await.unwrap();
        assert_eq!(approved.name, "scheduled");
        let denied = api.deny_scheduled_job("123").await.unwrap();
        assert_eq!(denied.name, "scheduled");
        let dry_run = api.dry_run_scheduled_job("123").await.unwrap();
        assert_eq!(dry_run.name, "job");

        let check = api.check_secret("123").await.unwrap();
        assert_eq!(check.result, Some(true));

        let members = api.list_dynamic_group_members("123").await.unwrap();
        assert_eq!(members.name, "group");
    }
}
