use std::fs;

#[cfg(unix)]
pub(super) fn device_id(meta: &fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    meta.dev()
}

#[cfg(not(unix))]
pub(super) fn device_id(_meta: &fs::Metadata) -> u64 {
    0
}

#[cfg(unix)]
pub(super) fn same_device(entry: &fs::DirEntry, root_dev: u64) -> bool {
    use std::os::unix::fs::MetadataExt;
    match entry.metadata() {
        Ok(meta) => meta.dev() == root_dev,
        Err(_) => true,
    }
}

#[cfg(not(unix))]
pub(super) fn same_device(_entry: &fs::DirEntry, _root_dev: u64) -> bool {
    true
}
