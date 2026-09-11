use falcon_api_client::{ApiClientError, describe_with_causes};

#[test]
fn keeps_the_servers_detail_from_a_json_api_error_document() {
    let body = r#"{"errors":[{"status":"403","title":"Forbidden","detail":"token has expired"}]}"#;

    let error = ApiClientError::from_response(403, body.to_string());

    assert!(matches!(&error, ApiClientError::Api(403, detail) if detail == "token has expired"));
    assert_eq!(error.to_string(), "API error 403: token has expired");
}

#[test]
fn falls_back_to_the_raw_body_without_a_detail() {
    let body = r#"{"errors":[{"status":"404","title":"Not Found"}]}"#;

    let error = ApiClientError::from_response(404, body.to_string());

    assert!(matches!(&error, ApiClientError::Api(404, raw) if raw == body));
}

#[test]
fn falls_back_to_the_raw_body_when_it_is_not_json_api() {
    let error = ApiClientError::from_response(502, "<html>bad gateway</html>".to_string());

    assert!(matches!(&error, ApiClientError::Api(502, raw) if raw == "<html>bad gateway</html>"));
}

#[derive(Debug)]
struct Layer {
    message: &'static str,
    source: Option<Box<Layer>>,
}

impl std::fmt::Display for Layer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for Layer {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|source| source as &(dyn std::error::Error + 'static))
    }
}

#[test]
fn describes_every_cause_in_the_chain() {
    let error = Layer {
        message: "outer",
        source: Some(Box::new(Layer {
            message: "middle",
            source: Some(Box::new(Layer {
                message: "inner",
                source: None,
            })),
        })),
    };

    assert_eq!(describe_with_causes(&error), "outer: middle: inner");
}

#[test]
fn describes_an_error_without_a_source_unchanged() {
    let error = Layer {
        message: "standalone",
        source: None,
    };

    assert_eq!(describe_with_causes(&error), "standalone");
}
