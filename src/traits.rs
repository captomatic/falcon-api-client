use std::future::Future;

use serde_json::Value;

use falcon_jsonapi::JsonApiResource;

use super::error::ApiClientError;

/// Trait for JSON:API HTTP clients.
///
/// Both the production `ApiClient` (reqwest) and the test adapter (tower oneshot)
/// implement this trait, making worker jobs testable without a real server.
pub trait JsonApiClient: Clone + Send + Sync + 'static {
    fn get_resource<T: JsonApiResource>(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send;

    fn list_resources<T: JsonApiResource>(
        &self,
        query: &str,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send;

    fn create_resource<T: JsonApiResource>(
        &self,
        body: Value,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send;

    fn patch_resource<T: JsonApiResource>(
        &self,
        id: &str,
        body: Value,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send;

    fn delete_resource<T: JsonApiResource>(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<bool, ApiClientError>> + Send;

    /// POST to an arbitrary API path with a raw JSON body.
    ///
    /// Returns `(status_code, body)` on success (2xx). Used for endpoints that
    /// don't follow the standard JSON:API `data` wrapper, such as
    /// `POST /api/v1/operations` (uses `atomic:operations` format) or
    /// `POST /api/v1/job-claims` (returns 201 on claim, 404 when empty).
    fn post_to_path(
        &self,
        path: &str,
        body: Value,
    ) -> impl Future<Output = Result<(u16, Value), ApiClientError>> + Send;
}
