//! Running the skeleton on a local cluster.
//!
//! Helpers shared by the `dnipro` binary and the tests: certificates for a
//! cluster on one machine, a heartbeat that sends placeholder commands, and a
//! one-line summary of a member's status. They exist for development and
//! demonstration on one machine, not for production.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use czuk_log::{Log, MemberRole, ProposeError, RequestNumber, Role, SessionId, Status};
use czuk_log_raft::grpc::TlsConfig;
use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};

/// Name of the local cluster. Each member's certificate carries the DNS
/// name `node-<id>.local`.
pub const CLUSTER: &str = "local";

/// Number of members of the local cluster.
pub const MEMBERS: u64 = 3;

/// Certificates for a cluster on one machine, in PEM: a certificate
/// authority and, for each member, a certificate signed by it and the
/// certificate's private key.
pub struct Certificates {
    ca: String,
    members: Vec<(String, String)>,
}

impl Certificates {
    /// Creates a new certificate authority and certificates for members 1
    /// to `members` of `cluster`, named `node-<id>.<cluster>`.
    ///
    /// # Errors
    ///
    /// Returns [`rcgen::Error`] if a key or a certificate cannot be made.
    pub fn generate(cluster: &str, members: u64) -> Result<Self, rcgen::Error> {
        let ca_key = KeyPair::generate()?;
        let mut ca_params = CertificateParams::new(Vec::<String>::new())?;
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca = ca_params.self_signed(&ca_key)?.pem();
        let issuer = Issuer::new(ca_params, ca_key);
        let members = (1..=members)
            .map(|node| {
                let key = KeyPair::generate()?;
                let params = CertificateParams::new(vec![format!("node-{node}.{cluster}")])?;
                let certificate = params.signed_by(&key, &issuer)?;
                Ok((certificate.pem(), key.serialize_pem()))
            })
            .collect::<Result<_, rcgen::Error>>()?;
        Ok(Self { ca, members })
    }

    /// TLS configuration of member `node`, or `None` if there is no such
    /// member.
    pub fn member(&self, node: u64) -> Option<TlsConfig> {
        let index = usize::try_from(node.checked_sub(1)?).ok()?;
        let (certificate, key) = self.members.get(index)?;
        Some(TlsConfig::from_pem(
            self.ca.clone(),
            certificate.clone(),
            key.clone(),
        ))
    }

    /// Writes `ca.pem`, and `node-<id>.pem` and `node-<id>.key` for each
    /// member, into a new directory `dir`. Private keys are readable by
    /// their owner only.
    ///
    /// # Errors
    ///
    /// Returns [`io::Error`] if `dir` already exists or a file cannot be
    /// written.
    pub fn write(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir(dir)?;
        fs::write(dir.join("ca.pem"), &self.ca)?;
        for (node, (certificate, key)) in (1..).zip(&self.members) {
            fs::write(dir.join(format!("node-{node}.pem")), certificate)?;
            write_private(&dir.join(format!("node-{node}.key")), key)?;
        }
        Ok(())
    }

    /// Reads the TLS configuration of member `node` from a directory written
    /// by [`write`](Self::write).
    ///
    /// # Errors
    ///
    /// Returns [`io::Error`] if a file cannot be read.
    pub fn read_member(dir: &Path, node: u64) -> io::Result<TlsConfig> {
        Ok(TlsConfig::from_pem(
            fs::read(dir.join("ca.pem"))?,
            fs::read(dir.join(format!("node-{node}.pem")))?,
            fs::read(dir.join(format!("node-{node}.key")))?,
        ))
    }
}

fn write_private(path: &Path, contents: &str) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?.write_all(contents.as_bytes())
}

/// Sends placeholder commands, empty byte strings, through a log, one per
/// call, so that the cluster keeps committing and applying entries.
#[derive(Debug, Default)]
pub struct Heartbeat {
    session: Option<SessionId>,
    last_request: u64,
}

impl Heartbeat {
    /// Creates a heartbeat with no session yet.
    pub const fn new() -> Self {
        Self {
            session: None,
            last_request: 0,
        }
    }

    /// Sends the next placeholder command through `log`, opening a session
    /// first if there is none.
    ///
    /// A command that was rejected, or whose outcome is unknown, is sent
    /// again with the same request number on the next call. If the session
    /// is lost, the next call opens a new one.
    ///
    /// # Errors
    ///
    /// Returns the [`ProposeError`] of the session or the command.
    pub async fn beat<L: Log>(&mut self, log: &L) -> Result<(), ProposeError> {
        let session = match self.session {
            Some(session) => session,
            None => {
                let session = log.open_session().await?;
                self.session = Some(session);
                self.last_request = 0;
                session
            }
        };
        let request = RequestNumber::new(self.last_request + 1);
        match log.propose(session, request, Vec::new()).await {
            Ok(_) => {
                self.last_request += 1;
                Ok(())
            }
            Err(ProposeError::UnknownSession) => {
                self.session = None;
                Err(ProposeError::UnknownSession)
            }
            Err(error) => Err(error),
        }
    }
}

/// One-line summary of a member's status, for example
/// `node=1 role=primary epoch=1 primary=1 committed=21 applied=21 version=1
/// members=1:voter,2:voter,3:voter`.
pub fn status_line(status: &Status) -> String {
    let primary = status
        .primary
        .map_or_else(|| "-".to_string(), |node| node.get().to_string());
    let members = status
        .members
        .iter()
        .map(|(node, role)| format!("{}:{}", node.get(), member_role(*role)))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "node={} role={} epoch={} primary={} committed={} applied={} version={} members={}",
        status.node.get(),
        role(status.role),
        status.epoch.get(),
        primary,
        status.committed.get(),
        status.applied.get(),
        status.state_machine_version.get(),
        if members.is_empty() { "-" } else { &members },
    )
}

const fn role(role: Role) -> &'static str {
    match role {
        Role::Primary => "primary",
        Role::Voter => "voter",
        Role::Follower => "follower",
        Role::Unavailable => "unavailable",
        _ => "other",
    }
}

const fn member_role(role: MemberRole) -> &'static str {
    match role {
        MemberRole::Voter => "voter",
        MemberRole::Follower => "follower",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czuk_log::{Epoch, NodeId, Position, StateMachineVersion};

    #[test]
    fn status_line_lists_every_field() {
        let status = Status::new(
            NodeId::new(2),
            Role::Voter,
            Epoch::new(3),
            Some(NodeId::new(1)),
            Position::new(21),
            Position::new(20),
            StateMachineVersion::new(1),
        )
        .with_members(vec![
            (NodeId::new(1), MemberRole::Voter),
            (NodeId::new(2), MemberRole::Voter),
            (NodeId::new(3), MemberRole::Follower),
        ]);
        assert_eq!(
            status_line(&status),
            "node=2 role=voter epoch=3 primary=1 committed=21 applied=20 version=1 \
             members=1:voter,2:voter,3:follower"
        );
    }

    #[test]
    fn certificates_cover_each_member() {
        let certificates = Certificates::generate(CLUSTER, MEMBERS).unwrap();
        assert!(certificates.member(0).is_none());
        assert!(certificates.member(MEMBERS).is_some());
        assert!(certificates.member(MEMBERS + 1).is_none());
    }
}
