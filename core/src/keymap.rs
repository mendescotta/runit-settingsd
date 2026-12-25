// SPDX-License-Identifier: LGPL-2.1-or-later
//! Console keymaps and their X11 layouts. Covers common layouts only.

use crate::Error;
use crate::xkb::Keyboard;
use alloc::string::ToString;

// (console keymap, X11 layout, X11 variant, X11 options)
const LAYOUTS: &[(&str, &str, &str, &str)] = &[
    ("us", "us", "", ""),
    ("dvorak", "us", "dvorak", ""),
    ("colemak", "us", "colemak", ""),
    ("uk", "gb", "", ""),
    ("ie", "ie", "", ""),
    ("de", "de", "", ""),
    ("de-latin1", "de", "", ""),
    ("de-latin1-nodeadkeys", "de", "nodeadkeys", ""),
    ("fr", "fr", "", ""),
    ("fr-latin1", "fr", "", ""),
    ("fr-latin9", "fr", "latin9", ""),
    ("be-latin1", "be", "", ""),
    ("es", "es", "", ""),
    ("pt-latin1", "pt", "", ""),
    ("br-abnt2", "br", "abnt2", ""),
    ("it", "it", "", ""),
    ("it2", "it", "", ""),
    ("nl", "nl", "", ""),
    ("no", "no", "", ""),
    ("no-latin1", "no", "", ""),
    ("dk", "dk", "", ""),
    ("dk-latin1", "dk", "", ""),
    ("sv-latin1", "se", "", ""),
    ("fi", "fi", "", ""),
    ("is-latin1", "is", "", ""),
    ("pl2", "pl", "", ""),
    ("cz", "cz", "", ""),
    ("cz-lat2", "cz", "", ""),
    ("sk-qwerty", "sk", "qwerty", ""),
    ("hu", "hu", "", ""),
    ("slovene", "si", "", ""),
    ("croat", "hr", "", ""),
    ("ro", "ro", "", ""),
    ("bg_bds-utf8", "bg", "", "grp:shift_toggle"),
    ("ru", "ru", "", "grp:shift_toggle"),
    ("ua", "ua", "", "grp:shift_toggle"),
    ("gr", "gr", "", "grp:shift_toggle"),
    ("tr_q-latin5", "tr", "", ""),
    ("il", "il", "", ""),
    ("lt", "lt", "", ""),
    ("lv", "lv", "", ""),
    ("et", "ee", "", ""),
    ("cf", "ca", "fr", ""),
    ("ca", "ca", "", ""),
    ("jp106", "jp", "", ""),
    ("sg", "ch", "", ""),
    ("fr_CH", "ch", "fr", ""),
    ("la-latin1", "latam", "", ""),
];

/// An empty keymap is valid and means "not set".
pub fn check(name: &str) -> Result<(), Error> {
    let ok = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
    if ok {
        Ok(())
    } else {
        Err(Error::Keymap(name.to_string()))
    }
}

pub fn to_xkb(keymap: &str) -> Option<Keyboard> {
    let &(_, layout, variant, options) = LAYOUTS.iter().find(|row| row.0 == keymap)?;
    let model = if layout == "jp" { "jp106" } else { "pc105" };
    Some(Keyboard {
        layout: layout.to_string(),
        model: model.to_string(),
        variant: variant.to_string(),
        options: options.to_string(),
    })
}

/// Uses the first layout of a list, and its plain form for an unknown variant.
pub fn from_xkb(keyboard: &Keyboard) -> Option<&'static str> {
    let layout = first(&keyboard.layout);
    let variant = first(&keyboard.variant);
    LAYOUTS
        .iter()
        .find(|row| row.1 == layout && row.2 == variant)
        .or_else(|| {
            LAYOUTS
                .iter()
                .find(|row| row.1 == layout && row.2.is_empty())
        })
        .map(|row| row.0)
}

fn first(list: &str) -> &str {
    list.split(',').next().unwrap_or("")
}
