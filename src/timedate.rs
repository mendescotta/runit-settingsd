// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::auth;
use crate::context::Context;
use crate::error::Error;
use crate::{files, sys};
use rustix::time::{ClockId, Timespec, clock_settime};
use settings_core::rtc::Mode;
use settings_core::{assignments, ntp, rtc, timezone};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::SystemTime;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

const ADJTIME: &str = "/etc/adjtime";
const CONFIG: &str = "/etc/runit-settingsd.conf";
const OLD_CONFIG: &str = "/etc/settingsd.conf";
const LOCALTIME: &str = "/etc/localtime";
const RC_CONF: &str = "/etc/rc.conf";
const RTC: &str = "/sys/class/rtc/rtc0/since_epoch";
const ZONEINFO: &str = "/usr/share/zoneinfo";
const USEC_PER_SEC: u64 = 1_000_000;

const SET_LOCAL_RTC: &str = "org.freedesktop.timedate1.set-local-rtc";
const SET_NTP: &str = "org.freedesktop.timedate1.set-ntp";
const SET_TIME: &str = "org.freedesktop.timedate1.set-time";
const SET_TIMEZONE: &str = "org.freedesktop.timedate1.set-timezone";

pub(crate) struct Timedate(pub(crate) Arc<Context>);

#[expect(
    clippy::too_many_arguments,
    reason = "the interface sets the signatures"
)]
#[interface(name = "org.freedesktop.timedate1")]
impl Timedate {
    #[zbus(property)]
    fn timezone(&self) -> String {
        self.0.touch();
        let target = fs::read_link(self.0.path(LOCALTIME)).unwrap_or_default();
        let target = target.to_string_lossy();
        timezone::from_link(&target).unwrap_or("UTC").to_string()
    }

    #[zbus(property, name = "LocalRTC")]
    fn local_rtc(&self) -> bool {
        rtc::mode(&self.0.text(ADJTIME)) == Mode::Local
    }

    #[zbus(property, name = "CanNTP")]
    fn can_ntp(&self) -> bool {
        self.installed_ntp().is_some()
    }

    #[zbus(property, name = "NTP")]
    fn ntp(&self) -> bool {
        self.is_ntp_active()
    }

    #[zbus(property, name = "NTPSynchronized")]
    fn ntp_synchronized(&self) -> bool {
        sys::is_clock_synchronized()
    }

    #[zbus(property, name = "TimeUSec")]
    fn time_usec(&self) -> u64 {
        now_usec()
    }

    #[zbus(property, name = "RTCTimeUSec")]
    fn rtc_time_usec(&self) -> u64 {
        let seconds = self.0.text(RTC).trim().parse().unwrap_or(0);
        USEC_PER_SEC.saturating_mul(seconds)
    }

    fn list_timezones(&self) -> Vec<String> {
        self.0.touch();
        let text = self.0.text(&format!("{ZONEINFO}/tzdata.zi"));
        let names = timezone::list(&text);
        names.into_iter().map(ToString::to_string).collect()
    }

    async fn set_timezone(
        &self,
        timezone: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_TIMEZONE, interactive).await?;
        self.save_timezone(&timezone)?;
        Ok(self.timezone_changed(&emitter).await?)
    }

    #[zbus(name = "SetLocalRTC")]
    async fn set_local_rtc(
        &self,
        local_rtc: bool,
        fix_system: bool,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_LOCAL_RTC, interactive).await?;
        let mode = if local_rtc { Mode::Local } else { Mode::Utc };
        let path = self.0.path(ADJTIME);
        files::write(&path, &rtc::with_mode(&files::read(&path)?, mode))?;
        if self.0.is_live() {
            hwclock(if fix_system { "--systz" } else { "--systohc" });
        }
        Ok(self.local_r_t_c_changed(&emitter).await?)
    }

    #[zbus(name = "SetNTP")]
    async fn set_ntp(
        &self,
        use_ntp: bool,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_NTP, interactive).await?;
        if use_ntp {
            self.enable_ntp()?;
        } else {
            self.disable_ntp()?;
        }
        Ok(self.n_t_p_changed(&emitter).await?)
    }

    async fn set_time(
        &self,
        usec_utc: i64,
        relative: bool,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_TIME, interactive).await?;
        if self.is_ntp_active() {
            let text = "Automatic time synchronization is enabled";
            return Err(fdo::Error::AccessDenied(text.into()));
        }
        let usec = if relative {
            now_usec().checked_add_signed(usec_utc)
        } else {
            u64::try_from(usec_utc).ok()
        };
        let Some(usec) = usec.and_then(|usec| i64::try_from(usec).ok()) else {
            return Err(fdo::Error::InvalidArgs("Invalid time".into()));
        };
        if self.0.is_live() {
            set_clock(usec)?;
            hwclock("--systohc");
        }
        Ok(self.time_u_sec_changed(&emitter).await?)
    }
}

impl Timedate {
    fn save_timezone(&self, name: &str) -> Result<(), Error> {
        timezone::check(name)?;
        let target = format!("{ZONEINFO}/{name}");
        if !self.0.path(&target).is_file() {
            return Err(settings_core::Error::Timezone(name.to_string()).into());
        }
        // First, so that an unreadable file does not leave half a change.
        let rc_conf = files::read(&self.0.path(RC_CONF))?;
        files::write_link(&self.0.path(LOCALTIME), Path::new(&target))?;
        if assignments::get(&rc_conf, "TIMEZONE").is_some() {
            self.0.assign(RC_CONF, "TIMEZONE", name)?;
        }
        Ok(())
    }

    fn ntp_services(&self) -> Vec<String> {
        if let Some(name) = &self.0.options.ntp_service {
            return vec![name.clone()];
        }
        let has_config = self.0.path(CONFIG).exists();
        let config = if has_config { CONFIG } else { OLD_CONFIG };
        ntp::services(&self.0.text(config))
    }

    fn installed_ntp(&self) -> Option<String> {
        let is_installed = |name: &String| self.0.path(&format!("/etc/sv/{name}")).is_dir();
        self.ntp_services().into_iter().find(is_installed)
    }

    fn is_ntp_active(&self) -> bool {
        self.ntp_services().iter().any(|name| self.is_enabled(name))
    }

    /// Also true for a link whose service is gone.
    fn is_enabled(&self, name: &str) -> bool {
        let link = self.0.path(&service_link(name));
        link.symlink_metadata().is_ok()
    }

    fn enable_ntp(&self) -> Result<(), Error> {
        let name = self.installed_ntp().ok_or(Error::NoNtpService)?;
        if self.is_enabled(&name) {
            return Ok(());
        }
        let link = self.0.path(&service_link(&name));
        files::write_link(&link, Path::new(&format!("/etc/sv/{name}")))
    }

    fn disable_ntp(&self) -> Result<(), Error> {
        for name in self.ntp_services() {
            files::remove(&self.0.path(&service_link(&name)))?;
        }
        Ok(())
    }
}

fn service_link(name: &str) -> String {
    format!("/var/service/{name}")
}

fn now_usec() -> u64 {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    now.map_or(0, |now| u64::try_from(now.as_micros()).unwrap_or(u64::MAX))
}

fn set_clock(usec: i64) -> Result<(), Error> {
    let time = Timespec {
        tv_sec: usec / 1_000_000,
        tv_nsec: usec % 1_000_000 * 1000,
    };
    clock_settime(ClockId::Realtime, time)
        .map_err(|error| Error::System("clock_settime", error.into()))
}

/// The change is already made; a machine without a hardware clock is fine.
fn hwclock(option: &str) {
    match Command::new("hwclock").arg(option).status() {
        Ok(status) if status.success() => {}
        Ok(status) => eprintln!("runit-settingsd: hwclock {option}: {status}"),
        Err(error) => eprintln!("runit-settingsd: hwclock: {error}"),
    }
}
