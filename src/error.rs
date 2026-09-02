use falcon_jsonapi::ErrorDocument;

pub const HTTP_STATUS_CONFLICT: u16 = 409;

#[derive(Debug)]
pub enum ApiClientError {
    Http(reqwest::Error),
    /// Status and the server's `detail` when the body was a JSON:API error
    /// document, otherwise the raw body.
    Api(u16, String),
}

impl ApiClientError {
    /// Build from a non-2xx response, keeping the part a user can read.
    pub fn from_response(status: u16, body: String) -> Self {
        let detail = serde_json::from_str::<ErrorDocument>(&body)
            .ok()
            .and_then(|document| document.first_detail().map(str::to_string));
        Self::Api(status, detail.unwrap_or(body))
    }
}

impl std::fmt::Display for ApiClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(e) => write!(f, "HTTP error: {}", e),
            Self::Api(status, detail) => write!(f, "API error {}: {}", status, detail),
        }
    }
}

impl std::error::Error for ApiClientError {}

impl From<reqwest::Error> for ApiClientError {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e)
    }
}
