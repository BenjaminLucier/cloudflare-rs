//! Request execution: URL building, authentication and response parsing.
//!
//! Nothing here is part of the public API.

mod envelope;
mod request;

use std::fmt;

use bytes::Bytes;
use reqwest::Url;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use secrecy::{ExposeSecret, SecretString};
use serde::de::DeserializeOwned;

pub(crate) use envelope::PageInfo;
pub(crate) use request::ApiRequest;
use request::Body;

use crate::error::{Error, Result};
use crate::types::AccountId;

/// Executes [`ApiRequest`]s for one account: builds the URL, authenticates and parses the response.
pub(crate) struct Transport {
    http: reqwest::Client,
    base_url: Url,
    account_id: AccountId,
    token: SecretString,
}

impl fmt::Debug for Transport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Transport")
            .field("base_url", &self.base_url.as_str())
            .field("account_id", &self.account_id)
            .field("token", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

impl Transport {
    pub(crate) fn new(
        http: reqwest::Client,
        base_url: Url,
        account_id: AccountId,
        token: SecretString,
    ) -> Self {
        Self {
            http,
            base_url,
            account_id,
            token,
        }
    }

    pub(crate) fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    pub(crate) fn base_url(&self) -> &Url {
        &self.base_url
    }

    /// Sends a request and returns the envelope's `result`.
    pub(crate) async fn json<T: DeserializeOwned>(&self, request: ApiRequest) -> Result<T> {
        let (status, headers, body) = self.send(request).await?;
        envelope::parse(status, &headers, &body)
    }

    /// Like [`json`](Self::json), for a `result` that holds secrets: a decode error doesn't show
    /// the response.
    pub(crate) async fn secret_json<T: DeserializeOwned>(&self, request: ApiRequest) -> Result<T> {
        self.json(request).await.map_err(Error::redact)
    }

    /// Sends a request and returns the envelope's `result` together with its top-level `range` and
    /// `total`.
    pub(crate) async fn json_page<T: DeserializeOwned>(
        &self,
        request: ApiRequest,
    ) -> Result<(T, PageInfo)> {
        let (status, headers, body) = self.send(request).await?;
        envelope::parse_page(status, &headers, &body)
    }

    /// Sends a request whose successful response body is ignored.
    pub(crate) async fn empty(&self, request: ApiRequest) -> Result<()> {
        let (status, headers, body) = self.send(request).await?;
        envelope::check(status, &headers, &body)
    }

    /// Sends a request whose successful response is UTF-8 text, not an envelope.
    pub(crate) async fn text(&self, request: ApiRequest) -> Result<String> {
        let (status, headers, body) = self.send(request).await?;
        if !status.is_success() {
            return Err(envelope::api_error(status, &headers, &body));
        }
        if let Some(err) = envelope::embedded_error(status, &headers, &body) {
            return Err(err);
        }
        String::from_utf8(body.to_vec()).map_err(|e| Error::decode(&body, e))
    }

    /// Sends a request whose successful response carries its result in headers (tus upload
    /// creation) and returns them.
    pub(crate) async fn headers(&self, request: ApiRequest) -> Result<HeaderMap> {
        let (status, headers, body) = self.send(request).await?;
        if !status.is_success() {
            return Err(envelope::api_error(status, &headers, &body));
        }
        match envelope::embedded_error(status, &headers, &body) {
            Some(err) => Err(err),
            None => Ok(headers),
        }
    }

    /// Fetches JSON (not an envelope) from a URL outside the API, such as the delivery domain,
    /// **without** the API token. The URL may hold a playback token, so errors leave it out and the
    /// span records `path_template` instead.
    pub(crate) async fn public_json<T: DeserializeOwned>(
        &self,
        url: Url,
        path_template: &str,
    ) -> Result<T> {
        let method = reqwest::Method::GET;
        let builder = self.http.request(method.clone(), url);
        let (status, headers, body) = self
            .execute(builder, &method, path_template)
            .await
            .map_err(|err| match err {
                Error::Http(err) => Error::Http(err.without_url()),
                other => other,
            })?;
        if !status.is_success() {
            return Err(envelope::api_error(status, &headers, &body));
        }
        serde_json::from_slice(&body).map_err(|e| Error::decode(&body, e))
    }

    /// Sends an API request and returns the raw status, headers and body.
    async fn send(&self, request: ApiRequest) -> Result<(reqwest::StatusCode, HeaderMap, Bytes)> {
        let url = self.url(&request)?;
        let mut extra = HeaderMap::new();
        for (name, value) in request.headers {
            let value = HeaderValue::from_str(&value)
                .map_err(|e| Error::InvalidInput(format!("invalid {name} header: {e}")))?;
            extra.append(HeaderName::from_static(name), value);
        }

        let mut builder = self
            .http
            .request(request.method.clone(), url.clone())
            .bearer_auth(self.token.expose_secret())
            .headers(extra);
        builder = match request.body {
            Body::Empty => builder,
            Body::Json(value) => builder.json(&value),
            Body::Multipart(form) => builder.multipart(form),
        };
        self.execute(builder, &request.method, url.path()).await
    }

    /// Sends a prepared request, reads the whole response, and traces it.
    #[cfg_attr(
        not(feature = "tracing"),
        expect(unused_variables, reason = "`method` and `url` are only traced")
    )]
    async fn execute(
        &self,
        builder: reqwest::RequestBuilder,
        method: &reqwest::Method,
        path: &str,
    ) -> Result<(reqwest::StatusCode, HeaderMap, Bytes)> {
        #[cfg(feature = "tracing")]
        let span = tracing::debug_span!(
            "cf_stream.request",
            http.method = %method,
            url.path = %path,
            http.status = tracing::field::Empty,
        );

        let fut = async move {
            let response = builder.send().await?;
            let status = response.status();
            let headers = response.headers().clone();
            let body = response.bytes().await?;
            Ok::<_, Error>((status, headers, body))
        };

        #[cfg(feature = "tracing")]
        let fut = {
            use tracing::Instrument as _;
            async move {
                let out = fut.await;
                match &out {
                    Ok((status, _, _)) => {
                        tracing::Span::current().record("http.status", status.as_u16());
                    }
                    Err(err) => tracing::debug!(error = %err, "request failed"),
                }
                out
            }
            .instrument(span)
        };

        fut.await
    }

    /// The full URL: `{base}/accounts/{account_id}/stream/{segments}?{query}`.
    fn url(&self, request: &ApiRequest) -> Result<Url> {
        for segment in &request.segments {
            crate::types::require_path_segment("identifier in the request path", segment)?;
        }
        let mut url = self.base_url.clone();
        {
            let mut path = url
                .path_segments_mut()
                // `ClientBuilder::build` only accepts http(s) URLs, which are always bases.
                .map_err(|()| Error::InvalidInput("base URL cannot be a base".into()))?;
            path.pop_if_empty()
                .extend(["accounts", self.account_id.as_str(), "stream"])
                .extend(&request.segments);
        }
        if !request.query.is_empty() {
            url.query_pairs_mut().extend_pairs(&request.query);
        }
        Ok(url)
    }
}

#[cfg(all(test, feature = "tracing"))]
mod tests {
    use std::fmt::Write as _;
    use std::sync::{Arc, Mutex};

    use tracing::field::{Field, Visit};
    use tracing::{Event, Metadata, Subscriber, span};

    use crate::{Client, Delivery};

    /// Collects the fields of every span and event as text.
    #[derive(Clone, Default)]
    struct Fields(Arc<Mutex<String>>);

    impl Visit for Fields {
        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            writeln!(self.0.lock().unwrap(), "{field}={value:?}").unwrap();
        }
    }

    impl Subscriber for Fields {
        fn enabled(&self, _: &Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, span: &span::Attributes<'_>) -> span::Id {
            span.record(&mut self.clone());
            span::Id::from_u64(1)
        }
        fn record(&self, _: &span::Id, values: &span::Record<'_>) {
            values.record(&mut self.clone());
        }
        fn event(&self, event: &Event<'_>) {
            event.record(&mut self.clone());
        }
        fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
        fn enter(&self, _: &span::Id) {}
        fn exit(&self, _: &span::Id) {}
    }

    #[tokio::test]
    async fn lifecycle_spans_hide_the_token() {
        let fields = Fields::default();
        let _guard = tracing::subscriber::set_default(fields.clone());
        let client = Client::builder("acc", "tok")
            .base_url("http://127.0.0.1:9")
            .build()
            .unwrap();
        let delivery = Delivery::with_base("http://127.0.0.1:9".parse().unwrap()).unwrap();
        let _ = client
            .live_inputs()
            .lifecycle(&delivery, "header.claims.signature")
            .await;
        let _ = client.videos().get(&"uid".into()).await;

        let fields = fields.0.lock().unwrap();
        assert!(
            fields.contains("url.path=/accounts/acc/stream/uid"),
            "{fields}"
        );
        assert!(fields.contains("url.path=/{id}/lifecycle"), "{fields}");
        assert!(!fields.contains("header.claims.signature"), "{fields}");
    }
}
