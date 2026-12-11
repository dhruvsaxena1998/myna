//! Settings › General › Command-line tool (#475): links `~/.local/bin/myna` to the app's binary, so `myna` runs in a
//! terminal. No admin password, and the link keeps working across updates, which replace the app in place.
//! A link already there is replaced (after the app moved, installing again repairs it); a file or a folder is left
//! alone (#472 Q15).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub const TAKEN: &str = "~/.local/bin/myna is already there and isn't Myna's link. Move it, then try again.";

/// Where the link goes under the home folder `home`.
pub fn link(home: &Path) -> PathBuf {
    home.join(".local/bin/myna")
}

/// Whether `link` already points at `bin`.
pub fn linked(link: &Path, bin: &Path) -> bool {
    std::fs::read_link(link).is_ok_and(|t| t == bin)
}

/// Why the binary at `bin` can't be linked, if it can't: a dev build (`dev`) reads Myna Dev's meetings, not the
/// app's, and a translocated app (run from a quarantined download) has a temporary path that's gone after it quits.
pub fn refuse(bin: &Path, dev: bool) -> Option<&'static str> {
    if dev {
        Some("A dev build doesn't install the command: it would read Myna Dev's meetings, not the app's.")
    } else if bin.to_string_lossy().contains("/AppTranslocation/") {
        Some("Move Myna to your Applications folder and open it from there, then install the command.")
    } else {
        None
    }
}

/// Links `link` to `bin`, making its folder when needed. The new link is made beside it and renamed over it, so
/// a link is always there and two installs at once both succeed.
pub fn install(link: &Path, bin: &Path) -> Result<(), String> {
    let shown = link.display();
    match std::fs::symlink_metadata(link) {
        Ok(m) if !m.file_type().is_symlink() => return Err(TAKEN.into()),
        Ok(_) => {}
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Couldn't check {shown}: {e}")),
    }
    let dir = link.parent().ok_or("No folder for the link.")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't make {}: {e}", dir.display()))?;
    let tmp = dir.join(format!(".myna-link-{}-{:?}", std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_file(&tmp); // a leftover from a crash
    std::os::unix::fs::symlink(bin, &tmp)
        .and_then(|()| std::fs::rename(&tmp, link))
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            format!("Couldn't link {shown}: {e}")
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_links_once_replaces_a_link_and_leaves_a_file_or_folder_alone() {
        let home = tempfile::tempdir().unwrap();
        let l = link(home.path());
        let bin = Path::new("/Applications/Myna.app/Contents/MacOS/myna");
        assert!(!linked(&l, bin));
        install(&l, bin).unwrap(); // ~/.local/bin is made
        assert!(linked(&l, bin));
        install(&l, bin).unwrap(); // again: no error
        let moved = Path::new("/Users/me/Apps/Myna.app/Contents/MacOS/myna");
        install(&l, moved).unwrap(); // the app moved: the link follows
        assert!(linked(&l, moved) && !linked(&l, bin));

        std::fs::remove_file(&l).unwrap();
        std::fs::write(&l, "someone's own script").unwrap();
        assert_eq!(install(&l, bin), Err(TAKEN.into()));
        assert_eq!(std::fs::read_to_string(&l).unwrap(), "someone's own script");
        std::fs::remove_file(&l).unwrap();
        std::fs::create_dir(&l).unwrap();
        assert_eq!(install(&l, bin), Err(TAKEN.into()));
        assert!(l.is_dir());
    }

    #[test]
    fn two_installs_at_once_both_succeed_and_leave_the_link() {
        let home = tempfile::tempdir().unwrap();
        let l = link(home.path());
        let bin = Path::new("/Applications/Myna.app/Contents/MacOS/myna");
        install(&l, bin).unwrap();
        std::thread::scope(|s| {
            for _ in 0..2 {
                s.spawn(|| (0..300).for_each(|_| install(&l, bin).unwrap()));
            }
        });
        assert!(linked(&l, bin));
        assert_eq!(std::fs::read_dir(l.parent().unwrap()).unwrap().count(), 1, "no temporary link left behind");
    }

    #[test]
    fn a_dev_build_or_a_translocated_app_is_refused() {
        assert!(refuse(Path::new("/Applications/Myna.app/Contents/MacOS/myna"), false).is_none());
        assert!(refuse(Path::new("/Users/me/myna/src-tauri/target/debug/myna"), true).unwrap().contains("dev build"));
        let moved = Path::new("/private/var/folders/x/T/AppTranslocation/1A2B/d/Myna.app/Contents/MacOS/myna");
        assert!(refuse(moved, false).unwrap().contains("Applications folder"));
    }
}
