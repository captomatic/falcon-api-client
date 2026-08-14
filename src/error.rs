pub const HTTP_STATUS_CONFLICT: u16 = 409;

#[derive(Debug)]
pub enum ApiClientError {
    Http(reqwest::Error),
    Api(u16, String),
}

impl std::fmt::Display for ApiClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(e) => write!(f, "HTTP error: {}", e),
            Self::Api(status, body) => write!(f, "API error {}: {}", status, body),
        }
    }
}

impl std::error::Error for ApiClientError {}

impl From<reqwest::Error> for ApiClientError {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e)
    }
}
