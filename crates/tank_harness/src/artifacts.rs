use std::fs::{self, DirBuilder};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::{directory_check::check_directory, ARTIFACT_ROOT_ENV};

pub(super) fn root() -> io::Result<PathBuf> {
    if let Some(path) = std::env::var_os(ARTIFACT_ROOT_ENV) {
        return Ok(path.into());
    }

    static DEFAULT_ROOT: OnceLock<tempfile::TempDir> = OnceLock::new();
    if DEFAULT_ROOT.get().is_none() {
        let _ = DEFAULT_ROOT.set(private_temp_root()?);
    }
    Ok(DEFAULT_ROOT
        .get()
        .expect("initialized root")
        .path()
        .to_owned())
}

fn private_temp_root() -> io::Result<tempfile::TempDir> {
    let parent = std::env::temp_dir().canonicalize()?;
    prepare_directory(&parent, false)?;
    let mut builder = tempfile::Builder::new();
    builder.prefix("tank-harness-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let directory = builder.tempdir_in(parent)?;
    check_directory(directory.path(), true)?;
    Ok(directory)
}

pub(super) fn prepare_bundle(path: &Path) -> io::Result<()> {
    // Check the root separately so that it must be owned by the writer even
    // when an ancestor is a system directory such as /tmp.
    let path = std::path::absolute(path)?;
    let root = path.parent().expect("artifact bundle has a parent");
    prepare_directory(root, true)?;
    create_directory(&path, true)
}

fn prepare_directory(path: &Path, owned: bool) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        prepare_directory(parent, false)?;
    }
    create_directory(path, owned)
}

fn create_directory(path: &Path, owned: bool) -> io::Result<()> {
    let mut builder = DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(path) {
        Ok(()) => {}
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
        Err(err) => return Err(err),
    }
    check_directory(path, owned)
}

pub(super) fn write(path: &Path, bytes: impl AsRef<[u8]>) -> io::Result<()> {
    // Replace existing entries atomically without following links.
    let mut file = tempfile::NamedTempFile::new_in(path.parent().expect("artifact has a parent"))?;
    file.write_all(bytes.as_ref())?;
    file.persist(path)?;
    Ok(())
}

#[cfg(all(test, unix))]
#[test]
fn protected_ancestor_can_have_a_different_owner() {
    use std::os::unix::fs::MetadataExt;

    // In the Nix build sandbox, the filesystem root has a different UID
    // from both the build user and UID 0.
    let ancestor = Path::new("/");
    check_directory(ancestor, false).unwrap();
    if fs::symlink_metadata(ancestor).unwrap().uid() != rustix::process::geteuid().as_raw() {
        assert_eq!(
            check_directory(ancestor, true).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
    }
}

#[cfg(all(test, unix))]
#[test]
fn bundle_rejects_unsafe_root_and_run_directories() {
    use std::os::unix::fs::{symlink, PermissionsExt};

    let scratch = crate::test_support::fixture_dir_in(std::env::temp_dir().canonicalize().unwrap());
    let root = scratch.path().join("artifacts");
    let bundle = root.join("scenario_seed1");
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o777)).unwrap();
    assert_eq!(
        prepare_bundle(&bundle).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert_eq!(
        prepare_bundle(&bundle.join("run")).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
    assert!(!bundle.exists());

    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    symlink(scratch.path(), &bundle).unwrap();
    assert_eq!(
        prepare_bundle(&bundle).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
}
