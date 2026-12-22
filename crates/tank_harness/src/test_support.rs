use std::path::Path;

#[cfg(unix)]
use std::{fs::Permissions, os::unix::fs::PermissionsExt};

pub(crate) fn fixture_dir_in(parent: impl AsRef<Path>) -> tempfile::TempDir {
    let mut builder = tempfile::Builder::new();
    builder.prefix("tank-fixture-");
    #[cfg(unix)]
    builder.permissions(Permissions::from_mode(0o700));
    let directory = builder.tempdir_in(parent).unwrap();
    #[cfg(unix)]
    {
        let mode = directory.path().metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0, "fixture directory must be owner-only");
    }
    directory
}
