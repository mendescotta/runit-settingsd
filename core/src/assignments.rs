// SPDX-License-Identifier: LGPL-2.1-or-later
//! KEY=VALUE files that a shell may source, edited line by line.

use crate::Error;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const ESCAPED: [char; 4] = ['\\', '"', '$', '`'];

struct Assignment<'a> {
    prefix: &'a str,
    key: &'a str,
    value: &'a str,
}

/// The last uncommented assignment of `key`, unquoted.
pub fn get(text: &str, key: &str) -> Option<String> {
    text.lines()
        .rev()
        .filter_map(parse)
        .find(|a| a.key == key)
        .map(|a| unquote(a.value))
}

/// Replaces, appends or (with `None`) removes `key`, leaving other lines alone.
pub fn set(text: &str, key: &str, value: Option<&str>) -> Result<String, Error> {
    if value.is_some_and(|v| v.contains(char::is_control)) {
        return Err(Error::Value(key.to_string()));
    }
    let mut pending = value.map(quote);
    let mut lines = Vec::new();
    for line in text.lines() {
        let Some(old) = parse(line).filter(|a| a.key == key) else {
            lines.push(line.to_string());
            continue;
        };
        if !is_complete(old.value) {
            return Err(Error::Assignment(key.to_string()));
        }
        if let Some(value) = pending.take() {
            lines.push(format!("{}{key}={value}", old.prefix));
        }
    }
    if let Some(value) = pending {
        lines.push(format!("{key}={value}"));
    }
    let mut new = lines.join("\n");
    if !new.is_empty() {
        new.push('\n');
    }
    Ok(new)
}

fn parse(line: &str) -> Option<Assignment<'_>> {
    let line = line.trim();
    if line.starts_with('#') {
        return None;
    }
    let (prefix, rest) = match line.strip_prefix("export ") {
        Some(rest) => ("export ", rest),
        None => ("", line),
    };
    let (key, value) = rest.split_once('=')?;
    Some(Assignment {
        prefix,
        key: key.trim(),
        value: value.trim(),
    })
}

/// False for a quoted value that continues on the next line.
fn is_complete(value: &str) -> bool {
    if let Some(rest) = value.strip_prefix('\'') {
        return rest.ends_with('\'');
    }
    let Some(rest) = value.strip_prefix('"') else {
        return true;
    };
    // An odd number of backslashes escapes the last quote.
    rest.strip_suffix('"')
        .is_some_and(|inner| (inner.len() - inner.trim_end_matches('\\').len()) % 2 == 0)
}

fn unquote(value: &str) -> String {
    if let Some(inner) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
        return inner.to_string();
    }
    let Some(inner) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) else {
        return value.to_string();
    };
    let mut out = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.next_if(|next| c == '\\' && ESCAPED.contains(next)) {
            Some(escaped) => out.push(escaped),
            None => out.push(c),
        }
    }
    out
}

fn quote(value: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "._-/:@+,".contains(c);
    if value.chars().all(is_plain) {
        return value.to_string();
    }
    let mut out = String::from('"');
    for c in value.chars() {
        if ESCAPED.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}
