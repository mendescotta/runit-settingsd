// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::Error;
use alloc::string::ToString;
use alloc::vec::Vec;

/// Accepts only names that stay below the zoneinfo directory.
pub fn check(name: &str) -> Result<(), Error> {
    if name.split('/').any(|part| matches!(part, "" | "." | "..")) {
        Err(Error::Timezone(name.to_string()))
    } else {
        Ok(())
    }
}

/// The zone an /etc/localtime link points to.
pub fn from_link(target: &str) -> Option<&str> {
    target.split_once("zoneinfo/").map(|(_, name)| name)
}

/// The zones and links in the text of tzdata.zi, sorted.
pub fn list(tzdata: &str) -> Vec<&str> {
    let mut names: Vec<&str> = tzdata
        .lines()
        .filter_map(name_in)
        .filter(|name| name.contains('/') || *name == "UTC")
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

fn name_in(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    match words.next()? {
        "Z" => words.next(),
        "L" => words.nth(1),
        _ => None,
    }
}
