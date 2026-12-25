// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::error::Error;
use settings_core::assignments;
use std::fs::{self, File, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

const MAX_BYTES: u64 = 1024 * 1024;
const DEFAULT_MODE: u32 = 0o644;

/// The text of a file, or "" if it does not exist.
pub fn read(path: &Path) -> Result<String, Error> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(at(path, error)),
    };
    let mut text = String::new();
    file.take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|error| at(path, error))?;
    if u64::try_from(text.len()).is_ok_and(|len| len <= MAX_BYTES) {
        Ok(text)
    } else {
        Err(at(path, io::ErrorKind::FileTooLarge.into()))
    }
}

/// Replaces a file in one step, keeping its mode and creating its folder.
pub fn write(path: &Path, text: &str) -> Result<(), Error> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| at(dir, error))?;
    }
    replace(path, |temporary| {
        let mode = fs::metadata(path).map_or(DEFAULT_MODE, |m| m.permissions().mode() & 0o7777);
        let mut file = File::create_new(temporary)?;
        file.write_all(text.as_bytes())?;
        file.set_permissions(Permissions::from_mode(mode))?;
        file.sync_all()
    })
}

/// Points a link somewhere else in one step.
pub fn write_link(path: &Path, target: &Path) -> Result<(), Error> {
    replace(path, |temporary| symlink(target, temporary))
}

/// Removes a file that may not exist.
pub fn remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(at(path, error)),
        _ => Ok(()),
    }
}

/// Sets or, with `None`, removes one assignment in a KEY=VALUE file.
pub fn assign(path: &Path, key: &str, value: Option<&str>) -> Result<(), Error> {
    assign_all(path, &[(key, value)])
}

pub fn assign_all(path: &Path, changes: &[(&str, Option<&str>)]) -> Result<(), Error> {
    let old = read(path)?;
    let mut new = old.clone();
    for (key, value) in changes {
        new = assignments::set(&new, key, *value)?;
    }
    if new == old {
        Ok(())
    } else {
        write(path, &new)
    }
}

fn replace(path: &Path, create: impl Fn(&Path) -> io::Result<()>) -> Result<(), Error> {
    let temporary = temporary_name(path);
    // A leftover of a run that was killed would make every later write fail.
    remove(&temporary)?;
    let result = create(&temporary).and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = result {
        remove(&temporary)?;
        return Err(at(path, error));
    }
    Ok(())
}

fn temporary_name(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap_or_default().display();
    path.with_file_name(format!(".{name}.settingsd.{}", std::process::id()))
}

fn at(path: &Path, source: io::Error) -> Error {
    let path = path.to_path_buf();
    Error::File { path, source }
}
