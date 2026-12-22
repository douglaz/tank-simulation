use std::path::Path;

use super::directory_check::check_directory;

#[cfg(unix)]
use std::{fs::Permissions, os::unix::fs::PermissionsExt};

pub(crate) fn fixture_dir_in(parent: impl AsRef<Path>) -> tempfile::TempDir {
    let parent = parent.as_ref().canonicalize().unwrap();
    for ancestor in parent.ancestors() {
        check_directory(ancestor, false).unwrap();
    }
    let mut builder = tempfile::Builder::new();
    builder.prefix("tank-fixture-");
    #[cfg(unix)]
    builder.permissions(Permissions::from_mode(0o700));
    let directory = builder.tempdir_in(parent).unwrap();
    check_directory(directory.path(), true).unwrap();
    directory
}
