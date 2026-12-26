// SPDX-License-Identifier: LGPL-2.1-or-later
//! The keyboard section of an xorg.conf.d file.

use crate::Error;
use alloc::string::{String, ToString};

const HEADER: &str = "# Written by runit-settingsd

Section \"InputClass\"
	Identifier \"keyboard\"
	MatchIsKeyboard \"on\"
";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Keyboard {
    pub layout: String,
    pub model: String,
    pub variant: String,
    pub options: String,
}

impl Keyboard {
    pub fn parse(text: &str) -> Self {
        Self {
            layout: option(text, "XkbLayout"),
            model: option(text, "XkbModel"),
            variant: option(text, "XkbVariant"),
            options: option(text, "XkbOptions"),
        }
    }

    pub fn check(&self) -> Result<(), Error> {
        let is_bad = |c: char| c == '"' || c.is_control();
        if self.fields().iter().any(|(_, v)| v.contains(is_bad)) {
            Err(Error::Keyboard)
        } else {
            Ok(())
        }
    }

    pub fn is_empty(&self) -> bool {
        self.fields().iter().all(|(_, value)| value.is_empty())
    }

    pub fn render(&self) -> String {
        let mut text = HEADER.to_string();
        for (name, value) in self.fields() {
            if !value.is_empty() {
                text.extend(["\tOption \"", name, "\" \"", value, "\"\n"]);
            }
        }
        text.push_str("EndSection\n");
        text
    }

    fn fields(&self) -> [(&'static str, &str); 4] {
        [
            ("XkbLayout", &self.layout),
            ("XkbModel", &self.model),
            ("XkbVariant", &self.variant),
            ("XkbOptions", &self.options),
        ]
    }
}

fn option(text: &str, name: &str) -> String {
    for line in text.lines() {
        let mut parts = line.split('"');
        let is_option = parts.next().is_some_and(|word| word.trim() == "Option");
        if is_option && parts.next() == Some(name) {
            return parts.nth(1).unwrap_or("").to_string();
        }
    }
    String::new()
}
