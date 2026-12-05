# IC Auth

IC Auth provides application authentication libraries for the Internet Computer.
The issuer issues a portable credential for a browser login. Each receiver
admits that credential into a caller-bound session. The application uses the
session when serving protected operations and owns account linking, role policy,
and resource permissions. See the [authentication ownership guide](docs/design/authentication.md#ownership).

## Application authentication

1. **Issue a credential.** The issuer binds the login to the browser principal
   and retains issuance and renewal results so an interrupted browser can recover
   an existing result. The host supplies account authentication and signing.
2. **Admit it at a receiver.** The receiver checks the proof against trusted
   enrollment, verifies the caller binding, and applies its session and scope
   policy. Canic owns endpoint wiring and supplies the authenticated caller,
   trusted time, and transaction boundaries. The receiver authorizes ordinary
   calls from its local session.
3. **Use the browser session.** The private browser client uses `establishSession`
   to retrieve the credential and admit it at the receiver. Its `SessionCoordinator`
   checks readiness before a protected call. The login journal retains
   reconciliation and logout progress. Follow the [browser admission guide](packages/client/README.md#credential-retrieval-and-admission).
4. **Preserve state on upgrades.** Select `issuer-stable` for an issuer and
   `receiver-stable` with a verifier for a receiver. Give each owner a dedicated
   host-owned `ic-storage` lease. Seal before upgrade and reopen from the same
   lease afterward. See the [checkpoint lifecycle, limits, and host obligations](docs/design/DESIGN.md#stable-upgrade-checkpoints).

The maintained [installed browser journey](packages/client/README.md#http-trust-boundary-and-evidence)
uses a combined issuer/receiver fixture to demonstrate issuance recovery,
admission, a protected write, and logout. Run `make qualify-client-http` with
[prepared PocketIC and Chromium](docs/development/tooling.md#installed-auth-qualification).
The [current status](docs/status/current.md) records qualification and remaining
production acceptance.

## Packages

| Package | Responsibility | Published version |
| --- | --- | --- |
| [`ic-auth`](crates/ic-auth/README.md) | Proof verification and bounded issuer and receiver state | 0.58.0 |
| [`ic-auth-wire`](crates/ic-auth-wire/README.md) | Wire schemas and generated browser codecs | 0.54.1 |
| [`ic-auth-protocol-types`](crates/ic-auth-protocol-types/README.md) | Validated protocol values | 0.45.1 |

The [browser client](packages/client/README.md) and the qualification packages
are private. See the [publication guide](docs/development/publication.md) for
release validation and scope.

## Development

Run these checks from the repository root with the [pinned tools prepared](docs/development/tooling.md#setup-and-focused-checks).

```sh
make tools-check
make test-request test-claims test-wire
```

Use the [architecture guide](docs/design/DESIGN.md) for protocol and state-machine
details, the [compatibility guide](docs/design/compatibility.md) for contract
transitions, and the [developer tooling guide](docs/development/tooling.md) for
focused checks. Source origin and retained fixtures are documented in
[historical provenance](docs/design/compatibility.md#current-contract-and-historical-provenance).
