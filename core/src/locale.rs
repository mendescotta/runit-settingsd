// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::Error;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const VARIABLES: [&str; 15] = [
    "LANG",
    "LANGUAGE",
    "LC_CTYPE",
    "LC_NUMERIC",
    "LC_TIME",
    "LC_COLLATE",
    "LC_MONETARY",
    "LC_MESSAGES",
    "LC_PAPER",
    "LC_NAME",
    "LC_ADDRESS",
    "LC_TELEPHONE",
    "LC_MEASUREMENT",
    "LC_IDENTIFICATION",
    "LC_ALL",
];

/// Splits "LANG=en_GB.UTF-8" items, accepting only locale variables.
pub fn parse(items: &[String]) -> Result<Vec<(&str, &str)>, Error> {
    items.iter().map(|item| parse_item(item)).collect()
}

/// Whether `name` exists without being generated.
pub fn is_builtin(name: &str) -> bool {
    matches!(name, "" | "C" | "POSIX") || name.starts_with("C.")
}

/// Compares names the way glibc does: "en_GB.UTF-8" is "en_GB.utf8".
pub fn is_same(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

fn parse_item(item: &str) -> Result<(&str, &str), Error> {
    let Some((key, value)) = item.split_once('=') else {
        return Err(Error::LocaleAssignment(item.to_string()));
    };
    if !VARIABLES.contains(&key) {
        return Err(Error::LocaleVariable(key.to_string()));
    }
    if value.contains(char::is_control) {
        return Err(Error::Value(key.to_string()));
    }
    Ok((key, value))
}

fn normalize(name: &str) -> String {
    name.to_lowercase().replace("utf-8", "utf8")
}
