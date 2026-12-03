//! Ethernet II frames: their addresses, building and parsing them.

pub type Mac = [u8; 6];

pub const BROADCAST: Mac = [0xff; 6];

/// The address at the start of `b`.
pub fn mac(b: &[u8]) -> Mac {
    b[..6].try_into().unwrap()
}

/// An Ethernet II frame.
pub fn ethernet(dst: Mac, src: Mac, ethertype: u16, payload: &[u8]) -> Vec<u8> {
    let mut f = Vec::with_capacity(14 + payload.len());
    f.extend_from_slice(&dst);
    f.extend_from_slice(&src);
    f.extend_from_slice(&ethertype.to_be_bytes());
    f.extend_from_slice(payload);
    f
}

/// Destination, source, EtherType and payload of an Ethernet II frame.
pub fn parse_ethernet(f: &[u8]) -> Option<(Mac, Mac, u16, &[u8])> {
    if f.len() < 14 {
        return None;
    }
    Some((
        mac(f),
        mac(&f[6..]),
        u16::from_be_bytes([f[12], f[13]]),
        &f[14..],
    ))
}

pub fn fmt_mac(m: &Mac) -> String {
    m.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_parses_back_into_its_parts() {
        let f = ethernet(BROADCAST, [2, 0, 0, 0, 0, 1], 0x0806, &[1, 2, 3]);
        assert_eq!(
            parse_ethernet(&f),
            Some((BROADCAST, [2, 0, 0, 0, 0, 1], 0x0806, &[1u8, 2, 3][..]))
        );
        assert_eq!(parse_ethernet(&f[..13]), None);
        assert_eq!(fmt_mac(&[2, 0, 0, 0, 0xab, 1]), "02:00:00:00:ab:01");
    }
}
