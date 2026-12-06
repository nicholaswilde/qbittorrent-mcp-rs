use qbittorrent_mcp_rs::client::QBitClient;
use qbittorrent_mcp_rs::server::mcp::{JsonRpcRequest, McpServer};
use serde_json::json;
use std::collections::HashMap;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_file_priority_rejects_out_of_range_before_http() {
    let mock_server = MockServer::start().await;
    let client = QBitClient::new_no_auth(mock_server.uri(), false);
    let mut clients = HashMap::new();
    clients.insert("default".to_string(), client);
    let server = McpServer::new(clients, false);

    Mock::given(method("POST"))
        .and(path("/api/v2/torrents/filePrio"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&mock_server)
        .await;

    for priority in [
        4_294_967_296_i64,
        4_294_967_297,
        4_294_967_302,
        4_294_967_303,
        -4_294_967_296,
        -2_147_483_649,
        2_147_483_648,
        i64::MIN,
        i64::MAX,
    ] {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": "set_file_priority",
                "arguments": {"hash": "hash1", "id": "0|1", "priority": priority}
            })),
            id: Some(json!(1)),
        };
        let result = server.handle_request(request).await;
        let requests = mock_server.received_requests().await.unwrap();
        assert!(
            requests.is_empty(),
            "overflow priority {priority} emitted HTTP: {requests:?}"
        );
        let error = result.expect_err("overflowing priority should fail");
        assert!(
            error.to_string().contains("Priority out of range"),
            "{error}"
        );
    }
}

#[tokio::test]
async fn test_file_priority_preserves_documented_priorities() -> anyhow::Result<()> {
    let mock_server = MockServer::start().await;
    let client = QBitClient::new_no_auth(mock_server.uri(), false);
    let mut clients = HashMap::new();
    clients.insert("default".to_string(), client);
    let server = McpServer::new(clients, false);

    Mock::given(method("POST"))
        .and(path("/api/v2/torrents/filePrio"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&mock_server)
        .await;

    let priorities = [(0_i64, "0"), (1, "1"), (6, "6"), (7, "7")];
    for (priority, _) in priorities {
        let request = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": "set_file_priority",
                "arguments": {"hash": "hash1", "id": "0|1", "priority": priority}
            })),
            id: Some(json!(1)),
        };
        let response = server.handle_request(request).await?;
        assert_ne!(response["isError"], true);
    }

    let requests = mock_server.received_requests().await.unwrap();
    assert_eq!(requests.len(), priorities.len());
    for (request, (_, expected_priority)) in requests.iter().zip(priorities) {
        assert_eq!(
            request.headers.get("content-type").unwrap(),
            "application/x-www-form-urlencoded"
        );
        let mut form: Vec<_> = url::form_urlencoded::parse(&request.body)
            .into_owned()
            .collect();
        form.sort();
        assert_eq!(
            form,
            vec![
                ("hash".to_string(), "hash1".to_string()),
                ("id".to_string(), "0|1".to_string()),
                ("priority".to_string(), expected_priority.to_string()),
            ]
        );
    }
    Ok(())
}
