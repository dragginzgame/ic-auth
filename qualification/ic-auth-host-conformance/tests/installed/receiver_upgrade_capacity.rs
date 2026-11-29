//! Retained device slots across a stopped upgrade of the installed receiver.
use super::{enrollment, receiver, receiver_support, support, wasm};
use ic_auth_host_fixture::{
    enrollment::Scenario,
    receiver::{Capacity, Command, Outcome, Refusal, TIME_ORIGIN_NS},
};
use ic_host_process::{Input, Ownership, Policy, Stderr, Stream, run};
use ic_testkit::pocket_ic::CanisterId;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, process, sync::atomic::AtomicBool, time::Duration};

const ROWS: u32 = 10_000;
const SESSIONS: u32 = 32;

fn signed_vectors() -> BTreeMap<String, Vec<u8>> {
    let mut command = process::Command::new("node");
    command
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/ic-auth/tests/verify-memory-fixtures.mjs"
        ))
        .arg("--host-capacity");
    let mut vectors = Vec::new();
    let mut diagnostics = Vec::new();
    let report = run(
        &mut command,
        Policy {
            ownership: Ownership::Direct,
            input: Input::Null,
            stdout_bytes: 8 * 1024 * 1024,
            stderr: Stderr::Capture(16 * 1024),
            elapsed: Duration::from_secs(60),
        },
        &AtomicBool::new(false),
        |stream, bytes| {
            match stream {
                Stream::Stdout => vectors.extend_from_slice(bytes),
                Stream::Stderr => diagnostics.extend_from_slice(bytes),
            }
            Ok(())
        },
    );
    assert!(
        report.failure.is_none()
            && report.cleanup.is_empty()
            && report.status.is_some_and(|status| status.success()),
        "independent signing failed: {report:?}\n{}",
        String::from_utf8_lossy(&diagnostics)
    );
    let vectors = receiver::parse_vectors(&vectors);
    assert_eq!(vectors.len(), (ROWS as usize + 1) * 3);
    vectors
}

#[tokio::test]
#[ignore = "requires prepared build tools, Node and PocketIC 16.x"]
async fn protected_login_capacity_survives_upgrade() {
    let vectors = signed_vectors();
    let wasm = wasm();
    let wasm_digest = Sha256::digest(&wasm);
    let pic = support::server_builder()
        .with_application_subnet()
        .build_async()
        .await;
    let admin = CanisterId::anonymous();
    receiver::time(&pic, 0).await;
    let id = receiver_support::install(
        &pic,
        &wasm,
        Capacity {
            sessions: SESSIONS,
            replays: 64,
            bytes: 32_768,
            logins: ROWS,
            verification: 128,
            refill_ns: 1_000_000,
            ..Capacity::default()
        },
    )
    .await;
    receiver::time(&pic, 25).await;
    receiver_support::enroll(&pic, id, admin).await;

    // The independent credentials expire after 100 ms. The slot protection
    // extends for 100 seconds after each login starts.
    for first in (0..ROWS).step_by(SESSIONS as usize) {
        let batch_ms = 25_000 + 200 * u64::from(first / SESSIONS);
        let end = (first + SESSIONS).min(ROWS);
        for index in first..end {
            let name = format!("capacity-{index}");
            let caller = CanisterId::from_slice(&vectors[&format!("{name}-caller")]);
            let login = receiver::credential(&vectors, &name, false);
            let result = receiver::control(&pic, id, caller, &login).await.unwrap();
            assert_eq!(
                result,
                Ok(Outcome::Admitted(
                    false,
                    TIME_ORIGIN_NS + (batch_ms + 100) * 1_000_000
                )),
                "login {index}"
            );
        }
        receiver::time_ms(&pic, batch_ms + 200).await;
        let size = end - first;
        assert_eq!(
            receiver::control(&pic, id, admin, &Command::Prune(2 * SESSIONS))
                .await
                .unwrap(),
            Ok(Outcome::Pruned(size, size, 0, 0)),
            "batch {first}"
        );
    }

    receiver::time(&pic, 90).await;
    let full = receiver::observe(&pic, id).await;
    assert_eq!(full.logins, (u64::from(ROWS), 0));
    assert_eq!(full.usage, (0, 0, 0));
    let caller = CanisterId::from_slice(&vectors["overflow-caller"]);
    let overflow = receiver::credential(&vectors, "overflow", false);
    assert_eq!(
        receiver::control(&pic, id, caller, &overflow)
            .await
            .unwrap(),
        Err(Refusal::Capacity)
    );

    let before = pic.cycle_balance(id).await;
    pic.stop_canister(id, None).await.unwrap();
    pic.upgrade_canister(id, wasm, vec![], None).await.unwrap();
    pic.start_canister(id, None).await.unwrap();
    let cycles = before.checked_sub(pic.cycle_balance(id).await).unwrap();
    assert!(cycles > 0);
    enrollment::configure(&pic, id, admin, Scenario::Refresh)
        .await
        .unwrap();
    receiver_support::enroll(&pic, id, admin).await;
    let reopened = receiver::observe(&pic, id).await;
    assert_eq!(reopened.enrollment.map(|entry| entry.0), Some(2));
    assert_eq!(reopened.logins, full.logins);
    assert_eq!(reopened.usage, full.usage);
    assert!(reopened.checkpoint_bytes > 0);
    assert_eq!(
        receiver::control(&pic, id, caller, &overflow)
            .await
            .unwrap(),
        Err(Refusal::Capacity)
    );

    receiver::time(&pic, 124).await;
    assert_eq!(
        receiver::control(&pic, id, admin, &Command::Prune(1))
            .await
            .unwrap(),
        Ok(Outcome::Pruned(0, 0, 0, 0))
    );
    receiver::time(&pic, 126).await;
    assert_eq!(
        receiver::control(&pic, id, admin, &Command::Prune(1))
            .await
            .unwrap(),
        Ok(Outcome::Pruned(0, 0, 0, 1))
    );
    assert_eq!(
        receiver::observe(&pic, id).await.logins,
        (u64::from(ROWS - 1), 0)
    );
    assert_eq!(
        receiver::control(&pic, id, caller, &overflow)
            .await
            .unwrap(),
        Ok(Outcome::Admitted(false, TIME_ORIGIN_NS + 135_000_000_000))
    );
    let reclaimed = receiver::observe(&pic, id).await;
    assert_eq!(reclaimed.logins, full.logins);
    assert_eq!((reclaimed.usage.0, reclaimed.usage.1), (1, 1));
    println!(
        "{ROWS} retained logins: {} receiver checkpoint bytes, {cycles} PocketIC stop/upgrade/start cycles, Wasm SHA-256 {wasm_digest:02x?}",
        reopened.checkpoint_bytes
    );
    pic.drop().await;
}
