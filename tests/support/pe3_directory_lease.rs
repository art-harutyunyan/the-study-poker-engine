//! BLOCKED T01.2B feasibility finding, not namespace protection.
//! FILE_SHARE_READ blocked GENERIC_WRITE and delete/rename in owned fixtures,
//! but FILE_WRITE_ATTRIBUTES (0x100) plus FSCTL_SET_REPARSE_POINT succeeded while
//! this lease remained held. Therefore this is NOT a protective namespace lease.
//! Implementation stopped before a namespace abstraction or T01.2C was begun.
//! No hashing, approval, process, wrapper or calculation integration exists.
//! Native evidence and failing regression are in tests/pe3_directory_lease.rs.
//! https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew
//! https://learn.microsoft.com/en-us/windows/win32/fileio/file-access-rights-constants
//! https://learn.microsoft.com/en-us/windows/win32/api/winioctl/ni-winioctl-fsctl_set_reparse_point
use crate::artifact::FileIdentity;
use std::fs::File;
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

#[derive(Debug)]
pub struct DirectoryLease {
    file: File,
}
impl DirectoryLease {
    pub fn open(path: &Path) -> io::Result<Self> {
        crate::artifact::validate_path(path)?;
        let file = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .custom_flags(0x02000000 | 0x00200000)
            .open(path)?;
        crate::artifact::ensure_noninheritable(&file)?;
        crate::artifact::inspect(&file, true)?;
        Ok(Self { file })
    }
    pub fn identity(&self) -> io::Result<FileIdentity> {
        crate::artifact::inspect(&self.file, true)
    }
}
