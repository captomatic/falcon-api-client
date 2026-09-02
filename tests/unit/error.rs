use falcon_api_client::ApiClientError;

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
