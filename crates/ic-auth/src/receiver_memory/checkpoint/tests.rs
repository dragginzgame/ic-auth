use super::super::{EnrollmentBinding, MemoryConfig};
use super::{MAX_PAYLOAD, read_rows, validate_checkpoint_budget};
use crate::stable_upgrade::UpgradeError;
use ic_auth_protocol_types::{AudienceId, CanonicalId, Principal};

#[test]
fn row_chunks_require_the_exact_count_and_full_consumption() {
    // One declared row, then a Postcard sequence of (u8, u8) rows.
    for body in [&[0][..], &[2, 1, 2, 3, 4], &[1, 1], &[1, 1, 2, 3]] {
        let mut bytes = 1u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
        bytes.extend_from_slice(body);
        assert_eq!(
            read_rows::<u8, u8>(&mut bytes.as_slice(), 1),
            Err(UpgradeError::InvalidCheckpoint)
        );
    }
}

#[test]
fn checkpoint_budget_accounts_for_dormant_slots_and_chunk_framing() {
    let mut config = MemoryConfig::starting_profile(
        AudienceId {
            canonical_network_id: CanonicalId::from_bytes([1; 32]),
            application_id: CanonicalId::from_bytes([2; 32]),
        },
        EnrollmentBinding {
            receiver: Principal::from_slice(&[10]),
            authority: Principal::from_slice(&[11]),
        },
    );
    assert_eq!(validate_checkpoint_budget(config), Ok(()));

    // 125,064 caller entries require 489 chunks. 400,000 replays need 1,563.
    let overhead = 4096 + 125_064 * 256 + (489 + 1563) * 8;
    config.capacity.max_encoded_bytes = MAX_PAYLOAD - overhead;
    assert_eq!(validate_checkpoint_budget(config), Ok(()));
    config.capacity.max_encoded_bytes += 1;
    assert_eq!(
        validate_checkpoint_budget(config),
        Err(UpgradeError::Configuration)
    );
    config.capacity.max_encoded_bytes -= 1;
    config.login.max_retained_device_slots += 1;
    assert_eq!(
        validate_checkpoint_budget(config),
        Err(UpgradeError::Configuration)
    );
    config.capacity.max_encoded_bytes = 1;
    config.login.max_retained_device_slots = usize::MAX;
    assert_eq!(
        validate_checkpoint_budget(config),
        Err(UpgradeError::Configuration)
    );
}
