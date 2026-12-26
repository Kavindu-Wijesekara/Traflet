//! Types shared by the kernel programs and the collector.
#![no_std]

/// `Key::flags`: the other end of the packet has a private or local address.
/// Only used for containers in their own network namespace.
pub const PRIVATE_PEER: u32 = 1;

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
