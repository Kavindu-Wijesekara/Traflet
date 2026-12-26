//! The background service: loads the kernel programs, reads their counters and
//! saves daily totals. Run as root. Usage: traflet-collector [database path]
//! With a database path given, the live feed is written beside it.

use aya::Ebpf;
use aya::maps::{MapData, PerCpuHashMap};
use aya::programs::{CgroupAttachMode, CgroupSkb, CgroupSkbAttachType, CgroupSock};
use traflet_collector::account::{Accounts, Iface};
use traflet_collector::collect::{self, Group};
use traflet_collector::live::Live;
use traflet_collector::store::Store;
use traflet_collector::appkey::SHARED_LABEL;
use traflet_common::{Key, Value};
use std::collections::HashMap;
use std::error::Error;
use std::fs::{self, File};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_DB: &str = "/var/lib/traflet/usage.db";
const DEFAULT_LIVE: &str = "/run/traflet/live.tsv";
const CGROUP_ROOT: &str = "/sys/fs/cgroup";
const READ_EVERY: Duration = Duration::from_secs(2);
const WRITE_EVERY: Duration = Duration::from_secs(30);

/// Bytes waiting to be written, by day and app.
type Pending = HashMap<(String, String), (u64, u64)>;

fn main() -> Result<(), Box<dyn Error>> {
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    let live_path = given.as_ref().map_or_else(|| DEFAULT_LIVE.into(), |db| db.with_file_name("live.tsv"));
    let db = given.unwrap_or_else(|| DEFAULT_DB.into());
    if let Some(dir) = db.parent() {
        fs::create_dir_all(dir)?;
    }
    let store = Store::open(&db)?;

    // Dropping `bpf`, or the process ending in any way, detaches the programs.
    let mut bpf = Ebpf::load(aya::include_bytes_aligned!(concat!(env!("OUT_DIR"), "/traflet-ebpf")))?;
    attach(&mut bpf)?;

    let stop = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&stop))?;
    }

    let counters: PerCpuHashMap<&MapData, Key, Value> =
        PerCpuHashMap::try_from(bpf.map("COUNTERS").ok_or("no COUNTERS map")?)?;
    let own_netns = fs::read_link("/proc/self/ns/net")?;
    let mut accounts = Accounts::default();
    let mut groups = HashMap::new();
    let mut interfaces = HashMap::new();
    let mut processes = HashMap::new();
    let mut pending = Pending::new();
    let mut live = Live::default();
    let mut last_read = Instant::now();
    let mut written = Instant::now();
    store.heartbeat(now())?;
    println!("recording to {}", db.display());

    loop {
        let stopping = stop.load(Ordering::Relaxed);
        // A map, because an eviction can make the walk repeat entries.
        let mut rows = HashMap::new();
        for item in counters.iter() {
            // An entry can be evicted while the map is being walked.
            let Ok((key, per_cpu)) = item else { continue };
            let total = per_cpu
                .iter()
                .fold(Value::default(), |a, v| Value { rx: a.rx + v.rx, tx: a.tx + v.tx });
            rows.insert(key, total);
        }
        let rows: Vec<_> = rows.into_iter().collect();
        // After reading, so that new groups and processes are already there.
        walk(Path::new(CGROUP_ROOT), &own_netns, &mut groups);
        read_interfaces(&mut interfaces);
        read_processes(&rows, &mut processes);
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let deltas = accounts.tick(&collect::samples(&rows, &groups, &interfaces, &processes));
        live.push(now_ms(), last_read.elapsed().as_millis().max(1) as u64, &deltas);
        last_read = Instant::now();
        // The graph is a convenience: failing to write it must not stop recording.
        if let Err(error) = publish(&live_path, &live.render()) {
            eprintln!("could not write the live feed: {error}");
        }
        for delta in deltas {
            let sum = pending.entry((today.clone(), delta.app)).or_default();
            sum.0 += delta.rx;
            sum.1 += delta.tx;
        }

        if stopping || written.elapsed() >= WRITE_EVERY {
            write(&store, &mut pending);
            written = Instant::now();
        }
        if stopping {
            return Ok(());
        }
        std::thread::sleep(READ_EVERY);
    }
}

fn attach(bpf: &mut Ebpf) -> Result<(), Box<dyn Error>> {
    let root = File::open(CGROUP_ROOT)?;
    // These attach through bpf_link, which always shares the cgroup with other
    // programs and rejects an explicit AllowMultiple flag. "Single" is aya's
    // name for passing no flags.
    let sock: &mut CgroupSock = bpf.program_mut("sock_create").ok_or("no sock_create")?.try_into()?;
    sock.load()?;
    sock.attach(&root, CgroupAttachMode::Single)
        .map_err(|e| format!("attach sock_create: {e:?}"))?;

    for (name, direction) in [
        ("ingress", CgroupSkbAttachType::Ingress),
        ("egress", CgroupSkbAttachType::Egress),
    ] {
        let program: &mut CgroupSkb = bpf.program_mut(name).ok_or("missing program")?.try_into()?;
        program.load()?;
        program
            .attach(&root, direction, CgroupAttachMode::Single)
            .map_err(|e| format!("attach {name}: {e:?}"))?;
    }
    Ok(())
}

/// Replaces the file in one step, so the window never reads half of it.
fn publish(path: &Path, text: &str) -> std::io::Result<()> {
    let next = path.with_extension("new");
    fs::write(&next, text)?;
    fs::rename(next, path)
}

/// Saves what is pending. On failure it is kept for the next attempt.
fn write(store: &Store, pending: &mut Pending) {
    pending.retain(|(day, app), (rx, tx)| match store.add(day, app, *rx, *tx) {
        Ok(()) => false,
        Err(error) => {
            eprintln!("could not save usage: {error}");
            true
        }
    });
    if let Err(error) = store.heartbeat(now()) {
        eprintln!("could not save heartbeat: {error}");
    }
}

/// Remembers each cgroup by its id (the directory's inode). Entries are kept
/// after the cgroup is gone, so a short-lived app keeps its name.
fn walk(dir: &Path, own_netns: &Path, groups: &mut HashMap<u64, Group>) {
    if let Ok(meta) = fs::metadata(dir) {
        let group = groups.entry(meta.ino()).or_insert_with(|| Group {
            path: dir.strip_prefix(CGROUP_ROOT).map_or_else(
                |_| String::new(),
                |p| if p.as_os_str().is_empty() { String::new() } else { format!("/{}", p.display()) },
            ),
            own_netns: false,
            program: String::new(),
        });
        // A container's cgroup can exist briefly before its process moves
        // into the new namespace, so keep looking until one is seen.
        if group.program.is_empty() && group.path.contains(SHARED_LABEL) {
            group.program = program_name(dir);
        }
        if !group.own_netns {
            group.own_netns = netns_differs(dir, own_netns);
        }
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&entry.path(), own_netns, groups);
        }
    }
}

fn netns_differs(cgroup: &Path, own_netns: &Path) -> bool {
    let Ok(procs) = fs::read_to_string(cgroup.join("cgroup.procs")) else { return false };
    let Some(pid) = procs.lines().next() else { return false };
    fs::read_link(format!("/proc/{pid}/ns/net")).is_ok_and(|ns| ns != own_netns)
}

/// File name of the main program in a cgroup, skipping crash reporters.
fn program_name(cgroup: &Path) -> String {
    let procs = fs::read_to_string(cgroup.join("cgroup.procs")).unwrap_or_default();
    procs
        .lines()
        .filter_map(|pid| fs::read_link(format!("/proc/{pid}/exe")).ok())
        .filter_map(|exe| exe.file_name()?.to_str().map(|n| n.trim_end_matches(" (deleted)").to_string()))
        .find(|name| !name.contains("crashpad"))
        .unwrap_or_default()
}

/// Looks up each new process's name once, while it is still running.
fn read_processes(rows: &[(Key, Value)], found: &mut HashMap<u32, String>) {
    for (key, _) in rows {
        if key.tgid == 0 || found.contains_key(&key.tgid) {
            continue;
        }
        if let Ok(name) = fs::read_to_string(format!("/proc/{}/comm", key.tgid)) {
            found.insert(key.tgid, name.trim_end().to_string());
        }
    }
}

/// Adds the current interfaces. Removed ones are kept, because their last
/// bytes may not have been read yet.
fn read_interfaces(found: &mut HashMap<u32, Iface>) {
    let number = |path: PathBuf| fs::read_to_string(path).ok()?.trim().parse::<u32>().ok();
    for card in fs::read_dir("/sys/class/net").into_iter().flatten().flatten() {
        let (Some(index), Some(kind)) = (number(card.path().join("ifindex")), number(card.path().join("type"))) else {
            continue;
        };
        found.insert(index, collect::host_iface(&card.file_name().to_string_lossy(), kind));
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
