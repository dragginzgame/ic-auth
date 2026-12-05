# Architecture

The receiver, issuer and browser owners below are implemented. See
[current status](../status/current.md) for evidence and remaining consumer work.

## 1 Decision

Every stateful Auth owner uses a stable upgrade checkpoint. The host selects the
issuer and receiver roles independently and provides a dedicated lease for each.
Ordinary operations use bounded heap indexes. The private browser coordinator
owns browser admission and logout.

The application flow remains:

**Portable credential → receiver-local admission → caller-bound session → current authorization on each ordinary call.**

A receiver does not call an issuer or repeat signature verification on every application operation. It checks its retained session against current protected authority, time, revocation, device generation and required scopes. Application account linking and resource permissions remain outside Auth.

The receiver applies session, replay, login denial, device replacement and
accounting changes in one bounded operation. The memory owner assembles facts for
private decisions and publishes changes. Stable checkpoints preserve that state
across upgrades.

## 2 Historical reference and current scope

Auth maintains one contract for current Rust and browser consumers. The
[compatibility guide](compatibility.md#current-contract-and-historical-provenance)
records the authorized hard cut, pinned reference source and fixture provenance.

## 3 Owners and package boundaries

| Owner | Owns | Must not own |
| - | - | - |
| Protocol types | Validated identifiers, passive credentials, grants and typed outcomes | Storage, runtime, signing effects |
| Wire adapter | Exact methods, DTO projections, limits and browser generation | Trust selection or handwritten alternative codecs |
| Canonical/proof code | Signed bytes, request identity, bounded complete verification | Session admission, enrollment provenance or resource policy |
| Receiver | Admission, authorization, logout, replacement, replay and maintenance rules | Transport, endpoint installation or automatic recovery from lost state |
| Receiver backends | Indexed facts, checked records, prepared mutations and accounting | Different authentication policy |
| Issuer | Login bindings, operation identity, renewal, effect intent and reconciliation | Wallet account authentication, private-key custody or a remote service |
| Browser coordinator | Login generation, issuance sequence, exact evidence, receiver inventory and logout uncertainty | Private-key storage or application-operation replay |
| Host | Authenticated caller/time, enrollment, transaction isolation, lifecycle and certification root | Reimplementation of Auth transition rules |
| Application | Account linking, eligibility, roles, resources and business effects | Treating a receipt as enduring authorization |

Retain three public packages: `ic-auth-protocol-types`, `ic-auth-wire` and `ic-auth`. The `issuer-stable` and `receiver-stable` features own separate modules in `ic-auth`; the issuer builds without receiver/verifier features, and the receiver does not depend on issuer state. Signing custody remains host-owned. No fourth issuer package is justified by current consumers. Qualify standalone and feature-unified graphs.

Keep receiver implementations as modules behind explicit capabilities, not one package per table or operation. Future persistence mechanics stay backend-local; do not expose them through protocol types, shared Auth decisions or mandatory receiver API bounds. Platform supplies cryptographic primitives and canonical Principal identity. Keep metadata generation, Host, Build, Testkit and release tooling out of deployed receiver dependencies.

Public signatures serve actual current consumers. Pre-recode package/API/Wire parity is not an acceptance gate; live-data custody and future delivery remain separate decisions.

## 4 Current protocol contracts

### Identity and authority

A fresh Ed25519 browser key identifies one login. Derive its self-authenticating Principal from the standard DER public key and compare it with the authenticated ingress caller. A delegated signature whose sender remains a different account Principal does not satisfy that binding. [IC authentication](https://docs.internetcomputer.org/references/ic-interface-spec/https-interface/#authentication).

Accounts are qualified by (issuer, subject) inside one protected AudienceId. Device slots are issuer-assigned 0–7, with nonzero monotonically increasing u64 generations. Renewal preserves browser key, account, slot, generation, login start and absolute deadline. A higher generation can replace a slot only after complete proof verification. Overflow refuses.

A request may name an issuer/key as a lookup hint; it cannot install authority, choose a public key, relax a verifier or supply trusted time. One protected role selects one signed grant. Never combine scopes from different roles.

### Canonical bytes and request identity

Portable claims begin with the ASCII domain `IC-AUTH-PORTABLE-CREDENTIAL-V1`
followed by a zero byte. The remaining fields are mechanism, network,
application, issuer, key binding, browser key, account subject, optional
extension, slot, device generation, login start, login deadline, issuance,
admission expiry, nonce and grants. Mechanism byte `0` selects certified claims
and `1` identifies Ed25519 claims. The extension tag is `0` for absence or `1`
followed by a big-endian u32 length and up to 4096 opaque bytes. A present empty
extension signs the tag and a zero length. Fixed-width integers use big-endian
encoding and principal, label and list lengths use u32. Both proof mechanisms
cover the complete record. The decoder refuses both retired claims layouts.

`AudienceId` holds `canonical_network_id` and `application_id`. Claims and
delegations bind the same two identifiers in that order. The Wire delegation
audience exposes this pair as `Application(AudienceId)`.

Roles and signed scopes must arrive strictly ordered and unique. Reject noncanonical signed inputs; do not sort them into validity. Preserve all other current signed domains used by delegation/certificate helpers.

Unsigned session requests are different: their existing constructor sorts unique requested scopes. Preserve that normalization, the exact canic-application-session-request-v1 hash framing and the distinction between absent TTL and an explicitly requested default TTL. The historical domain text is a byte contract, not ownership of Canic policy.

The replay fingerprint is SHA-256 of exact claims bytes. Alternate proof bytes do not create another credential identity. Ed25519 verifies that digest using ordinary strict Ed25519, not Ed25519ph. Preserve small-order rejection and canonical scalar checking even under dependency feature unification. Certified verification preserves its separate ic-auth-portable-credential framing, complete delegation/issuer checks, trusted IC root and zero future-skew allowance.

Sources: [signed protocol](https://github.com/dragginzgame/ic-auth-legacy/blob/e52a40be75dd9809d0528189d84b43fe96952ad9/docs/design/0.6-auth-protocol.md), [request identity](https://github.com/dragginzgame/ic-auth-legacy/blob/e52a40be75dd9809d0528189d84b43fe96952ad9/crates/ic-auth/src/session_request.rs), [strict verifier](https://github.com/dragginzgame/ic-auth-legacy/blob/e52a40be75dd9809d0528189d84b43fe96952ad9/crates/ic-auth/src/portable_signature.rs).

### Limits and time

| Contract | Reference bound |
| - | - |
| Claims | 65,536 bytes |
| Fresh certified proof material | Aggregate variable-material cap at most 131,072 bytes, plus protected witness/signature/time bounds |
| Fresh credential grants | At most 16 roles and 32 role–scope entries in total; a repeated scope under another role counts again |
| Labels | 1–64 bytes under their existing grammars |
| Requested session scopes | 1–16 unique scopes |
| Grant allocation admission | 4,096-byte defensive cap; maximum valid fresh grant list is 3,332 canonical bytes |
| Login / proof / session ceilings | 90 days / 60 seconds / 1,800 seconds; host may tighten |
| Time | Checked u64 nanoseconds; exclusive deadlines; no positive grace |

Fresh claims require login_start ≤ issued_at ≤ now < admission_expiry ≤ login_deadline, with all original duration and enrollment checks. A session lease is capped by requested/protected TTL, the login deadline and issuer authority expiry. Current enrollment freshness and generation are checked independently at admission and authorization.

Proof expiry stops fresh admission. Enrollment expiry suspends authorization. A same-generation refresh restores access for an otherwise live session through its original deadline. NotYetValid is a refusal/retry hint, never evidence of validity. No safety-critical finite clock-skew bound is assumed.

Completed issuer evidence retains its original accepted structural recovery rules. Do not turn the newer fresh-grant ceiling into permission to discard already completed results.

## 5 Exact Wire surface

These are the current method identities, DTO order, tags and error projections, qualified together with the browser codecs. They are not immutable historical bindings. Hosts own actual exports; direction checks and bounded admission remain required.

| Contract | Identity | Request | Response |
| - | - | - | - |
| CredentialEnvelope | 0x415554480101 | PortableCredential | PortableCredential |
| EstablishSession | 0x415554480112 | credential, scopes, optional ttl_secs | Result of SessionView or AdmissionRefusal |
| ReadSession | 0x415554480113 | unit | Result of SessionView or SessionReadRefusal |
| Logout | 0x415554480114 | unit | LogoutResult |

SessionView fields remain caller, issuer, subject, expires_at_ns. Credential proof variants remain Certified then Ed25519. Admission refusal order remains NotYetValid, Expired, InvalidCredential, AuthorityUnavailable, BeforeReset, ScopeRejected, ReplayConflict, Revoked, Capacity, Throttled, Unavailable. Preserve the complete nested model rather than regenerating an “equivalent” enum order.

| Limit set | Bytes | Allocation | Nodes | Depth |
| - | -: | -: | -: | -: |
| Credential and admission requests | 524,288 | 2,097,152 | 65,536 | 32 |
| Ordinary replies | 4,096 | 16,384 | 128 | 8 |
| Session replies | 8,192 | 131,072 | 128 | 8 |
| Unit requests | 12 | 8,192 | 32 | 8 |

Credential and admission writers have a 3 MiB allocation allowance. Credential-envelope replies use the credential limit set. Browser credential retention defaults to 131,072 bytes, with configurable maximum 1,048,576 that never overrides Wire's lower bound. Browser logout replies retain their additional 1,024-byte cap.

Wire bounds, proof-domain bounds and browser retention limits are separate. For example, a bounded 64-byte signature transport field still requires exact signature length at verification. Host raw-argument admission precedes copying/decoding. Every boundary rejects truncation and trailing input according to its own contract.

Generate browser codecs from the Rust-owned schema through Wire. Canonical
signed claims travel as opaque bytes. See the
[current Wire methods](../../crates/ic-auth-wire/src/lib.rs) and
[nested models](../../crates/ic-auth-wire/src/model/mod.rs).

## 6 Receiver state and operation model

Use these logical records; this is not a chosen storage encoding.

| State | Key and invariant |
| - | - |
| Caller state | Browser Principal → active session or retained known/unknown denial/fence |
| Device binding | (issuer, subject, slot) → current generation and caller; survives ordinary expiry/logout |
| Replay | Claims fingerprint → consuming caller, issuer-qualified account and retention deadline |
| Account counters | Physical replay occupancy across all devices, including after logout |
| Expiry indexes | Deadline plus stable tie-breaker → bounded maintenance work |
| Control state | Domain/configuration, authority generation, trusted clock observations, budgets and physical totals |

Keep active-session login binding in one authoritative logical record. Derived indexes must update atomically with it. Retain existing logical session/replay byte ceilings and accounting semantics even if an in-memory representation is smaller; separately bound actual heap/index/backing costs.

Admission reads the caller, selected slot owner, replay entry and account occupancy from heap indexes. Stable storage is accessed when creating, sealing or reopening a checkpoint.

Private receiver policy consumes bounded session/login snapshots and admission footprints. `MemoryReceiver` owns indexed records, prepared session/replay values and publication. No universal `ReceiverFacts`/`ReceiverChange` protocol is required. Decisions and receipts cannot establish authority outside the host transaction; reads must recheck current host inputs before protected effects.

Stable owners run the same indexed heap operations between upgrades. Reopen validates the complete checkpoint inside the upgrade transaction.

## 7 Admission, authorization and logout

### Fresh admission and exact retry

The synchronous receiver operation has this order:

1. Establish a ready host snapshot, enabled policy and trusted caller/time; preserve required clock observation semantics.

2. Bound and canonically decode claims once. Reject browser/caller mismatch before stable caller/slot lookups.

3. Load bounded facts. If an unchanged live session has the claims fingerprint and request hash, perform current liveness/revocation checks and return its original receipt.

4. Otherwise reject consumed replay, invalid context, disallowed narrowing, login denial, device conflict and capacity before expensive verification where the reference permits.

5. Check the selected proof's shape and protected mechanism; charge the shared weighted budget at the reference charging boundary.

6. Execute the complete verifier. No caller-supplied boolean verification callback.

7. Prepare session/replay/login/displacement/index/accounting changes and the reply. Commit atomically; do no fallible post-commit read.

The exact-retry identity is canonical claims fingerprint plus canonical narrowing request and a still-live current session. It does not require another signature verification or identical certificate-witness bytes. Changed scopes or TTL conflict; reordered unsigned scopes keep their established normalization. Proof-expired exact retries can succeed; lease-expired, revoked or stale-authority retries cannot revive state.

Cheap preflight may reject untrusted claims but must never reserve an account binding, advance a device fence or acquire authority from them.

### Ordinary authorization

Read the caller record once where the backend permits. Validate current authority/key/enrollment generation, lease, login binding/revocation, device fencing, eligibility and required scopes. Run the application projection only after success.

Returned account metadata and admission receipts are facts, not transferable permissions. Recheck after every await before a new privileged mutation or outbound effect. Already dispatched external work follows application reconciliation policy. [IC callback and rollback boundaries](https://docs.internetcomputer.org/guides/security/inter-canister-calls/).

### Logout

Only the authenticated nonanonymous self-authenticating caller selects the target. The request supplies no issuer, subject, credential or deadline. Expired proof/key/enrollment or disabled new admission does not prevent self-revocation when the retained safety state is usable.

Known login: remove the session and retain denial through its original authenticated login deadline, preserving any longer live denial. Return Revoked only after commit. Unknown login: use the separately bounded denial pool and unknown-login budget; return Unconfirmed even on a retry. Its temporary deadline is not proof that all outstanding credentials are excluded.

Logout preserves replay ownership and device fences. A known slot remains protected through the maximum login lifetime from its generation’s start and any longer retained denial or predecessor deadline. Bounded pruning then releases it.

## 8 API ownership and transaction semantics

`MemoryReceiver` owns admission, `read`/`authorize`, logout, bounded pruning and
`inspect_sessions`. Enrollment uses `request_enrollment`/`install_enrollment`.
The public definitions in `crates/ic-auth/src/receiver_memory` own exact signatures
and typed errors; there is no generic `Receiver<B>` or common backend result API.

Host inputs carry actual caller, trusted clock, current protected enrollment, role/eligibility and a serialized transaction context. These inputs are host assertions, not authentication created by a public constructor. Use separate host projections: admission/authorization require current protected authority; logout requires authenticated caller, trusted clock and intact safety state without fresh proof/enrollment; maintenance requires host administrative authority. The library performs no await and cannot choose its own system caller or clock.

Typed operation results describe normal success/refusal; host traps are a separate transaction boundary. A normal refusal can still contain required control-state changes. Endpoint adapters must not convert every refusal into a trap.

| Event | Session/replay/login state | Control state |
| - | - | - |
| Cheap refusal | Unchanged | Retain clock/refill observation where the reference requires |
| Invalid proof after charged verification begins | Unchanged | Retain attempted-work charge |
| Exact live retry | Unchanged | No new verification charge; same-time stable retry need not write |
| Recoverable authorization-record commit refusal | Unchanged | Preserve required attempted-work charges and clock |
| Successful admission/replacement/logout | Atomic affected-record commit | Consistent metadata/budget publication |
| Fatal collection/IO fault or enclosing host transaction abort | Entire transaction rolls back | Same rollback boundary; do not claim charges survive an IC trap |

Malformed signatures and noncanonical scalars can refuse before a charge in the reference. Preserve an explicit failure-stage matrix; “all invalid signatures are charged” is too broad.

Prepare validation, bounded encodings and capacity before publishing changes. Interrupted native publication closes the owner. The host owns transaction rollback. [Installed qualification](../../qualification/ic-auth-host-conformance/README.md) exercises rollback on the IC execution model.

A projection cannot leak a borrowed guard across await. A copied result does not become later authority. Read-only session access does not imply that a required trusted clock observation is absent; passive inspection, by contrast, must not advance it.

The pre-recode custom commit-callback API need not be retained. Current host transaction boundaries must independently prove their behavior. Preserve typed callback failures, exact deltas, post-commit counts, no writes on rejected changes and no success before durable completion.

## 9 Backends, budgets and retention

Ordinary calls use bounded heap indexes. Each stable owner uses one
host-governed lease from published `ic-storage` for its upgrade checkpoint.

Reopen validates the checkpoint schema, protected configuration, record counts and index relationships before admitting the reconstructed state.

Receiver proof verification uses one persistent weighted bucket across mechanisms, callers and endpoints. Unknown logout has a separate operation bucket. Both begin empty in the reference. Issuer fresh-intent credit begins at the configured burst and is charged once when a new intent is retained. Reopen/restart does not refill any bucket. No partial weighted charge occurs when credit is insufficient.

Physical expired rows count until explicit pruning. Replay quota belongs to the issuer-qualified account, not the changing browser key. Preserve deterministic tie ordering and bounded removal. Qualify current public maintenance bounds: memory session/replay batches up to 128, persistent issuer pruning up to 32, and inspection up to 32 sessions over 128 visited caller rows plus one lookahead. Select future backend-specific ceilings from its measured requirements; historical equivalence is not required.

The receiver groups replay counts and device-slot owners in one row per issuer-qualified account. Each row holds up to eight slot–caller pairs and survives replay pruning while any device slot is retained. Reopen reconstructs these indexes from the caller and replay records. The issuer keeps each account’s logins in an identity-sorted vector of up to eight entries and encodes them as the v1 identity-to-login map.

Pruning cannot erase consumed operation watermarks, live replay, unexpired denial or known device generations. Empty inspection pages may still advance their exclusive cursor; callers must not loop internally until a full page appears.

Issuer transitions retain bounded heap state between upgrades. A missing checkpoint follows the closed recovery rules.

### Stable upgrade checkpoints

Select `receiver-stable` with a verifier or `issuer-stable` independently.
`StableReceiver` and `StableIssuer` store separate v1 checkpoints in an exclusive
named `ic_storage::RuntimeMemory` lease. Ordinary operations on `state()` use
the indexed heap records and the host’s IC message transaction.

1. On a genuinely fresh installation, call `new_fresh(lease, config, now_ns)`
   and perform normal enrollment. Creation requires a zero-page allocation.
2. In pre-upgrade, call `seal(canister_version)` on each stable owner. Seal writes a bounded
   image and closes that instance. Commit the host's challenge generator,
   authority entries and terminal revocations, pending effect identities and
   certification state in the same upgrade transaction. Trap on any failure.
3. In post-upgrade, call `reopen(lease, config, now_ns, canister_version)` with the original
   protected configuration, optionally raising the receiver’s global session, replay, encoded-byte or retained-device-slot ceilings within its checkpoint budget. Reopen checks the version-specific SHA-256 digest,
   decodes the bounded Postcard payload, checks indexes and
   accounting and consumes the checkpoint. A skipped pre-upgrade hook, malformed
   image, foreign configuration or regressing clock cannot create fresh state.
   Trap on refusal so the IC restores the old module, heap and stable memory.
4. Restore host-owned state and republish the certification root. Obtain a
   fresh authenticated enrollment with a new challenge and revision before
   serving receiver calls. A still-valid session can then resume under the
   current authority. Issuer restart advances the boot and epoch fences.
   Completed results and unresolved effect identities remain available for
   reconciliation.

Read `ic0.canister_version` separately inside each upgrade hook. Seal binds the
checkpoint digest to the next version using checked addition. Reopen uses the
actual post-upgrade version. An intervening install fences both owners even if
its module never calls Auth. Any version gap refuses the upgrade. Pre-cut
checkpoint images are refused. Use `new_fresh` only during a genuinely fresh install. A missing image in post-upgrade must leave Auth closed.

Sealing also commits the issuer's per-login renewal states and the receiver's
caller/fingerprint/application-extension associations before encoding. Each owner
adds one 32-byte commitment to its payload. Reopen verifies those commitments
during record validation, checks issuer operation deadlines, renewal indexes and
unique login generations, and remeasures each receiver session. These checks
detect disagreement between independently stored fields under exclusive host custody.
The issuer caps its payload at 8 MiB. The receiver caps its payload at 128 MiB,
with up to 256 caller or replay rows and 2 MiB per length-prefixed Postcard chunk.
It stores the authoritative rows and
rebuilds the slot, expiry and account indexes during reopen. The receiver checks
configuration against the image ceiling, reserving for caller rows and framing
on top of the session and replay budget. On reopen it checks row counts, exact
chunk consumption and row charges. Qualify the expected
workload against the whole upgrade's instructions, heap use and encoded size.
The digest detects accidental corruption under exclusive host custody. Hosts
must also protect against restoring an obsolete whole-canister backup.

The first stable installation requires intact authority and safety state. An
already-lost volatile receiver cannot recover its sessions or fences. Images
from the pre-recode implementation have no reader in this contract.

## 10 Issuer intent and recovery

Keep one issuer operation owner, with states for reserved intent, retained nonce/approval, authorized signing input, pending external outcome and completed evidence. The issuer checkpoint preserves the operation identity, deadlines and recovery state.

Proposed operations are prepare_issue, select_renewal, prepare_renewal, record_nonce, record_approval, signing_input, complete, reconcile, revoke and prune. Their arguments distinguish authenticated account, authenticated browser, protected signing authority and untrusted request data.

Initial issuance requires account authentication. Renewal uses the retained browser binding and preserves its original window, slot and generation. Application grant approval remains host-owned and is rechecked after any await. Read-only renewal selection reserves neither capacity nor signing authority.

Reserve completed-result capacity before randomness, approval or signing. Commit the exact intent and effect identity before external dispatch. A lost response remains pending/unknown; reconciliation is lookup-only unless a qualified effect adapter proves that resuming the same operation is safe. Missing/pruned evidence cannot authorize replacement issuance.

Before accepting a signing completion, recheck boot/operation epoch, authority, revocation, original binding and deadlines. A stale callback cannot publish. Repeated completion/retrieval returns retained evidence, including expired evidence where the contract allows; it does not reauthorize a new credential.

Exactness has three owners:

- Issuer retains exact canonical claims, nonce, original deadlines and Ed25519 signature where applicable.

- Certified completion retains claims and commits the signature leaf with the host's certification owner; current witness/certificate assembly remains host-owned.

- Browser commits the complete credential frame it received as the exact evidence for its sequence.

Do not promise that every reconstructed certified witness is byte-identical. Do not use a changed witness to change claims or credential identity. [Issuer result representation](https://github.com/dragginzgame/ic-auth-legacy/blob/e52a40be75dd9809d0528189d84b43fe96952ad9/crates/ic-auth/src/persistent/issuer/model.rs).

Renewal sequence watermarks and operation epochs prevent recreation after result pruning. Bound operations globally and per account, reserve bytes for completion and prevent login reclamation while operations reference it. On binding-state loss, disable old bindings and require new account authentication and a fresh browser key.

No production wallet issuer, signing service or secret-key store is selected. Retain only signature/delegation/batch helpers needed by the current contract and its consumers.

### Issuer operation phases

Each operation retains its phase and immutable login binding. The phase determines
which evidence is available and which callbacks the issuer can accept.

| Private phase | Retained evidence and permitted progress |
| --- | --- |
| Reserved | Exact request, original deadlines, protected authority/epoch and capacity for completion; accept the first nonce or an exact retry |
| Challenged | Original nonce; accept host-authenticated approval for that exact intent, with conflicting callbacks refused |
| Approved | Original nonce/approval and fixed canonical signing input; recheck current authority before Ed25519 dispatch or synchronous certified publication |
| Dispatched | Ed25519 only: exact effect identity and signing input; a lost response stays unresolved and reconciliation is lookup-only |
| Completed | Exact retained claims and mechanism-specific completion evidence; repeated completion/retrieval returns the original result without another signing effect |

Capacity reservation, caller/account authentication, immutable device binding,
renewal watermarks, original deadlines, stale-callback refusal and result retention
are preserved capabilities. Nonce acquisition, application approval, actual signing
and certification-root publication remain host effects. Memory publication must
finish before effects are dispatched; a failed or interrupted response never
authorizes an additional effect. Closing lost state is containment, not recovery.

Initial issue and authenticated renewal enter the same operation owner after
their distinct caller/binding checks. They do not create separate pending-result
stores. The issuer checkpoint has explicit reopen and incompatible-format refusal;
current consumers and helper APIs are qualified at their actual boundaries.

The issuer supports Ed25519/certified issuance and renewal through
`ic_auth::issuer_memory`, independently of receiver/verifier features. It retains
one account owner with login and operation maps; each account has at most eight
logins, so slot/browser selection needs no separate indexes. Operations refer to
the immutable login binding and retain their own original times, authority and
private progress. No initial/renewal split store or public transition/fact API is
introduced. Initial issuance may reuse an exact retained login under fresh account
authentication; this is not browser-authenticated renewal.

Browser-authenticated renewal compares the actual ingress principal with the
retained browser key using the same Platform-backed derivation as verification.
Its account/login fields are lookup hints; grants must match the original binding.
Read-only preflight returns inputs for current application permission without
observing time, consuming credit or reserving a sequence. Preparation repeats the
checks after any await. The first renewal requires completed issuance; each later
sequence requires completion of the previous renewal or pruning of that exact
renewal after both effect deadlines and the reconciliation interval. Only its
immediate successor is eligible. The original sequence stays consumed and an
unknown signing outcome stays unknown. Original start, deadline, browser,
slot, generation and policy remain unchanged.

One per-account lookup index maps `(login identity, sequence)` to the shared
operation, including its original epoch. It owns no nonce, approval or result.
The login retains its renewal sequence and disposition; an
old issuance completion cannot complete a newer renewal. Missing result evidence
does not reset this watermark or authorize recreating consumed work. Retained
browser-authenticated reconciliation remains readable after expiry, restart or
revocation; fresh preparation does not bypass revocation.

A renewal ID is SHA-256 over the ASCII domain `ic-auth.renewal.v1` followed by
the Postcard encoding of account, login epoch, login ID, sequence and grants in
that order. Three independently packed Node vectors cover consecutive IDs and
wide integer, principal and grant fields. Stateful Auth uses Postcard directly
for private records. Canic mounts the separate Auth Wire transport contracts.

Only the first Ed25519 dispatch returns signing input. An unknown outcome permits lookup of the original operation. Completion requires the host to authenticate the 64-byte signing result.

The byte limit reserves exact canonical claims for every operation, including
pending work, plus 64 signature bytes for Ed25519. Record counts bound remaining
memory; this is not the legacy serialized-record quota or a heap/allocator measurement. The host
must still commit dispatch before the effect and authenticate its outcome. Native
interruption closes partially published state; it does not roll back writes.

Bounded pruning now uses an operation-expiry index and an idle-login expiry index.
Each operation captures removal at `max(admission, receipt) + reconciliation_retention`;
pending/unknown/completed outcomes have the same retention obligation. The host's
positive retention interval is part of the immutable login policy. A stored exact
result-byte reservation avoids re-encoding records during maintenance. References
keep logins alive until every retained operation is gone; adding work to an idle
login removes its expiry entry before publication completes. Once the final
operation is pruned, a login that never reached signing is eligible for the next
prune call. A dispatched initial operation with unknown outcome keeps its login
until the login deadline unless explicitly revoked. Revocation releases the slot
on bounded pruning after the last operation’s retention ends. Hosts sizing for
rapid device replacement must allow for this retention interval and run pruning.

One call selects at most 32 records: operations first, then already-idle expired
logins with the remaining budget. Newly idle logins wait for the next call. Ties
preserve reference order: time, principal length/bytes, epoch and identity. No
account/history scan or full-state clone is used, and empty accounts are reclaimed.
Expired rows remain charged until explicit pruning. Maintenance observes trusted
time but neither charges nor refills fresh-intent credit.

Forgetting a current-epoch operation/login advances the operation epoch in the
same publication. A separate boot fence changes only on restart, so pruning does
not invalidate unrelated live callbacks. Renewal sequence watermarks survive
result pruning; expired unreferenced login reclamation is protected by closed
epochs, and newly authenticated slot reuse receives a higher global generation.
Neither pruning nor volatile state reconstruction establishes fresh authority.

Certified completion now uses the same operation/login owner and completion
watermark. Protected authority captures either Ed25519 or a certified seed hash;
request fields cannot switch the mechanism. Certified work moves directly from
approved to completed through one synchronous host callback, without an external
signing dispatch. Auth supplies the exact claims and empty-leaf path
`/sig/SHA256(seed)/SHA256(domain-framed-claims-digest)`. The existing fixed-domain
framing is shared with verification, preserving all signed bytes.

The host preflights its leaf capacity, then publishes the leaf and composed root
in the same transaction as Auth completion. Ordinary Auth refusals invoke no
callback. A callback error or unwind closes the issuer because host writes may
already exist; an IC host must trap to roll back, and native hosts must discard
the failed enclosing state. This boundary adds no signature store, executor or
rollback framework. It retains necessary coordination rather than claiming a
removed legacy invariant. Exact completed retries skip the callback after expiry,
revocation, restart or leaf loss. Current witness/certificate bytes can change;
retained claims and their fingerprint cannot. Host leaf pruning is separate from
issuer result pruning and cannot authorize re-signing a consumed operation.

Native and installed evidence is recorded by boundary in
[compatibility and acceptance](compatibility.md), including actual leaf/root
rollback and volatile loss. Stable reopen, external signer recovery and complete
consumer integration remain separate obligations. Keep those evidence limits out
of the semantic publication contract above.

## 11 Browser lifecycle

The implemented package has one strict IndexedDB journal, one internal bounded
signing-attempt owner, credential retrieval, explicit admission and one-step cleanup.
The supported surface is a lifecycle-only `LoginJournal` handle and complete
operations. Claim/guard/settlement stages remain internal. The opening factory
returns the same state owner without a second store, public mutable-record API
or generic backend interface.

`retrieveCredential` commits an issuance claim before its single bounded issuer
call and exact evidence before returning. `establishSession` commits target inventory
before one browser-signed admission call. `cleanupOnce` commits a lease/count before
one generated Wire update and confirms only a matching authenticated revocation.
`cleanupUntilFinished` schedules that operation using journal-derived wait delays;
it preserves the fixed deadline and attempt counts. A failed destination backs off.
Other due destinations proceed in order of fewest attempts. Cancellation and local
identity, configuration, storage or clock errors stop the run with progress retained.
The internal signing owner captures principal/destination and rechecks the journal
around asynchronous signing and reply acceptance; every exit closes that attempt.
These are retained safety obligations, not a claimed equivalent-feature LOC saving.

One HTTP adapter serves admission and cleanup directly. Platform owns certificate
verification/polling; Auth owns captured gateway/root/endpoint configuration,
single submission, cancellation and fresh journal-guarded signatures. No replacement
crypto, runtime or automatic application replay is introduced.

[Browser usage](../../packages/client/README.md) defines the supported API;
[compatibility and acceptance](compatibility.md#browser-evidence-and-remaining-acceptance)
records native and installed evidence. Raw HTTP reply authentication and a fixed combined issuer/receiver journey are
qualified on one subnet, including reconciliation, a protected write and logout.
The per-login SessionCoordinator shares readiness/admission and credential flights,
checks ephemeral hints against journal time, and bounds outstanding callers at 64.
Only typed expiry or completed expired evidence permits its second preparation
attempt; explicit admission never uses that retry. It returns scheduling metadata,
not an SDK signer or application authority. Its ordinary-call wrapper then invokes
one application callback with the existing bounded temporary signer. Every signature
and final result rechecks the captured readiness deadline and durable generation.
Once the callback starts, expiry refuses without renewal or replay.
Terminal cleanup now permits retryable host-owned key disposal using the retained
public binding. The host owns conditional deletion and replacement protection;
Auth retains the journal and unresolved evidence. Production Canic integration,
complete multi-receiver acceptance, host key custody and broader renderer recovery
remain open. The lifecycle requirements below still apply to that remaining work.

Keep one coordinator over one strict journal owner. Inject Platform SDK identities, issuer transport, receiver transport and clock mapping. Do not recreate a second SDK identity facade or implement application retries.

Retain distinct account and browser signer roles. Initial issuance/reconciliation uses the account identity; renewal and subsequent reconciliation use the browser binding. Receiver calls use only the browser identity. Capture destination and principal bytes before asynchronous work and bind temporary signers to their target, generation and attempt.

Persist issuance intent before dispatch. Pending sequences reconcile; completed sequences reuse retained evidence. Store completion before receiver admission. Record each receiver in the logout inventory before contacting it.

Preserve the current private journal profile ic-auth-login-cleanup-journal-sparse-v1 unless a separately authorized browser migration changes it. Metadata and exact credential evidence commit atomically, while ordinary guards load bounded metadata only. Unknown issuance remains authoritative even when its recoverable sequence is absent.

Logout commits durable local invalidation before waiting for any admission flight or sending cleanup. Fence late signatures, completions and replies; already returned signatures or accepted requests cannot be recalled. A storage failure means durable local logout was not established.

Preserve the reference limits: 64 destinations including issuer, eight attempts per destination, 64 outstanding admission/readiness/application operations per coordinator, five-second network attempts and a fixed cleanup deadline. This bounds cooperating coordinator work, not all tabs or hostile scripts.

Only authenticated Revoked replies confirm a destination. Unconfirmed, capacity refusal, timeout and HTTP acceptance do not. Expiry of local cleanup is not evidence of remote expiry. Keep unknown issuance and unconfirmed destinations visible.

Readiness may perform the reference's bounded preparation/retry sequence, at most two attempts under its specified authenticated expiry conditions. Explicit establish remains forced admission without that expiry retry. Never replay an application mutation after an uncertain reply. Preserve injected conservative clock mapping; infer no issuer/receiver/browser offset.

Require real SDK transport and native browser IndexedDB qualification, including two tabs, strict durability, renderer interruption and suspended signing. Fake storage tests are a separate layer.

Installed issuer transaction evidence is available through
[`make qualify-host`](../../qualification/ic-auth-host-conformance/README.md).
The standalone Platform/Wire fixture checks real IC rollback at leaf/root/local
completion boundaries and verifies actual certified claims. This qualifies the
synchronous transaction contract, not Canic application endpoint integration.

## 12 Boot, authority and lost state

Every install, upgrade and recovery starts authentication closed. Checked retained safety state and a fresh authenticated enrollment response bound to receiver and boot challenge are both required for readiness.

Snapshots retain monotonic revision/generation and terminal key revocation. Exact repeat revision/digest is idempotent; lower revision or same revision with changed content refuses. Authority generation changes invalidate prior sessions atomically. Freshness is at most the reference's 3,600 seconds and any tighter approval deadline; refreshing it cannot extend earlier leases.

Complete persistent reopen is distinct from volatile loss or stale backup restoration. Missing replay, denial, device or authority evidence cannot be replaced with an empty store, local timestamp, bumped local generation or fresh enrollment. Complete volatile loss permanently closes that installation. Stable installations reopen only from a valid retained checkpoint.

No finite clock-skew assumption makes unknown logout conclusive. An issuer-ahead credential may remain capable of later admission. Preserve the reference's explicit Unconfirmed outcome and lost-state refusal.

Ordinary admission may be disabled while safe self-revocation remains available. Missing safety state must not report successful revocation. Authority refresh scheduling belongs to the host; Auth supplies validity rules, not another timer/executor.

The installed issuer fixture exercises an actual upgrade with no retained heap:
its post-upgrade hook clears the signature contribution and leaves the issuer
absent. Completion, preparation and revocation remain closed. This establishes
volatile issuer loss containment only. The receiver fixture now also checks actual
upgrade loss after known revocation or unknown denial: enrollment requests cannot
recreate missing safety state. An intact receiver accepts the same valid credential,
including an issuer-ahead proof after temporary denial expiry. Receiver/application
writes roll back together on a trap; ordinary invalid proofs retain their charge.
The fixture now fetches a single-key enrollment reply from an installation-bound
IC destination, preserving callback source provenance across the await. It checks
receiver/challenge/freshness/revision and key identity, retains terminal revocation,
and commits host entry/receiver metadata in one callback transaction. Callback
traps do not undo the earlier request submission. This enrollment case uses
one simulated subnet. The delegated issuer case uses an NNS and an application
subnet. Late/overlapping-reply integration checks remain
outstanding for the supported single-subnet Canic flow; the response freshness and
challenge-fencing requirements remain unchanged. Fixed fixture domain/grants and
deterministic challenges do not qualify the complete Canic registry, production
entropy/refresh scheduling, trusted recovery or application endpoint wiring.

## 13 Deletions, reuse and compatibility policy

| Candidate | Disposition |
| - | - |
| Stable-to-memory mini-ledger reconstruction | Replace with bounded operation facts and shared pure decisions |
| Parallel receiver orchestration and redundant record projection | Remove only after the common operation trace covers both backends |
| Full-store cloning, mirrors or scans introduced for convenience | Prohibited on ordinary calls |
| Duplicate canonical bytes, request hashes or browser codecs | One authoritative owner; retain independent vectors |
| Separate policy for Ed25519/certified or volatile/stable | Prohibited |
| Retired token/session flows and historical compatibility readers | Do not reintroduce |
| Historical verifier/signature helpers | Retain only capabilities required by current consumers |
| Historical custom commit/restore API | Retired by the authorized hard cut; preserve current host atomicity obligations |
| Release scripts, npm publication and deployment framework | Do not transplant into the implementation scaffold |
| Tests for uniquely required guarantees | Retain/re-express independently; delete only redundant coverage with a recorded mapping |

Reuse of a sound primitive is permitted with a named invariant, caller, dependency review and evidence. Copying an existing package is not a completed design milestone.

Current Wire and signed-byte expectations are explicit and independently tested. Historical parity is not required. Passing Wire checks does not establish storage compatibility; any future opening of retained backing requires separate admission and recovery evidence. The source hard cut authorizes no live-data reset or deletion.

Do not reuse the current schema identifiers for different records. Do not erase browser journals or issuer pending work to simplify the cut. Old production state remains owned by its existing host until an authorized transition is qualified.

## Consumer cutover

Before cutover, identify the exact issuer, receiver and browser versions, the
disposition of existing stable state and journals, and who retains pending
signing and logout evidence. Qualify authority refresh, rollback and application
permission checks with the consumer. A rollback must account for external
effects already dispatched. Any reset or conversion of live state requires
explicit authorization.

Use the [current qualification evidence](compatibility.md#current-evidence-by-boundary)
and [installed cost measurements](../development/installed-costs.md) when assessing
a deployment. Production resource ceilings require a matched workload and a
consumer decision. The [original recode acceptance plan](https://github.com/dragginzgame/ic-auth/blob/932e5695a5904802ccefdfd7aca23ceb76d40e56/docs/design/DESIGN.md#implementation-and-qualification)
records the historical sequence and measurements.
