//! Read the issuer checkpoint written through IC Auth 0.57.5.
use super::{
    Account, BTreeMap, BTreeSet, Deserialize, Expiry, IssuerConfig, IssuerUsage, MemoryIssuer,
    Principal, UpgradeError, decode_exact,
};

#[derive(Deserialize)]
struct PreviousBucket {
    capacity: u32,
    available: u32,
    interval_ns: u64,
    refill_at_ns: u64,
    observed_at_ns: u64,
}

#[derive(Deserialize)]
struct Previous {
    config: IssuerConfig,
    // Trailing fields of the former inline IssuerConfig.
    burst: u32,
    interval: u64,
    accounts: BTreeMap<Principal, Account>,
    operation_expiry: BTreeSet<Expiry>,
    idle_logins: BTreeSet<Expiry>,
    usage: IssuerUsage,
    budget: PreviousBucket,
    observed: u64,
    epoch: u64,
    boot: u64,
    generation: u64,
    open: bool,
}

pub(super) fn decode(bytes: &[u8]) -> Result<(MemoryIssuer, [u8; 32]), UpgradeError> {
    let (old, digest): (Previous, [u8; 32]) = decode_exact(bytes)?;
    let b = old.budget;
    if old.burst == 0
        || old.interval == 0
        || b.capacity != old.burst
        || b.interval_ns != old.interval
        || b.available > b.capacity
        || b.refill_at_ns > b.observed_at_ns
        || b.observed_at_ns > old.observed
    {
        return Err(UpgradeError::InvalidCheckpoint);
    }
    Ok((
        MemoryIssuer {
            config: old.config,
            accounts: old.accounts,
            operation_expiry: old.operation_expiry,
            idle_logins: old.idle_logins,
            usage: old.usage,
            observed: old.observed,
            epoch: old.epoch,
            boot: old.boot,
            generation: old.generation,
            open: old.open,
        },
        digest,
    ))
}
