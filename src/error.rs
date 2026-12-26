// SPDX-License-Identifier: LGPL-2.1-or-later
use std::path::PathBuf;
use std::{fmt, io};
use zbus::fdo;

#[derive(Debug)]
pub enum Error {
    File { path: PathBuf, source: io::Error },
    Invalid(settings_core::Error),
    LocaleNotGenerated(String),
    NoNtpService,
    System(&'static str, io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Invalid(error) => write!(f, "{error}"),
            Self::LocaleNotGenerated(name) => write!(
                f,
                "Locale '{name}' is not generated; enable it in /etc/default/libc-locales \
                 and run xbps-reconfigure -f glibc-locales"
            ),
            Self::NoNtpService => write!(f, "no NTP service installed"),
            Self::System(what, source) => write!(f, "{what}: {source}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<settings_core::Error> for Error {
    fn from(error: settings_core::Error) -> Self {
        Self::Invalid(error)
    }
}

impl From<Error> for fdo::Error {
    fn from(error: Error) -> Self {
        let text = error.to_string();
        match error {
            Error::Invalid(_) | Error::LocaleNotGenerated(_) => Self::InvalidArgs(text),
            Error::File { .. } | Error::NoNtpService | Error::System(..) => Self::Failed(text),
        }
    }
}
