//! A line saying what a program or service is, from the system's own records.

use std::process::Command;

/// The service's description, or the summary of the package the program came
/// from. `None` when neither is known.
pub fn describe(program: &str, unit: &str) -> Option<String> {
    if is_service(unit) {
        for scope in ["--system", "--user"] {
            let shown = run("systemctl", &[scope, "show", "--property=Description", "--value", "--", unit]);
            if let Some(text) = shown.and_then(|out| meaningful(&out, unit)) {
                return Some(text);
            }
        }
    }
    if !program.starts_with('/') {
        return None;
    }
    let summary = rpm_summary(program).or_else(|| dpkg_summary(program)).or_else(|| pacman_summary(program))?;
    meaningful(&summary, unit)
}

fn rpm_summary(program: &str) -> Option<String> {
    run("rpm", &["--query", "--file", "--queryformat", "%{SUMMARY}\n", "--", program])
}

fn dpkg_summary(program: &str) -> Option<String> {
    // Debian may have the file listed without the "/usr" it now lives under.
    let owner = [Some(program), program.strip_prefix("/usr")]
        .into_iter()
        .flatten()
        .find_map(|path| run("dpkg-query", &["--search", "--", path]))?;
    run("dpkg-query", &["--show", "--showformat", "${binary:Summary}\n", "--", dpkg_owner(&owner)?])
}

/// The package in `dpkg-query --search` output such as `bash: /usr/bin/bash` or
/// `libc6:amd64, libc6:i386: /lib/x`.
fn dpkg_owner(output: &str) -> Option<&str> {
    let (packages, _) = output.lines().find(|line| !line.starts_with("diversion "))?.split_once(": ")?;
    packages.split(", ").next()
}

fn pacman_summary(program: &str) -> Option<String> {
    let owner = run("pacman", &["--query", "--owns", "--quiet", "--", program])?;
    pacman_description(&run("pacman", &["--query", "--info", "--", owner.lines().next()?])?)
}

/// The "Description" field of `pacman -Qi`.
fn pacman_description(info: &str) -> Option<String> {
    let (_, text) = info.lines().find(|line| line.starts_with("Description"))?.split_once(':')?;
    Some(text.trim().to_string())
}

fn is_service(unit: &str) -> bool {
    unit.ends_with(".service")
}

/// The first line, unless it says nothing. systemd answers with the unit's own
/// name for one it does not know.
fn meaningful(output: &str, unit: &str) -> Option<String> {
    let line = output.lines().next()?.trim();
    (!line.is_empty() && line != unit).then(|| line.to_string())
}

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).env("LC_ALL", "C").output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_that_only_repeats_the_name_is_no_description() {
        assert_eq!(meaningful("CUPS Scheduler\n", "cups.service"), Some("CUPS Scheduler".into()));
        assert_eq!(meaningful("x.service\n", "x.service"), None);
        assert_eq!(meaningful("\n", ""), None);
    }

    #[test]
    fn the_owning_package_and_its_description_are_read_from_each_tool() {
        assert_eq!(dpkg_owner("bash: /usr/bin/bash\n"), Some("bash"));
        assert_eq!(dpkg_owner("libc6:amd64, libc6:i386: /lib/x\n"), Some("libc6:amd64"));
        assert_eq!(dpkg_owner("diversion by dash from: /bin/sh\ndash: /bin/sh\n"), Some("dash"));
        assert_eq!(
            pacman_description("Name            : bash\nDescription     : The GNU Bourne Again shell\n"),
            Some("The GNU Bourne Again shell".into())
        );
    }

    #[test]
    fn only_services_and_full_paths_are_looked_up() {
        assert!(!is_service("run-1.scope"));
        assert_eq!(describe("relative/path", "run-1.scope"), None);
    }
}
