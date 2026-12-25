// SPDX-License-Identifier: LGPL-2.1-or-later
use std::fmt;
use std::path::{Path, PathBuf};

pub const HELP: &str = "runit-settingsd [--read-only] [--ntp-service NAME] [--version]
	[--root DIR] [--bus system|session] [--no-auth] [--persist]";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bus {
    System,
    Session,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub root: PathBuf,
    pub bus: Bus,
    pub no_auth: bool,
    pub persist: bool,
    pub read_only: bool,
    pub ntp_service: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Serve(Options),
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Bus(String),
    MissingValue(&'static str),
    SystemBus,
    Unknown(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bus(name) => write!(f, "unknown bus '{name}'"),
            Self::MissingValue(option) => write!(f, "{option} needs a value"),
            Self::SystemBus => write!(f, "--root and --no-auth need --bus session"),
            Self::Unknown(argument) => write!(f, "unknown argument '{argument}'"),
        }
    }
}

impl std::error::Error for Error {}

impl Options {
    pub fn is_live(&self) -> bool {
        self.root == Path::new("/")
    }
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Action, Error> {
    let mut options = Options {
        root: PathBuf::from("/"),
        bus: Bus::System,
        no_auth: false,
        persist: false,
        read_only: false,
        ntp_service: None,
    };
    while let Some(argument) = args.next() {
        let mut value = |option| args.next().ok_or(Error::MissingValue(option));
        match argument.as_str() {
            "--root" => options.root = value("--root")?.into(),
            "--bus" => options.bus = parse_bus(value("--bus")?)?,
            "--no-auth" => options.no_auth = true,
            "--persist" => options.persist = true,
            "--read-only" => options.read_only = true,
            "--ntp-service" => options.ntp_service = Some(value("--ntp-service")?),
            "--version" => return Ok(Action::Version),
            "-h" | "--help" => return Ok(Action::Help),
            _ => return Err(Error::Unknown(argument)),
        }
    }
    let is_test = options.no_auth || !options.is_live();
    if is_test && options.bus == Bus::System {
        return Err(Error::SystemBus);
    }
    Ok(Action::Serve(options))
}

fn parse_bus(name: String) -> Result<Bus, Error> {
    match name.as_str() {
        "system" => Ok(Bus::System),
        "session" => Ok(Bus::Session),
        _ => Err(Error::Bus(name)),
    }
}
