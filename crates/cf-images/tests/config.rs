//! The account settings endpoints, against a mock of the Cloudflare API.

mod common;

use cf_images::UpdateAccountConfig;
use common::*;
use serde_json::json;
use wiremock::matchers::body_json;

#[tokio::test]
async fn config() {
    let (server, client) = setup().await;
    mock("GET", "/v1/config")
        .respond_with(success(json!({
            "flexible_variants": true,
            "preserve_content_credentials": true,
            "some_future_setting": 1,
        })))
        .expect(1)
        .mount(&server)
        .await;
    let config = client.config().await.unwrap();
    assert!(config.flexible_variants);
    assert!(config.preserve_content_credentials);
}

#[tokio::test]
async fn omitted_settings_are_disabled() {
    let (server, client) = setup().await;
    mock("GET", "/v1/config")
        .respond_with(success(json!({})))
        .mount(&server)
        .await;
    let config = client.config().await.unwrap();
    assert!(!config.flexible_variants);
    assert!(!config.preserve_content_credentials);
}

#[tokio::test]
async fn update_config_sends_only_the_settings_that_were_set() {
    let updates = [
        (UpdateAccountConfig::new(), json!({})),
        (
            UpdateAccountConfig::new().flexible_variants(false),
            json!({"flexible_variants": false}),
        ),
        (
            UpdateAccountConfig::new().preserve_content_credentials(true),
            json!({"preserve_content_credentials": true}),
        ),
    ];
    for (update, body) in updates {
        let (server, client) = setup().await;
        mock("PATCH", "/v1/config")
            .and(body_json(body))
            .respond_with(success(json!({"preserve_content_credentials": true})))
            .expect(1)
            .mount(&server)
            .await;
        let config = client.update_config(update).await.unwrap();
        assert!(!config.flexible_variants);
        assert!(config.preserve_content_credentials);
    }
}

#[tokio::test]
async fn config_errors() {
    let (server, client) = setup().await;
    for method in ["GET", "PATCH"] {
        mock(method, "/v1/config")
            .respond_with(failure(403, 10000, "Authentication error"))
            .mount(&server)
            .await;
    }
    let update = UpdateAccountConfig::new().flexible_variants(true);
    assert!(client.config().await.unwrap_err().is_unauthorized());
    assert!(
        client
            .update_config(update)
            .await
            .unwrap_err()
            .is_unauthorized()
    );
}
