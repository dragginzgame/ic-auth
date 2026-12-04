# Crates.io publication scope

See the [package table](../../README.md#packages) for published versions and the
[product lockfile](../../Cargo.lock) for the checkout's supplier selections.

| Product crate | Published responsibility | In-repository prerequisite |
| --- | --- | --- |
| `ic-auth-protocol-types` | Passive validated authentication protocol values | None |
| `ic-auth` | Authentication verification and bounded receiver and issuer decisions | `ic-auth-protocol-types` |
| `ic-auth-wire` | Credential, admission, read and logout Wire contracts; optional TypeScript generation | `ic-auth-protocol-types` |

Publish the selected protocol-types version first. Once that exact required
version is available from crates.io, Auth and Auth Wire can publish independently;
neither depends on the other. All product-to-product Cargo dependencies must retain
explicit registry version requirements alongside their local development paths.
Changed supplier versions must be available before dependent uploads. Do not bump
or republish an unchanged product solely to make all three version numbers match.

The independent `qualification/` workspace is permanently outside this publication
scope: `ic-auth-certified-conformance`, `ic-auth-host-conformance`,
`ic-auth-host-fixture` and `ic-auth-wire-conformance` remain `publish = false`.
Product packages must not acquire dependencies on these packages. The private
`@dragginzgame/ic-auth-client` browser package is not a Rust crate and is not a
crates.io publication candidate; npm delivery requires its own future decision.
Do not introduce empty crates, endpoint installers or storage adapters to expand
this inventory.

## Upload authorization boundary

At the authorized publication milestone, review each affected product package's
actual archive and public feature/dependency surface, confirm the intended
crates.io destination, and qualify registry resolution in dependency order.
Verify package contents, repository/documentation metadata, required source and
fixtures, and consumer compilation against uploaded supplier versions. Recheck
crates.io name ownership and existing versions then; this plan does not claim
that any name or version is currently available. Confirm each upload before
publishing its dependents.

Auth uses direct Cargo publication. The shared release Make targets are opt-in
and absent from this checkout. The [baseline release rules](../../TOKO-TOOLING.md#release-commands)
govern validation and recovery. Crates.io delivery covers the selected product
packages. Production deployment, consumer migration and live-storage changes
require separate authorization.

## Validation and recovery sequence

Prepare the final intended dependency/version selection and required tools before
expensive validation. For a release affecting the current complete Auth surface,
run the existing product checks once through the installed shared runner:

```sh
VALIDATION_REPOSITORY_ROOT="$PWD" \
VALIDATION_LOG_DIR="$PWD/target/release-validation" \
bash vendor/toko-tooling/scripts/ci/run-validation-targets.sh --fail-fast \
  test-product test-qualification verify-fixtures fmt-check lint-protocol \
  lint-certified-qualification lint-wire-qualification lint-host doc-protocol \
  check-protocol-wasm check-client-generated test-client qualify-wire-browser
```

The same runner and leaf selections are exercised by local CI qualification.
Installed behavior has a separate guarantee: with the documented PocketIC server
and Chromium executable prepared, run `qualify-host` and `qualify-client-http`
through that runner with the same retained log root. Those commands and environment
inputs are documented in [installed qualification](tooling.md#installed-auth-qualification).
Retain supported-host CI evidence separately; a local Linux pass does not qualify
macOS. Select narrower release scope only when all affected consumers and required
guarantees are accounted for.

### Package and publish

After validation, package the clean release commit and inspect its archive.
The commands select Auth. Substitute the exact package name for another
approved release group.

```sh
cargo package --locked --all-features -p ic-auth
```

Check the contents and VCS metadata in `target/package/`, then test the extracted
archive outside the workspace with `cargo test --locked --all-features`. After
the archive passes, push the prepared release commit and tag to GitHub and
verify the remote refs. With its prerequisites on crates.io, publish the same
version:

```sh
cargo publish --locked --all-features -p ic-auth --registry crates-io
```

Verify the downloaded archive against the tested package and the registry
checksum, then compile a consumer against the published versions. Archive tests
cover shipped source separately from the workspace and installed checks.

On failure, retain the original logs and inspect the failed phase. A setup failure
needs setup recovery; a validation failure needs the affected checks after repair.
Changed source, locks, compiler or fixtures invalidate their affected validation.
If an upload's outcome is uncertain, inspect the registry version and checksum
before retrying; do not bump versions or repeat the whole release to discover
whether the upload succeeded. Shared release orchestration remains a future
qualified adoption, not a second repository-local release engine.
