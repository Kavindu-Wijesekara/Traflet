//! Types shared by the kernel programs and the collector.
#![no_std]

/// `Key::flags`: the other end of the packet has a private, local, multicast or
/// broadcast address, so the packet did not use the internet connection.
pub const PRIVATE_PEER: u32 = 1;

/// Whether an IPv4 address, by its first two bytes, is one that stays local.
/// 224 and up are multicast, broadcast and reserved.
pub const fn local_v4(a: u8, b: u8) -> bool {
    matches!((a, b), (10, _) | (127, _) | (192, 168) | (169, 254) | (172, 16..=31) | (224..=255, _))
}

/// The same for IPv6: fc00::/7, fe80::/10 and multicast (ff00::/8).
pub const fn local_v6(a: u8, b: u8) -> bool {
    a & 0xfe == 0xfc || (a == 0xfe && b & 0xc0 == 0x80) || a == 0xff
}

/// Counter map key. It has no hidden padding, so the kernel map never hashes
/// uninitialised bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub cgroup_id: u64,
    pub ifindex: u32,
    pub flags: u32,
    /// Name of the thread that created the socket.
    pub comm: [u8; 16],
    /// Process that created the socket, 0 if it predates the programs.
    pub tgid: u32,
    pub _pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Value {
    pub rx: u64,
    pub tx: u64,
}

#[cfg(feature = "user")]
mod user {
    unsafe impl aya::Pod for super::Key {}
    unsafe impl aya::Pod for super::Value {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_that_stay_off_the_internet_are_local() {
        for [a, b] in [[10, 1], [127, 0], [192, 168], [169, 254], [172, 16], [172, 31], [224, 0], [239, 255], [255, 255]] {
            assert!(local_v4(a, b), "{a}.{b}");
        }
        for [a, b] in [[8, 8], [172, 32], [192, 169], [100, 64], [1, 1]] {
            assert!(!local_v4(a, b), "{a}.{b}");
        }
        for [a, b] in [[0xfd, 0], [0xfc, 1], [0xfe, 0x80], [0xff, 0x02]] {
            assert!(local_v6(a, b));
        }
        assert!(!local_v6(0x20, 0x01));
    }
}
