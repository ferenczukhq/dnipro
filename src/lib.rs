//! Skeleton of Dnipro, the open-source money-movement flows specified in
//! this repository.
//!
//! # Status
//!
//! This crate has **no money-movement functionality**. It holds a placeholder state
//! machine, [`Skeleton`], that runs on `czuk-log`, the replicated log of the
//! [Ferenczuk platform](https://github.com/ferenczukhq/platform). Integration
//! tests exercise it against the log's reference implementation, so that the
//! product and the platform evolve together from the start. Product
//! implementation will begin once Ferenczuk's U.S. practice is operating.
//!
//! The `dnipro` command runs the skeleton on a local three-member cluster,
//! in one process or in three, with the helpers in [`local`].

use std::ops::RangeInclusive;

use czuk_log::{ApplyContext, RestoreError, StateMachine, StateMachineVersion};

pub mod local;

/// Placeholder state machine.
///
/// It does not interpret commands. It counts the commands applied to it and
/// answers each one with the log position and consensus time it received, so
/// that tests can observe what `czuk-log` delivers.
///
/// # Encoding
///
/// | Message | Encoding |
/// |---|---|
/// | Command | any bytes, ignored |
/// | Response to a command | position (8 bytes) followed by consensus time in nanoseconds (8 bytes) |
/// | Query | any bytes, ignored |
/// | Response to a query | number of commands applied (8 bytes) |
/// | Snapshot | number of commands applied (8 bytes) |
///
/// All integers are big-endian.
///
/// # Versions
///
/// The skeleton supports state machine versions 1 and 2 and applies the same
/// rules in both. Version 2 exists so that tests can exercise upgrades
/// coordinated through the log.
#[derive(Debug, Default)]
pub struct Skeleton {
    applied: u64,
}

impl Skeleton {
    /// Creates a skeleton with no commands applied.
    pub const fn new() -> Self {
        Self { applied: 0 }
    }

    /// Number of commands applied so far.
    pub const fn applied(&self) -> u64 {
        self.applied
    }
}

impl StateMachine for Skeleton {
    fn apply(&mut self, ctx: &ApplyContext, _command: &[u8]) -> Vec<u8> {
        self.applied += 1;
        let mut response = Vec::with_capacity(16);
        response.extend_from_slice(&ctx.position().get().to_be_bytes());
        response.extend_from_slice(&ctx.consensus_time().as_unix_nanos().to_be_bytes());
        response
    }

    fn query(&self, _query: &[u8]) -> Vec<u8> {
        self.applied.to_be_bytes().to_vec()
    }

    fn snapshot(&self) -> Vec<u8> {
        self.applied.to_be_bytes().to_vec()
    }

    fn restore(&mut self, snapshot: &[u8]) -> Result<(), RestoreError> {
        let bytes: [u8; 8] = snapshot
            .try_into()
            .map_err(|_| RestoreError::new("snapshot must be 8 bytes"))?;
        self.applied = u64::from_be_bytes(bytes);
        Ok(())
    }

    fn supported_versions(&self) -> RangeInclusive<StateMachineVersion> {
        StateMachineVersion::new(1)..=StateMachineVersion::new(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czuk_log::{ConsensusTime, Position, StateMachineVersion};

    #[test]
    fn snapshot_round_trips() {
        let ctx = ApplyContext::new(
            Position::new(7),
            ConsensusTime::from_unix_nanos(42),
            StateMachineVersion::new(1),
        );
        let mut skeleton = Skeleton::new();
        let response = skeleton.apply(&ctx, b"ignored");
        assert_eq!(response[..8], 7u64.to_be_bytes());
        assert_eq!(response[8..], 42u64.to_be_bytes());

        let mut restored = Skeleton::new();
        restored.restore(&skeleton.snapshot()).unwrap();
        assert_eq!(restored.applied(), 1);
        assert_eq!(restored.query(&[]), skeleton.query(&[]));
    }

    #[test]
    fn a_malformed_snapshot_is_rejected() {
        assert!(Skeleton::new().restore(b"short").is_err());
    }
}
