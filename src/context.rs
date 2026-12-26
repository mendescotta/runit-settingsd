// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::error::Error;
use crate::files;
use crate::options::Options;
use settings_core::assignments;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// What the three services share.
pub(crate) struct Context {
    pub(crate) options: Options,
    started: Instant,
    last_used: AtomicU64,
}

impl Context {
    pub(crate) fn new(options: Options) -> Self {
        Self {
            options,
            started: Instant::now(),
            last_used: AtomicU64::new(0),
        }
    }

    /// Whether changes apply to the running system, not to a test root.
    pub(crate) fn is_live(&self) -> bool {
        self.options.is_live()
    }

    pub(crate) fn touch(&self) {
        let now = self.started.elapsed().as_secs();
        self.last_used.store(now, Ordering::Relaxed);
    }

    pub(crate) fn idle(&self) -> Duration {
        let last_used = Duration::from_secs(self.last_used.load(Ordering::Relaxed));
        self.started.elapsed().saturating_sub(last_used)
    }

    pub(crate) fn path(&self, path: &str) -> PathBuf {
        self.options.root.join(path.trim_start_matches('/'))
    }

    pub(crate) fn text(&self, path: &str) -> String {
        read_or_report(&self.path(path))
    }

    pub(crate) fn value(&self, path: &str, key: &str) -> String {
        assignments::get(&self.text(path), key).unwrap_or_default()
    }

    /// Sets one assignment, or removes it if `value` is empty.
    pub(crate) fn assign(&self, path: &str, key: &str, value: &str) -> Result<(), Error> {
        let value = Some(value).filter(|v| !v.is_empty());
        files::assign(&self.path(path), key, value)
    }
}

/// For properties, which have no way to fail: an unreadable file is "".
pub(crate) fn read_or_report(path: &Path) -> String {
    files::read(path).unwrap_or_else(|error| {
        eprintln!("runit-settingsd: {error}");
        String::new()
    })
}
