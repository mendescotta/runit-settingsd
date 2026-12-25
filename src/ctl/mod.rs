// SPDX-License-Identifier: LGPL-2.1-or-later
//! The timedatectl, hostnamectl and localectl commands.

mod hostnamectl;
mod localectl;
mod timedatectl;

use std::fmt;
use std::path::Path;
use zbus::blocking::{Connection, Proxy};

const USAGE: &str = "runit-settingsctl timedatectl|hostnamectl|localectl [args]
(or invoke through a timedatectl/hostnamectl/localectl symlink)";

/// Every call may ask for a password.
const INTERACTIVE: bool = true;

type Command = fn(&Proxy<'_>, &str, &[String]) -> Result<(), Error>;

struct Tool {
    name: &'static str,
    interface: &'static str,
    path: &'static str,
    usage: &'static str,
    run: Command,
}

static TOOLS: [Tool; 3] = [timedatectl::TOOL, hostnamectl::TOOL, localectl::TOOL];

#[derive(Debug)]
pub enum Error {
    Bus(zbus::Error),
    Connect(zbus::Error),
    NotBoolean(String),
    Run(&'static str, std::io::Error),
    SetTime,
    Usage(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bus(error) => write!(f, "{error}"),
            Self::Connect(error) => write!(f, "Failed to connect to system bus: {error}"),
            Self::NotBoolean(text) => write!(f, "Failed to parse boolean '{text}'"),
            Self::Run(program, error) => write!(f, "{program}: {error}"),
            Self::SetTime => write!(f, "set-time is not supported"),
            Self::Usage(text) => write!(f, "{text}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<zbus::Error> for Error {
    fn from(error: zbus::Error) -> Self {
        Self::Bus(error)
    }
}

/// Runs the tool named by the program's own name or by its first argument.
pub fn run(arguments: &[String]) -> Result<(), Error> {
    let (tool, arguments) = select(arguments).ok_or(Error::Usage(USAGE))?;
    let command = arguments.first().map_or("status", String::as_str);
    if matches!(command, "-h" | "--help") {
        return Err(Error::Usage(tool.usage));
    }
    let connection = Connection::system().map_err(Error::Connect)?;
    let proxy = Proxy::new(&connection, tool.interface, tool.path, tool.interface)?;
    (tool.run)(&proxy, command, arguments.get(1..).unwrap_or_default())
}

fn select(arguments: &[String]) -> Option<(&'static Tool, &[String])> {
    let (program, rest) = arguments.split_first()?;
    let program = Path::new(program).file_name()?.to_str()?;
    if let Some(tool) = find(program) {
        return Some((tool, rest));
    }
    let (name, rest) = rest.split_first()?;
    Some((find(name)?, rest))
}

fn find(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.name == name)
}

/// A property as text, or "" if the service does not answer it.
fn text(proxy: &Proxy<'_>, property: &str) -> String {
    proxy.get_property(property).unwrap_or_default()
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}
