# IC Auth

Read the installed [Toko Tooling baseline](TOKO-TOOLING.md). Its common rules
apply alongside the product constraints below. The [snapshot receipt](.toko-tooling.snapshot)
records the installed tooling version. [Developer tooling](docs/development/tooling.md)
describes Cargo-based admission and focused checks.

Read the [current handoff](docs/status/current.md), then follow the route for
the work below. The [README](README.md#application-authentication) introduces
the application flow and packages.

- This repository is an explicitly authorized clean restart. The sibling
  `../ic-auth-legacy` is read-only reference, not an implementation destination.
- The maintainer authorized the pre-recode hard cut in Auth #2: no existing
  users/deployments require compatibility with that implementation. Maintain one
  current Auth contract, independent fixtures and Rust/browser interoperability.
  Historical Wire/API identities and layouts are provenance, not preservation
  requirements. Do not execute the legacy implementation as a test oracle or
  enable the retired legacy-compatibility qualification graph.
- Require stable upgrade checkpoints for stateful Auth through published
  `ic-storage`. Keep bounded issuer and receiver operations on heap indexes
  between upgrades. Qualify stable reopen, missing and corrupt checkpoint refusal,
  fresh enrollment and IC rollback. Each owner has one current v1 checkpoint
  format. Pre-cut checkpoint images are refused.
- Host inputs own caller, time, authority, memory leases, transactions and
  certification-root publication. Untrusted fields never establish authority.
- Auth must not depend on Canic or Toko. Use published Platform/Types, Storage,
  Wire, Host, Build and Testkit at their established ownership boundaries. Do not
  implement cryptography or introduce a replacement runtime executor.
- Canic owns application endpoint wiring using IC Wire. Auth owns its contract
  schemas and decisions; do not add endpoint installation to `ic-auth-wire`.
- Build only required capabilities. No speculative wallet service, placeholder
  accepting endpoints, generic storage framework or legacy format readers.
- Keep product packages in a virtual root under crates/ and qualification-only
  packages in an independent qualification/ workspace. Do not create empty
  packages to imply implemented capabilities. Public packages never depend on
  qualification packages.
- Preserve provenance for retained code and fixtures. Tests must establish
  behavior independently of the replacement implementation.
- Refresh tooling only through the authenticated exporter. Preserve the
  installed snapshot and its immutable policy references; do not follow a moving
  sibling baseline. Do not add synthetic packages to hold the tooling dependency.
- Do not import historical release scripts, journals or build trees. Add only
  checks and commands that exist and have been exercised. Keep status short;
  owning GitHub issues are the tracker, not a parallel local backlog.
- The maintainer authorized crates.io publication of `ic-auth`,
  `ic-auth-protocol-types` and `ic-auth-wire`. Keep these product crates
  `publish = true` and qualification crates `publish = false`. Release validation,
  package provenance and registry verification remain required.
  Production deployment, consumer migration and deletion of the original
  repository or live storage remain outside the authorized scope.

## Read by task

| Work | Start with | Check or follow up |
| --- | --- | --- |
| Issuer or receiver checkpoints and stable upgrades | [Checkpoint lifecycle and limits](docs/design/DESIGN.md#stable-upgrade-checkpoints) | [Installed qualification](qualification/ic-auth-host-conformance/README.md) for reopen, enrollment and rollback |
| Browser login, admission or logout | [Browser admission and recovery](packages/client/README.md#credential-retrieval-and-admission) | [Journal guarantees](packages/client/README.md#journal-and-lifetime-guarantees) or [logout and cleanup](packages/client/README.md#logout-and-cleanup), as applicable |
| Wire, signed-claims or persisted-contract transition | [Compatibility and transition requirements](docs/design/compatibility.md) | [Current protocol contracts](docs/design/DESIGN.md#4-current-protocol-contracts) and [Wire conformance](docs/development/wire-boundary.md) for affected callers and fixtures |
| Release or publication | [Publication scope and validation](docs/development/publication.md) | [Baseline release rules](TOKO-TOOLING.md#release-commands) for delivery and recovery |

For other changes, open the owning boundary from the [developer tooling
guide](docs/development/tooling.md#setup-and-focused-checks). Follow additional
sections when the change reaches those boundaries.
