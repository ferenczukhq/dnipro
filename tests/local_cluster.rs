//! Integration tests: three members of a cluster, each a `GrpcNode` on a
//! local port with mutual TLS, as the `dnipro node` command runs them.

use std::time::{Duration, Instant};

use czuk_log::{Log, NodeId, ProposeError, Role};
use czuk_log_raft::grpc::GrpcNode;
use dnipro::Skeleton;
use dnipro::local::{CLUSTER, Certificates, Heartbeat, MEMBERS};

const WAIT: Duration = Duration::from_secs(20);

/// Starts the three members on ports chosen by the system, forms the
/// cluster and waits until one of them is the primary.
async fn start_cluster(deadline: Instant) -> Vec<GrpcNode<Skeleton>> {
    let certificates = Certificates::generate(CLUSTER, MEMBERS).unwrap();
    let mut members = Vec::new();
    for node in 1..=MEMBERS {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let member = GrpcNode::builder(NodeId::new(node), Skeleton::new())
            .cluster(CLUSTER)
            .listener(listener)
            .tls(certificates.member(node).unwrap())
            .start()
            .await
            .unwrap();
        members.push(member);
    }
    let addresses: Vec<_> = (1..)
        .zip(&members)
        .map(|(node, member)| (NodeId::new(node), member.local_addr().to_string()))
        .collect();
    members[0].initialize(addresses).await.unwrap();
    while !members
        .iter()
        .any(|member| member.log().status().role == Role::Primary)
    {
        assert!(Instant::now() < deadline, "no primary elected");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    members
}

#[tokio::test(flavor = "multi_thread")]
async fn three_members_apply_the_same_commands() {
    let deadline = Instant::now() + WAIT;
    let members = start_cluster(deadline).await;

    // Commands sent through member 2 reach the primary, wherever it is.
    let mut heartbeat = Heartbeat::new();
    let mut committed = 0;
    while committed < 3 {
        assert!(Instant::now() < deadline, "commands not committed");
        if heartbeat.beat(members[1].log()).await.is_ok() {
            committed += 1;
        }
    }

    for member in &members {
        let applied = member.log().read(Vec::new()).await.unwrap();
        assert_eq!(
            applied,
            3u64.to_be_bytes(),
            "member {}",
            member.local_addr()
        );
    }
    for member in members {
        member.shutdown().await.unwrap();
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_member_without_a_quorum_is_unavailable() {
    let deadline = Instant::now() + WAIT;
    let mut members = start_cluster(deadline).await;
    let mut heartbeat = Heartbeat::new();
    while heartbeat.beat(members[2].log()).await.is_err() {
        assert!(Instant::now() < deadline, "command not committed");
    }

    // Stop members 1 and 2: member 3 alone is not a majority of three.
    let survivor = members.pop().unwrap();
    for member in members {
        member.shutdown().await.unwrap();
    }

    loop {
        let status = survivor.log().status();
        if status.role == Role::Unavailable && status.primary.is_none() {
            break;
        }
        assert!(Instant::now() < deadline, "still reported as {status:?}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(matches!(
        heartbeat.beat(survivor.log()).await,
        Err(ProposeError::Rejected(_))
    ));
    survivor.shutdown().await.unwrap();
}
