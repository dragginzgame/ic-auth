# Auth Wire changelog

The `wire` group covers `ic-auth-wire`. Its separate ledger follows [0.45.0](../history.md#0485---2026-11-19).

## [0.54.1] - 2026-12-05

### 🧪 Testing

- Check browser credential encoding rejects an unknown audience tag and an application audience missing `application_id`. [#28 — Remove retired audience spellings from browser codec qualification](https://github.com/dragginzgame/ic-auth/issues/28)

## [0.54.0] - 2026-12-01

### ⚠️ Breaking

- Use `application_id` and the `Application` delegation audience in Rust and generated TypeScript. Rebuild callers against the new schema. The encoded frames keep their existing layout and method identities. [#23 — Use application identity terminology throughout the credential model](https://github.com/dragginzgame/ic-auth/issues/23)

### 🔧 Changed

- Re-export IC Wire 0.34.4 and regenerate the private browser client's codecs.

## [0.53.2] - 2026-11-30

### 🔧 Changed

- Re-export IC Wire 0.34.2 and regenerate the private browser runtime with more precise short-frame and trailing-byte diagnostics. Auth method IDs and transport layouts are unchanged.

## [0.53.1] - 2026-11-29

### 🔧 Changed

- Re-export IC Wire 0.34.1 and regenerate the private browser client's Wire runtime. Auth method IDs and sparse transport layouts are unchanged.

## [0.53.0] - 2026-11-28

- Re-export IC Wire 0.34.0. Auth method IDs and sparse transport layouts are unchanged.

## [0.52.0] - 2026-11-28

### ⚠️ Breaking

- Switch all public contracts and generated browser codecs to IC Wire 0.33 sparse frames with new method IDs. Older positional frames are refused.

## [0.51.0] - 2026-11-28

- Re-export IC Wire 0.32.0. Auth records use the default positional layout. Generated browser codecs accept byte arrays from other browser realms.

## [0.50.1] - 2026-11-28

- Adopt IC Wire 0.31.2 for its smaller decoder and shared encoder preflight.

## [0.50.0] - 2026-11-26

### 🔧 Changed

- Update the public IC Wire re-export to 0.31.1. Consumers deriving fixed Serde records through the re-export must use `#[wire(fixed)]`.
- Declare fixed Auth records explicitly and regenerate the browser codec runtime.

## [0.49.1] - 2026-11-25

### 📦 Dependencies

- The IC Wire re-export and browser codec generator now require IC Wire 0.30.2 or later in the 0.30 line. Generated browser errors now report `WireError` as their name.

## [0.49.0] - 2026-11-24

### ⚠️ Breaking

- Auth Wire re-exports IC Wire 0.30.0. Callers exchanging Rust Wire types must use the re-export or update their direct IC Wire dependency to 0.30. Match limit failures as `Error::Limit(kind)` to identify the exhausted allowance.

## [0.48.0] - 2026-11-22

### ⚠️ Breaking

- Append the optional bounded application extension to successful session admission and read replies. Update host encoders and browser decoders together. [#8 Carry an issuer-attested application user ID into verified sessions](https://github.com/dragginzgame/ic-auth/issues/8)

## [0.47.0] - 2026-11-21

### ⚠️ Breaking

- Auth Wire now re-exports IC Wire 0.28.0. Consumers passing Wire types across
  crate boundaries should use the re-export or align their direct dependency to 0.28.

## [0.46.0] - 2026-11-20

### ⚠️ Breaking

- Re-export IC Wire 0.27.1. Consumers passing Wire types across crate boundaries
  should use the re-export or update their direct dependency to 0.27.
