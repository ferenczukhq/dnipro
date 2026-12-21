//! Integration test: three members of a cluster, each a `GrpcNode` on a
//! local port with mutual TLS, as the `dnipro node` command runs them.

use std::time::{Duration, Instant};

use czuk_log::{Log, NodeId, Role};
use czuk_log_raft::grpc::GrpcNode;
use dnipro::Skeleton;
use dnipro::local::{CLUSTER, Certificates, Heartbeat, MEMBERS};

const WAIT: Duration = Duration::from_secs(20);

#[tokio::test(flavor = "multi_thread")]
async fn three_members_apply_the_same_commands() {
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

    let deadline = Instant::now() + WAIT;
    while !members
        .iter()
        .any(|member| member.log().status().role == Role::Primary)
    {
        assert!(Instant::now() < deadline, "no primary elected");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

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
