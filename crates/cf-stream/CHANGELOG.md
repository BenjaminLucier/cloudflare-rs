# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.5...cf-stream-v0.2.0) - 2026-12-24

### Added

- *(cf-stream)* [**breaking**] refuse signed tokens valid for more than 24 hours ([#72](https://github.com/BenjaminLucier/cloudflare-rs/pull/72))
- *(cf-stream)* [**breaking**] return an error for IDs that can't form a delivery URL ([#71](https://github.com/BenjaminLucier/cloudflare-rs/pull/71))
- *(cf-stream)* add encoding mode, preview status, customer code and public details updates ([#69](https://github.com/BenjaminLucier/cloudflare-rs/pull/69))

## [0.1.5](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.4...cf-stream-v0.1.5) - 2026-12-24

### Fixed

- *(cf-stream)* hide upload and live output URLs in Debug output ([#66](https://github.com/BenjaminLucier/cloudflare-rs/pull/66))

## [0.1.4](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.3...cf-stream-v0.1.4) - 2026-12-24

### Fixed

- *(cf-stream)* report a failed envelope whatever its shape ([#56](https://github.com/BenjaminLucier/cloudflare-rs/pull/56))
- *(cf-stream)* report out-of-range expiries and durations without a panic ([#52](https://github.com/BenjaminLucier/cloudflare-rs/pull/52))
- *(cf-stream)* hide playback tokens in lifecycle errors and spans ([#49](https://github.com/BenjaminLucier/cloudflare-rs/pull/49))
- *(cf-stream)* keep secrets out of decode errors ([#46](https://github.com/BenjaminLucier/cloudflare-rs/pull/46))
- *(cf-stream)* reject identifiers that would change the request path ([#44](https://github.com/BenjaminLucier/cloudflare-rs/pull/44))
- *(cf-stream)* keep sub-second precision in video list bounds ([#41](https://github.com/BenjaminLucier/cloudflare-rs/pull/41))

### Other

- *(cf-stream)* add property tests for signing, webhooks and encoding ([#61](https://github.com/BenjaminLucier/cloudflare-rs/pull/61))
- *(cf-stream)* state token, tus chunk and idempotency key limits ([#59](https://github.com/BenjaminLucier/cloudflare-rs/pull/59))
- *(cf-stream)* give lint reasons and wrap long attributes ([#58](https://github.com/BenjaminLucier/cloudflare-rs/pull/58))

## [0.1.3](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.2...cf-stream-v0.1.3) - 2026-12-20

### Fixed

- update repository metadata for cloudflare-rs ([#37](https://github.com/BenjaminLucier/cloudflare-rs/pull/37))

### Other

- apply the logos code standards ([#30](https://github.com/BenjaminLucier/cloudflare-rs/pull/30))

## [0.1.2](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.1...cf-stream-v0.1.2) - 2026-10-26

### Fixed

- raise MSRV to 1.87 and update ctutils (RUSTSEC-2026-0385) ([#18](https://github.com/BenjaminLucier/cloudflare-rs/pull/18))

## [0.1.1](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.0...cf-stream-v0.1.1) - 2026-10-21

### Fixed

- *(cf-stream)* page oldest-first video lists past the inclusive `after` ([#12](https://github.com/BenjaminLucier/cloudflare-rs/pull/12))

### Other

- say what gap the crates fill ([#11](https://github.com/BenjaminLucier/cloudflare-rs/pull/11))

## [0.1.0] - 2026-10-21

### Added

- `Client` / `ClientBuilder` with API-token auth, custom base URL and request
  timeout. Like the official `cloudflare` crate, the client builds and owns its
  own `reqwest::Client`.
- Videos: `get`, `update`, `delete`, `list` (filters, `range`/`total`),
  `list_all` / `into_stream` (pages by creation time, deduplicating
  boundaries), basic `upload` (bytes or streams), `copy` from a URL, `clip`,
  `storage_usage` and API-side `create_token`.
- Direct creator uploads: `direct_uploads().create()`, and tus upload
  creation with `create_tus()` (including `direct_user`). Sending tus chunks
  is left to a tus client; see the crate docs and the `stream_tus_upload`
  example.
- Captions: `list`, `get`, `upload` (WebVTT), `generate` (AI), `delete`, `vtt`.
- Audio tracks: `list`, `copy`, `update`, `delete`.
- Downloads: `get`, and per-type `create` / `delete` (MP4 and M4A).
- Signing keys: `create`, `list`, `delete`.
- Live inputs: `list`, `get`, `create` (with an idempotency key), `update`,
  `delete`, `enable`, `disable`, `rotate_keys`; outputs: `list`, `create`,
  `update`, `delete`. Stream keys and passphrases are `SecretString`s.
- Live status: `live_inputs().lifecycle()` fetches whether an input is
  broadcasting (and which video holds the broadcast) from the delivery
  domain, without sending the API token; `Delivery::lifecycle` builds the
  URL.
- Watermark profiles: `create` (file upload or URL), `list`, `get`, `delete`.
- Webhooks: `get`, `set`, `delete`.
- `Delivery` URL builder for `customer-<code>.cloudflarestream.com`:
  HLS/DASH manifests, player iframe, preview page, still and animated
  thumbnails, and downloads.
- `TokenSigner` for offline RS256 signed playback tokens, with
  `AccessRule`s (feature `signing`).
- `WebhookVerifier` for `Webhook-Signature` verification (feature
  `webhooks`).
- `Error` with status/code helpers (`is_not_found`, `is_rate_limited`,
  `is_unauthorized`, `retry_after`).
- Re-exports of `reqwest` and `secrecy`, so callers can match the versions
  used in the public API.
- Features: `rustls-tls` (default), `native-tls`, `signing` (default),
  `webhooks` (default), `tracing`.

[Unreleased]: https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-stream-v0.1.0...HEAD
[0.1.0]: https://github.com/BenjaminLucier/cloudflare-rs/releases/tag/cf-stream-v0.1.0
