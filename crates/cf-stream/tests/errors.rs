//! Error handling and client configuration.

mod common;

use std::time::Duration;

use cf_stream::{Client, Error};
use common::*;
use serde_json::json;
use wiremock::matchers::{any, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn rate_limit_exposes_retry_after() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(
            failure(
                429,
                971,
                "Please wait and consider throttling your request speed",
            )
            .insert_header("retry-after", "17"),
        )
        .mount(&server)
        .await;
    let err = client.videos().storage_usage().send().await.unwrap_err();
    assert!(err.is_rate_limited());
    assert_eq!(err.retry_after(), Some(Duration::from_secs(17)));
    assert_eq!(err.api_errors()[0].code(), 971);
}

#[tokio::test]
async fn unauthorized() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(failure(401, 10001, "Unable to authenticate request"))
        .mount(&server)
        .await;
    let err = client.videos().storage_usage().send().await.unwrap_err();
    assert!(err.is_unauthorized());
    assert!(!err.is_not_found());
    assert!(
        err.to_string()
            .contains("Unable to authenticate request (10001)")
    );
}

#[tokio::test]
async fn success_false_with_200_is_an_error() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(failure(200, 5000, "odd"))
        .mount(&server)
        .await;
    let err = client.videos().storage_usage().send().await.unwrap_err();
    assert!(matches!(err, Error::Api { status: 200, .. }), "{err:?}");
}

#[tokio::test]
async fn malformed_json_is_a_decode_error_with_snippet() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(ResponseTemplate::new(200).set_body_string("{\"success\": tru"))
        .mount(&server)
        .await;
    match client.videos().storage_usage().send().await.unwrap_err() {
        Error::Decode { body, .. } => assert_eq!(body, "{\"success\": tru"),
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn wrong_result_shape_is_a_decode_error() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(success(json!({"totalStorageMinutes": "lots"})))
        .mount(&server)
        .await;
    assert!(matches!(
        client.videos().storage_usage().send().await.unwrap_err(),
        Error::Decode { .. }
    ));
}

#[tokio::test]
async fn decode_errors_never_hold_secrets() {
    let (server, client) = setup().await;
    // Wrong types beside, around and in place of the secret.
    for result in [
        json!([{"id": 1, "uid": 1, "modified": 1, "pem": "SECRET", "streamKey": "SECRET"}]),
        json!({"id": 1, "uid": 1, "modified": 1, "secret": "SECRET", "tokens": "SECRET"}),
        json!("SECRET"),
    ] {
        server.reset().await;
        Mock::given(any())
            .respond_with(success(result))
            .mount(&server)
            .await;
        let input = "input".into();
        let settings = cf_stream::LiveInputSettings::new;
        let errors = [
            client.signing_keys().create().await.unwrap_err(),
            client
                .videos()
                .create_token(&"uid".into())
                .send()
                .await
                .unwrap_err(),
            client.live_inputs().get(&input).await.unwrap_err(),
            client
                .live_inputs()
                .create(settings())
                .send()
                .await
                .unwrap_err(),
            client
                .live_inputs()
                .update(&input, settings())
                .await
                .unwrap_err(),
            client.live_inputs().rotate_keys(&input).await.unwrap_err(),
            client.live_outputs().list(&input).await.unwrap_err(),
            client
                .live_outputs()
                .create(&input, "rtmp://example.com", "key")
                .await
                .unwrap_err(),
            client
                .live_outputs()
                .update(&input, &"output".into(), true)
                .await
                .unwrap_err(),
            client.webhooks().get().await.unwrap_err(),
            client
                .webhooks()
                .set("https://example.com".parse().unwrap())
                .await
                .unwrap_err(),
        ];
        for err in errors {
            assert!(matches!(err, Error::Decode { .. }), "{err:?}");
            let source = std::error::Error::source(&err).unwrap();
            let text = format!("{err} {err:?} {source}");
            assert!(!text.contains("SECRET"), "{text}");
        }
    }
}

#[tokio::test]
async fn connection_failure_is_http_error() {
    let client = Client::builder("acc", "tok")
        // Port 9 (discard) on localhost is almost certainly closed.
        .base_url("http://127.0.0.1:9/client/v4")
        .build()
        .unwrap();
    let err = client.videos().storage_usage().send().await.unwrap_err();
    assert!(matches!(err, Error::Http(_)), "{err:?}");
    assert_eq!(err.status(), None);
}

#[tokio::test]
async fn timeout_applies() {
    let (server, _) = setup().await;
    mock("GET", "/storage-usage")
        .respond_with(success(json!({})).set_delay(Duration::from_secs(5)))
        .mount(&server)
        .await;
    let client = Client::builder(ACCOUNT, TOKEN)
        .base_url(format!("{}/client/v4", server.uri()))
        .timeout(Duration::from_millis(100))
        .build()
        .unwrap();
    let err = client.videos().storage_usage().send().await.unwrap_err();
    match err {
        Error::Http(e) => assert!(e.is_timeout(), "{e:?}"),
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn base_url_without_trailing_slash_or_prefix() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/accounts/{ACCOUNT}/stream/storage-usage")))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(success(json!({"videoCount": 1})))
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::builder(ACCOUNT, TOKEN)
        .base_url(server.uri())
        .build()
        .unwrap();
    client.videos().storage_usage().send().await.unwrap();
}

#[tokio::test]
async fn default_client_sends_user_agent() {
    let (server, client) = setup().await;
    mock("GET", "/storage-usage")
        .and(header(
            "user-agent",
            concat!("cf-stream/", env!("CARGO_PKG_VERSION")),
        ))
        .respond_with(success(json!({})))
        .expect(1)
        .mount(&server)
        .await;
    client.videos().storage_usage().send().await.unwrap();
}

#[tokio::test]
async fn redirects_to_another_host_drop_the_token() {
    let (server, client) = setup().await;
    let other = MockServer::start().await;
    mock("GET", "/storage-usage")
        .respond_with(
            ResponseTemplate::new(307).insert_header("location", format!("{}/x", other.uri())),
        )
        .mount(&server)
        .await;
    Mock::given(path("/x"))
        .respond_with(success(json!({})))
        .mount(&other)
        .await;
    client.videos().storage_usage().send().await.unwrap();
    let request = only_request(&other).await;
    assert!(!request.headers.contains_key("authorization"));
}

#[test]
fn invalid_base_url() {
    let err = Client::builder("acc", "tok")
        .base_url("::nope")
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)));
}

#[tokio::test]
async fn invalid_header_values_are_rejected_before_sending() {
    let (server, client) = setup().await;
    let err = client
        .direct_uploads()
        .create_tus(10)
        .creator("bad\nvalue")
        .send()
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)), "{err:?}");
    assert_no_requests(&server).await;
}

#[tokio::test]
async fn identifiers_cannot_change_the_path() {
    let (server, client) = setup().await;
    let delivery = cf_stream::Delivery::with_base(server.uri().parse().unwrap()).unwrap();
    for id in ["", ".", "..", "a\nb", ".\t."] {
        let results = [
            client.videos().get(&id.into()).await.map(drop),
            client.captions().delete(&"video".into(), id).await,
            client
                .live_inputs()
                .lifecycle(&delivery, id)
                .await
                .map(drop),
        ];
        for result in results {
            let err = result.unwrap_err();
            assert!(matches!(err, Error::InvalidInput(_)), "{id:?}: {err:?}");
        }
    }
    let err = Client::new("..", TOKEN).unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)), "{err:?}");
    assert_no_requests(&server).await;
}
