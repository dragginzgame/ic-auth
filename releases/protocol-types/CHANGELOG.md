# Auth protocol types changelog

The `protocol-types` group covers `ic-auth-protocol-types`. Its separate ledger follows [0.43.2](../history.md#0486---2026-11-19).

## [0.45.1] - 2026-12-05

### 📚 Documentation

- Clarify how the issuer and receiver use the shared protocol values.

## [0.45.0] - 2026-12-01

### ⚠️ Breaking

- Rename the `AudienceId` application field to `application_id`. Update Rust field access and struct literals. [#23 — Use application identity terminology throughout the credential model](https://github.com/dragginzgame/ic-auth/issues/23)

## [0.44.3] - 2026-11-28

- Validate scope labels in one byte scan while preserving the grammar, error precedence and offsets.

## [0.44.2] - 2026-11-26

### 🔧 Changed

- Adopt IC Platform Types 0.21.6, which uses a bounded Base32 implementation for principal text.

## [0.44.1] - 2026-11-25

### 📦 Dependencies

- Adopt IC Platform Types 0.21.5 for protocol principals.

## [0.44.0] - 2026-11-22

### ⚠️ Breaking

- Add `ext: Option<Vec<u8>>` to `PortableClaims`. Use `None` for pre-registration claims. [#8 Carry an issuer-attested application user ID into verified sessions](https://github.com/dragginzgame/ic-auth/issues/8)

## [0.43.3] - 2026-11-21

### 📖 Documentation

- Update the Rust API documentation for protocol values to the Toko Tooling 0.46.0 type-header format.
