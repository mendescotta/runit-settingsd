// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{Error, INTERACTIVE, Tool, yes_no};
use std::process::Command;
use zbus::blocking::Proxy;

const USAGE: &str = "timedatectl [status|show|set-timezone TZ|list-timezones\
    |set-ntp BOOL|set-local-rtc BOOL]";
const TIME_FORMAT: &str = "+%a %Y-%m-%d %H:%M:%S %Z";
const USEC_PER_SEC: u64 = 1_000_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Zone {
    Utc,
    Local,
}

pub(super) const TOOL: Tool = Tool {
    name: "timedatectl",
    interface: "org.freedesktop.timedate1",
    path: "/org/freedesktop/timedate1",
    usage: USAGE,
    run,
};

fn run(proxy: &Proxy<'_>, command: &str, arguments: &[String]) -> Result<(), Error> {
    let argument = || arguments.first().ok_or(Error::Usage(USAGE));
    match command {
        "status" => return status(proxy),
        "show" => return show(proxy),
        "list-timezones" => {
            let names: Vec<String> = proxy.call("ListTimezones", &())?;
            println!("{}", names.join("\n"));
        }
        "set-timezone" => proxy.call("SetTimezone", &(argument()?, INTERACTIVE))?,
        "set-ntp" => proxy.call("SetNTP", &(parse_bool(argument()?)?, INTERACTIVE))?,
        "set-local-rtc" => {
            let fix_system = false;
            let body = (parse_bool(argument()?)?, fix_system, INTERACTIVE);
            proxy.call::<_, _, ()>("SetLocalRTC", &body)?;
        }
        "set-time" => return Err(Error::SetTime),
        _ => return Err(Error::Usage(USAGE)),
    }
    Ok(())
}

fn status(proxy: &Proxy<'_>) -> Result<(), Error> {
    let timezone: String = proxy.get_property("Timezone")?;
    let now = proxy.get_property("TimeUSec")?;
    let rtc = proxy.get_property("RTCTimeUSec")?;
    let ntp = match (proxy.get_property("CanNTP")?, proxy.get_property("NTP")?) {
        (false, _) => "n/a",
        (true, true) => "active",
        (true, false) => "inactive",
    };
    let synchronized = yes_no(proxy.get_property("NTPSynchronized")?);
    let local_rtc = yes_no(proxy.get_property("LocalRTC")?);
    println!("               Local time: {}", format(now, Zone::Local)?);
    println!("           Universal time: {}", format(now, Zone::Utc)?);
    println!("                 RTC time: {}", format(rtc, Zone::Utc)?);
    println!("                Time zone: {timezone}");
    println!("System clock synchronized: {synchronized}");
    println!("              NTP service: {ntp}");
    println!("          RTC in local TZ: {local_rtc}");
    Ok(())
}

fn show(proxy: &Proxy<'_>) -> Result<(), Error> {
    println!("Timezone={}", proxy.get_property::<String>("Timezone")?);
    for name in ["LocalRTC", "CanNTP", "NTP", "NTPSynchronized"] {
        println!("{name}={}", yes_no(proxy.get_property(name)?));
    }
    for name in ["TimeUSec", "RTCTimeUSec"] {
        println!("{name}={}", format(proxy.get_property(name)?, Zone::Local)?);
    }
    Ok(())
}

/// Zero means the service could not read the clock.
fn format(usec: u64, zone: Zone) -> Result<String, Error> {
    if usec == 0 {
        return Ok("n/a".into());
    }
    let mut date = Command::new("date");
    if zone == Zone::Utc {
        date.arg("-u");
    }
    let time = format!("@{}", usec / USEC_PER_SEC);
    let output = date
        .env("LC_ALL", "C")
        .args(["-d", &time, TIME_FORMAT])
        .output()
        .map_err(|error| Error::Run("date", error))?;
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text.trim_end().to_string())
}

fn parse_bool(text: &str) -> Result<bool, Error> {
    match text {
        "1" | "true" | "yes" | "on" | "y" | "t" => Ok(true),
        "0" | "false" | "no" | "off" | "n" | "f" => Ok(false),
        _ => Err(Error::NotBoolean(text.into())),
    }
}
