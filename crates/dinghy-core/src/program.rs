//! Where this program's own file is, and whether winget put it there.
//!
//! winget starts programs through links: `...\WinGet\Links\dinghy.exe` points at the real file in
//! `...\WinGet\Packages\BitDinghy.BitDinghy_<source>\`. Windows tells a program the name it was
//! started by, so without looking further BitDinghy would take the shared `Links` folder for its
//! own. (Linux already gives the real file.)

use std::path::{Component, Path, PathBuf};

/// BitDinghy's name in winget. winget names the folder it installs into after it.
const WINGET_ID: &str = "BitDinghy.BitDinghy";

/// This program's real file: links to the file itself are followed. Links on the way to its folder
/// are kept, because they can be there to stay the same (Scoop's `current` folder).
pub fn file() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|exe| real_file(&exe))
}

/// Whether winget installed this program. winget throws the program's folder away at every update,
/// with everything the program keeps in it, so nothing may be kept there.
pub fn installed_by_winget() -> bool {
    std::env::current_exe().is_ok_and(|exe| is_wingets(&exe) || is_wingets(&real_file(&exe)))
}

fn real_file(exe: &Path) -> PathBuf {
    let mut file = exe.to_path_buf();
    // A link may point at another link; more than a few means they go round in a circle.
    for _ in 0..8 {
        let Ok(target) = std::fs::read_link(&file) else {
            break;
        };
        file = match file.parent() {
            Some(folder) => folder.join(target), // (an absolute target replaces the folder)
            None => target,
        };
    }
    file
}

fn is_wingets(file: &Path) -> bool {
    let folders: Vec<String> = file
        .parent()
        .into_iter()
        .flat_map(Path::components)
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().to_lowercase()),
            _ => None,
        })
        .collect();
    let package = format!("{}_", WINGET_ID.to_lowercase());
    folders.iter().any(|name| name.starts_with(&package))
        || folders.ends_with(&["winget".to_string(), "links".to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The path with this system's own separators, so the tests run on Windows and Linux.
    fn path(parts: &[&str]) -> PathBuf {
        parts.iter().collect()
    }

    #[test]
    fn wingets_folders_are_recognized() {
        let local = ["Users", "you", "AppData", "Local", "Microsoft", "WinGet"];
        let with = |rest: &[&str]| path(&[&local[..], rest].concat());
        for theirs in [
            with(&["Links", "dinghy.exe"]),
            with(&[
                "Packages",
                "BitDinghy.BitDinghy_Microsoft.Winget.Source_8wekyb3d8bbwe",
                "BitDinghy.exe",
            ]),
            path(&[
                "Program Files",
                "WinGet",
                "Packages",
                "bitdinghy.bitdinghy__DefaultSource",
                "old",
                "dinghy.exe",
            ]),
        ] {
            assert!(is_wingets(&theirs), "{}", theirs.display());
        }
        for ours in [
            path(&["Tools", "BitDinghy", "BitDinghy.exe"]),
            path(&["Tools", "BitDinghy.BitDinghy", "BitDinghy.exe"]),
            path(&["Tools", "Links", "dinghy.exe"]),
            path(&["scoop", "apps", "bitdinghy", "current", "dinghy.exe"]),
            path(&["BitDinghy.exe"]),
        ] {
            assert!(!is_wingets(&ours), "{}", ours.display());
        }
    }

    #[test]
    fn a_link_to_the_program_is_followed_but_a_linked_folder_is_kept() {
        let work = tempfile::tempdir().unwrap();
        let version = work.path().join("0.2.1");
        std::fs::create_dir(&version).unwrap();
        let program = version.join("dinghy.exe");
        std::fs::write(&program, b"x").unwrap();
        assert_eq!(real_file(&program), program);

        let link = work.path().join("link.exe");
        if link_file(&program, &link).is_err() {
            return; // Windows without the right to make links
        }
        assert_eq!(real_file(&link), program);
        let relative = work.path().join("relative.exe");
        link_file(Path::new("link.exe"), &relative).unwrap();
        assert_eq!(real_file(&relative), program);

        // Scoop: apps\bitdinghy\current is a link to the newest version's folder.
        let current = work.path().join("current");
        link_folder(&version, &current).unwrap();
        assert_eq!(
            real_file(&current.join("dinghy.exe")),
            current.join("dinghy.exe")
        );

        let circle = work.path().join("circle.exe");
        link_file(&circle, &circle).unwrap();
        assert_eq!(real_file(&circle), circle, "a circle ends");
    }

    #[cfg(unix)]
    use std::os::unix::fs::{symlink as link_file, symlink as link_folder};
    #[cfg(windows)]
    use std::os::windows::fs::{symlink_dir as link_folder, symlink_file as link_file};
}
