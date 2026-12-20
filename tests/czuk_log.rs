//! Integration tests: the skeleton running on `czuk-log`'s in-memory
//! reference log, through the public contract only.

use std::future::Future;
use std::num::NonZeroUsize;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use czuk_log::{
    ConsensusTime, Log, MemoryLog, ProposeError, RequestNumber, RestoreError, Role, SessionPolicy,
    StateMachineVersion,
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

/// A clock that starts at `start_nanos` and advances by 1 ms on every reading.
fn ticking_clock(start_nanos: u64) -> impl Fn() -> ConsensusTime + Send + Sync + 'static {
    let now = AtomicU64::new(start_nanos);
    move || ConsensusTime::from_unix_nanos(now.fetch_add(1_000_000, Ordering::SeqCst))
}

/// A log whose consensus time advances by 1 ms on every reading.
fn log() -> MemoryLog<Skeleton> {
    MemoryLog::with_clock(Skeleton::new(), ticking_clock(1_000_000))
}

/// Restores a log from a snapshot, with a clock that resumes one second
/// after the original log's clock started.
fn restore(snapshot: &[u8]) -> Result<MemoryLog<Skeleton>, RestoreError> {
    MemoryLog::builder(Skeleton::new())
        .clock(ticking_clock(1_000_000_000))
        .restore(snapshot)
}

/// A consensus-time clock that moves only when a test advances it.
struct ManualClock(Arc<AtomicU64>);

impl ManualClock {
    fn advance(&self, by: Duration) {
        let nanos = u64::try_from(by.as_nanos()).unwrap();
        self.0.fetch_add(nanos, Ordering::SeqCst);
    }
}

/// A log with the given session policy and a clock the test controls.
fn log_with_policy(policy: SessionPolicy) -> (MemoryLog<Skeleton>, ManualClock) {
    let now = Arc::new(AtomicU64::new(1_000_000));
    let clock = ManualClock(Arc::clone(&now));
    let log = MemoryLog::builder(Skeleton::new())
        .clock(move || ConsensusTime::from_unix_nanos(now.load(Ordering::SeqCst)))
        .session_policy(policy)
        .build();
    (log, clock)
}

const IDLE_TIMEOUT: Duration = Duration::from_secs(10);
const MILLISECOND: Duration = Duration::from_millis(1);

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
    assert!(
        matches!(
            block_on(log.propose_upgrade(StateMachineVersion::new(3))),
            Err(ProposeError::Rejected(_))
        ),
        "version 3 is outside the skeleton's supported versions"
    );
    assert_eq!(
        log.status().state_machine_version,
        StateMachineVersion::new(2)
    );
}

#[test]
fn an_idle_session_expires() {
    let policy = SessionPolicy::new(IDLE_TIMEOUT, SessionPolicy::DEFAULT_MAX_SESSIONS);
    let (log, clock) = log_with_policy(policy);
    let idle = block_on(log.open_session()).unwrap();
    clock.advance(MILLISECOND);
    let active = block_on(log.open_session()).unwrap();

    clock.advance(Duration::from_secs(6));
    block_on(log.propose(active, RequestNumber::new(1), b"a".to_vec())).unwrap();
    clock.advance(Duration::from_secs(5));

    assert_eq!(
        block_on(log.propose(idle, RequestNumber::new(1), b"b".to_vec())),
        Err(ProposeError::UnknownSession),
        "idle for 11 s with a 10 s timeout"
    );
    block_on(log.propose(active, RequestNumber::new(2), b"c".to_vec()))
        .expect("active 5 s ago, so still open");
    assert_eq!(applied(&log), 2);
}

#[test]
fn a_full_session_table_evicts_the_least_recently_active_session() {
    let policy = SessionPolicy::new(
        SessionPolicy::DEFAULT_IDLE_TIMEOUT,
        NonZeroUsize::new(2).unwrap(),
    );
    let (log, clock) = log_with_policy(policy);
    let first = block_on(log.open_session()).unwrap();
    clock.advance(MILLISECOND);
    let second = block_on(log.open_session()).unwrap();
    clock.advance(MILLISECOND);
    block_on(log.propose(first, RequestNumber::new(1), b"a".to_vec())).unwrap();
    clock.advance(MILLISECOND);

    let third = block_on(log.open_session()).unwrap();

    assert_eq!(
        block_on(log.propose(second, RequestNumber::new(1), b"b".to_vec())),
        Err(ProposeError::UnknownSession),
        "the second session was opened after the first, but used least recently"
    );
    block_on(log.propose(first, RequestNumber::new(2), b"c".to_vec())).unwrap();
    block_on(log.propose(third, RequestNumber::new(1), b"d".to_vec())).unwrap();
    assert_eq!(applied(&log), 3);
}

#[test]
fn a_retry_does_not_keep_a_session_alive() {
    let policy = SessionPolicy::new(IDLE_TIMEOUT, SessionPolicy::DEFAULT_MAX_SESSIONS);
    let (log, clock) = log_with_policy(policy);
    let session = block_on(log.open_session()).unwrap();
    clock.advance(MILLISECOND);
    let first = block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();

    clock.advance(Duration::from_secs(9));
    let retry = block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();
    assert_eq!(retry, first, "a retry returns the original result");
    clock.advance(Duration::from_secs(2));

    assert_eq!(
        block_on(log.propose(session, RequestNumber::new(2), b"b".to_vec())),
        Err(ProposeError::UnknownSession),
        "11 s after the last new request, even with a retry 2 s ago"
    );
    assert_eq!(applied(&log), 1);
}

#[test]
fn a_snapshot_restores_state_and_sessions() {
    let log = log();
    let session = block_on(log.open_session()).unwrap();
    block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();
    let second = block_on(log.propose(session, RequestNumber::new(2), b"b".to_vec())).unwrap();
    let snapshot = log.snapshot().unwrap();

    let restored = restore(&snapshot).unwrap();

    assert_eq!(applied(&restored), 2);
    let retry = block_on(restored.propose(session, RequestNumber::new(2), b"b".to_vec())).unwrap();
    assert_eq!(
        retry, second,
        "a retry returns the result stored before the snapshot"
    );
    let third = block_on(restored.propose(session, RequestNumber::new(3), b"c".to_vec())).unwrap();
    assert_eq!(third.position.get(), second.position.get() + 1);
    assert_eq!(applied(&restored), 3);
}

#[test]
fn a_corrupted_snapshot_is_rejected() {
    let log = log();
    let session = block_on(log.open_session()).unwrap();
    block_on(log.propose(session, RequestNumber::new(1), b"a".to_vec())).unwrap();
    let mut snapshot = log.snapshot().unwrap();

    let last = snapshot.len() - 1;
    snapshot[last] ^= 0x01;

    assert!(restore(&snapshot).is_err());
}
