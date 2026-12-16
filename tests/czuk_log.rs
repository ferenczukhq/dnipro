//! Integration tests: the skeleton running on `czuk-log`'s in-memory
//! reference log, through the public contract only.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};

use czuk_log::{
    ConsensusTime, Log, MemoryLog, ProposeError, RequestNumber, Role, StateMachineVersion,
};
use dnipro::Skeleton;

/// Runs a future returned by `MemoryLog`, which is always ready.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("MemoryLog futures are always ready"),
    }
}

/// A log whose consensus time advances by 1 ms on every reading.
fn log() -> MemoryLog<Skeleton> {
    let now = Arc::new(AtomicU64::new(1_000_000));
    MemoryLog::with_clock(Skeleton::new(), move || {
        ConsensusTime::from_unix_nanos(now.fetch_add(1_000_000, Ordering::SeqCst))
    })
}

fn decode_response(response: &[u8]) -> (u64, u64) {
    let position = u64::from_be_bytes(response[..8].try_into().unwrap());
    let time = u64::from_be_bytes(response[8..16].try_into().unwrap());
    (position, time)
}

fn applied(log: &MemoryLog<Skeleton>) -> u64 {
    let bytes = block_on(log.read(Vec::new())).unwrap();
    u64::from_be_bytes(bytes.try_into().unwrap())
}

#[test]
fn commands_are_applied_in_log_order() {
    let log = log();
    let session = block_on(log.open_session()).unwrap();

    let mut last_time = 0;
    for request in 1..=3 {
        let committed =
            block_on(log.propose(session, RequestNumber::new(request), b"hello".to_vec())).unwrap();
        let (position, time) = decode_response(&committed.response);
        assert_eq!(position, committed.position.get());
        assert!(time > last_time, "consensus time must increase");
        last_time = time;
    }

    assert_eq!(applied(&log), 3);
    let status = log.status();
    assert_eq!(status.role, Role::Primary);
    assert_eq!(status.applied, status.committed);
}

#[test]
fn a_retried_request_is_applied_once() {
    let log = log();
    let session = block_on(log.open_session()).unwrap();

    let first = block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();
    let retry = block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();

    assert_eq!(retry, first, "a retry returns the original result");
    assert_eq!(applied(&log), 1);
}

#[test]
fn a_request_out_of_order_is_rejected() {
    let log = log();
    let session = block_on(log.open_session()).unwrap();

    let skipped = block_on(log.propose(session, RequestNumber::new(2), b"a".to_vec()));

    assert!(matches!(skipped, Err(ProposeError::Rejected(_))));
    assert_eq!(applied(&log), 0);
}

#[test]
fn sessions_are_independent() {
    let log = log();
    let first = block_on(log.open_session()).unwrap();
    let second = block_on(log.open_session()).unwrap();
    assert_ne!(first, second);

    let a = block_on(log.propose(first, RequestNumber::new(1), b"a".to_vec())).unwrap();
    let b = block_on(log.propose(second, RequestNumber::new(1), b"b".to_vec())).unwrap();

    assert!(b.position > a.position);
    assert_eq!(applied(&log), 2);
}

#[test]
fn state_machine_upgrades_are_coordinated_through_the_log() {
    let log = log();
    assert_eq!(
        log.status().state_machine_version,
        StateMachineVersion::new(1)
    );

    let at = block_on(log.propose_upgrade(StateMachineVersion::new(2))).unwrap();

    let status = log.status();
    assert_eq!(status.state_machine_version, StateMachineVersion::new(2));
    assert!(status.applied >= at);
    assert!(matches!(
        block_on(log.propose_upgrade(StateMachineVersion::new(1))),
        Err(ProposeError::Rejected(_))
    ));
}
