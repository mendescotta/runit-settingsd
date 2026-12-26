// SPDX-License-Identifier: LGPL-2.1-or-later
use alloc::string::String;
use core::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Assignment(String),
    Chassis(String),
    Hostname(String),
    Keyboard,
    Keymap(String),
    LocaleAssignment(String),
    LocaleVariable(String),
    Timezone(String),
    Value(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Assignment(key) => write!(f, "{key} is not a simple assignment"),
            Self::Chassis(name) => write!(f, "Invalid chassis '{name}'"),
            Self::Hostname(name) => write!(f, "Invalid hostname '{name}'"),
            Self::Keyboard => write!(f, "Invalid keyboard setting"),
            Self::Keymap(name) => write!(f, "Invalid keymap '{name}'"),
            Self::LocaleAssignment(item) => write!(f, "Invalid locale assignment '{item}'"),
            Self::LocaleVariable(name) => write!(f, "Invalid locale variable '{name}'"),
            Self::Timezone(name) => write!(f, "Invalid time zone '{name}'"),
            Self::Value(key) => write!(f, "Invalid value for {key}"),
        }
    }
}

impl core::error::Error for Error {}
