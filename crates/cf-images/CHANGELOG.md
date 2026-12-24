# Changelog

All notable changes to this crate are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this crate
follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.4...cf-images-v0.2.0) - 2026-12-24

### Added

- *(cf-images)* support the account config endpoint ([#68](https://github.com/BenjaminLucier/cloudflare-rs/pull/68))

### Fixed

- *(cf-images)* [**breaking**] return an error for IDs that can't form a delivery URL ([#70](https://github.com/BenjaminLucier/cloudflare-rs/pull/70))

## [0.1.4](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.3...cf-images-v0.1.4) - 2026-12-24

### Fixed

- *(images)* hide upload URLs in Debug output ([#65](https://github.com/BenjaminLucier/cloudflare-rs/pull/65))

## [0.1.3](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.2...cf-images-v0.1.3) - 2026-12-24

### Fixed

- *(images)* reject non-http schemes in custom delivery domains ([#60](https://github.com/BenjaminLucier/cloudflare-rs/pull/60))
- *(images)* return an error instead of panicking on a huge expiry ([#50](https://github.com/BenjaminLucier/cloudflare-rs/pull/50))
- *(images)* report a failed envelope whatever its shape ([#48](https://github.com/BenjaminLucier/cloudflare-rs/pull/48))
- *(images)* reject IDs that a URL path can't carry ([#43](https://github.com/BenjaminLucier/cloudflare-rs/pull/43))
- *(images)* keep signing key values out of decode errors ([#42](https://github.com/BenjaminLucier/cloudflare-rs/pull/42))

### Other

- *(images)* drop the unused url dependency ([#62](https://github.com/BenjaminLucier/cloudflare-rs/pull/62))
- *(images)* cover signed URL encoding and the expiry calendar ([#57](https://github.com/BenjaminLucier/cloudflare-rs/pull/57))
- *(images)* correct flexible variant and API coverage claims ([#55](https://github.com/BenjaminLucier/cloudflare-rs/pull/55))
- *(images)* give lint reasons and wrap long attributes ([#51](https://github.com/BenjaminLucier/cloudflare-rs/pull/51))

## [0.1.2](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.1...cf-images-v0.1.2) - 2026-12-20

### Fixed

- update repository metadata for cloudflare-rs ([#37](https://github.com/BenjaminLucier/cloudflare-rs/pull/37))

### Other

- apply the logos code standards ([#30](https://github.com/BenjaminLucier/cloudflare-rs/pull/30))

## [0.1.1](https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.0...cf-images-v0.1.1) - 2026-10-26

### Fixed

- raise MSRV to 1.87 and update ctutils (RUSTSEC-2026-0385) ([#18](https://github.com/BenjaminLucier/cloudflare-rs/pull/18))

### Other

- *(cf-images)* record live-verified pagination, blob and stats behaviour ([#13](https://github.com/BenjaminLucier/cloudflare-rs/pull/13))
- say what gap the crates fill ([#11](https://github.com/BenjaminLucier/cloudflare-rs/pull/11))
- *(cf-images)* document API quirks and unverified assumptions ([#10](https://github.com/BenjaminLucier/cloudflare-rs/pull/10))
- *(cf-images)* prefix example names ([#7](https://github.com/BenjaminLucier/cloudflare-rs/pull/7))
- fix live test PNG and cleanup deadlock ([#6](https://github.com/BenjaminLucier/cloudflare-rs/pull/6))
- add CI and license badges ([#2](https://github.com/BenjaminLucier/cloudflare-rs/pull/2))

## [0.1.0] - 2026-10-21

### Added

- `Client` / `ClientBuilder` with API-token auth, custom base URL and request
  timeout. Like the official `cloudflare` crate, the client builds and owns its
  own `reqwest::Client`.
- Images: `upload` (bytes, streams, or URL; custom ID, metadata, creator,
  signed-URL requirement), `get`, `update`, `delete`, `blob`, `list` (v2,
  with metadata filters), `list_all` / `into_stream` (follows continuation
  tokens), and the deprecated `list_v1`.
- Variants: `list`, `get`, `create`, `update`, `delete`.
- Signing keys: `list`, `create`, `delete`.
- Usage statistics: `Client::stats`.
- Direct creator uploads: `direct_uploads().create()`.
- `Delivery` URL builder for `imagedelivery.net` and custom domains, with
  `FlexibleVariant` options.
- `UrlSigner` for signed delivery URLs (feature `signing`).
- `Error` with status/code helpers (`is_not_found`, `is_rate_limited`,
  `is_unauthorized`, `retry_after`).
- Re-exports of `reqwest` and `secrecy`, so callers can match the versions
  used in the public API.
- Features: `rustls-tls` (default), `native-tls`, `signing` (default),
  `tracing`.

[Unreleased]: https://github.com/BenjaminLucier/cloudflare-rs/compare/cf-images-v0.1.0...HEAD
[0.1.0]: https://github.com/BenjaminLucier/cloudflare-rs/releases/tag/cf-images-v0.1.0
