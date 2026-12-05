use qbittorrent_mcp_rs::client::QBitClient;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn form(request: &Request) -> Vec<(String, String)> {
    assert_eq!(
        request.headers.get("content-type").unwrap(),
        "application/x-www-form-urlencoded"
    );
    let mut fields: Vec<_> = url::form_urlencoded::parse(&request.body)
        .into_owned()
        .collect();
    fields.sort();
    fields
}

#[tokio::test]
async fn removal_uses_api_form_contract() -> anyhow::Result<()> {
    for (urls, expected_urls) in [
        ("wss://one.invalid/announce", "wss://one.invalid/announce"),
        (
            "wss://one.invalid/announce\nwss://two.invalid/announce",
            "wss://one.invalid/announce|wss://two.invalid/announce",
        ),
        (
            "wss://one.invalid/announce\r\n\r\nwss://two.invalid/announce\r\n",
            "wss://one.invalid/announce|wss://two.invalid/announce",
        ),
        (
            "wss://one.invalid/announce|wss://two.invalid/announce",
            "wss://one.invalid/announce|wss://two.invalid/announce",
        ),
        (
            "https://one.invalid/announce?key=a+b&tag=c",
            "https://one.invalid/announce?key=a+b&tag=c",
        ),
        (
            "https://one.invalid/announce?key=a%2Fb%25+c&tag=d",
            "https://one.invalid/announce?key=a%2Fb%25+c&tag=d",
        ),
    ] {
        let server = MockServer::start().await;
        let client = QBitClient::new_no_auth(server.uri(), false);
        Mock::given(method("POST"))
            .and(path("/api/v2/torrents/removeTrackers"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        client.remove_trackers("hash1", urls).await?;

        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            form(&requests[0]),
            vec![
                ("hash".to_owned(), "hash1".to_owned()),
                ("urls".to_owned(), expected_urls.to_owned()),
            ]
        );
    }
    Ok(())
}

#[tokio::test]
async fn bulk_removal_uses_single_hash_requests() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let client = QBitClient::new_no_auth(server.uri(), false);
    Mock::given(method("POST"))
        .and(path("/api/v2/torrents/removeTrackers"))
        .respond_with(ResponseTemplate::new(200))
        .expect(2)
        .mount(&server)
        .await;

    client
        .remove_trackers(" hash1 || hash2 | ", "wss://one.invalid\nwss://two.invalid")
        .await?;

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for (request, hash) in requests.iter().zip(["hash1", "hash2"]) {
        assert_eq!(
            form(request),
            vec![
                ("hash".to_owned(), hash.to_owned()),
                (
                    "urls".to_owned(),
                    "wss://one.invalid|wss://two.invalid".to_owned(),
                ),
            ]
        );
    }
    Ok(())
}

#[tokio::test]
async fn empty_removal_is_rejected_before_http() {
    for (hashes, urls) in [
        ("", "wss://one.invalid"),
        ("||", "wss://one.invalid"),
        ("hash1", " \r\n "),
        ("hash1", "||"),
    ] {
        let server = MockServer::start().await;
        let client = QBitClient::new_no_auth(server.uri(), false);
        Mock::given(method("POST"))
            .and(path("/api/v2/torrents/removeTrackers"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&server)
            .await;

        let result = client.remove_trackers(hashes, urls).await;

        assert!(result.is_err());
        assert!(server.received_requests().await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn http_errors_stop_before_later_hashes() {
    for (status, expected_status) in [(403, "403 Forbidden"), (500, "500 Internal Server Error")] {
        let server = MockServer::start().await;
        let client = QBitClient::new_no_auth(server.uri(), false);
        Mock::given(method("POST"))
            .and(path("/api/v2/torrents/removeTrackers"))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&server)
            .await;

        let error = client
            .remove_trackers("hash1|hash2", "wss://one.invalid")
            .await
            .unwrap_err();

        assert!(error.to_string().contains(expected_status), "{error}");
        let requests = server.received_requests().await.unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            form(&requests[0]),
            vec![
                ("hash".to_owned(), "hash1".to_owned()),
                ("urls".to_owned(), "wss://one.invalid".to_owned()),
            ]
        );
    }
}

#[tokio::test]
async fn later_http_error_does_not_report_success_or_process_remaining_hashes() {
    let server = MockServer::start().await;
    let client = QBitClient::new_no_auth(server.uri(), false);
    Mock::given(method("POST"))
        .and(path("/api/v2/torrents/removeTrackers"))
        .respond_with(|request: &Request| {
            let hash = url::form_urlencoded::parse(&request.body)
                .find(|(key, _)| key == "hash")
                .map(|(_, value)| value.into_owned());
            ResponseTemplate::new(match hash.as_deref() {
                Some("hash1") => 200,
                Some("hash2") => 500,
                _ => 400,
            })
        })
        .expect(2)
        .mount(&server)
        .await;

    let error = client
        .remove_trackers("hash1|hash2|hash3", "wss://one.invalid")
        .await
        .unwrap_err();

    assert!(
        error.to_string().contains("500 Internal Server Error"),
        "{error}"
    );
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    for (request, hash) in requests.iter().zip(["hash1", "hash2"]) {
        assert_eq!(
            form(request),
            vec![
                ("hash".to_owned(), hash.to_owned()),
                ("urls".to_owned(), "wss://one.invalid".to_owned()),
            ]
        );
    }
}
