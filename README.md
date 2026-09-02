# falcon-api-client

A generic [JSON:API](https://jsonapi.org/) HTTP client built on `reqwest`, over the types in
[`falcon-jsonapi`](https://github.com/captomatic/falcon-jsonapi).

`ApiClient` handles bearer authentication, the `application/vnd.api+json` content negotiation, and
the standard resource operations — get, list, create, patch, delete — plus `post_to_path` for
endpoints that don't follow the `data` wrapper. All operations are exposed through the
`JsonApiClient` trait, so tests can substitute an in-process adapter for a real server.

`ApiClient::unauthenticated` builds a client for public endpoints, and `post_response` returns the
raw `reqwest::Response` for callers that interpret non-2xx statuses themselves. A non-2xx response
becomes `ApiClientError::Api(status, detail)`, where `detail` is the server's JSON:API `detail` when
it sent one, so `Display` reads as the server worded it.

## Usage

```toml
[dependencies]
falcon-api-client = { git = "https://github.com/captomatic/falcon-api-client", tag = "v1.1.0" }
```

```rust
use std::time::Duration;
use falcon_api_client::{ApiClient, JsonApiClient};

let client = ApiClient::new(
    "https://api.example.com".to_string(),
    token,
    Duration::from_secs(15),
);
let sites = client.list_resources::<Site>("").await?;
```

## License

MIT — see [LICENSE](LICENSE).
