//! T01.2A only: retained-handle identity and a read-only file lease.
//! No hashing, approval, manifest integration, execution or process APIs.
//! Ancestor leases, canonical namespace/reparse-target protection, executable
//! mapping, suspended-parent/child binding, Jobs and READY/START are deferred.
//! File IDs describe one local object, not approved content or a stable path.
//! IDs may be reused after deletion; matching IDs do not attest file bytes.
//!
//! Official contracts:
//! https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html
//! https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
//! https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-getfileinformationbyhandleex
//! https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_id_info
//! https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_standard_info
//!
//! Observed tests: Windows 10.0.26200, C: NTFS, inert local Temp files only.
//! Reparse/delete-pending rejection is implemented but not exercised by special
//! fixtures. Remote/non-NTFS volumes, writable mappings, hard links, ancestor
//! mutation and executable-loader compatibility are not established here.

use std::ffi::c_void;
use std::fs::File;
use std::io::{self, Read};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

#[repr(C)]
#[derive(Default)]
struct NativeId {
    volume: u64,
    id: [u8; 16],
}
#[repr(C)]
#[derive(Default)]
struct NativeStandard {
    allocation: i64,
    length: i64,
    links: u32,
    delete_pending: u8,
    directory: u8,
}
#[repr(C)]
#[derive(Default)]
struct NativeAttributes {
    attributes: u32,
    reparse_tag: u32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetHandleInformation(handle: *mut c_void, flags: *mut u32) -> i32;
    fn GetFileInformationByHandleEx(
        handle: *mut c_void,
        class: i32,
        info: *mut c_void,
        size: u32,
    ) -> i32;
    fn GetFileType(handle: *mut c_void) -> u32;
    fn SetLastError(error: u32);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume_serial: u64,
    pub file_id: [u8; 16],
    pub length: u64,
    pub attributes: u32,
}

impl FileIdentity {
    pub fn same_object(&self, other: &Self) -> bool {
        self.volume_serial == other.volume_serial && self.file_id == other.file_id
    }
}

/// Sole File owner; no Clone, public raw-handle access or ownership transfer.
/// Dropping the File releases the lease. This does not protect ancestor paths.
#[derive(Debug)]
pub struct ArtifactLease {
    file: File,
}

impl ArtifactLease {
    pub fn open(path: &Path) -> io::Result<Self> {
        Self::open_with_query(path, |file| inspect(file, false))
    }

    pub fn identity(&self) -> io::Result<FileIdentity> {
        inspect(&self.file, false)
    }

    fn open_with_query(
        path: &Path,
        query: impl FnOnce(&File) -> io::Result<FileIdentity>,
    ) -> io::Result<Self> {
        validate_path(path)?;
        // read(true) + neither create nor truncate => OPEN_EXISTING. The final
        // component is opened without following a reparse point, then rejected
        // from retained-handle attributes. BACKUP_SEMANTICS permits directory
        // handles solely so we can inspect and reject them; no privilege enabled.
        let file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .custom_flags(0x00200000 | 0x02000000)
            .open(path)?;
        ensure_noninheritable(&file)?;
        query(&file)?;
        Ok(Self { file })
    }
}

pub(super) fn ensure_noninheritable(file: &File) -> io::Result<()> {
    let mut flags = 0;
    // SAFETY: borrowed handle is live; out pointer has valid DWORD storage.
    if unsafe { GetHandleInformation(file.as_raw_handle(), &mut flags) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if flags & 1 != 0 {
        return Err(io::Error::other("inheritable artifact handle rejected"));
    }
    Ok(())
}

impl Read for ArtifactLease {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.file.read(buffer)
    }
}

// Private only: each caller must pair its class with the corresponding repr(C)
// Win32 structure. File owns the handle throughout the synchronous call.
unsafe fn query<T: Default>(file: &File, class: i32) -> io::Result<T> {
    let mut value = T::default();
    // SAFETY: caller supplies the correct class/structure; output storage is live
    // and exactly size_of::<T>() bytes. No handle ownership is transferred.
    if unsafe {
        GetFileInformationByHandleEx(
            file.as_raw_handle(),
            class,
            (&mut value as *mut T).cast(),
            std::mem::size_of::<T>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(value)
}

// Shared retained-handle query; callers specify the required object kind.
pub(super) fn inspect(file: &File, directory: bool) -> io::Result<FileIdentity> {
    // SAFETY: a live File handle is borrowed. Clear the thread's last error so
    // FILE_TYPE_UNKNOWN can be distinguished from a failed native query.
    let kind = unsafe {
        SetLastError(0);
        GetFileType(file.as_raw_handle())
    };
    if kind == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(0) {
            return Err(error);
        }
    }
    if kind != 1 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "artifact is not a disk file",
        ));
    }
    // SAFETY: documented FileAttributeTagInfo=9, FileStandardInfo=1 and
    // FileIdInfo=18 are paired with their exact corresponding repr(C) layouts.
    let attributes: NativeAttributes = unsafe { query(file, 9)? };
    let standard: NativeStandard = unsafe { query(file, 1)? };
    if attributes.attributes & (0x40 | 0x400) != 0
        || (attributes.attributes & 0x10 != 0) != directory
        || attributes.reparse_tag != 0
        || (standard.directory != 0) != directory
        || standard.delete_pending != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "directory, device, reparse or delete-pending artifact",
        ));
    }
    let length = u64::try_from(standard.length)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "negative file length"))?;
    let id: NativeId = unsafe { query(file, 18)? };
    Ok(FileIdentity {
        volume_serial: id.volume,
        file_id: id.id,
        length,
        attributes: attributes.attributes,
    })
}

pub(super) fn validate_path(path: &Path) -> io::Result<()> {
    // A deliberately limited representation gate, not canonicalization or an
    // ancestor/reparse guarantee. Normal absolute drive-letter representation
    // only; this does not establish that the drive is local or uses NTFS.
    let valid = path.to_str().is_some_and(|path| {
        let bytes = path.as_bytes();
        bytes.len() > 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && bytes[2] == b'\\'
            && path[3..].split('\\').all(|part| {
                let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
                !part.is_empty()
                    && !part.ends_with(['.', ' '])
                    && !part
                        .chars()
                        .any(|c| c.is_control() || "<>:\"/|?*".contains(c))
                    && !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                    && !(stem.len() == 4
                        && (stem.starts_with("COM") || stem.starts_with("LPT"))
                        && matches!(stem.as_bytes()[3], b'1'..=b'9'))
            })
    });
    if !valid {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsupported artifact path representation",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lease_handle_is_not_inheritable() {
        let fixture = crate::Fixture::new();
        let lease = ArtifactLease::open(&fixture.path).unwrap();
        let mut flags = 0;
        // SAFETY: File owns the live handle and flags points to a valid DWORD.
        assert_ne!(
            unsafe { GetHandleInformation(lease.file.as_raw_handle(), &mut flags) },
            0
        );
        assert_eq!(flags & 1, 0);
    }

    #[test]
    fn identity_query_error_closes_acquired_handle() {
        let fixture = crate::Fixture::new();
        let result = ArtifactLease::open_with_query(&fixture.path, |file| {
            // SAFETY: deliberately invalid information class cannot produce a
            // valid output structure; API must reject, never return identity.
            let _: NativeId = unsafe { query(file, i32::MAX)? };
            Err(io::Error::other("unsupported class unexpectedly succeeded"))
        });
        assert_eq!(result.unwrap_err().raw_os_error(), Some(87));
        std::fs::OpenOptions::new()
            .write(true)
            .open(&fixture.path)
            .unwrap();
    }
}
