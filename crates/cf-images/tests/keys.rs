//! The signing key endpoints, against a mock of the Cloudflare API.

mod common;

use common::*;
use serde_json::json;

fn keys() -> serde_json::Value {
    json!({"keys": [
        {"name": "default", "value": "Oix0bbNaT8Rge9PuyxUBrjI6zrgnsyJ5="},
        {"name": "backend", "value": "second-secret-value"}
    ]})
}

#[tokio::test]
async fn list_signing_keys() {
    let (server, client) = setup().await;
    mock("GET", "/v1/keys")
        .respond_with(success(keys()))
        .expect(1)
        .mount(&server)
        .await;
    let keys = client.signing_keys().list().await.unwrap();
    assert_eq!(keys.len(), 2);
    assert_eq!(keys[0].name.as_ref().unwrap(), "default");
    assert_eq!(keys[0].value(), Some("Oix0bbNaT8Rge9PuyxUBrjI6zrgnsyJ5="));

    let debug = format!("{keys:?}");
    assert!(!debug.contains("Oix0bb"), "{debug}");
    assert!(!debug.contains("second-secret-value"), "{debug}");
}

#[tokio::test]
async fn create_signing_key_uses_put() {
    let (server, client) = setup().await;
    mock("PUT", "/v1/keys/backend")
        .respond_with(success(keys()))
        .expect(1)
        .mount(&server)
        .await;
    let keys = client
        .signing_keys()
        .create(&"backend".into())
        .await
        .unwrap();
    assert_eq!(keys.len(), 2);
}

#[tokio::test]
async fn delete_signing_key() {
    let (server, client) = setup().await;
    mock("DELETE", "/v1/keys/backend")
        .respond_with(success(
            json!({"keys": [{"name": "default", "value": "v"}]}),
        ))
        .expect(1)
        .mount(&server)
        .await;
    let remaining = client
        .signing_keys()
        .delete(&"backend".into())
        .await
        .unwrap();
    assert_eq!(remaining.len(), 1);
}

#[tokio::test]
async fn signing_key_error() {
    let (server, client) = setup().await;
    mock("DELETE", "/v1/keys/default")
        .respond_with(failure(400, 5400, "Cannot delete default key"))
        .mount(&server)
        .await;
    let err = client
        .signing_keys()
        .delete(&"default".into())
        .await
        .unwrap_err();
    assert_eq!(err.status(), Some(400));
}

#[tokio::test]
async fn unexpected_key_response_does_not_leak_key_values() {
    let malformed = [
        json!({"keys": [{"name": 5, "value": "secret-value"}]}),
        json!({"keys": [{"name": "default", "value": ["secret-value"]}]}),
        json!({"keys": "secret-value"}),
    ];
    for result in malformed {
        let (server, client) = setup().await;
        for (method, path) in [
            ("GET", "/v1/keys"),
            ("PUT", "/v1/keys/a"),
            ("DELETE", "/v1/keys/a"),
        ] {
            mock(method, path)
                .respond_with(success(result.clone()))
                .mount(&server)
                .await;
        }
        let keys = client.signing_keys();
        for outcome in [
            keys.list().await,
            keys.create(&"a".into()).await,
            keys.delete(&"a".into()).await,
        ] {
            let err = anyhow::Error::new(outcome.unwrap_err());
            let shown = format!(
                "{err:#} {err:?} {:?}",
                err.downcast_ref::<cf_images::Error>()
            );
            assert!(!shown.contains("secret-value"), "{shown}");
        }
    }
}
