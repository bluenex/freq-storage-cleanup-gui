use std::ffi::CString;

use super::types::DiskSpace;

/// Total and free bytes on the data volume.
#[cfg(target_os = "macos")]
pub fn disk_space() -> Option<DiskSpace> {
    let path = CString::new("/System/Volumes/Data").ok()?;
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(path.as_ptr(), &mut stat) } != 0 {
        return None;
    }
    let block = u64::from(stat.f_bsize);
    Some(DiskSpace {
        total: stat.f_blocks * block,
        free: stat.f_bavail * block,
    })
}

/// Total and free bytes on the filesystem that holds `$HOME`, where most targets live.
#[cfg(not(target_os = "macos"))]
pub fn disk_space() -> Option<DiskSpace> {
    use std::os::unix::ffi::OsStrExt;

    let path = CString::new(crate::rules::home().as_os_str().as_bytes()).ok()?;
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        return None;
    }
    let block = stat.f_frsize as u64;
    Some(DiskSpace {
        total: stat.f_blocks as u64 * block,
        free: stat.f_bavail as u64 * block,
    })
}
