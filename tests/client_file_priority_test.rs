use qbittorrent_mcp_rs::client::QBitClient;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_set_file_priority_posts_form() -> anyhow::Result<()> {
    for priority in [0, 1] {
        let mock_server = MockServer::start().await;
        let client = QBitClient::new_no_auth(mock_server.uri(), false);

        Mock::given(method("POST"))
            .and(path("/api/v2/torrents/filePrio"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&mock_server)
            .await;

        client.set_file_priority("hash1", "0|1", priority).await?;

        let requests = mock_server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert_eq!(
            request.headers.get("content-type").unwrap(),
            "application/x-www-form-urlencoded"
        );
        let mut form: Vec<_> = url::form_urlencoded::parse(&request.body)
            .into_owned()
            .collect();
        form.sort();
        let expected_priority = if priority == 0 { "0" } else { "1" };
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

#[tokio::test]
async fn test_set_file_priority_propagates_http_errors() {
    for (status, expected_status) in [(403, "403 Forbidden"), (500, "500 Internal Server Error")] {
        let mock_server = MockServer::start().await;
        let client = QBitClient::new_no_auth(mock_server.uri(), false);

        Mock::given(method("POST"))
            .and(path("/api/v2/torrents/filePrio"))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&mock_server)
            .await;

        let error = client
            .set_file_priority("hash1", "0|1", 1)
            .await
            .unwrap_err();
        assert!(error.to_string().contains(expected_status), "{error}");
    }
}
