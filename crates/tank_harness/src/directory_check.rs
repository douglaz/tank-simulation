use std::{fs, io, path::Path};

pub(super) fn check_directory(path: &Path, require_owner: bool) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    let safe = metadata.is_dir();
    #[cfg(unix)]
    let safe = {
        use std::os::unix::fs::MetadataExt;
        let mode = metadata.mode();
        let writable_by_others = mode & 0o022 != 0;
        safe && if require_owner {
            metadata.uid() == rustix::process::geteuid().as_raw() && !writable_by_others
        } else {
            !writable_by_others || mode & 0o1000 != 0
        }
    };
    #[cfg(not(unix))]
    let _ = require_owner;
    if safe {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("unsafe artifact directory '{}': expected a trusted directory without symlinks or unprotected write access", path.display()),
        ))
    }
}
