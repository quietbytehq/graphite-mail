//! Sister apps: attachments that QuietByte Office edits (documents, spreadsheets, presentations and PDFs) open in its
//! Write, Ledger, Deck or Proof window when the suite is installed (Linux, and Windows from its installer). Anything else, or no suite, opens in the
//! computer's default app as before.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The QuietByte Office app that edits a file, by its extension (the suite picks the editor the same way).
pub fn app_for(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "docx" | "doc" | "docm" | "dotx" | "dot" | "odt" | "ott" | "rtf" => "Write",
        "xlsx" | "xls" | "xlsm" | "xltx" | "xlt" | "ods" | "ots" | "csv" => "Ledger",
        "pptx" | "ppt" | "pptm" | "potx" | "pot" | "ppsx" | "pps" | "odp" | "otp" => "Deck",
        "pdf" => "Proof",
        _ => return None,
    })
}

/// The suite's launcher, when it is installed. (Inside the snap /opt isn't visible, so attachments go through the
/// default app there; QuietByte Office registers itself for these file types, so that is normally the suite too.)
fn launcher() -> Option<PathBuf> {
    #[cfg(test)]
    if let Ok(p) = std::env::var("GM_TEST_SUITE") {
        return Some(PathBuf::from(p));
    }
    installed_launcher(std::env::var_os("LOCALAPPDATA").map(PathBuf::from)).filter(|p| p.is_file())
}

/// Where QuietByte Office puts its launcher: /opt/quietbyte-office on Linux; on Windows its installer's default,
/// a per-user install in %LOCALAPPDATA%\Programs\QuietByte Office.
fn installed_launcher(local_app_data: Option<PathBuf>) -> Option<PathBuf> {
    if cfg!(target_os = "linux") {
        Some(PathBuf::from("/opt/quietbyte-office/quietbyte-office"))
    } else if cfg!(windows) {
        local_app_data.map(|d| d.join("Programs").join("QuietByte Office").join("DesktopEditors.exe"))
    } else {
        None
    }
}

pub fn installed() -> bool {
    launcher().is_some()
}

/// Opens a file in its own QuietByte Office window. Returns the app's name, or None when the file isn't one the
/// suite edits or the suite isn't installed (the caller then uses the default app).
pub fn open(path: &Path) -> std::io::Result<Option<&'static str>> {
    let (Some(app), Some(bin)) = (app_for(path), launcher()) else { return Ok(None) };
    if !path.is_absolute() {
        return Ok(None); // never let a file name be read as an option
    }
    let mut child = Command::new(bin)
        .arg("--force-use-window")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    // The launcher hands the file to the running suite and exits; reap it so it doesn't linger.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(Some(app))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_file_goes_to_its_app() {
        let app = |n: &str| app_for(Path::new(n));
        assert_eq!(app("/t/Report.DOCX"), Some("Write"));
        assert_eq!(app("/t/notes.odt"), Some("Write"));
        assert_eq!(app("/t/budget.xlsx"), Some("Ledger"));
        assert_eq!(app("/t/marks.csv"), Some("Ledger"));
        assert_eq!(app("/t/talk.pptx"), Some("Deck"));
        assert_eq!(app("/t/scan.pdf"), Some("Proof"));
        assert_eq!(app("/t/photo.jpg"), None);
        assert_eq!(app("/t/readme"), None);
    }

    #[test]
    fn the_launcher_is_where_the_suite_installs_it() {
        let found = installed_launcher(Some(PathBuf::from("C:/Users/ana/AppData/Local")));
        if cfg!(target_os = "linux") {
            assert_eq!(found, Some(PathBuf::from("/opt/quietbyte-office/quietbyte-office")));
        } else if cfg!(windows) {
            assert_eq!(found, Some(PathBuf::from("C:/Users/ana/AppData/Local/Programs/QuietByte Office/DesktopEditors.exe")));
            assert_eq!(installed_launcher(None), None);
        }
    }

    #[cfg(unix)]
    #[test]
    fn opens_in_its_own_suite_window_and_otherwise_leaves_it_to_the_default_app() {
        use std::os::unix::fs::PermissionsExt;
        let _g = crate::storage::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("gm-suite-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let log = dir.join("args.txt");
        let fake = dir.join("quietbyte-office");
        std::fs::write(&fake, format!("#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n", log.display())).unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        unsafe { std::env::set_var("GM_TEST_SUITE", &fake) };
        let doc = dir.join("Term 2 timetable.docx");
        assert!(installed());
        assert_eq!(open(&doc).unwrap(), Some("Write"));
        for _ in 0..50 {
            if log.exists() { break; }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(std::fs::read_to_string(&log).unwrap(), format!("--force-use-window\n{}\n", doc.display()));
        // a picture isn't the suite's: the default app opens it
        assert_eq!(open(&dir.join("photo.jpg")).unwrap(), None);
        // a relative name is never handed over (it could look like an option)
        assert_eq!(open(Path::new("--evil.docx")).unwrap(), None);
        unsafe { std::env::remove_var("GM_TEST_SUITE") };
    }
}
