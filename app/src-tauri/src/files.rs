//! Files the window reads and writes: app icons and CSV exports.

use base64::{Engine, engine::general_purpose::STANDARD};
use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const LARGEST_ICON: u64 = 1024 * 1024;

/// The image as a `data:` URL, or `None` when the page could not show it.
pub fn data_url(path: &Path) -> Option<String> {
    let kind = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "svg" => "svg+xml",
        "png" => "png",
        "webp" => "webp",
        "jpg" | "jpeg" => "jpeg",
        _ => return None,
    };
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > LARGEST_ICON {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    Some(format!("data:image/{kind};base64,{}", STANDARD.encode(bytes)))
}

/// Saves an export under a name that is not taken yet.
pub fn save_csv(dir: &Path, from: &str, to: &str, text: &str) -> Result<PathBuf, String> {
    if !is_day(from) || !is_day(to) {
        return Err("not a valid period".into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let period = if from == to { from.to_string() } else { format!("{from}-to-{to}") };
    for n in 1..1000 {
        let copy = if n == 1 { String::new() } else { format!("-{n}") };
        let path = dir.join(format!("traflet-{period}{copy}.csv"));
        // Only for its owner: the history itself is not open to every account.
        let mut file = match OpenOptions::new().write(true).create_new(true).mode(0o600).open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        file.write_all(text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
        return Ok(path);
    }
    Err(format!("{} already has too many exports of this period", dir.display()))
}

/// Digits and dashes in the shape YYYY-MM-DD, so it is safe in a file name.
fn is_day(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("traflet-app-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn an_export_is_readable_by_its_owner_only() {
        let dir = temp("csv-mode");
        let path = save_csv(&dir, "2026-12-26", "2026-12-26", "a").unwrap();
        assert_eq!(fs::metadata(path).unwrap().permissions().mode() & 0o077, 0);
    }

    #[test]
    fn exports_never_overwrite() {
        let dir = temp("csv");
        let one = save_csv(&dir, "2026-12-26", "2026-12-26", "a").unwrap();
        let two = save_csv(&dir, "2026-12-26", "2026-12-26", "b").unwrap();
        let range = save_csv(&dir, "2026-12-20", "2026-12-26", "c").unwrap();
        assert!(one.ends_with("traflet-2026-12-26.csv"));
        assert!(two.ends_with("traflet-2026-12-26-2.csv"));
        assert!(range.ends_with("traflet-2026-12-20-to-2026-12-26.csv"));
        assert_eq!(fs::read_to_string(one).unwrap(), "a");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_period_cannot_leave_the_folder() {
        let dir = temp("path");
        assert!(save_csv(&dir, "../../x", "2026-12-26", "").is_err());
        assert!(save_csv(&dir, "2026/12/26", "2026-12-26", "").is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_images_the_page_can_show() {
        let dir = temp("icon");
        fs::write(dir.join("a.SVG"), "<svg/>").unwrap();
        fs::write(dir.join("a.xpm"), "x").unwrap();
        assert_eq!(data_url(&dir.join("a.SVG")).unwrap(), "data:image/svg+xml;base64,PHN2Zy8+");
        assert_eq!(data_url(&dir.join("a.xpm")), None);
        assert_eq!(data_url(&dir.join("missing.png")), None);
        fs::remove_dir_all(dir).unwrap();
    }
}
