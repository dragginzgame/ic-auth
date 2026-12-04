# Current status

Auth ships bounded issuer and receiver state, complete Ed25519 and certified
verification, and the current Rust/browser Wire contracts. The
[package table](../../README.md#packages) lists the published versions. Exact
checkout selections live in the [product lock](../../Cargo.lock), the
[qualification lock](../../qualification/Cargo.lock), and the
[tooling receipt](../../.toko-tooling.snapshot).

## Contracts and qualification

- **Compatibility.** The current models use `application_id` and the Wire
  `Application` audience. Both stable owners refuse predecessor images from
  before the portable claims v1 cut. Use the
  [compatibility guide](../design/compatibility.md) for coordinated upgrade and
  login requirements.
- **State and recovery.** Issuer and receiver operations use bounded heap
  indexes. Their v1 [upgrade checkpoints](../design/DESIGN.md#stable-upgrade-checkpoints)
  require adjacent canister versions. Native and
  [installed checks](../../qualification/ic-auth-host-conformance/README.md)
  cover reopen, refusal, fresh enrollment and rollback.
- **Proof and Wire.** [Independent fixtures](../development/wire-boundary.md)
  cover the current frames and Rust/browser interoperability. Separate
  [certified verification checks](../development/certified-verification-boundary.md)
  exercise proof composition and charging.
- **Browser.** The private [browser client](../../packages/client/README.md)
  retains issuance and logout uncertainty across interruption. Native IndexedDB
  and local PocketIC/Chromium checks cover journal recovery, admission, a guarded
  write and logout. The external-signer and multi-receiver cases use host test
  doubles.
- **Costs.** [Installed measurements](../development/installed-costs.md) record
  the exact workloads and artifacts behind fixture resource observations.

## Consumer and delivery boundaries

The [pinned Canic evidence](../design/compatibility.md#pinned-canic-consumer-evidence)
records browser integration and stable upgrade evidence separately from Auth's
own checks. Production cutover, external signing, key custody, certified consumer
integration, and accepted resource budgets remain open.

[Canic #89](https://github.com/dragginzgame/canic/issues/89) owns receiver row
budgets. [Toko #23](https://github.com/dragginzgame/toko-new/issues/23) owns browser
epoch discovery. Consumer integration is tracked in
[Canic #10](https://github.com/dragginzgame/canic/issues/10) and
[Canic #11](https://github.com/dragginzgame/canic/issues/11).

[Developer tooling](../development/tooling.md) provides focused checks.
[Publication scope](../development/publication.md) governs the three public Rust
crates. Production deployment, consumer migration, and live storage changes
require separate authorization.
