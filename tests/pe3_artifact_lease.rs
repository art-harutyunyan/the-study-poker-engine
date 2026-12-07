//! Windows-native, same-process tests on disposable inert files only.
//! Exact target: cargo test --locked --test pe3_artifact_lease
//! Non-Windows: explicitly not compiled; zero tests is not native verification.
#![cfg(windows)]

#[path = "support/pe3_artifact_lease.rs"]
mod lease;
use lease::ArtifactLease;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const DATA: &[u8] = b"inert T01.2A fixture\n";
static SERIAL: AtomicU64 = AtomicU64::new(0);

struct Fixture {
    root: PathBuf,
    path: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pe3-lease-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        // Exclusive creation: never take ownership of an existing location.
        fs::create_dir(&root).unwrap();
        let fixture = Self {
            path: root.join("inert.bin"),
            root,
        };
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&fixture.path)
            .unwrap();
        file.write_all(DATA).unwrap();
        fixture
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        // No recursive deletion: only immediate entries in this exclusively
        // created test directory. No fixture has a nested directory tree.
        assert!(self.root.starts_with(std::env::temp_dir()));
        assert!(
            self.root
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("pe3-lease-")
        );
        let cleanup = || -> std::io::Result<()> {
            for entry in fs::read_dir(&self.root)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    fs::remove_dir(entry.path())?;
                } else {
                    fs::remove_file(entry.path())?;
                }
            }
            fs::remove_dir(&self.root)
        };
        if let Err(error) = cleanup() {
            if std::thread::panicking() {
                eprintln!("fixture cleanup failed: {error}");
            } else {
                panic!("fixture cleanup failed: {error}");
            }
        }
    }
}

#[test]
fn acquire_existing_regular_file() {
    let f = Fixture::new();
    ArtifactLease::open(&f.path).unwrap();
}
#[test]
fn missing_file_rejected_without_creation() {
    let f = Fixture::new();
    let absent = f.root.join("absent.bin");
    let error = ArtifactLease::open(&absent).unwrap_err();
    assert_eq!(error.raw_os_error(), Some(2));
    assert!(!absent.exists());
}
#[test]
fn directory_rejected_and_error_path_releases_handle() {
    let f = Fixture::new();
    let dir = f.root.join("directory");
    fs::create_dir(&dir).unwrap();
    assert!(ArtifactLease::open(&dir).is_err());
    fs::remove_dir(&dir).unwrap();
}
#[test]
fn read_inert_contents_through_lease() {
    let f = Fixture::new();
    let mut lease = ArtifactLease::open(&f.path).unwrap();
    let mut data = Vec::new();
    lease.read_to_end(&mut data).unwrap();
    assert_eq!(data, DATA);
}
#[test]
fn repeated_queries_have_stable_object_identity() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    let first = lease.identity().unwrap();
    let second = lease.identity().unwrap();
    assert_eq!(first, second);
    assert!(first.same_object(&second));
}
#[test]
fn independently_created_files_have_distinct_identities() {
    let a = Fixture::new();
    let b = Fixture::new();
    let a = ArtifactLease::open(&a.path).unwrap();
    let b = ArtifactLease::open(&b.path).unwrap();
    assert!(!a.identity().unwrap().same_object(&b.identity().unwrap()));
}
#[test]
fn identity_length_and_regular_attributes_match_fixture() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    let id = lease.identity().unwrap();
    assert_eq!(id.length, DATA.len() as u64);
    assert_eq!(id.attributes & (0x10 | 0x400), 0);
}
#[test]
fn compatible_readers_and_second_lease_are_allowed() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    File::open(&f.path).unwrap();
    let other = ArtifactLease::open(&f.path).unwrap();
    assert!(
        lease
            .identity()
            .unwrap()
            .same_object(&other.identity().unwrap())
    );
}
#[test]
fn write_access_is_denied_while_held() {
    let f = Fixture::new();
    let _lease = ArtifactLease::open(&f.path).unwrap();
    assert_eq!(
        OpenOptions::new()
            .write(true)
            .open(&f.path)
            .unwrap_err()
            .raw_os_error(),
        Some(32)
    );
}
#[test]
fn truncate_is_denied_without_content_change() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    assert_eq!(
        OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(&f.path)
            .unwrap_err()
            .raw_os_error(),
        Some(32)
    );
    drop(lease);
    assert_eq!(fs::read(&f.path).unwrap(), DATA);
}
#[test]
fn create_overwrite_is_denied_without_content_change() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    assert_eq!(File::create(&f.path).unwrap_err().raw_os_error(), Some(32));
    drop(lease);
    assert_eq!(fs::read(&f.path).unwrap(), DATA);
}
#[test]
fn delete_is_denied_until_drop() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    assert!(fs::remove_file(&f.path).is_err());
    assert!(f.path.exists());
    drop(lease);
    fs::remove_file(&f.path).unwrap();
}
#[test]
fn leaf_rename_is_denied_until_drop() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    let to = f.root.join("renamed.bin");
    assert!(fs::rename(&f.path, &to).is_err());
    assert!(!to.exists());
    drop(lease);
    fs::rename(&f.path, &to).unwrap();
}
#[test]
fn replacement_of_leased_leaf_is_denied() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    let source = f.root.join("replacement.bin");
    fs::write(&source, b"replacement inert data").unwrap();
    assert!(fs::rename(&source, &f.path).is_err());
    drop(lease);
    assert_eq!(fs::read(&f.path).unwrap(), DATA);
    fs::rename(&source, &f.path).unwrap();
    assert_eq!(fs::read(&f.path).unwrap(), b"replacement inert data");
}
#[test]
fn existing_writer_blocks_lease_then_recovery_succeeds() {
    let f = Fixture::new();
    // Writer allows all sharing, so rejection must come from the lease contract.
    let writer = OpenOptions::new()
        .write(true)
        .share_mode(7)
        .open(&f.path)
        .unwrap();
    assert_eq!(
        ArtifactLease::open(&f.path).unwrap_err().raw_os_error(),
        Some(32)
    );
    drop(writer);
    let lease = ArtifactLease::open(&f.path).unwrap();
    drop(lease);
    OpenOptions::new().write(true).open(&f.path).unwrap();
}
#[test]
fn drop_restores_write_and_normal_cleanup() {
    let f = Fixture::new();
    let lease = ArtifactLease::open(&f.path).unwrap();
    drop(lease);
    fs::write(&f.path, b"new inert data").unwrap();
    fs::remove_file(&f.path).unwrap();
}
#[test]
fn repeated_acquire_release_does_not_leak_access() {
    let f = Fixture::new();
    for _ in 0..32 {
        let lease = ArtifactLease::open(&f.path).unwrap();
        lease.identity().unwrap();
        drop(lease);
    }
    fs::remove_file(&f.path).unwrap();
}
#[test]
fn obvious_unsupported_paths_are_rejected() {
    for path in [
        "relative.bin",
        r"\\server\share\file",
        r"\\?\C:\file",
        r"C:\file:stream",
        r"C:\..\file",
        r"C:\NUL",
    ] {
        assert_eq!(
            ArtifactLease::open(std::path::Path::new(path))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
}
