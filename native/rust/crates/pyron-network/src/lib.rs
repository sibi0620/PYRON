//! Non-blocking UDP LAN host, client, server discovery, and diagnostics for PYRON.

pub mod protocol;

pub use protocol::{decode_packet, encode_packet, NetMessage, MAX_PACKET_BYTES, PROTOCOL_VERSION};

use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{SocketAddr, UdpSocket};

use pyron_core::{PyronError, PyronResult};

/// Network diagnostic counters for profiling bandwidth and malformed packet drops.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetStats {
    pub packets_sent: u64,
    pub packets_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub malformed_dropped: u64,
}

#[derive(Debug, Clone)]
pub struct ConnectedPeer {
    pub player_id: u32,
    pub name: String,
    pub addr: SocketAddr,
}

/// Non-blocking UDP LAN host handling joins, discovery queries, state broadcasts, and ping/pong.
pub struct LanHost {
    socket: UdpSocket,
    session_name: String,
    max_players: u8,
    port: u16,
    next_player_id: u32,
    sequence: u32,
    peers: HashMap<SocketAddr, ConnectedPeer>,
    stats: NetStats,
}

impl LanHost {
    pub fn bind(addr: &str, session_name: impl Into<String>, max_players: u8) -> PyronResult<Self> {
        let socket = UdpSocket::bind(addr)
            .map_err(|e| PyronError::Internal(format!("failed to bind LAN host '{addr}': {e}")))?;
        socket
            .set_nonblocking(true)
            .map_err(|e| PyronError::Internal(format!("failed to set non-blocking: {e}")))?;
        let port = socket
            .local_addr()
            .map_err(|e| PyronError::Internal(format!("local_addr failed: {e}")))?
            .port();

        Ok(Self {
            socket,
            session_name: session_name.into(),
            max_players: max_players.max(1),
            port,
            next_player_id: 1,
            sequence: 0,
            peers: HashMap::new(),
            stats: NetStats::default(),
        })
    }

    pub fn local_addr(&self) -> PyronResult<SocketAddr> {
        self.socket
            .local_addr()
            .map_err(|e| PyronError::Internal(format!("local_addr failed: {e}")))
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn player_count(&self) -> usize {
        self.peers.len()
    }

    pub fn stats(&self) -> NetStats {
        self.stats
    }

    fn send_to(&mut self, addr: SocketAddr, msg: &NetMessage) -> PyronResult<()> {
        let seq = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        let bytes = encode_packet(seq, msg)?;
        let sent = self
            .socket
            .send_to(&bytes, addr)
            .map_err(|e| PyronError::Internal(format!("UDP send_to failed: {e}")))?;
        self.stats.packets_sent += 1;
        self.stats.bytes_sent += sent as u64;
        Ok(())
    }

    /// Processes all pending UDP packets without blocking; returns decoded `(addr, message)` events.
    pub fn poll(&mut self) -> Vec<(SocketAddr, NetMessage)> {
        let mut buf = [0u8; MAX_PACKET_BYTES];
        let mut events = Vec::new();

        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((len, src)) => {
                    self.stats.packets_received += 1;
                    self.stats.bytes_received += len as u64;
                    let Ok((_, msg)) = decode_packet(&buf[..len]) else {
                        self.stats.malformed_dropped += 1;
                        continue;
                    };

                    match &msg {
                        NetMessage::DiscoveryQuery => {
                            let resp = NetMessage::DiscoveryResponse {
                                session_name: self.session_name.clone(),
                                player_count: self.peers.len() as u8,
                                max_players: self.max_players,
                                port: self.port,
                            };
                            let _ = self.send_to(src, &resp);
                        }
                        NetMessage::JoinRequest { player_name } => {
                            if let Some(existing) = self.peers.get(&src) {
                                let pid = existing.player_id;
                                let _ =
                                    self.send_to(src, &NetMessage::JoinAccept { player_id: pid });
                            } else if self.peers.len() >= self.max_players as usize {
                                let _ = self.send_to(
                                    src,
                                    &NetMessage::JoinReject {
                                        reason: "session full".into(),
                                    },
                                );
                            } else {
                                let pid = self.next_player_id;
                                self.next_player_id += 1;
                                self.peers.insert(
                                    src,
                                    ConnectedPeer {
                                        player_id: pid,
                                        name: player_name.clone(),
                                        addr: src,
                                    },
                                );
                                let _ =
                                    self.send_to(src, &NetMessage::JoinAccept { player_id: pid });
                            }
                        }
                        NetMessage::Leave { .. } => {
                            self.peers.remove(&src);
                        }
                        NetMessage::Ping { nonce } => {
                            let _ = self.send_to(src, &NetMessage::Pong { nonce: *nonce });
                        }
                        _ => {}
                    }

                    events.push((src, msg));
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }

        events
    }
}

/// Non-blocking UDP LAN client.
pub struct LanClient {
    socket: UdpSocket,
    sequence: u32,
    stats: NetStats,
}

impl LanClient {
    pub fn new() -> PyronResult<Self> {
        let socket = UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| PyronError::Internal(format!("failed to bind LAN client: {e}")))?;
        socket
            .set_nonblocking(true)
            .map_err(|e| PyronError::Internal(format!("failed to set non-blocking: {e}")))?;
        Ok(Self {
            socket,
            sequence: 0,
            stats: NetStats::default(),
        })
    }

    pub fn stats(&self) -> NetStats {
        self.stats
    }

    pub fn send(&mut self, addr: &str, msg: &NetMessage) -> PyronResult<()> {
        let target: SocketAddr = addr
            .parse()
            .map_err(|e| PyronError::InvalidArgument(format!("invalid address '{addr}': {e}")))?;
        let seq = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        let bytes = encode_packet(seq, msg)?;
        let sent = self
            .socket
            .send_to(&bytes, target)
            .map_err(|e| PyronError::Internal(format!("UDP send_to failed: {e}")))?;
        self.stats.packets_sent += 1;
        self.stats.bytes_sent += sent as u64;
        Ok(())
    }

    pub fn poll(&mut self) -> Vec<(SocketAddr, NetMessage)> {
        let mut buf = [0u8; MAX_PACKET_BYTES];
        let mut events = Vec::new();
        loop {
            match self.socket.recv_from(&mut buf) {
                Ok((len, src)) => {
                    self.stats.packets_received += 1;
                    self.stats.bytes_received += len as u64;
                    if let Ok((_, msg)) = decode_packet(&buf[..len]) {
                        events.push((src, msg));
                    } else {
                        self.stats.malformed_dropped += 1;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn loopback_join_discovery_state_ping_and_full_reject() {
        let mut host = LanHost::bind("127.0.0.1:0", "PYRON Test LAN", 1).unwrap();
        let addr = host.local_addr().unwrap().to_string();

        let mut c1 = LanClient::new().unwrap();
        let mut c2 = LanClient::new().unwrap();

        c1.send(&addr, &NetMessage::DiscoveryQuery).unwrap();
        thread::sleep(Duration::from_millis(20));
        let _ = host.poll();
        thread::sleep(Duration::from_millis(20));
        let disc = c1.poll();
        assert!(disc.iter().any(|(_, m)| matches!(
            m,
            NetMessage::DiscoveryResponse { session_name, max_players: 1, .. }
            if session_name == "PYRON Test LAN"
        )));

        c1.send(
            &addr,
            &NetMessage::JoinRequest {
                player_name: "Alice".into(),
            },
        )
        .unwrap();
        thread::sleep(Duration::from_millis(20));
        let _ = host.poll();
        thread::sleep(Duration::from_millis(20));
        let c1_events = c1.poll();
        assert!(c1_events
            .iter()
            .any(|(_, m)| matches!(m, NetMessage::JoinAccept { player_id: 1 })));
        assert_eq!(host.player_count(), 1);

        // Second client rejected because max_players=1
        c2.send(
            &addr,
            &NetMessage::JoinRequest {
                player_name: "Bob".into(),
            },
        )
        .unwrap();
        thread::sleep(Duration::from_millis(20));
        let _ = host.poll();
        thread::sleep(Duration::from_millis(20));
        let c2_events = c2.poll();
        assert!(c2_events
            .iter()
            .any(|(_, m)| matches!(m, NetMessage::JoinReject { .. })));

        // Ping / Pong
        c1.send(&addr, &NetMessage::Ping { nonce: 12345 }).unwrap();
        thread::sleep(Duration::from_millis(20));
        let _ = host.poll();
        thread::sleep(Duration::from_millis(20));
        assert!(c1
            .poll()
            .iter()
            .any(|(_, m)| matches!(m, NetMessage::Pong { nonce: 12345 })));
    }
}
