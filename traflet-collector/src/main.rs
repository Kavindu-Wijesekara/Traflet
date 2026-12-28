//! The background service: loads the kernel programs, reads their counters and
//! saves daily and hourly totals. Run as root. Usage: traflet-collector [database path]
//! With a database path given, the live feed is written beside it.

use aya::Ebpf;
use aya::maps::{MapData, PerCpuHashMap};
use aya::programs::{CgroupAttachMode, CgroupSkb, CgroupSkbAttachType, CgroupSock};
use chrono::Timelike;
use traflet_collector::account::{Accounts, Iface, Origin};
use traflet_collector::collect::{self, Group, Process};
use traflet_collector::live::Live;
use traflet_collector::networks::{self, Networks};
use traflet_collector::store::Store;
use traflet_collector::appkey::SHARED_LABEL;
use traflet_common::{Key, Value};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const DEFAULT_DB: &str = "/var/lib/traflet/usage.db";
const DEFAULT_LIVE: &str = "/run/traflet/live.tsv";
const CGROUP_ROOT: &str = "/sys/fs/cgroup";
const READ_EVERY: Duration = Duration::from_secs(2);
const WRITE_EVERY: Duration = Duration::from_secs(30);
/// Network names are asked for this often, as that starts a program.
const NETWORKS_EVERY: Duration = Duration::from_secs(10);

/// Bytes waiting to be written, by day, hour, app and origin.
type Pending = HashMap<(String, u8, String, Origin), (u64, u64)>;

fn main() -> Result<(), Box<dyn Error>> {
    let given = std::env::args_os().nth(1).map(PathBuf::from);
    let live_path = given.as_ref().map_or_else(|| DEFAULT_LIVE.into(), |db| db.with_file_name("live.tsv"));
    let db = given.unwrap_or_else(|| DEFAULT_DB.into());
    if let Some(dir) = db.parent() {
        // Closed to other accounts if it is made here.
        DirBuilder::new().recursive(true).mode(0o750).create(dir)?;
    }
    if !Path::new(CGROUP_ROOT).join("cgroup.controllers").exists() {
        return Err(format!("Traflet needs cgroup v2 mounted at {CGROUP_ROOT}").into());
    }
    let store = Store::open(&db)?;

    // Dropping `bpf`, or the process ending in any way, detaches the programs.
    let mut bpf = Ebpf::load(aya::include_bytes_aligned!(concat!(env!("OUT_DIR"), "/traflet-ebpf")))
        .map_err(|e| unsupported(&e))?;
    attach(&mut bpf).map_err(|e| unsupported(&e))?;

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
    let mut networks = Networks::default();
    let mut asked: Option<Instant> = None;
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
        let mut seen = HashSet::new();
        walk(Path::new(CGROUP_ROOT), &own_netns, &mut groups, &mut seen);
        collect::prune(&mut groups, &seen, &rows);
        read_interfaces(&mut interfaces);
        read_processes(&rows, &mut processes);
        if asked.is_none_or(|at| at.elapsed() >= NETWORKS_EVERY) {
            read_networks(&mut networks);
            asked = Some(Instant::now());
        }
        let local = chrono::Local::now();
        let (today, hour) = (local.format("%Y-%m-%d").to_string(), local.hour() as u8);
        let deltas = accounts.tick(&collect::samples(&rows, &groups, &interfaces, &processes, &networks));
        live.push(now_ms(), last_read.elapsed().as_millis().max(1) as u64, &deltas);
        last_read = Instant::now();
        // The graph is a convenience: failing to write it must not stop recording.
        if let Err(error) = publish(&live_path, &live.render()) {
            eprintln!("could not write the live feed: {error}");
        }
        for delta in deltas {
            let sum = pending.entry((today.clone(), hour, delta.app, delta.origin)).or_default();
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

/// Loading fails mostly on old or cut down kernels, so say which this one is.
fn unsupported(error: &dyn std::fmt::Display) -> String {
    let kernel = fs::read_to_string("/proc/sys/kernel/osrelease").unwrap_or_default();
    format!("could not start counting on kernel {} (Linux 5.8 or later is needed): {error}", kernel.trim())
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

/// Replaces the file in one step, so a reader never sees half of it. This runs
/// as root, possibly in a folder a user can write to, so it never writes through
/// a file or link that is already there.
fn publish(path: &Path, text: &str) -> io::Result<()> {
    let next = path.with_extension("new");
    match fs::remove_file(&next) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    // `create_new` fails on anything already there, links included.
    let mut file = OpenOptions::new().write(true).create_new(true).mode(0o640).open(&next)?;
    // The umask may have narrowed the mode, and the "traflet" group has to read this.
    file.set_permissions(Permissions::from_mode(0o640))?;
    file.write_all(text.as_bytes())?;
    fs::rename(next, path)
}

/// Saves what is pending. On failure it is kept for the next attempt.
fn write(store: &Store, pending: &mut Pending) {
    pending.retain(|(day, hour, app, origin), (rx, tx)| match store.add(day, *hour, app, origin, *rx, *tx) {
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
fn walk(dir: &Path, own_netns: &Path, groups: &mut HashMap<u64, Group>, seen: &mut HashSet<u64>) {
    if let Ok(meta) = fs::metadata(dir) {
        seen.insert(meta.ino());
        let group = groups.entry(meta.ino()).or_insert_with(|| Group {
            path: dir.strip_prefix(CGROUP_ROOT).map_or_else(
                |_| String::new(),
                |p| if p.as_os_str().is_empty() { String::new() } else { format!("/{}", p.display()) },
            ),
            own_netns: false,
            program: String::new(),
            main_program: String::new(),
            main_folder: String::new(),
        });
        // A container's cgroup can exist briefly before its process moves
        // into the new namespace, so keep looking until one is seen.
        if group.main_program.is_empty() {
            (group.main_program, group.main_folder) = main_process(dir);
        }
        if group.program.is_empty() && group.path.contains(SHARED_LABEL) {
            group.program = file_name(&group.main_program);
        }
        if !group.own_netns {
            group.own_netns = netns_differs(dir, own_netns);
        }
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&entry.path(), own_netns, groups, seen);
        }
    }
}

fn netns_differs(cgroup: &Path, own_netns: &Path) -> bool {
    let Ok(procs) = fs::read_to_string(cgroup.join("cgroup.procs")) else { return false };
    let Some(pid) = procs.lines().next() else { return false };
    fs::read_link(format!("/proc/{pid}/ns/net")).is_ok_and(|ns| ns != own_netns)
}

/// Executable and working folder of the main program in a cgroup, skipping
/// crash reporters. Empty while the group has no process.
fn main_process(cgroup: &Path) -> (String, String) {
    let procs = fs::read_to_string(cgroup.join("cgroup.procs")).unwrap_or_default();
    procs
        .lines()
        .map(|pid| (link(pid, "exe"), pid))
        .find(|(exe, _)| !exe.is_empty() && !file_name(exe).contains("crashpad"))
        .map(|(exe, pid)| (exe, link(pid, "cwd")))
        .unwrap_or_default()
}

/// Where a process's `exe` or `cwd` link points, empty when it cannot be read.
fn link(pid: impl std::fmt::Display, what: &str) -> String {
    fs::read_link(format!("/proc/{pid}/{what}"))
        .ok()
        .map(|p| p.to_string_lossy().trim_end_matches(" (deleted)").to_string())
        .unwrap_or_default()
}

fn file_name(path: &str) -> String {
    Path::new(path).file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// Looks up each new process once, while it is still running.
fn read_processes(rows: &[(Key, Value)], found: &mut HashMap<u32, Process>) {
    let referred: HashSet<u32> = rows.iter().map(|(key, _)| key.tgid).collect();
    found.retain(|tgid, _| referred.contains(tgid));
    for (key, _) in rows {
        if key.tgid == 0 || found.contains_key(&key.tgid) {
            continue;
        }
        if let Ok(name) = fs::read_to_string(format!("/proc/{}/comm", key.tgid)) {
            // Tools such as npm rewrite this to their command line.
            let name = name.trim_end();
            let name = match name.split_once(' ') {
                Some((tool @ ("npm" | "npx"), _)) => tool,
                _ => name,
            };
            let program = link(key.tgid, "exe");
            // Node calls its main thread "MainThread", which says nothing.
            let name = match Path::new(&program).file_name() {
                Some(file) if name == "MainThread" => file.to_string_lossy().into_owned(),
                _ => name.to_string(),
            };
            found.insert(key.tgid, Process { name, folder: link(key.tgid, "cwd"), program });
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

/// Refreshes each card's network name, from NetworkManager where it runs.
/// Cards it does not know keep their device name.
fn read_networks(found: &mut Networks) {
    let named = Command::new("nmcli")
        .args(["-t", "-f", "NAME,DEVICE", "connection", "show", "--active"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| networks::connections(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default();
    let name_of = |device: &str| named.get(device).cloned().unwrap_or_else(|| device.to_string());
    for card in fs::read_dir("/sys/class/net").into_iter().flatten().flatten() {
        let device = card.file_name().to_string_lossy().into_owned();
        let index = fs::read_to_string(card.path().join("ifindex")).ok().and_then(|t| t.trim().parse().ok());
        if let Some(index) = index {
            found.cards.insert(index, name_of(&device));
        }
    }
    let routes = fs::read_to_string("/proc/net/route").unwrap_or_default();
    // Only real hardware has a "device" link, so a VPN's route is passed over.
    let real = |device: &str| Path::new("/sys/class/net").join(device).join("device").exists();
    // With no network at all, keep the last one for bytes not read yet.
    if let Some(device) = networks::default_device(&routes, real) {
        found.default = name_of(device);
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::{PermissionsExt, symlink};

    #[test]
    fn publish_replaces_the_file_readable_by_all() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("live.tsv");
        publish(&path, "one").unwrap();
        publish(&path, "two").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
        assert!(!path.with_extension("new").exists());
    }

    #[test]
    fn publish_never_writes_through_a_planted_link() {
        let dir = tempfile::tempdir().unwrap();
        let victim = dir.path().join("victim");
        fs::write(&victim, "keep me").unwrap();
        fs::set_permissions(&victim, fs::Permissions::from_mode(0o600)).unwrap();
        let path = dir.path().join("live.tsv");
        symlink(&victim, path.with_extension("new")).unwrap();
        publish(&path, "feed").unwrap();
        assert_eq!(fs::read_to_string(&victim).unwrap(), "keep me");
        assert_eq!(fs::metadata(&victim).unwrap().permissions().mode() & 0o777, 0o600);
        assert!(!fs::symlink_metadata(&path).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&path).unwrap(), "feed");
    }

    #[test]
    fn process_names_are_forgotten_once_no_counter_refers_to_them() {
        // Test servers come and go all day; their names must not pile up.
        let mut found: HashMap<u32, Process> = [(4_000_000_000, Process::default())].into();
        read_processes(&[], &mut found);
        assert!(found.is_empty());
    }
}
