//! Atomic text-file persistence for small user settings.
//!
//! Write to a sibling temp file and rename it into place so a crash cannot
//! leave a half-written settings or tag file. The fallback mirrors the cache
//! writer for filesystems that refuse to replace an existing target.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.flush()?;
    }
    if let Err(err) = std::fs::rename(&tmp, path) {
        if std::fs::remove_file(path).is_ok() {
            std::fs::rename(&tmp, path)?;
        } else {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_replaces_content() {
        let dir = std::env::temp_dir().join(format!("tessera-persist-{}", std::process::id()));
        let path = dir.join("settings.txt");
        write_atomic(&path, b"first").expect("write");
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        write_atomic(&path, b"second").expect("replace");
        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
