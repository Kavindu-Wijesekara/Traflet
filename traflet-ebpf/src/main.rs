//! Kernel side. Every program returns 1 ("allow"): it only counts.
#![no_std]
#![no_main]

use aya_ebpf::{
    EbpfContext,
    bindings::__sk_buff,
    helpers::{bpf_get_current_comm, bpf_get_current_pid_tgid, bpf_get_socket_cookie, bpf_skb_cgroup_id},
    macros::{cgroup_skb, cgroup_sock, map},
    maps::{LruHashMap, LruPerCpuHashMap},
    programs::{SkBuffContext, SockContext},
};
use traflet_common::{Key, PRIVATE_PEER, Value, local_v4, local_v6};

#[map]
static COUNTERS: LruPerCpuHashMap<Key, Value> = LruPerCpuHashMap::with_max_entries(10240, 0);

#[derive(Clone, Copy)]
pub struct Creator {
    tgid: u32,
    comm: [u8; 16],
}

/// Socket cookie to the process and thread that created the socket.
#[map]
static CREATORS: LruHashMap<u64, Creator> = LruHashMap::with_max_entries(16384, 0);

#[cgroup_sock(sock_create)]
pub fn sock_create(ctx: SockContext) -> i32 {
    let cookie = unsafe { bpf_get_socket_cookie(ctx.as_ptr()) };
    if let Ok(comm) = bpf_get_current_comm() {
        let creator = Creator { tgid: (bpf_get_current_pid_tgid() >> 32) as u32, comm };
        let _ = CREATORS.insert(&cookie, &creator, 0);
    }
    1
}

#[cgroup_skb]
pub fn ingress(ctx: SkBuffContext) -> i32 {
    count(&ctx, true);
    1
}

#[cgroup_skb]
pub fn egress(ctx: SkBuffContext) -> i32 {
    count(&ctx, false);
    1
}

fn count(ctx: &SkBuffContext, incoming: bool) {
    let skb = ctx.as_ptr().cast::<__sk_buff>();
    let cookie = unsafe { bpf_get_socket_cookie(ctx.as_ptr()) };
    let creator = unsafe { CREATORS.get(&cookie) }.copied().unwrap_or(Creator { tgid: 0, comm: [0; 16] });
    let key = Key {
        cgroup_id: unsafe { bpf_skb_cgroup_id(skb) },
        ifindex: unsafe { (*skb).ifindex },
        flags: if private_peer(ctx, incoming) { PRIVATE_PEER } else { 0 },
        comm: creator.comm,
        tgid: creator.tgid,
        _pad: 0,
    };
    let len = ctx.len() as u64;
    let (rx, tx) = if incoming { (len, 0) } else { (0, len) };
    if let Some(value) = COUNTERS.get_ptr_mut(&key) {
        unsafe {
            (*value).rx += rx;
            (*value).tx += tx;
        }
    } else {
        let _ = COUNTERS.insert(&key, &Value { rx, tx }, 0);
    }
}

/// Whether the other end has a local address.
/// The data seen by these programs starts at the IP header.
fn private_peer(ctx: &SkBuffContext, incoming: bool) -> bool {
    let Ok(first) = ctx.load::<u8>(0) else { return false };
    match first >> 4 {
        4 => {
            let at = if incoming { 12 } else { 16 };
            let Ok([a, b, _, _]) = ctx.load::<[u8; 4]>(at) else { return false };
            local_v4(a, b)
        }
        6 => {
            let at = if incoming { 8 } else { 24 };
            let Ok([a, b]) = ctx.load::<[u8; 2]>(at) else { return false };
            local_v6(a, b)
        }
        _ => false,
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[unsafe(link_section = "license")]
#[unsafe(no_mangle)]
static LICENSE: [u8; 13] = *b"Dual MIT/GPL\0";
