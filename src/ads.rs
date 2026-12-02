//! Alternate data streams (NTFS ADS).
//!
//! Windows stores extra payloads next to a file (`file.txt:Zone.Identifier`).
//! Explorer and most tools hide them, yet they consume disk space. When the
//! scanner is asked to count streams it calls `FindFirstStreamW` /
//! `FindNextStreamW` once per file and sums the named streams.
//!
//! On other platforms this is a no-op so callers need no `cfg` branches.

use std::io;
use std::path::Path;

/// Number of named streams and their total size, excluding the default
/// `::$DATA` stream (which is the file itself).
#[cfg(windows)]
pub fn streams(path: &Path) -> io::Result<(u32, u64)> {
    use std::os::windows::ffi::OsStrExt;

    #[repr(C)]
    struct StreamData {
        size: i64,
        name: [u16; MAX_PATH_PLUS],
    }

    const MAX_PATH_PLUS: usize = 296;
    const INVALID_HANDLE_VALUE: isize = -1;

    extern "system" {
        fn FindFirstStreamW(
            file_name: *const u16,
            info_level: u32,
            data: *mut StreamData,
            flags: u32,
        ) -> isize;
        fn FindNextStreamW(handle: isize, data: *mut StreamData) -> i32;
        fn FindClose(handle: isize) -> i32;
    }

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);

    let mut data = StreamData {
        size: 0,
        name: [0; MAX_PATH_PLUS],
    };
    let handle = unsafe { FindFirstStreamW(wide.as_ptr(), 0, &mut data, 0) };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }

    let mut count = 0u32;
    let mut bytes = 0u64;
    loop {
        let len = data
            .name
            .iter()
            .position(|ch| *ch == 0)
            .unwrap_or(MAX_PATH_PLUS);
        let name = String::from_utf16_lossy(&data.name[..len]);
        let is_default = name.eq_ignore_ascii_case("::$DATA");
        if !is_default && name.starts_with(':') {
            count = count.saturating_add(1);
            bytes = bytes.saturating_add(data.size.max(0) as u64);
        }
        if unsafe { FindNextStreamW(handle, &mut data) } == 0 {
            break;
        }
    }
    unsafe { FindClose(handle) };
    Ok((count, bytes))
}

/// Non-Windows filesystems do not carry NTFS streams.
#[cfg(not(windows))]
pub fn streams(_path: &Path) -> io::Result<(u32, u64)> {
    Ok((0, 0))
}
