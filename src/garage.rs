//! The garage: which engines have been taken to redline, saved between runs.
//!
//! The file is plain text with one engine code per line, so it is easy to read,
//! back up or edit. It is the only thing tenka ever writes.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

const HEADER: &str = "# tenka garage: engines taken to redline\n";
/// Far more than a full garage needs. Anything longer is not our file.
const MAX_BYTES: u64 = 64 * 1024;
const MAX_CODE: usize = 32;

#[derive(Debug, Default)]
pub struct Garage {
    /// `None` keeps the garage in memory only.
    path: Option<PathBuf>,
    /// Also holds codes this version does not know, so they are never lost.
    codes: BTreeSet<String>,
}

impl Garage {
    /// Opens a saved garage. A missing file is an empty garage.
    ///
    /// When the file is there but cannot be read, the garage still works but is
    /// not saved, so that the file is never overwritten with less.
    pub fn open(path: Option<PathBuf>) -> (Self, Option<String>) {
        let Some(path) = path else {
            let problem = "garage not saved: no home folder found";
            return (Self::default(), Some(problem.into()));
        };
        match read(&path) {
            Ok(codes) => {
                let path = Some(path);
                (Garage { path, codes }, None)
            }
            Err(error) => {
                let problem = format!("garage not loaded: {error}");
                (Self::default(), Some(problem))
            }
        }
    }

    pub fn contains(&self, code: &str) -> bool {
        self.codes.contains(code)
    }

    /// Adds an engine and saves. Returns whether it is new.
    pub fn collect(&mut self, code: &str) -> io::Result<bool> {
        if !self.codes.insert(code.to_owned()) {
            return Ok(false);
        }
        if let Some(path) = &self.path {
            // Another window may have saved something since we last read it.
            self.codes.extend(read(path)?);
            write(path, &self.codes)?;
        }
        Ok(true)
    }
}

/// Where the garage lives for this user.
pub fn default_path() -> Option<PathBuf> {
    let base = data_folder(
        std::env::consts::OS,
        |name| std::env::var_os(name),
        std::env::home_dir(),
    )?;
    Some(base.join("tenka").join("garage.txt"))
}

fn data_folder(
    os: &str,
    var: impl Fn(&str) -> Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    // The specifications for these variables say to ignore relative paths.
    let absolute = |p: PathBuf| p.is_absolute().then_some(p);
    let from_var = |name| var(name).map(PathBuf::from).and_then(absolute);
    let home = home.and_then(absolute);
    match os {
        "windows" => from_var("APPDATA"),
        "macos" => home.map(|h| h.join("Library/Application Support")),
        _ => from_var("XDG_DATA_HOME").or_else(|| home.map(|h| h.join(".local/share"))),
    }
}

fn read(path: &Path) -> io::Result<BTreeSet<String>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::Error::other("the file is too large"));
    }
    let text = String::from_utf8_lossy(&bytes);
    let codes = text.lines().map(str::trim).filter(|line| is_code(line));
    Ok(codes.map(str::to_owned).collect())
}

/// Damaged lines and comments are skipped.
fn is_code(line: &str) -> bool {
    let valid = |c: char| c.is_ascii_alphanumeric() || c == '-';
    (1..=MAX_CODE).contains(&line.len()) && line.chars().all(valid)
}

/// Writes a new file next to the old one and swaps them, so that a crash or a
/// full disk never leaves half a garage behind.
fn write(path: &Path, codes: &BTreeSet<String>) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut text = HEADER.to_owned();
    for code in codes {
        text.push_str(code);
        text.push('\n');
    }
    // If the file is a link, such as into a backed-up folder, keep the link.
    let path = &fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = File::create(&temporary)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A folder of its own for each test, removed afterwards.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("tenka-test-{}-{n}", std::process::id());
            let path = std::env::temp_dir().join(name);
            fs::create_dir_all(&path).unwrap();
            Folder(path)
        }

        fn file(&self) -> PathBuf {
            self.0.join("tenka").join("garage.txt")
        }

        fn with(text: &[u8]) -> Self {
            let folder = Self::new();
            fs::create_dir_all(folder.0.join("tenka")).unwrap();
            fs::write(folder.file(), text).unwrap();
            folder
        }

        fn open(&self) -> Garage {
            let (garage, problem) = Garage::open(Some(self.file()));
            assert_eq!(problem, None);
            garage
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn progress_survives_a_restart() {
        let folder = Folder::new();
        let mut garage = folder.open();
        assert!(garage.collect("2JZ-GTE").unwrap());
        assert!(!garage.collect("2JZ-GTE").unwrap());
        assert!(garage.collect("13B-REW").unwrap());

        let garage = folder.open();
        assert!(garage.contains("2JZ-GTE") && garage.contains("13B-REW"));
        assert!(!garage.contains("F20C"));
        // No temporary files are left behind.
        assert_eq!(fs::read_dir(folder.0.join("tenka")).unwrap().count(), 1);
    }

    #[test]
    fn two_windows_do_not_undo_each_other() {
        let folder = Folder::new();
        let (mut a, mut b) = (folder.open(), folder.open());
        a.collect("F20C").unwrap();
        b.collect("B16B").unwrap();
        let garage = folder.open();
        assert!(garage.contains("F20C") && garage.contains("B16B"));
    }

    #[test]
    fn damaged_lines_are_skipped_and_the_rest_is_kept() {
        let folder =
            Folder::with(b"# note\r\n2JZ-GTE\r\n\xff\xfe\x00\n\x1b[31mF20C\n  B16B  \nNEW-1\n");
        let mut garage = folder.open();
        assert!(garage.contains("2JZ-GTE") && garage.contains("B16B"));
        assert!(!garage.contains("F20C"));
        // A code from a newer version is still there after saving.
        garage.collect("EJ207").unwrap();
        assert!(folder.open().contains("NEW-1"));
    }

    #[test]
    fn an_unreadable_file_is_reported_and_left_alone() {
        let huge = vec![b'A'; MAX_BYTES as usize + 10];
        let folder = Folder::with(&huge);
        let (mut garage, problem) = Garage::open(Some(folder.file()));
        assert!(problem.unwrap().contains("too large"));
        assert!(garage.collect("F20C").unwrap());
        assert_eq!(fs::read(folder.file()).unwrap(), huge);
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_file_stays_a_link() {
        let folder = Folder::with(b"");
        let real = folder.0.join("backup.txt");
        fs::rename(folder.file(), &real).unwrap();
        std::os::unix::fs::symlink(&real, folder.file()).unwrap();
        folder.open().collect("F20C").unwrap();
        assert!(fs::symlink_metadata(folder.file()).unwrap().is_symlink());
        assert!(fs::read_to_string(&real).unwrap().contains("F20C"));
    }

    #[test]
    fn a_failed_save_is_reported() {
        let folder = Folder::with(b"");
        // A file stands where the folder should be.
        let path = folder.file().join("garage.txt");
        let mut garage = Garage {
            path: Some(path),
            codes: BTreeSet::new(),
        };
        assert!(garage.collect("F20C").is_err());
        assert!(garage.contains("F20C"));
    }

    #[cfg(unix)]
    #[test]
    fn each_system_uses_its_own_folder() {
        let home = || Some(PathBuf::from("/home/me"));
        let none = |_: &str| None;
        let folder = |os, home| data_folder(os, none, home);
        assert_eq!(
            folder("linux", home()),
            Some(PathBuf::from("/home/me/.local/share"))
        );
        assert_eq!(
            folder("macos", home()),
            Some(PathBuf::from("/home/me/Library/Application Support"))
        );
        assert_eq!(folder("linux", None), None);

        let xdg = |name: &str| (name == "XDG_DATA_HOME").then(|| "/data".into());
        assert_eq!(data_folder("linux", xdg, home()), Some("/data".into()));
        let relative = |_: &str| Some("data".into());
        assert_eq!(data_folder("windows", relative, home()), None);
    }
}
