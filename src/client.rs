use std::future::Future;
use std::time::Duration;

use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use reqwest::{RequestBuilder, Response};
use serde_json::Value;

use falcon_jsonapi::paths;
use falcon_jsonapi::{JSONAPI_CONTENT_TYPE, JsonApiResource};

use super::error::ApiClientError;
use super::traits::JsonApiClient;

/// General-purpose JSON:API HTTP client.
///
/// Used by workers to interact with the Falcon API. Can also be used by CLI
/// tools or any other HTTP client that needs to talk to the API.
#[derive(Clone)]
pub struct ApiClient {
    http: reqwest::Client,
    api_endpoint: String,
    /// `None` for the public endpoints a caller reaches before it holds a token.
    api_token: Option<String>,
}

impl ApiClient {
    pub fn new(api_endpoint: String, api_token: String, timeout: Duration) -> Self {
        Self::build(api_endpoint, Some(api_token), timeout)
    }

    /// A client that sends no `Authorization` header, for public endpoints.
    pub fn unauthenticated(api_endpoint: String, timeout: Duration) -> Self {
        Self::build(api_endpoint, None, timeout)
    }

    fn build(api_endpoint: String, api_token: Option<String>, timeout: Duration) -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .expect("failed to build HTTP client"),
            api_endpoint: api_endpoint.trim_end_matches('/').to_string(),
            api_token,
        }
    }

    /// POST and return the raw response, for callers that interpret non-2xx
    /// statuses themselves (polling endpoints answering with `meta.code`,
    /// `Retry-After`, and the like).
    pub async fn post_response(&self, path: &str, body: Value) -> Result<Response, ApiClientError> {
        Ok(self
            .authorized(self.http.post(self.url(path)))
            .header(CONTENT_TYPE, JSONAPI_CONTENT_TYPE)
            .header(ACCEPT, JSONAPI_CONTENT_TYPE)
            .json(&body)
            .send()
            .await?)
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.api_endpoint, path)
    }

    fn authorized(&self, request: RequestBuilder) -> RequestBuilder {
        match &self.api_token {
            Some(token) => request.header(AUTHORIZATION, format!("Bearer {token}")),
            None => request,
        }
    }

    async fn do_get(&self, url: String) -> Result<Value, ApiClientError> {
        let resp = self
            .authorized(self.http.get(&url))
            .header(ACCEPT, JSONAPI_CONTENT_TYPE)
            .send()
            .await?;
        json_or_error(resp).await
    }

    async fn do_post(&self, url: String, body: Value) -> Result<Value, ApiClientError> {
        let resp = self
            .authorized(self.http.post(&url))
            .header(CONTENT_TYPE, JSONAPI_CONTENT_TYPE)
            .json(&body)
            .send()
            .await?;
        json_or_error(resp).await
    }

    async fn do_patch(&self, url: String, body: Value) -> Result<Value, ApiClientError> {
        let resp = self
            .authorized(self.http.patch(&url))
            .header(CONTENT_TYPE, JSONAPI_CONTENT_TYPE)
            .json(&body)
            .send()
            .await?;
        json_or_error(resp).await
    }

    async fn do_delete(&self, url: String) -> Result<bool, ApiClientError> {
        let resp = self
            .authorized(self.http.delete(&url))
            .header(ACCEPT, JSONAPI_CONTENT_TYPE)
            .send()
            .await?;

        match resp.status().as_u16() {
            204 => Ok(true),
            404 => Ok(false),
            _ => Err(api_error(resp).await),
        }
    }
}

async fn json_or_error(resp: Response) -> Result<Value, ApiClientError> {
    if resp.status().is_success() {
        Ok(resp.json().await?)
    } else {
        Err(api_error(resp).await)
    }
}

async fn api_error(resp: Response) -> ApiClientError {
    let status = resp.status().as_u16();
    let body = resp.text().await.unwrap_or_default();
    ApiClientError::from_response(status, body)
}

impl JsonApiClient for ApiClient {
    fn get_resource<T: JsonApiResource>(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send {
        let url = self.url(&paths::resource_path::<T>(id));
        self.do_get(url)
    }

    fn list_resources<T: JsonApiResource>(
        &self,
        query: &str,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send {
        let path = paths::collection_path::<T>();
        let url = if query.is_empty() {
            self.url(&path)
        } else {
            format!("{}?{}", self.url(&path), query)
        };
        self.do_get(url)
    }

    fn create_resource<T: JsonApiResource>(
        &self,
        body: Value,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send {
        let url = self.url(&paths::collection_path::<T>());
        self.do_post(url, body)
    }

    fn patch_resource<T: JsonApiResource>(
        &self,
        id: &str,
        body: Value,
    ) -> impl Future<Output = Result<Value, ApiClientError>> + Send {
        let url = self.url(&paths::resource_path::<T>(id));
        self.do_patch(url, body)
    }

    fn delete_resource<T: JsonApiResource>(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<bool, ApiClientError>> + Send {
        let url = self.url(&paths::resource_path::<T>(id));
        self.do_delete(url)
    }

    async fn post_to_path(&self, path: &str, body: Value) -> Result<(u16, Value), ApiClientError> {
        let resp = self.post_response(path, body).await?;
        if resp.status().is_success() {
            let status = resp.status().as_u16();
            Ok((status, resp.json().await?))
        } else {
            Err(api_error(resp).await)
        }
    }
}
