use super::super::{RenewalProgress, tests::completed_login};
use super::{CHECKPOINT_DOMAIN, SavedRef, StableIssuer};
use crate::stable_upgrade::{Checkpoint, UpgradeError};
use ic_auth_protocol_types::Principal;
use ic_storage::{StableKey, VectorMemory, testing::fixture_runtime};

#[test]
fn lowered_sequence_refuses_even_after_its_operation_has_been_pruned() {
    let mut issuer = completed_login();
    issuer.prune(50, 32).unwrap();
    assert_eq!(issuer.usage().operations, 0);
    let account = Principal::from_slice(&[2]);
    let id = (1, [2; 32]);
    let login = issuer
        .accounts
        .get_mut(&account)
        .unwrap()
        .logins
        .get_mut(&id)
        .unwrap();
    login.renewal = RenewalProgress::Completed(1);
    let commitment = issuer.renewal_digest();
    issuer
        .accounts
        .get_mut(&account)
        .unwrap()
        .logins
        .get_mut(&id)
        .unwrap()
        .renewal = RenewalProgress::Completed(0);
    let key = "auth.issuer.v1";
    let runtime = fixture_runtime(
        VectorMemory::default(),
        "auth",
        "auth.",
        &[key],
        Default::default(),
    )
    .unwrap();
    let key = StableKey::parse(key).unwrap();
    let lease = || runtime.open_memory(&key).unwrap();
    let mut cell = Checkpoint::<_>::create(lease()).unwrap();
    cell.save(CHECKPOINT_DOMAIN, 10, &(SavedRef(&issuer), commitment))
        .unwrap();
    drop(cell);
    assert!(matches!(
        StableIssuer::reopen(lease(), issuer.config, 51, 11),
        Err(UpgradeError::InvalidCheckpoint)
    ));
}
