// SPDX-License-Identifier: LGPL-2.1-or-later
#![forbid(unsafe_code)]

use runit_settingsd::daemon;
use runit_settingsd::options::{self, Action};
use std::process::ExitCode;

const USAGE_ERROR: u8 = 2;

fn main() -> ExitCode {
    let options = match options::parse(std::env::args().skip(1)) {
        Ok(Action::Serve(options)) => options,
        Ok(Action::Help) => {
            println!("{}", options::HELP);
            return ExitCode::SUCCESS;
        }
        Ok(Action::Version) => {
            println!("runit-settingsd {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            eprintln!("runit-settingsd: {error}");
            return ExitCode::from(USAGE_ERROR);
        }
    };
    match daemon::run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("runit-settingsd: {error}");
            ExitCode::FAILURE
        }
    }
}
