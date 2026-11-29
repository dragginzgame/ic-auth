# Installed Auth qualification

`make qualify-host` exercises volatile state, stable upgrades and resource costs through IC Testkit/PocketIC.
The harness uses IC Build to build the release Wasm fixture once per process
and install its owned, hash-checked bytes in every case. Build owns the private target directory and artifact capture. The locked IC Build
0.87.6 invokes Cargo with `--locked --offline` internally, so the fixture requires
locally available dependencies even when the caller permits network access.
Start a prepared PocketIC 16.x server and supply its URL; the target never
downloads or launches a server. For example, run `pocket-ic --port 4943` in a
separate terminal and use `http://127.0.0.1:4943` in place of the URL below:

```sh
POCKET_IC_SERVER_URL=http://127.0.0.1:PORT make qualify-host
make lint-host
# To select only receiver cases:
POCKET_IC_SERVER_URL=http://127.0.0.1:PORT make qualify-host HOST_TEST_FILTER=receiver::
# To select the authenticated enrollment case:
POCKET_IC_SERVER_URL=http://127.0.0.1:PORT make qualify-host HOST_TEST_FILTER=enrollment::
```

`make qualify-client-http` is a separate opt-in gate using the same built Auth
fixture on one live PocketIC subnet. It also requires the prepared client npm
dependencies and an explicitly selected Chromium executable:

```sh
POCKET_IC_SERVER_URL=http://127.0.0.1:PORT \
IC_AUTH_BROWSER_EXECUTABLE=/absolute/path/to/chromium make qualify-client-http
```

The `enrollment::stable_auth_upgrade` filter exercises successful upgrades,
rollback after a post-upgrade trap, and rejection by both Auth owners after
an intervening Wasm module without upgrade hooks.

The `delegated_application_subnet_issuer` case uses PocketIC server 16.0.0
with an NNS and an application subnet. The first application canister certifies
the witness root for the independent OpenSSL-signed `certified-installed.tsv`
claims. Its query returns the replica certificate. The test checks the subnet ID
and its witnessed `application` type, then admits a fresh signature and the
frozen `tests/fixtures/delegated/issuer-signature.cbor` through separate installed
receivers. The replay receiver trusts the captured `root.der`. Both use the
fixture clock and independent application root delegation.

The 288-byte qualification issuer was assembled from the adjacent `issuer.wat`
with Binaryen 132 using `wasm-opt issuer.wat -o issuer.wasm`. To capture a new
certificate and DER root, set `AUTH_DELEGATED_CAPTURE_DIR` to an existing scratch
directory and run `make qualify-host HOST_TEST_FILTER=delegated_application_subnet_issuer`
against the prepared server.

The harness owns each Testkit instance and deletes it at completion; the caller
owns the prepared server. PocketIC exposes a loopback gateway
and advances real time. Host Process 0.80.2 owns the direct Node child, with a
90-second deadline and 64 KiB per output stream. Playwright owns Chromium's
separate group and closes it in the runner's `finally`; forced descendant cleanup
after a killed Node process is not claimed. Node reuses the existing
browser runner; its `installed-http` and `installed-flow` groups are excluded from
ordinary browser runs. Both harnesses share setup through ordinary Rust modules.
Gateway/instance closure precedes the final result, including browser-test failure.

Five native Chromium cases exercise the public Auth HTTP adapter and actual SDK
certificate verification. A signed fixture `Prepare` update returns the exact
native Wire reply under the simulator's protected root. The wrong root and a
modified certificate response refuse. Replaying the valid Prepare certificate
against a distinct Complete request keeps the new request unresolved until the
bounded attempt times out, with only one update submission. An untampered Complete
retry then verifies successfully. No certificate verifier or successful reply is
mocked. These five raw transport cases retain their existing commands.

The second harness test runs four browser journey cases against the same Wasm's
qualification-only combined issuer/receiver owner. It uses real MemoryIssuer and
MemoryReceiver operations, generated product Wire codecs, the public browser API
and SDK-authenticated HTTP replies. A fixed account signs initial issuance; its
separate browser key signs admission, protected application calls and cleanup.

- A lookup before issuance cannot create an operation; a missing session cannot write.
- Losing a committed issuer reply leaves sequence zero pending. Reconciliation
  retrieves its original credential without another signature. Wrong scope refuses;
  actual admission binds the browser caller and account subject.
- The account identity cannot use the browser session. One authorized browser write
  commits; exact admission retry retains its lease without another issuer call.
- Durable local logout blocks new admission. One real remote cleanup confirms;
  subsequent writes and captured credential replay refuse at the host even when a
  raw caller deliberately bypasses the local journal. Repeated cleanup dispatches nothing.

The native harness independently observes one signature, one write, one retained
issuer operation, one receiver login fence and zero sessions. It aligns installation
time with the live gateway before creating bounded enrollment. Enrollment is a
protected installation-local test authority, not an invented IC response. Platform
signs with the existing public test seed locally; no external signing effect escapes
before message commit. The fixed proof has 60 seconds and the adapter conservatively
keeps 30 seconds from before initial dispatch, never refreshing that deadline on lookup.
This does not establish a general production clock mapping or external signer recovery.

These are qualification endpoints and one combined issuer/receiver, not Canic mounts
or multi-receiver integration. The combined logout handler now uses Auth's
`revoke_browser` to authenticate the retained issuer login, followed by receiver
logout in the same host message. A raw account-signed logout probe refuses before
the valid browser write; the final browser cleanup still leaves the receiver denial
and exactly one issuer operation. Native issuer cases separately cover pending
initial/renewal completion fencing, selectors, pruning and original-deadline retries.
Production Canic wiring, key disposal and broader renderer recovery remain separate
acceptance gates. The separate five rollback/loss cases still
run through `make qualify-host` without requiring a browser.

The Rust toolchain must include `wasm32-unknown-unknown`; both workspaces' locked
dependencies must already be fetched. Node 24.21.0 generates the independent
Ed25519 host vectors before each installed run. The Make target supplies absolute
Cargo/rustc paths from rustup and the fixture's exact Cargo package identity.
Build scratch belongs under `qualification/target/host-build/`; Build removes
its private child before returning success. Host FS 0.80.2 opens the scratch
parent and vector file through held directories; Host Artifacts 0.80.2 bounds
the vector read to 32 KiB. Tests are ignored in ordinary Cargo runs because they
require the explicit build/server setup. They are not yet part of hosted CI.

The fixture uses Platform's supported standalone entrypoints and IC Wire 0.24.2.
Its control identities are test-only and do not replace Auth endpoint identities.
Canic still owns production application wiring; this is not full Canic integration.
All new source is test code, classified through Toko LOC metadata. Rust product source,
features and dependency lock are unchanged; the fixture enables the existing
receiver/Ed25519 features alongside its issuer feature.

The tests install actual Wasm and establish:

- Traps after host leaf mutation, system root publication and Auth completion
  restore the previous issuer phase, reservations, credit and certified root.
  A host publication error must become an enclosing trap to achieve this rollback.
- A successful completion verifies against the simulator's actual IC root key,
  actual query certificate and canonical Auth claims. Completed retries skip
  publication and retain the original claims and root.
- Actual ingress caller mismatch, elapsed IC time and account revocation refuse
  before publication. These ordinary refusals return without trapping.
- A real upgrade loses the volatile heap, clears its certification contribution
  and leaves issuance, completion and revocation closed. There is no reset route.

Receiver cases additionally establish:

- Admission, known/unknown logout and a protected application projection roll
  back with the enclosing IC trap, including retained clocks, work credit,
  replay rows and login fences. Faults occur after successful Auth operations;
  internal publication interruption remains covered by the native fault tests.
- Ordinary bad-proof refusal commits its work charge and no identity. Successful
  exact retry after proof expiry preserves the original lease and proof credit.
  Committed logout removes the session but keeps replay and known-login fences;
  subsequent authorization cannot invoke the application projection.
- Actual upgrades lose both known revocation and unknown denial state. Enrollment,
  admission, authorization and logout stay closed afterward. An intact companion
  admits the same valid proof; its issuer-ahead credential also shows why an
  expired temporary denial cannot establish conclusive logout.

Enrollment now uses a real IC call to the authority chosen at installation.
Empty fixture install arguments select self; the enrollment case installs a
separate authority and encodes its principal with Wire's bounded payload codec.
Ingress carries neither the authority destination nor trusted reply metadata.
The receiver captures the destination before awaiting; the runtime owns callback
provenance, and the authority binds its reply to its actual IC caller.

The single-key enrollment case checks wrong receiver/challenge, expired response,
substituted key, unavailable authority and revision regression. After a successful
refresh, exact retry keeps its old session deadline. Traps after metadata or key
publication restore both within the callback transaction; the separately committed
request clock/challenge are not rolled back. The old session remains usable after
those traps. Committed key revocation disables admission/authorization, preserves
safe logout and refuses reactivation at a higher revision/generation. Upgrade
loss still prevents dispatch or reconstruction. Only the authority's actual IC
controller can configure these test failures.

This is a bounded single-key host fixture with fixed issuer/domain/grants and a
public test key, not Canic's complete enrollment registry or production boot flow.
Its host digests cover the test reply and key/revocation entry through Wire and
Platform. Challenges use a deterministic test sequence; production unpredictable
entropy, production refresh scheduling, complete multi-entry validation and
recovery remain separate obligations. No state borrow crosses the await, and no
new executor or cryptography is introduced.

All fixture canisters share one simulated subnet. The harness uses PocketIC's
single NNS/root subnet because its public `root_key()` API needs that subnet for
certificate verification. No application canister calls across a subnet boundary;
this is not a recommendation to deploy Auth on NNS. The enrollment test asserts
both canisters share the same subnet and the topology contains exactly one.

This Auth fixture does not exercise installed late/overlapping replies. Canic's
separate Root/receiver qualification now reports overlapping-refresh and expiry
coverage, including a multiple-subnet setup to isolate await boundaries. See the
[pinned consumer handoff](../../docs/design/compatibility.md#pinned-canic-consumer-evidence)
for identities and limits. No alternate topology or request-order instrumentation
is retained in this fixture to duplicate those consumer checks.

The independent Node/OpenSSL memory-fixture packer has a `--host` mode: original
scenario timestamps become seconds relative to Unix nanoseconds
`2000000000000000000`. This permits forward-only simulator time changes while
preserving the field layout, grants, caller derivation and public test key.
It signs and verifies each generated digest outside Auth. The unchanged default
mode still reproduces all nine retained vectors exactly; generated host bytes
stay in `qualification/target/host-vectors/`. No production credential is created.

Initial installation deliberately creates fresh issuer state with protected fixture
constants and deterministic nonce/approval. It does not qualify production account
identity providers, entropy, complete authority enrollment or external signing services.
The fixture has one signature leaf and no application certification tree. Complete
authenticated receiver boot, browser lifecycle, Canic wiring, composed certification owners and durable
storage remain separate acceptance work. Closed loss containment is not recovery.

The Platform migration was exercised with the prepared PocketIC 16.1.0 server,
Rust 1.100.0 and Chromium 141.0.7390.37. All five installed tests and both HTTP
harness tests (five certificate cases and four journey cases) pass.

The qualification graph selects Testkit 0.107.1 and one Platform 0.34.5 / Types
0.21.1 cohort. The Wasm fixture selects Runtime/macros/guard 0.23.12 and explicit
bounded decoder/encoder hooks. Queries are synchronous; updates use the supplied
executor. Upgrade cases stop the canister before upgrade and restart afterward.
The qualification unsafe-code lint is `deny` so the Runtime macro can narrowly
expect its generated Wasm export attribute; no handwritten unsafe code is added.
PocketIC still owns its thiserror 2.0.18 constraint. No legacy Platform, Agent or
second Runtime is selected. Simulator/server provisioning remains host-owned.

## Receiver cost observations

The ignored `receiver_cost_observations` filter measures six synchronous receiver
paths through a qualification-only endpoint. It checks actual outcomes and reports
Runtime instruction deltas, total Wasm pages and ordinary fixture reply sizes.
[Installed costs](../../docs/development/installed-costs.md) records the command,
artifact identity and baseline. Enrollment, outer codec/runtime overhead, production
capacity and accepted budgets remain outside this interval.

The `issuer_cost_observations` filter adds six certified-issuer control measurements,
including wrong-caller refusal and retained completion retries before/after
revocation. Root-publication fault probes must not run on those retries. Use
`cost_observations` to select all measurement tests. Neither establishes
production cost ceilings or measures certificate delivery.

The `limit_cost_observations` filter adds budget exhaustion/refill and revoked
pending completion. It creates those states through actual operations, checks
retained state and recovery, and records the refusal instruction intervals.

The `capacity_cost_observations` filter qualifies the one-known-login limit against
an empty-receiver positive control, preserved authorization and retained fences
after logout. It does not independently saturate session/replay/byte limits.

The `replay_capacity_cost_observations` filter fills the two replay slots for one
login, compares refusal against an empty control, and checks exact retry after
proof expiry plus retained replay fences after logout. Global/per-account replay
limits are equal in this fixture and are not independently saturated.


`renewal_witness_cost_observations` adds browser-bound renewal preparation,
certified completion/retry, and query-side current certificate/witness assembly.
It checks unchanged login deadlines, exact result retention and real PocketIC
signature verification. `certified_receiver_cost_observations` executes complete
ECDSA/BLS admission in installed Wasm using independently signed frozen claims,
installation-owned test network trust and native fixture BLS signing. Wrong-message
proof refusal spends work without installing state; exact retry and authorization
avoid fresh proof charges, and logout retains its replay fence.

The certified lane reconstructs fixed claims/delegation inside the measured
interval; its ingress request is not a full product credential. Witness assembly
excludes replica certificate generation and network latency. See the installed
cost document for exact boundaries, artifact identity and all observations.


The three `independent_capacity` cases select receiver capacity only at
installation. Each compares a saturated receiver with an empty control and a
populated control whose selected limit alone is relaxed. Session slots, logical
encoded bytes and per-account replay slots are saturated separately, leaving
login/global replay limits spare. Byte admission checks an observed exact-fit
ceiling and one byte below; account isolation additionally admits a separately
signed subject. Refusal preserves state/credit and existing authorization. Logout
frees session/byte space but retains the per-account replay reservation.


`global_replay_capacity_cost_observations` saturates the global replay ceiling
with per-account quota still spare. The same account and a different subject both
refuse; empty controls and a larger global ceiling admit. Logout retains the full
replay reservation.

`population_pruning_cost_observations` installs 1, 8 and 32 independently signed
sessions under identical capacity/budget settings. It measures the final admission,
authorization of the first/last admitted callers, the first four-row replay/session
pruning batch, and an empty batch. Every batch's report is checked against observed
state. Proof-expired sessions still return their exact leases after replay pruning;
later session pruning removes all charged bytes but retains every known login fence.
These populations are bounded qualification samples, not production sizing guidance.


`mixed_expiry_cost_observations` prunes interleaved session/replay deadlines and
an unknown-caller denial. It checks future rows remain, live sessions still retry
and authorize after replay expiry, and known login fences survive all cleanup.
`wide_scope_cost_observations` uses a 64-byte role, thirty-two 64-byte grant scopes
and a sixteen-scope session. Its independently summed 1,440-byte session/replay
footprint admits at the exact ceiling and refuses one byte below without charging.
A seventeenth granted scope cannot authorize through the narrower session.

The host vector file is now 39,159 bytes and admitted under a 65,536-byte cap.
Wide frames retain the receiver fixture's 4,096-byte cap and depth eight, with
524,288 allocation units and 32,768 traversal nodes. The prior allocation and node
allowances each independently refuse the wide fixture. These are qualification
transport allowances; product Wire contracts are unchanged.

### Complete loss recovery witness

With the prepared PocketIC 16.1.0 server selected by `POCKET_IC_SERVER_URL`, run
`make qualify-host HOST_TEST_FILTER='missing_predecessor --nocapture'`. The
harness builds the Wasm and generates signed fixture inputs through the usual
installed qualification path. It prints the installed module hash from PocketIC.

Both histories used receiver `xp3jw-ot777-77777-aaaaa-cai` and its actual
simulator controller `2vxsx-fae`, issuer principal bytes `01`, network/fleet
bytes `11`/`22` repeated 32 times, enrollment revision 1 and generation 7.
The Ed25519 key binding was
`56475aa75463474c0285df5dbf2bcab73da651358839e9b77481b2eab107708c`.
The fixture started from Auth v0.48.0 with qualification lock SHA-256
`fced508b977c08ab2d49ca4a02c85820e260ed4d8ea45fd7fc1736ec0a1dabe6`.
The 1,531,424-byte installed Wasm had SHA-256
`13472696f166bd12f04d17dcef3128ca9debcf82a9b3700bf96ac56f7a034e5d`
and the generated host vector TSV had SHA-256
`a3269426a7cf5c40fcded4e2bea0b34ea4b48f4aa37411becbbcfd36ab994835`.

At fixture second 25, both receivers admitted the independently signed initial
login and authorized a write. One retained a live session and a replay. In the
other, the test submitted logout, let it commit, and verified revocation before
collecting the ingress response. That receiver retained zero sessions and one
replay. After upgrading each receiver with the same Wasm and an empty upgrade
argument, the client collected the delayed logout receipt with the original
second-100 deadline. At seconds 26, 99, 100 and 101, both histories refused
controller refresh, original credential admission, an unrelated account's
authorization and logout retry. Their receiver observations were identical.

For [Canic #31](https://github.com/dragginzgame/canic/issues/31), the tested
predecessor is missing. Keep both histories closed. This witness supports the
[complete-loss decision](../../docs/design/authentication.md#receiver-recovery-after-complete-volatile-loss).
Recovery of a private application record and any future independently authorized
cutover need separate qualification.

### Receiver capacity across upgrade

Run the installed scale case with a prepared PocketIC 16.x server and Node.

```sh
POCKET_IC_SERVER_URL=http://127.0.0.1:PORT \
  make qualify-host HOST_TEST_FILTER='protected_login_capacity_survives_upgrade --nocapture'
```

The receiver has 10,000 protected login slots and 32 session slots. Node/OpenSSL
independently signs one credential per account. The harness advances simulator
time and prunes expired sessions and replays between batches, leaving the device
slots protected. The same valid overflow credential receives a capacity refusal
before the stopped upgrade and after reopening the same Wasm and refreshing
authority. Once protection expires, a one-row prune frees a slot and the same
credential is admitted. The run reports the receiver checkpoint image size and
the simulator cycle balance delta for stop, upgrade and start.

The local Linux x86-64 run used PocketIC 16.1.0 on an application subnet, Rust
1.100.0 and Node 24.21.0. It measured **1,630,751 checkpoint bytes** and
**9,802,736,327 stop/upgrade/start cycles**. The installed Wasm SHA-256 was
`4c0fc99105156e69539bbaab7640576fd8ad4c653a1b9dbcb2aca6cad2daf40e`.
