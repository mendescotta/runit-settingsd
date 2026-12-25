// SPDX-License-Identifier: LGPL-2.1-or-later
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod assignments;
pub mod error;
pub mod hostname;
pub mod keymap;
pub mod locale;
pub mod ntp;
pub mod rtc;
pub mod timezone;
pub mod xkb;

pub use error::Error;
