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

/// Links `link` to `bin`, making its folder when needed.
pub fn install(link: &Path, bin: &Path) -> Result<(), String> {
    let shown = link.display();
    match std::fs::symlink_metadata(link) {
        Ok(m) if m.file_type().is_symlink() => std::fs::remove_file(link).map_err(|e| format!("Couldn't replace {shown}: {e}"))?,
        Ok(_) => return Err(TAKEN.into()),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Couldn't check {shown}: {e}")),
    }
    if let Some(dir) = link.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't make {}: {e}", dir.display()))?;
    }
    std::os::unix::fs::symlink(bin, link).map_err(|e| format!("Couldn't link {shown}: {e}"))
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
}
