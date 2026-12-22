//! Versioned binary packet protocol with strict bounds checking for untrusted UDP input.

use pyron_core::{PyronError, PyronResult};

pub const PROTOCOL_MAGIC: &[u8; 4] = b"PYRN";
pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_PACKET_BYTES: usize = 1200;
const MAX_STRING_BYTES: usize = 128;

#[derive(Debug, Clone, PartialEq)]
pub enum NetMessage {
    JoinRequest {
        player_name: String,
    },
    JoinAccept {
        player_id: u32,
    },
    JoinReject {
        reason: String,
    },
    Leave {
        player_id: u32,
    },
    PlayerState {
        player_id: u32,
        x: f32,
        y: f32,
    },
    DiscoveryQuery,
    DiscoveryResponse {
        session_name: String,
        player_count: u8,
        max_players: u8,
        port: u16,
    },
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
}

fn write_str(buf: &mut Vec<u8>, s: &str) -> PyronResult<()> {
    let bytes = s.as_bytes();
    if bytes.len() > MAX_STRING_BYTES {
        return Err(PyronError::InvalidArgument(format!(
            "string length {} exceeds max {MAX_STRING_BYTES}",
            bytes.len()
        )));
    }
    buf.push(bytes.len() as u8);
    buf.extend_from_slice(bytes);
    Ok(())
}

fn read_str(data: &[u8], cursor: &mut usize) -> PyronResult<String> {
    let len = *data
        .get(*cursor)
        .ok_or_else(|| PyronError::InvalidArgument("truncated string length".into()))?
        as usize;
    *cursor += 1;
    if len > MAX_STRING_BYTES || *cursor + len > data.len() {
        return Err(PyronError::InvalidArgument("invalid string bounds".into()));
    }
    let slice = &data[*cursor..*cursor + len];
    *cursor += len;
    std::str::from_utf8(slice)
        .map(str::to_string)
        .map_err(|_| PyronError::InvalidArgument("invalid UTF-8 in packet".into()))
}

fn read_u16(data: &[u8], cursor: &mut usize) -> PyronResult<u16> {
    if *cursor + 2 > data.len() {
        return Err(PyronError::InvalidArgument("truncated u16".into()));
    }
    let val = u16::from_le_bytes([data[*cursor], data[*cursor + 1]]);
    *cursor += 2;
    Ok(val)
}

fn read_u32(data: &[u8], cursor: &mut usize) -> PyronResult<u32> {
    if *cursor + 4 > data.len() {
        return Err(PyronError::InvalidArgument("truncated u32".into()));
    }
    let val = u32::from_le_bytes([
        data[*cursor],
        data[*cursor + 1],
        data[*cursor + 2],
        data[*cursor + 3],
    ]);
    *cursor += 4;
    Ok(val)
}

fn read_u64(data: &[u8], cursor: &mut usize) -> PyronResult<u64> {
    if *cursor + 8 > data.len() {
        return Err(PyronError::InvalidArgument("truncated u64".into()));
    }
    let mut b = [0u8; 8];
    b.copy_from_slice(&data[*cursor..*cursor + 8]);
    *cursor += 8;
    Ok(u64::from_le_bytes(b))
}

fn read_f32(data: &[u8], cursor: &mut usize) -> PyronResult<f32> {
    let bits = read_u32(data, cursor)?;
    let val = f32::from_bits(bits);
    if !val.is_finite() {
        return Err(PyronError::InvalidArgument(
            "non-finite float in packet".into(),
        ));
    }
    Ok(val)
}

/// Encodes `(sequence, message)` into a bounded binary packet.
pub fn encode_packet(sequence: u32, msg: &NetMessage) -> PyronResult<Vec<u8>> {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(PROTOCOL_MAGIC);
    buf.extend_from_slice(&PROTOCOL_VERSION.to_le_bytes());
    buf.extend_from_slice(&sequence.to_le_bytes());

    match msg {
        NetMessage::JoinRequest { player_name } => {
            buf.push(1);
            write_str(&mut buf, player_name)?;
        }
        NetMessage::JoinAccept { player_id } => {
            buf.push(2);
            buf.extend_from_slice(&player_id.to_le_bytes());
        }
        NetMessage::JoinReject { reason } => {
            buf.push(3);
            write_str(&mut buf, reason)?;
        }
        NetMessage::Leave { player_id } => {
            buf.push(4);
            buf.extend_from_slice(&player_id.to_le_bytes());
        }
        NetMessage::PlayerState { player_id, x, y } => {
            buf.push(5);
            buf.extend_from_slice(&player_id.to_le_bytes());
            buf.extend_from_slice(&x.to_le_bytes());
            buf.extend_from_slice(&y.to_le_bytes());
        }
        NetMessage::DiscoveryQuery => {
            buf.push(6);
        }
        NetMessage::DiscoveryResponse {
            session_name,
            player_count,
            max_players,
            port,
        } => {
            buf.push(7);
            write_str(&mut buf, session_name)?;
            buf.push(*player_count);
            buf.push(*max_players);
            buf.extend_from_slice(&port.to_le_bytes());
        }
        NetMessage::Ping { nonce } => {
            buf.push(8);
            buf.extend_from_slice(&nonce.to_le_bytes());
        }
        NetMessage::Pong { nonce } => {
            buf.push(9);
            buf.extend_from_slice(&nonce.to_le_bytes());
        }
    }

    if buf.len() > MAX_PACKET_BYTES {
        return Err(PyronError::InvalidArgument(format!(
            "encoded packet size {} exceeds MAX_PACKET_BYTES ({MAX_PACKET_BYTES})",
            buf.len()
        )));
    }
    Ok(buf)
}

/// Validates and decodes an untrusted packet slice into `(sequence, message)`.
pub fn decode_packet(data: &[u8]) -> PyronResult<(u32, NetMessage)> {
    if data.len() < 11 || data.len() > MAX_PACKET_BYTES {
        return Err(PyronError::InvalidArgument("invalid packet size".into()));
    }
    if &data[0..4] != PROTOCOL_MAGIC {
        return Err(PyronError::InvalidArgument("bad protocol magic".into()));
    }
    let mut cursor = 4;
    let version = read_u16(data, &mut cursor)?;
    if version != PROTOCOL_VERSION {
        return Err(PyronError::VersionMismatch {
            expected: PROTOCOL_VERSION.to_string(),
            actual: version.to_string(),
        });
    }
    let sequence = read_u32(data, &mut cursor)?;
    let msg_type = data[cursor];
    cursor += 1;

    let msg = match msg_type {
        1 => NetMessage::JoinRequest {
            player_name: read_str(data, &mut cursor)?,
        },
        2 => NetMessage::JoinAccept {
            player_id: read_u32(data, &mut cursor)?,
        },
        3 => NetMessage::JoinReject {
            reason: read_str(data, &mut cursor)?,
        },
        4 => NetMessage::Leave {
            player_id: read_u32(data, &mut cursor)?,
        },
        5 => NetMessage::PlayerState {
            player_id: read_u32(data, &mut cursor)?,
            x: read_f32(data, &mut cursor)?,
            y: read_f32(data, &mut cursor)?,
        },
        6 => NetMessage::DiscoveryQuery,
        7 => {
            let session_name = read_str(data, &mut cursor)?;
            let player_count = *data
                .get(cursor)
                .ok_or_else(|| PyronError::InvalidArgument("truncated player_count".into()))?;
            cursor += 1;
            let max_players = *data
                .get(cursor)
                .ok_or_else(|| PyronError::InvalidArgument("truncated max_players".into()))?;
            cursor += 1;
            let port = read_u16(data, &mut cursor)?;
            NetMessage::DiscoveryResponse {
                session_name,
                player_count,
                max_players,
                port,
            }
        }
        8 => NetMessage::Ping {
            nonce: read_u64(data, &mut cursor)?,
        },
        9 => NetMessage::Pong {
            nonce: read_u64(data, &mut cursor)?,
        },
        _ => {
            return Err(PyronError::InvalidArgument(format!(
                "unknown message type {msg_type}"
            )));
        }
    };

    Ok((sequence, msg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_and_rejects_malformed_packets() {
        let msg = NetMessage::PlayerState {
            player_id: 7,
            x: 12.5,
            y: -4.25,
        };
        let bytes = encode_packet(42, &msg).unwrap();
        let (seq, decoded) = decode_packet(&bytes).unwrap();
        assert_eq!(seq, 42);
        assert_eq!(decoded, msg);

        assert!(decode_packet(b"").is_err());
        assert!(decode_packet(b"NOPE0123456789").is_err());

        let mut bad_ver = bytes.clone();
        bad_ver[4] = 99;
        assert!(matches!(
            decode_packet(&bad_ver),
            Err(PyronError::VersionMismatch { .. })
        ));
    }
}
