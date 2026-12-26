// SPDX-License-Identifier: LGPL-2.1-or-later
use alloc::string::{String, ToString};
use alloc::vec::Vec;

const DEFAULT: [&str; 3] = ["chronyd", "ntpd", "openntpd"];

/// The services to try, in order, from the text of runit-settingsd.conf.
pub fn services(config: &str) -> Vec<String> {
    let configured = config
        .lines()
        .find_map(|line| line.trim().strip_prefix("ntp-services="));
    match configured {
        Some(list) => list
            .split([',', ' '])
            .filter(|name| !name.is_empty())
            .map(ToString::to_string)
            .collect(),
        None => DEFAULT.map(ToString::to_string).to_vec(),
    }
}
