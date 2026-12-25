// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::Error;
use alloc::format;
use alloc::string::{String, ToString};

const MAX_LEN: usize = 64;

const CHASSIS: [&str; 10] = [
    "desktop",
    "laptop",
    "convertible",
    "server",
    "tablet",
    "handset",
    "watch",
    "embedded",
    "vm",
    "container",
];

/// The name in the text of /etc/hostname, or "".
pub fn parse(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))
        .unwrap_or("")
}

pub fn check(name: &str) -> Result<(), Error> {
    let ok = !name.is_empty()
        && name.len() <= MAX_LEN
        && !name.starts_with(['.', '-'])
        && !name.ends_with(['.', '-'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    if ok {
        Ok(())
    } else {
        Err(Error::Hostname(name.to_string()))
    }
}

/// An empty chassis is valid and means "not set".
pub fn check_chassis(name: &str) -> Result<(), Error> {
    if name.is_empty() || CHASSIS.contains(&name) {
        Ok(())
    } else {
        Err(Error::Chassis(name.to_string()))
    }
}

/// Maps the SMBIOS chassis type in /sys/class/dmi/id/chassis_type.
pub fn chassis_from_dmi(code: &str) -> &'static str {
    match code {
        "3" | "4" | "5" | "6" | "7" | "13" | "15" | "16" | "23" | "24" | "35" => "desktop",
        "8" | "9" | "10" | "14" => "laptop",
        "11" => "handset",
        "17" | "25" | "28" | "29" => "server",
        "30" => "tablet",
        "31" | "32" => "convertible",
        _ => "",
    }
}

pub fn icon_for(chassis: &str) -> String {
    if chassis.is_empty() {
        "computer".to_string()
    } else {
        format!("computer-{chassis}")
    }
}
