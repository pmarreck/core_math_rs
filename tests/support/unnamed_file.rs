// A result file with no directory entry.
//
// The oracle writes its results to a path. A named file in the temp directory
// stays there when the test process is killed, and that directory is often a
// memory-backed filesystem. The file is created with Linux
// `O_TMPFILE` (or created and unlinked), so the kernel frees it when the last
// handle closes, including when the process is killed. The oracle opens it
// through `/proc/<pid>/fd/<n>`.

use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Linux `O_TMPFILE` (`__O_TMPFILE | O_DIRECTORY`, octal 020200000).
const O_TMPFILE: i32 = 0o20200000;

/// Opens a readable and writable file in `std::env::temp_dir` that has no name.
/// The path is how another process opens the same file.
pub fn open() -> (File, PathBuf) {
    open_in(&std::env::temp_dir())
}

/// Opens a readable and writable file in `directory` that has no name.
pub fn open_in(directory: &Path) -> (File, PathBuf) {
    let file = match unnamed(directory) {
        Ok(file) => file,
        Err(error) if unsupported(&error) => create_and_unlink(directory),
        Err(error) => panic!(
            "cannot open an unnamed result file in {}: {error}",
            directory.display()
        ),
    };
    let path = PathBuf::from(format!(
        "/proc/{}/fd/{}",
        std::process::id(),
        file.as_raw_fd()
    ));
    (file, path)
}

fn unnamed(directory: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .mode(0o600)
        .custom_flags(O_TMPFILE)
        .open(directory)
}

fn unsupported(error: &std::io::Error) -> bool {
    // ENOTSUP (95) and EINVAL (22): the filesystem or the kernel has no O_TMPFILE.
    matches!(error.raw_os_error(), Some(95 | 22)) || error.kind() == ErrorKind::Unsupported
}

fn create_and_unlink(directory: &Path) -> File {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = directory.join(format!(
        "core-math-rs-result-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&name)
        .unwrap_or_else(|error| {
            panic!(
                "cannot create an unnamed result file in {}: {error}",
                directory.display()
            )
        });
    fs::remove_file(&name).unwrap_or_else(|error| {
        panic!("cannot unlink the result file {}: {error}", name.display())
    });
    file
}
