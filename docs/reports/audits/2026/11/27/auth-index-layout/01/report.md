# Auth index layout and Wasm size

**Verdict — PASS WITH FINDINGS.** The most promising design groups device slots with their receiver account and uses a sorted list for each issuer account’s bounded logins. Large global indexes still provide logarithmic access. Separate expiry sets preserve the receiver’s session → replay → unknown-denial pruning priority.

## What to change

1. **Receiver account and slot indexes · MEDIUM.** Both use the issuer–subject pair. Give each account one row with its replay count and up to eight (slot, caller) entries. Admission resolves the device within this bounded row. Removing the last replay can release the account row only once its device slots are empty. Checkpoint reopen rebuilds the row from authoritative caller and replay records and must still reject duplicate slots. The account-grouped prototype saved 9,619 code bytes and reduced ordinary authorization by 58 instructions. It increased first admission by 1,042 instructions. Slot allocation policy matters at high population (below).
2. **Issuer login index · MEDIUM.** Each account has at most eight logins. Store them in an identity-sorted vector, use binary search for identity lookups and retain the existing bounded scans for browser and free-slot selection. Preserve identity ordering for checkpoint serialization and renewal digest traversal. The prototype emitted and read the existing map representation, bounded the decoded list to eight and rejected duplicate keys. Alone it saved 10,168 code bytes. Preparing an approved renewal increased by 63 instructions. Wrong-browser renewal increased by 202 instructions. The operations and renewals maps have independent lifetimes and different cardinality bounds.
3. **Receiver expiry key alignment · LOW.** The session and unknown-denial sets already share their concrete type. Encoding their principals as length-first, zero-padded 32-byte keys lets replay expiry use the same tree specialization while preserving deadline tie ordering. It saves 2,565 code bytes but adds 1,598 instructions to the eight-entry session-pruning measurement (+11.33%). Retain the typed expiry keys.
4. **Shared physical map types · LOW.** Using a common slot-shaped key and tagged caller/count value in two separate trees saved 11,498 code bytes. It adds a runtime variant invariant and expands each replay-count value to accommodate a principal. Eight-entry replay pruning rose by 1,138 instructions. Grouping by account expresses the domain relationship directly.
5. **Caller records · LOW.** Boxing caller records shrank the code section by 1,714 bytes and saved 195 instructions on ordinary authorization. It adds one allocation per retained record. Keep caller and replay records independently typed. They have different keys, payload sizes and retention rules. At the starting profile the replay budget alone is 80,000 rows. A shared inline value enum would size every value for its largest variant.

## Measured builds

All sizes below are bytes. Code is the payload of Wasm section 10, including its vector count and function bodies. Each delta uses the baseline from the same source directory. The checkout path affected total module bytes. The two baseline code sections had the same length.

| Build | Module | Δ module | Code | Δ code |
| --- | ---: | ---: | ---: | ---: |
| Receiver baseline | 1,940,766 | 0 | 1,513,689 | 0 |
| Box caller records | 1,939,223 | -1,543 | 1,511,975 | -1,714 |
| Align expiry keys | 1,936,598 | -4,168 | 1,511,124 | -2,565 |
| Align two map types | 1,927,486 | -13,280 | 1,502,191 | -11,498 |
| Align map and expiry types | 1,925,628 | -15,138 | 1,500,272 | -13,417 |
| Group slots and replay counts | 1,928,702 | -12,064 | 1,504,070 | -9,619 |
| Issuer and joined-build baseline | 1,940,826 | 0 | 1,513,689 | 0 |
| Bound issuer login list | 1,926,803 | -14,023 | 1,503,521 | -10,168 |
| Group accounts + bound issuer logins | 1,922,007 | -18,819 | 1,496,702 | -16,987 |
| Both with exact slot reservation | 1,921,844 | -18,982 | 1,496,687 | -17,002 |

## Costs and scale

The exact-reservation combined build used 19,870 instructions for ordinary authorization (−48), 2,572,588 for first Ed25519 admission (+1,024) and 16,975 for wrong-browser renewal (+202, the largest relative regression at 1.20%). The combined saving of 17,002 code bytes is 1.12% of this fixture’s baseline code section. Link-time effects mean per-owner savings cannot be added. A project canister that only selects the receiver needs its own final build to determine its saving.

The full receiver profile populated 65,536 distinct accounts with one device each, 20,000 active sessions and 80,000 replay rows. Three isolated native test processes per layout measured Linux private dirty memory growth from immediately before population to immediately before sealing. The baseline median was 92,564 KiB. Ordinary vector growth reached 99,404 KiB (+6,840 KiB). Reserving exactly one extra entry on new-slot insertion brought it to 93,536 KiB (+972 KiB). These are process measurements on x86-64 with allocator noise. They do not establish Wasm heap consumption. Exact reservation may reallocate on each new device, up to eight per account. That trade-off matters especially for accounts using all eight devices.

## Qualification and decision

Prefer the account-grouped receiver and bounded issuer login list for implementation trials. Stage them per owner. For a receiver-only consumer, price the extra per-account allocation on its actual module before adopting it. The next decision needs installed heap and instruction measurements at both sparse and eight-device occupancy, including device replacement, last-replay removal and checkpoint rebuild. Retain the globally indexed caller and replay maps and ordered expiry sets. The measurements support single-digit to low tens of kilobytes in code savings from these individual changes.

The exact-reservation build passed all 24 installed tests, including a mixed-version case that installed the baseline receiver/issuer fixture and upgraded to the candidate with session, logout, certified result and rollback checks. All other measured builds also passed 24 installed tests. The combined ordinary-reservation prototype passed the all-features Auth native suite. The full-capacity native checkpoint round trip was exercised for both reservation policies. Installed cost cases used populations up to 32 for the population/pruning comparison. Million-user throughput, full-population Wasm heap and final Toko Project linkage remain unmeasured.

## Measurement identity

Source commit `88a18f244d11aaa95b2df00be353bd30f7f45e03`. Snapshot 0.46.9 and its local documentation edits were pending in the working tree. Prototypes used isolated copies of the committed product, lockfiles and qualification sources. Linux x86-64, Rust 1.100.0, Cargo release profile defaults, target `wasm32-unknown-unknown`, no post-link optimizer. The fixture selects both stable owners, Ed25519 and certified verification. Every size row used the final uncompressed module produced by the same Cargo command within its comparison directory.

```sh
cargo build --locked --manifest-path qualification/Cargo.toml \
  -p ic-auth-host-fixture --lib --target wasm32-unknown-unknown --release
```

The installed harness selected each saved Wasm artifact explicitly, with PocketIC server 16.0.0, identical vectors and two test threads. Evidence includes hashes, all 64 matched instruction observations per build and the raw native memory samples. The structural review followed the pinned audit and Wasm measurement guidance. [Measurements](measurements.json) · [Audit method](https://github.com/dragginzgame/toko-tooling/blob/626da7cd9626cc2e152594862a2d82ea82ef51da/audits/README.md) · [Wasm measurement policy](https://github.com/dragginzgame/toko-tooling/blob/a716b501274678a8ebf163ef576bbb549e974acd/rules/engineering-details.md#wasm-optimization)
