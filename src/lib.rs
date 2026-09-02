mod client;
mod error;
mod traits;

pub use client::ApiClient;
pub use error::{ApiClientError, HTTP_STATUS_CONFLICT};
pub use traits::JsonApiClient;

/// Re-exported so callers of [`ApiClient::post_response`] read the response
/// without depending on `reqwest` themselves.
pub use reqwest;
