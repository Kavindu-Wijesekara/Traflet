//! Turns a cgroup path into the stable key stored in the database.

/// Apps whose traffic is split by program name, so that commands run inside
/// them do not all show up as the terminal.
const TERMINALS: &[&str] = &[
    "org.kde.konsole",
    "org.kde.yakuake",
    "org.gnome.Ptyxis",
    "org.gnome.Terminal",
    "dev.warp.Warp",
    "kitty",
    "Alacritty",
    "org.wezfurlong.wezterm",
];

/// Chromium-based browsers move themselves into a group with this label,
/// whichever browser they are.
pub const SHARED_LABEL: &str = "org.chromium.Chromium";

const UPDATE_UNITS: &[&str] = &[
    "packagekit.service",
    "dnf5daemon-server.service",
    "dnf-makecache.service",
    "fwupd.service",
    "fwupd-refresh.service",
];

/// Programs that carry a rootless container's traffic on the host.
pub fn is_container_helper(comm: &str) -> bool {
    comm == "pasta" || comm.starts_with("pasta.") || comm == "slirp4netns" || comm == "rootlessport"
}

pub fn app_key(cgroup_path: &str, comm: &str, program: &str) -> String {
    // Containers may put their processes in a group below their own scope.
    let container = cgroup_path
        .split('/')
        .any(|part| part.ends_with(".scope") && (part.starts_with("docker-") || part.starts_with("libpod-")));
    if container || is_container_helper(comm) {
        return "containers".into();
    }
    // The deepest "app-" unit wins: terminals nest tab scopes inside theirs.
    if let Some(id) = cgroup_path.rsplit('/').find_map(desktop_id) {
        if TERMINALS.contains(&id.as_str()) && !comm.is_empty() {
            return comm.to_string();
        }
        if id == SHARED_LABEL && !program.is_empty() {
            return program.to_string();
        }
        return id;
    }
    let unit = cgroup_path.rsplit('/').next().unwrap_or("");
    if UPDATE_UNITS.contains(&unit) {
        "updates".into()
    } else if unit.ends_with(".service") || unit == "init.scope" {
        "system".into()
    } else {
        "other".into()
    }
}

/// `app[-<launcher>]-<id>[@<n>].service` or `app[-<launcher>]-<id>-<random>.scope`.
/// A "-" inside the id is escaped by systemd, so splitting on it is safe.
fn desktop_id(unit: &str) -> Option<String> {
    let rest = unit.strip_prefix("app-")?;
    let id = if let Some(name) = rest.strip_suffix(".service") {
        let name = name.split('@').next()?;
        name.rsplit('-').next()?
    } else {
        rest.strip_suffix(".scope")?.rsplit('-').nth(1)?
    };
    Some(unescape(id))
}

/// Undoes systemd's `\xNN` escaping.
fn unescape(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let mut rest = s.as_bytes();
    while let Some((&b, tail)) = rest.split_first() {
        if b == b'\\' && tail.first() == Some(&b'x') {
            let hex = tail.get(1..3).and_then(|h| std::str::from_utf8(h).ok());
            if let Some(byte) = hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(byte);
                rest = &tail[3..];
                continue;
            }
        }
        out.push(b);
        rest = tail;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const APP: &str = "/user.slice/user-1000.slice/user@1000.service/app.slice";

    fn key(unit: &str, comm: &str) -> String {
        app_key(&format!("{APP}/{unit}"), comm, "")
    }

    #[test]
    fn desktop_app_service_gives_desktop_id() {
        assert_eq!(key("app-org.kde.dolphin@665ac717.service", "dolphin"), "org.kde.dolphin");
        assert_eq!(key("app-com.cloudflare.WarpTaskbar@autostart.service", "x"), "com.cloudflare.WarpTaskbar");
    }

    #[test]
    fn scopes_drop_launcher_and_random_suffix() {
        assert_eq!(key("app-flatpak-com.discordapp.Discord-4242.scope", "x"), "com.discordapp.Discord");
        assert_eq!(key("app-gnome-firefox-991.scope", "x"), "firefox");
    }

    #[test]
    fn systemd_escapes_are_undone() {
        assert_eq!(key(r"app-google\x2dchrome-12.scope", "x"), "google-chrome");
    }

    #[test]
    fn terminals_are_split_by_program_name() {
        assert_eq!(key("app-org.kde.konsole-5911.scope/tab(5940).scope", "dnf"), "dnf");
        assert_eq!(key("app-org.kde.konsole@e9b7.service", "git"), "git");
        assert_eq!(key("app-org.kde.konsole-5911.scope", ""), "org.kde.konsole");
    }

    #[test]
    fn update_services_group_together() {
        for unit in ["packagekit", "dnf5daemon-server", "fwupd", "dnf-makecache"] {
            assert_eq!(app_key(&format!("/system.slice/{unit}.service"), "x", ""), "updates");
        }
    }

    #[test]
    fn shared_chromium_label_uses_the_running_program() {
        let unit = format!("{APP}/app-org.chromium.Chromium-609.scope");
        assert_eq!(app_key(&unit, "x", "helium"), "helium");
        assert_eq!(app_key(&unit, "x", ""), "org.chromium.Chromium");
        // Other labels are trusted as they are.
        assert_eq!(app_key(&format!("{APP}/app-org.kde.dolphin@1.service"), "x", "helium"), "org.kde.dolphin");
    }

    #[test]
    fn containers_group_together() {
        assert_eq!(app_key("/system.slice/docker-731de2f6.scope", "x", ""), "containers");
        assert_eq!(key("libpod-99aa.scope", "x"), "containers");
        assert_eq!(app_key("/system.slice/docker.service", "x", ""), "system");
    }

    #[test]
    fn nested_groups_and_helpers_are_containers() {
        assert_eq!(key("libpod-99aa.scope/container", "apt"), "containers");
        assert_eq!(key("app-org.kde.konsole-1.scope", "pasta.avx2"), "containers");
        assert_eq!(key("session-c3.scope", "slirp4netns"), "containers");
    }

    #[test]
    fn other_services_are_system() {
        assert_eq!(app_key("/system.slice/systemd-resolved.service", "x", ""), "system");
        assert_eq!(app_key("/init.scope", "x", ""), "system");
        assert_eq!(key("dconf.service", "x"), "system");
    }

    #[test]
    fn unresolved_is_other() {
        assert_eq!(app_key("", "x", ""), "other");
        assert_eq!(app_key("/user.slice/user-1000.slice/session-3.scope", "x", ""), "other");
    }
}
