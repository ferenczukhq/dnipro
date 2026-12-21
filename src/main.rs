//! The `dnipro` command: runs the Dnipro skeleton on a local cluster, so
//! that the skeleton and the platform can be watched working together.
//!
//! ```text
//! dnipro local                        three members in this process
//! dnipro certs                        certificates for the three-process cluster
//! dnipro node <1|2|3> [--initialize]  one member of the three-process cluster
//! ```
//!
//! Every two seconds the command sends a placeholder command, an empty byte
//! string, and prints the status of each member it runs. Ctrl+C stops it.
//! Members keep their log in memory: a member that stops loses it and cannot
//! rejoin its cluster.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::pin::pin;
use std::process::ExitCode;
use std::time::Duration;

use czuk_log::{Log, NodeId};
use czuk_log_raft::LocalCluster;
use czuk_log_raft::grpc::GrpcNode;
use dnipro::Skeleton;
use dnipro::local::{self, Certificates, Heartbeat};

const USAGE: &str = "\
usage:
  dnipro local                        run the three members in this process
  dnipro certs                        create certificates in ./local-cluster
  dnipro node <1|2|3> [--initialize]  run one member; pass --initialize to one only";

/// Directory, relative to the working directory, with the certificates of
/// the three-process cluster.
const CERTIFICATES: &str = "local-cluster";

/// Member `n` of the three-process cluster listens on `127.0.0.1` at port
/// `BASE_PORT + n`.
const BASE_PORT: u16 = 7300;

/// Time between placeholder commands and status lines.
const INTERVAL: Duration = Duration::from_secs(2);

enum Command {
    Local,
    Certs,
    Node { node: u64, initialize: bool },
}

fn parse(args: &[String]) -> Option<Command> {
    match args {
        [command] if command == "local" => Some(Command::Local),
        [command] if command == "certs" => Some(Command::Certs),
        [command, node] if command == "node" => member(node, false),
        [command, node, flag] if command == "node" && flag == "--initialize" => member(node, true),
        _ => None,
    }
}

fn member(node: &str, initialize: bool) -> Option<Command> {
    let node = node
        .parse()
        .ok()
        .filter(|node| (1..=local::MEMBERS).contains(node))?;
    Some(Command::Node { node, initialize })
}

fn address(node: u64) -> SocketAddr {
    let offset = u16::try_from(node).expect("member numbers are small");
    SocketAddr::from((Ipv4Addr::LOCALHOST, BASE_PORT + offset))
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = match command {
        Command::Local => run_local().await,
        Command::Certs => certs(),
        Command::Node { node, initialize } => run_node(node, initialize).await,
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run_local() -> Result<(), String> {
    let cluster = LocalCluster::<Skeleton>::builder()
        .start(|_| Skeleton::new())
        .await
        .map_err(|error| format!("cannot start the local cluster: {error}"))?;
    println!(
        "local cluster of {} members running in this process; Ctrl+C stops it",
        local::MEMBERS
    );
    let mut heartbeat = Heartbeat::new();
    let mut ticks = tokio::time::interval(INTERVAL);
    let mut stop = pin!(tokio::signal::ctrl_c());
    let mut turn = 0;
    loop {
        tokio::select! {
            _ = ticks.tick() => {
                // Each placeholder command goes through the next member in
                // turn; members that are not the primary forward it.
                let members: Vec<_> = cluster.members().collect();
                if let Some(member) = members.get(turn % members.len())
                    && let Err(error) = heartbeat.beat(*member).await
                {
                    println!("placeholder command not committed: {error}");
                }
                turn += 1;
                print_cluster(&cluster);
            }
            _ = &mut stop => break,
        }
    }
    print_cluster(&cluster);
    println!("local cluster stopped");
    Ok(())
}

fn print_cluster(cluster: &LocalCluster<Skeleton>) {
    for member in cluster.members() {
        println!("{}", local::status_line(&member.status()));
    }
    println!();
}

fn certs() -> Result<(), String> {
    if Path::new(CERTIFICATES).exists() {
        return Err(format!(
            "{CERTIFICATES}/ already exists, so the certificates are already there; \
             delete it to create new ones"
        ));
    }
    Certificates::generate(local::CLUSTER, local::MEMBERS)
        .map_err(|error| format!("cannot create certificates: {error}"))?
        .write(Path::new(CERTIFICATES))
        .map_err(|error| format!("cannot write {CERTIFICATES}/: {error}"))?;
    println!(
        "certificates for members 1 to {} of cluster '{}' written to {CERTIFICATES}/",
        local::MEMBERS,
        local::CLUSTER
    );
    Ok(())
}

async fn run_node(node: u64, initialize: bool) -> Result<(), String> {
    let tls = Certificates::read_member(Path::new(CERTIFICATES), node).map_err(|error| {
        format!("cannot read certificates in {CERTIFICATES}/ ({error}); run `dnipro certs` first")
    })?;
    let member = GrpcNode::builder(NodeId::new(node), Skeleton::new())
        .cluster(local::CLUSTER)
        .listen(address(node))
        .tls(tls)
        .start()
        .await
        .map_err(|error| format!("cannot start member {node}: {error}"))?;
    println!(
        "member {node} listening on {}; Ctrl+C stops it",
        member.local_addr()
    );
    if initialize {
        let members =
            (1..=local::MEMBERS).map(|node| (NodeId::new(node), address(node).to_string()));
        member
            .initialize(members)
            .await
            .map_err(|error| format!("cannot form the cluster: {error}"))?;
        println!("cluster formed with members 1 to {}", local::MEMBERS);
    }
    let mut heartbeat = Heartbeat::new();
    let mut ticks = tokio::time::interval(INTERVAL);
    let mut stop = pin!(tokio::signal::ctrl_c());
    loop {
        tokio::select! {
            _ = ticks.tick() => {
                if let Err(error) = heartbeat.beat(member.log()).await {
                    println!("placeholder command not committed: {error}");
                }
                println!("{}", local::status_line(&member.log().status()));
            }
            _ = &mut stop => break,
        }
    }
    println!("{}", local::status_line(&member.log().status()));
    member
        .shutdown()
        .await
        .map_err(|error| format!("cannot stop member {node}: {error}"))?;
    println!("member {node} stopped; its log was kept in memory, so it cannot rejoin this cluster");
    Ok(())
}
