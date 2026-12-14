# Changelog

## [0.1.9] - 2026-12-14

### Fixed
- `lettre` 0.11.26+: SMTP command injection and header injection (RUSTSEC-2026-0665 to -0669)

## [0.1.8] - 2026-12-06

### Changed
- SMTP TLS runs on aws-lc-rs instead of ring
- Post-quantum key exchange (X25519MLKEM768) preferred on aws-lc-rs backends
- `postmark` 2.0.1: reqwest 0.13 and the system trust store
- `ProviderConfig` redacts secrets in `Debug`

### Fixed
- `lettre` 0.11.24+: STARTTLS response injection and SMTP command injection

## [0.1.7] - 2026-11-02

### Added
- Amazon SES provider (`ses` feature) via the SESv2 API
- `ses` variant in `ProviderConfig`

## [0.1.6] - 2026-07-09

### Added
- `config` feature: deserializable `ProviderConfig` for TOML/env-driven setup
- `FallbackMailer::from_configs` builds a fallback chain from configs

## [0.1.5] - 2026-07-05

### Added
- Lettermint on reqwest 0.12 via the `lettermint-reqwest-012` feature

### Changed
- `with_reqwest_client` takes the version-agnostic `backend::Client`

## [0.1.4] - 2026-07-04

### Added
- Inject a custom `reqwest::Client` into the Lettermint mailer

## [0.1.3] - 2026-07-04

### Added
- SMTP provider (`smtp` feature) via lettre

## [0.1.2] - 2026-05-27

### Changed
- Upgrade postmark to 2.0
- Upgrade lettermint to 0.3
- Update dependencies

## [0.1.1] - 2026-04-11

### Changed
- Version bump
