# IC Auth changelog

The `auth` group covers `ic-auth`. Its separate ledger follows [0.48.7](../history.md#0487---2026-11-19).

## [0.58.0] - 2026-12-05

### 🔧 Changed

- Remove issuer rate limits for new credentials and renewals. The issuer can reopen 0.57.5 checkpoints with their existing login, replay and signing evidence. [Auth #30 — Remove the issuer-wide rate cap](https://github.com/dragginzgame/ic-auth/issues/30)

## [0.57.5] - 2026-12-05

### ➕ Added

- Issuers can check fresh-work credit before fetching application data or entropy. The read-only check accounts for refill and lets retained operations proceed to replay validation. [Auth #29 — Check fresh-work throttling before fetching application data](https://github.com/dragginzgame/ic-auth/issues/29)

### 🔧 Changed

- Adopt Toko Tooling 0.48.5 and lock IC Platform 0.35.4 for the packaged build.

## [0.57.4] - 2026-12-05

### 🔧 Changed

- Adopt Toko Tooling 0.48.3. Use `tcloc` for workspace counts and `tcloc --docs .` for Markdown.

## [0.57.3] - 2026-12-04

### 🔧 Changed

- Adopt Toko Tooling 0.47.7. Use `toko-cloc --docs .` to rank tracked Markdown files by nonblank lines.
- Select IC Platform 0.35.3, IC Storage 0.80.11, and IC Wire 0.34.9 in both workspaces and IC Testkit 0.111.1 in qualification.

### 📚 Documentation

- Introduce Auth through the issuer, receiver, and application flow, with a maintained browser example and checkpoint guidance. [Auth #26 — Introduce IC Auth through the application flow](https://github.com/dragginzgame/ic-auth/issues/26)
- Route agent reading directly to the checkpoint, browser login, contract transition, and release guides. [Auth #27 — Route agent reading by authentication task](https://github.com/dragginzgame/ic-auth/issues/27)
- Correct checkpoint, verifier, and publication guidance. Point to current Wire contracts and document the scope and prerequisites of browser and host qualification.

## [0.57.2] - 2026-12-02

### 🔧 Changed

- Lock IC Storage 0.80.8 for the packaged build.

### 🧪 Testing

- Move issuer and receiver checkpoint tests and the issuer login-row tests into dedicated test files. [Auth #25 — Move stable-memory checkpoint tests into dedicated test modules](https://github.com/dragginzgame/ic-auth/issues/25)

## [0.57.1] - 2026-12-02

### 🔧 Changed

- Lock IC Platform 0.35.2 and IC Storage 0.80.7 for the packaged build.

### 🧪 Testing

- Use opaque foreign-domain fixtures to check wrong-message Ed25519 signatures, mismatched certified witnesses and rejection before charging. [Auth #24](https://github.com/dragginzgame/ic-auth/issues/24)

## [0.57.0] - 2026-12-01

### ⚠️ Breaking

- Use `AudienceId::application_id` in claims, delegation and enrollment-facing Auth APIs. The claims and delegation signing bytes and checkpoint layout are preserved. [#23 — Use application identity terminology throughout the credential model](https://github.com/dragginzgame/ic-auth/issues/23)

### 🔧 Changed

- Adopt Toko Tooling 0.47.1 and IC Platform Runtime 0.23.31, and lock SHA-2 0.11.3.

## [0.56.0] - 2026-11-30

### ⚠️ Breaking

- Use one v1 portable claims layout with a new signing domain and an explicit extension tag. Both proof mechanisms refuse previous claims and both stable owners refuse predecessor checkpoints. Coordinate issuer and receiver updates, provision fresh Auth state, enroll receivers and obtain fresh browser credentials. [#22 — Hard-cut portable signed claims to one v1 layout](https://github.com/dragginzgame/ic-auth/issues/22)

### 🔧 Changed

- Adopt Toko Tooling 0.47.0. Auth's native CI targets Ubuntu x86-64 and Apple Silicon macOS.

## [0.55.1] - 2026-11-29

### 🎯 Qualification

- Verify that an installed receiver restores 10,000 protected login slots across upgrade and admits an extra account after bounded slot reclamation. [#21 — Qualify receiver upgrade and slot reclamation with 10,000 protected logins](https://github.com/dragginzgame/ic-auth/issues/21)

### 🔧 Changed

- Update the locked IC Platform Runtime to 0.23.29 and curve25519-dalek to 5.1.0.

## [0.55.0] - 2026-11-28

### ⚠️ Breaking changes

- Stateful Auth uses Postcard directly. Issuer and receiver checkpoints from 0.54.4 and earlier are refused. Populated installations require fresh Auth state and users must authenticate again.
- Renewal operation IDs use an Auth-specific hash domain. Wire remains available through the separate transport crate for endpoint consumers.

## [0.54.4] - 2026-11-28

- Use IC Wire 0.34.0 and its shared encoder for closed checkpoint chunks and renewal identities.

## [0.54.3] - 2026-11-28

- Speed up matching scope lists, reuse canonically validated grants during admission, and move verified extension bytes into the session receipt.

## [0.54.2] - 2026-11-28

- Update the locked Wasm storage dependency to IC Platform Runtime 0.23.28 and qualify the host fixture with its matching endpoint macros.

## [0.54.1] - 2026-11-28

- Derive the caller principal once per decoded credential and reuse the issuer account lookup during renewal.
- Share checkpoint hashing between state owners and across seal and reopen. Existing 0.54.0 checkpoints can reopen with 0.54.1.

## [0.54.0] - 2026-11-28

### ⚠️ Breaking

- Use IC Wire 0.33 for checkpoint rows and renewal identities. Both state owners refuse previous checkpoints. A populated 0.53 installation requires fresh provisioning.

## [0.53.0] - 2026-11-28

### ⚠️ Breaking

- Synchronous authorization callbacks borrow the signed application extension. Admission and read return owned receipts.

### 🔧 Changed

- Support 100,000 sessions, 400,000 replay rows and 125,000 retained device slots in the starting profile. Permit trusted increases to global row and byte ceilings at upgrade and validate retained state against its original limits.
- Reuse caller and authority checks during authorization, borrow grants for renewal identity, and use bounded slot counters during issuer reopen.

## [0.52.0] - 2026-11-28

- Use IC Wire 0.32.0 for checkpoint encoding.

- Rename `LoginLimits::max_admitted_logins` to `max_retained_device_slots`. The host may increase this ceiling when reopening a v1 receiver checkpoint during upgrade.
- Bounded pruning now reclaims abandoned device slots after their protection deadlines. Include `PruneReport::device_slots` when counting work.
- Group receiver slots and replay counts by account and store up to eight issuer logins per account in identity order.

## [0.51.2] - 2026-11-28

- Adopt IC Wire 0.31.2 for its smaller decoder and shared encoder preflight.

## [0.51.1] - 2026-11-26

### 🔧 Changed

- Use IC Wire 0.31.1 for stable checkpoint encoding and Auth protocol-types 0.44.2 for principals.
- Adopt authenticated Toko Tooling 0.46.8 in both workspaces.

## [0.51.0] - 2026-11-26

### ⚠️ Breaking

- Stateful Auth requires a stable lease. Hosts select `issuer-stable` or `receiver-stable` and initialize through `StableIssuer` or `StableReceiver`. Ordinary operations use heap indexes.
- Use one current v1 checkpoint format per owner and refuse pre-cut images. The receiver stores rows in bounded chunks and rebuilds derived indexes. Fresh receivers default to 20,000 sessions, 80,000 replay rows and 65,536 device slots.
- Provide a 15-minute default session policy with a 30-minute request ceiling. The starting receiver profile accepts original logins up to one hour. The receiver starting profile gives Ed25519 more admission headroom and weights certified verification by its higher measured cost.

### 🐛 Fixed

- Reject receiver profiles that cannot fit the checkpoint byte budget. Count session and replay bytes from their compact checkpoint encoding, recompute charges on reopen, and seal directly into one image buffer.
- Treat enrollment freshness as a current authorization check. Same-generation refresh restores access through the original session deadline, and changed authority generations still invalidate old sessions.

### 📦 Dependencies

- Adopt authenticated Toko Tooling 0.46.5 in both workspaces.

## [0.50.0] - 2026-11-25

### ⚠️ Breaking

- Stable issuer and receiver checkpoints require the trusted canister version in both `seal` and `reopen`. A skipped reopen permanently fences that image. V1 and v2 images cannot upgrade in place to this format. Hosts must trap on refusal and reserve fresh initialization for a genuinely new installation. [#10](https://github.com/dragginzgame/ic-auth/issues/10)

### 🐛 Fixed

- Keep a displaced browser logged out through its promised deadline, including after stable reopen. Replacement can return capacity when the unbound denial pool is full. [#9](https://github.com/dragginzgame/ic-auth/issues/9)
- Reserve issuer credit for newly retained intents so one account’s capacity refusals leave credit available for other accounts. [#11](https://github.com/dragginzgame/ic-auth/issues/11)
- Issuer pruning releases device slots from abandoned preparations and revoked logins once their last operation leaves retention. [#12](https://github.com/dragginzgame/ic-auth/issues/12)
- A browser can prepare the next renewal after the issuer prunes its fenced predecessor. The original sequence stays consumed across upgrades. [#17](https://github.com/dragginzgame/ic-auth/issues/17)
- Stable reopen validates issuer renewal sequences, deadlines and generations, recomputes receiver session sizes and checks each application binding against its caller and credential fingerprint. [#16](https://github.com/dragginzgame/ic-auth/issues/16)
- Browser logout cleanup continues to other due destinations after a failed transport or malformed reply, while retaining each destination’s uncertainty and attempt limit. [#13](https://github.com/dragginzgame/ic-auth/issues/13)
- Restore issuer-only library test compilation and check the issuer and individual receiver verifier builds in Linux CI. [#14](https://github.com/dragginzgame/ic-auth/issues/14)
- Browser calls hold capacity until their callbacks settle and restrict each poll to the latest signed update. Plaintext gateway URLs require loopback. [#19](https://github.com/dragginzgame/ic-auth/issues/19)
- Qualify full certified admission against fresh and frozen PocketIC application-subnet delegations. [#15](https://github.com/dragginzgame/ic-auth/issues/15)

### 📚 Documentation

- Document receiver host throttling, pruning and sizing for retained device slots. [#18](https://github.com/dragginzgame/ic-auth/issues/18)

### 📦 Dependencies

- Stable issuer and receiver checkpoints now require fresh IC Storage 0.80 backing. Both memory and stable modes use IC Wire 0.30.2 or later in the 0.30 line.
- Adopt IC Platform 0.35.1 for Auth verification and Platform Runtime 0.23.27 for qualification. Both workspaces use Toko Tooling 0.46.4. Storage now owns its Cell engine, removing the transitive Platform 0.34 dependency.

## [0.49.3] - 2026-11-24

### 📦 Dependencies

- Use IC Wire 0.30.0 for stable checkpoints, renewal operation identifiers and receiver size accounting. Both workspaces use Toko Tooling 0.46.3.

## [0.49.2] - 2026-11-23

### 📚 Documentation

- Document sizing for retained receiver device slots and epoch selection for fresh sign-ins. A stable-reopen regression test covers stale epoch refusal and successful fresh issuance.

## [0.49.1] - 2026-11-22

### ✨ Added

- Receiver endpoints can use `authorize_with_scopes` to check optional permissions with `session.has_scope(&scope)` inside a guarded operation. It checks the scopes retained at session admission.

## [0.49.0] - 2026-11-22

### ⚠️ Breaking

- Bind up to 4096 optional bytes of issuer-supplied application data to each issuance operation. Verified session reads, renewal and stable reopen retain the binding. [#8 Carry an issuer-attested application user ID into verified sessions](https://github.com/dragginzgame/ic-auth/issues/8)

### 📦 Dependencies

- Adopt IC Platform 0.34.19, Platform Types 0.21.4 and qualification Runtime 0.23.25. Both workspaces use Toko Tooling 0.46.2.

## [0.48.9] - 2026-11-21

### 📦 Dependencies

- Use IC Wire 0.28.0 for stable checkpoints, renewal request identities and
  receiver session-size accounting.

### 🔧 Tooling

- Adopt Toko Tooling 0.46.0 in both workspaces. CI verifies the shared signing
  fixtures once on Linux and runs native Rust contracts on all three hosts.

## [0.48.8] - 2026-11-20

### 🔧 Tooling

- Adopt Toko Tooling 0.45.25 across both workspaces and remove the offline
  requirement from the receiver-policy test instructions.
- Declare separate release groups for Auth, Auth Wire and protocol types so Toko
  validates each package’s own version. [#7 Reconcile shared dependency-pin and inheritance audit findings](https://github.com/dragginzgame/ic-auth/issues/7)
- Use IC Wire 0.27.1 for issuer and receiver storage codecs.
