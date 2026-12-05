# Canonical claims boundary

`ic-auth::claims` implements v1 portable claims with bounded decode, structural
encode and streaming SHA-256. Passive claim fields,
audience bytes and role labels live in `ic-auth-protocol-types`. Principal identity
comes from published `ic-platform-types` 0.21.2 with default features disabled;
there is no local identity, cryptography, runtime or storage implementation.

This is newly written, source-informed code for the specified boundary. The
independently packed [252-byte vector and digest](../../crates/ic-auth/tests/fixtures/README.md#v1-claims)
pin the layout. One private field traversal feeds both encoding and hashing. A private
claims cursor owns checked slice reads. Neither is a public serialization or
storage framework.

| Preserved obligation | Evidence |
| --- | --- |
| Domain, mechanism and field order | Exact v1 bytes and digest, both mechanism tags and fingerprint coverage of semantic fields |
| Optional extension | Explicit absent and present tags, exact encoding for present empty, and independent signed vectors with a nonempty extension |
| Single current interpretation | Every truncated prefix, retired signed layouts, unknown tags, trailing bytes and malformed lengths refuse |
| Bounded allocation admission | Principal/label/count limits, entire-blob and remaining-grant byte caps, aggregate entry refusal before reading excess payload |
| Signed grant order | Duplicate/descending scope cases and duplicate role cases refuse without normalization |
| Fresh grant ceilings | All 1–16 role distributions with 32 total maximum-length scopes; 3,332-byte worst-case grant list; 33rd entry refused |
| Structural identity checks | Slots 0–7, nonzero generation, nonanonymous subject, empty/full-length principal cases and refusal order |
| Canonical representation | Accepted mutations of the independent fixture re-encode exactly; no alternate spelling is accepted |
| Authority separation | Invalid time windows and anonymous issuers remain structural input; no trusted context is manufactured |

The public byte ceiling remains 65,536, while the decoder bounds the remaining
grant payload to 4,096 before allocation. Valid fresh grants fit in at most
3,332 bytes. Every label is at most 64 bytes; count checks bound allocations to
16 grants and 32 aggregate scope entries. Per-role and aggregate scope limits
have separate owners even though both currently equal 32.

`ClaimsError` reports structural refusals during claims decoding. The Wire
envelope carries opaque claims bytes. Proof verification and authority checks
run after the receiver selects trusted context.

Run `make test-claims` for the signed layout and `make test-request` for unsigned
requests. See the [Wire boundary](wire-boundary.md) for independent frames and
Rust/browser interoperability.
