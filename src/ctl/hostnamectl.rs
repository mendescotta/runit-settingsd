// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{Error, INTERACTIVE, Tool, text};
use zbus::blocking::Proxy;

const USAGE: &str = "hostnamectl [status|hostname [NAME]\
    |set-hostname [--static|--pretty|--transient] NAME\
    |set-icon-name|set-chassis|set-deployment|set-location VALUE]";

pub(super) const TOOL: Tool = Tool {
    name: "hostnamectl",
    interface: "org.freedesktop.hostname1",
    path: "/org/freedesktop/hostname1",
    usage: USAGE,
    run,
};

fn run(proxy: &Proxy<'_>, command: &str, arguments: &[String]) -> Result<(), Error> {
    let method = match command {
        "status" => {
            status(proxy);
            return Ok(());
        }
        "hostname" if arguments.is_empty() => {
            println!("{}", text(proxy, "Hostname"));
            return Ok(());
        }
        "hostname" | "set-hostname" => return set_hostname(proxy, arguments),
        "set-icon-name" => "SetIconName",
        "set-chassis" => "SetChassis",
        "set-deployment" => "SetDeployment",
        "set-location" => "SetLocation",
        _ => return Err(Error::Usage(USAGE)),
    };
    let value = arguments.first().ok_or(Error::Usage(USAGE))?;
    Ok(proxy.call(method, &(value, INTERACTIVE))?)
}

fn status(proxy: &Proxy<'_>) {
    let kernel = [text(proxy, "KernelName"), text(proxy, "KernelRelease")].join(" ");
    let rows = [
        ("Static hostname", text(proxy, "StaticHostname")),
        ("Pretty hostname", text(proxy, "PrettyHostname")),
        ("Transient hostname", text(proxy, "Hostname")),
        ("Icon name", text(proxy, "IconName")),
        ("Chassis", text(proxy, "Chassis")),
        ("Deployment", text(proxy, "Deployment")),
        ("Location", text(proxy, "Location")),
        ("Operating System", text(proxy, "OperatingSystemPrettyName")),
        ("Kernel", kernel),
        ("Hardware Vendor", text(proxy, "HardwareVendor")),
        ("Hardware Model", text(proxy, "HardwareModel")),
    ];
    for (label, value) in rows {
        if !value.trim().is_empty() {
            println!("{label:>20}: {value}");
        }
    }
}

/// Without an option, sets the static and the transient name.
fn set_hostname(proxy: &Proxy<'_>, arguments: &[String]) -> Result<(), Error> {
    let mut methods = Vec::new();
    let mut name = None;
    for argument in arguments {
        match argument.as_str() {
            "--pretty" => methods.push("SetPrettyHostname"),
            "--static" => methods.push("SetStaticHostname"),
            "--transient" => methods.push("SetHostname"),
            _ => name = Some(argument),
        }
    }
    let name = name.ok_or(Error::Usage(USAGE))?;
    if methods.is_empty() {
        methods = vec!["SetStaticHostname", "SetHostname"];
    }
    for method in methods {
        proxy.call::<_, _, ()>(method, &(name, INTERACTIVE))?;
    }
    Ok(())
}
