//! Account-level Images settings.

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::transport::ApiRequest;

/// Account-level Images settings. Cloudflare may omit a disabled setting from its response, so a
/// missing setting is `false`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct AccountConfig {
    /// Whether [flexible
    /// variants](https://developers.cloudflare.com/images/optimization/hosted-images/enable-flexible-variants/)
    /// are enabled. If not, images are only delivered in named variants, and the URLs built by
    /// [`Delivery::flexible_url`](crate::Delivery::flexible_url) don't work.
    #[serde(default)]
    pub flexible_variants: bool,
    /// Whether delivered images keep the source image's [Content
    /// Credentials](https://developers.cloudflare.com/images/optimization/preserve-content-credentials/)
    /// (C2PA provenance metadata). Cloudflare then also signs the transformations it applies.
    #[serde(default)]
    pub preserve_content_credentials: bool,
}

/// Changes to the account's settings, for [`Client::update_config`]. Settings you don't set stay
/// as they are.
///
/// ```
/// let update = cf_images::UpdateAccountConfig::new().flexible_variants(true);
/// ```
#[derive(Clone, Debug, Default, Serialize)]
#[non_exhaustive]
pub struct UpdateAccountConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    flexible_variants: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    preserve_content_credentials: Option<bool>,
}

impl UpdateAccountConfig {
    /// An update that changes nothing; add settings with the setters.
    ///
    /// ```
    /// let update = cf_images::UpdateAccountConfig::new();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Turns flexible variants on or off.
    ///
    /// ```
    /// let update = cf_images::UpdateAccountConfig::new().flexible_variants(true);
    /// ```
    #[must_use]
    pub fn flexible_variants(mut self, enabled: bool) -> Self {
        self.flexible_variants = Some(enabled);
        self
    }

    /// Turns the preservation of Content Credentials on or off.
    ///
    /// ```
    /// let update = cf_images::UpdateAccountConfig::new().preserve_content_credentials(true);
    /// ```
    #[must_use]
    pub fn preserve_content_credentials(mut self, enabled: bool) -> Self {
        self.preserve_content_credentials = Some(enabled);
        self
    }
}

impl Client {
    /// Fetches the account's Images settings.
    ///
    /// `GET /accounts/{account_id}/images/v1/config`
    ///
    /// # Errors
    ///
    /// As for any API call: see [Errors and retries](crate#errors-and-retries).
    ///
    /// ```no_run
    /// # async fn run(client: cf_images::Client) -> cf_images::Result<()> {
    /// let config = client.config().await?;
    /// println!("flexible variants: {}", config.flexible_variants);
    /// # Ok(()) }
    /// ```
    pub async fn config(&self) -> Result<AccountConfig> {
        self.inner.json(ApiRequest::get(["v1", "config"])).await
    }

    /// Changes the account's Images settings and returns the settings afterwards. The changes apply
    /// to every image in the account. Needs a token with the **Edit** permission.
    ///
    /// `PATCH /accounts/{account_id}/images/v1/config`
    ///
    /// # Errors
    ///
    /// As for any API call: see [Errors and retries](crate#errors-and-retries).
    ///
    /// ```no_run
    /// # async fn run(client: cf_images::Client) -> cf_images::Result<()> {
    /// use cf_images::UpdateAccountConfig;
    ///
    /// let update = UpdateAccountConfig::new().flexible_variants(true);
    /// let config = client.update_config(update).await?;
    /// assert!(config.flexible_variants);
    /// # Ok(()) }
    /// ```
    pub async fn update_config(&self, update: UpdateAccountConfig) -> Result<AccountConfig> {
        let body = serde_json::to_value(&update).map_err(|e| Error::InvalidInput(e.to_string()))?;
        let request = ApiRequest::new(Method::PATCH, ["v1", "config"]).json(body);
        self.inner.json(request).await
    }
}
