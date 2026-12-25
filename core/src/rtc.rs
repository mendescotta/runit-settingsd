// SPDX-License-Identifier: LGPL-2.1-or-later
//! The hardware clock mode, on the third line of /etc/adjtime.

use alloc::string::String;
use alloc::vec::Vec;

const EMPTY: [&str; 3] = ["0.0 0 0.0", "0", "UTC"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Utc,
    Local,
}

pub fn mode(adjtime: &str) -> Mode {
    match adjtime.lines().nth(2) {
        Some(line) if line.trim().eq_ignore_ascii_case("LOCAL") => Mode::Local,
        _ => Mode::Utc,
    }
}

pub fn with_mode(adjtime: &str, mode: Mode) -> String {
    let mut lines: Vec<&str> = adjtime.lines().collect();
    lines.extend(EMPTY.iter().skip(lines.len()));
    lines[2] = match mode {
        Mode::Utc => "UTC",
        Mode::Local => "LOCAL",
    };
    let mut text = lines.join("\n");
    text.push('\n');
    text
}
