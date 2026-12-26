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
    let summary = run("rpm", &["--query", "--file", "--queryformat", "%{SUMMARY}\n", "--", program])?;
    meaningful(&summary, unit)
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
    let out = Command::new(program).args(args).output().ok()?;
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
    fn only_services_and_full_paths_are_looked_up() {
        assert!(!is_service("run-1.scope"));
        assert_eq!(describe("relative/path", "run-1.scope"), None);
    }
}
