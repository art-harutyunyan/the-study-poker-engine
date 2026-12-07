//! Native same-process tests confined to exclusive inert temporary fixtures.
//! T01.2B BLOCKED: the reparse regression intentionally remains a failing gate.
//! Do not ignore it or weaken sharing. Rooted namespace acquisition, filesystem/
//! locality certification, delete-pending/hard-link/mapping coverage, and all
//! T01.2C process-image/loader/parent-child work remain unimplemented/unverified.
//! RED: cargo test --locked --test pe3_directory_lease => 4 failed, 2 shared passed.
//! Initial directory subset GREEN: same command => 6 passed.
//! Native contradiction: same target, exact reparse regression => 1 failed.
//! Fixture cleanup initially could not remove a junction via remove_file; the
//! test-owned residue was removed nonrecursively after inspecting its owned target.
//! Cleanup now uses non-following attributes and remove_dir for directory links.
#![cfg(windows)]
#[path = "support/pe3_artifact_lease.rs"]
mod artifact;
#[path = "support/pe3_directory_lease.rs"]
mod directory;
use directory::DirectoryLease;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SERIAL: AtomicU64 = AtomicU64::new(0);
struct Fixture {
    root: PathBuf,
    path: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "pe3-directory-{}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let fixture = Self {
            path: root.join("inert.bin"),
            root,
        };
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&fixture.path)
            .unwrap()
            .write_all(b"inert directory lease fixture")
            .unwrap();
        fixture
    }
    fn directory(&self) -> PathBuf {
        let path = self.root.join("directory");
        fs::create_dir(&path).unwrap();
        path
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        assert!(self.root.starts_with(std::env::temp_dir()));
        assert!(
            self.root
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("pe3-directory-")
        );
        // Only immediate known-depth entries; never recursive traversal or following links.
        let cleanup = || -> std::io::Result<()> {
            for entry in fs::read_dir(&self.root)? {
                let entry = entry?;
                if fs::symlink_metadata(entry.path())?.file_attributes() & 0x10 != 0 {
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
fn write_directory(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    OpenOptions::new()
        .access_mode(0x40000000)
        .share_mode(7)
        .custom_flags(0x02000000)
        .open(path)
}
#[test]
fn directory_identity_is_stable() {
    let f = Fixture::new();
    let path = f.directory();
    let lease = DirectoryLease::open(&path).unwrap();
    let first = lease.identity().unwrap();
    assert!(first.same_object(&lease.identity().unwrap()));
    assert_ne!(first.attributes & 0x10, 0);
}
#[test]
fn directory_conflicting_write_is_blocked_with_positive_controls() {
    let f = Fixture::new();
    let path = f.directory();
    drop(write_directory(&path).unwrap());
    let lease = DirectoryLease::open(&path).unwrap();
    assert_eq!(write_directory(&path).unwrap_err().raw_os_error(), Some(32));
    drop(lease);
    drop(write_directory(&path).unwrap());
}
#[test]
fn directory_rename_blocked_then_allowed() {
    let f = Fixture::new();
    let path = f.directory();
    let to = f.root.join("renamed");
    let lease = DirectoryLease::open(&path).unwrap();
    assert!(fs::rename(&path, &to).is_err());
    drop(lease);
    fs::rename(&path, &to).unwrap();
}
#[test]
fn empty_directory_delete_blocked_then_allowed() {
    let f = Fixture::new();
    let path = f.directory();
    let lease = DirectoryLease::open(&path).unwrap();
    assert!(fs::remove_dir(&path).is_err());
    drop(lease);
    fs::remove_dir(&path).unwrap();
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn DeviceIoControl(
        handle: *mut std::ffi::c_void,
        code: u32,
        input: *const std::ffi::c_void,
        input_size: u32,
        output: *mut std::ffi::c_void,
        output_size: u32,
        returned: *mut u32,
        overlapped: *mut std::ffi::c_void,
    ) -> i32;
}
fn set_junction(
    path: &std::path::Path,
    target: &std::path::Path,
    access: u32,
) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    // Test-owned empty directories only, no privilege enablement. Mount-point
    // buffers refer exclusively to another location inside this same fixture.
    let file = OpenOptions::new()
        .access_mode(access)
        .share_mode(7)
        .custom_flags(0x02000000 | 0x00200000)
        .open(path)?;
    let substitute: Vec<u16> = format!(r"\??\{}", target.display())
        .encode_utf16()
        .collect();
    let print: Vec<u16> = target
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .collect();
    let data_size = 8 + (substitute.len() + print.len() + 2) * 2;
    let mut data = Vec::new();
    data.extend_from_slice(&0xA0000003u32.to_le_bytes());
    data.extend_from_slice(&(data_size as u16).to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    for field in [
        0,
        (substitute.len() * 2) as u16,
        ((substitute.len() + 1) * 2) as u16,
        (print.len() * 2) as u16,
    ] {
        data.extend_from_slice(&field.to_le_bytes());
    }
    for word in substitute.into_iter().chain([0]).chain(print).chain([0]) {
        data.extend_from_slice(&word.to_le_bytes());
    }
    let mut returned = 0;
    // SAFETY: live owned handle, valid mount-point buffer and DWORD output;
    // synchronous call, no output buffer, no ownership transfer.
    if unsafe {
        DeviceIoControl(
            file.as_raw_handle(),
            0x000900A4,
            data.as_ptr().cast(),
            data.len() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

#[test]
fn directory_lease_blocks_in_place_reparse_mutation_with_native_controls() {
    let f = Fixture::new();
    let path = f.directory();
    let target = f.root.join("target");
    fs::create_dir(&target).unwrap();
    // Establish real fixture feasibility with ordinary write access, then restore
    // an ordinary directory. remove_dir removes the junction, never its target.
    set_junction(&path, &target, 0x40000000).unwrap();
    fs::remove_dir(&path).unwrap();
    fs::create_dir(&path).unwrap();
    let attribute_only_before = set_junction(&path, &target, 0x100);
    match attribute_only_before {
        Ok(()) => {
            fs::remove_dir(&path).unwrap();
            fs::create_dir(&path).unwrap();
        }
        Err(error) => assert_eq!(error.raw_os_error(), Some(5)),
    }
    let lease = DirectoryLease::open(&path).unwrap();
    let write_result = set_junction(&path, &target, 0x40000000);
    let attribute_result = set_junction(&path, &target, 0x100);
    assert!(
        write_result.is_err(),
        "write-access reparse mutation bypassed the lease"
    );
    assert!(
        attribute_result.is_err(),
        "attribute-only reparse mutation bypassed the lease"
    );
    drop(lease);
    set_junction(&path, &target, 0x40000000).unwrap();
}
