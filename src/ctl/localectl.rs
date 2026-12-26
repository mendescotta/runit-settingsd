// SPDX-License-Identifier: LGPL-2.1-or-later
use super::{Error, INTERACTIVE, Tool, text};
use std::process::Command;
use zbus::blocking::Proxy;

const USAGE: &str = "localectl [status|list-locales|set-locale VAR=VALUE...\
    |set-keymap MAP|set-x11-keymap LAYOUT [MODEL [VARIANT [OPTIONS]]]]";

/// Leaves the other keyboard setting, console or X11, as it is.
const CONVERT: bool = false;

pub(super) const TOOL: Tool = Tool {
    name: "localectl",
    interface: "org.freedesktop.locale1",
    path: "/org/freedesktop/locale1",
    usage: USAGE,
    run,
};

fn run(proxy: &Proxy<'_>, command: &str, arguments: &[String]) -> Result<(), Error> {
    let optional = |index| arguments.get(index).map_or("", String::as_str);
    match (command, arguments) {
        ("status", _) => status(proxy),
        ("list-locales", _) => list_locales(),
        ("set-locale", [_, ..]) => {
            let items: Vec<String> = arguments.iter().map(|item| assignment(item)).collect();
            Ok(proxy.call("SetLocale", &(items, INTERACTIVE))?)
        }
        ("set-keymap", [keymap, ..]) => {
            let body = (keymap, optional(1), CONVERT, INTERACTIVE);
            Ok(proxy.call("SetVConsoleKeyboard", &body)?)
        }
        ("set-x11-keymap", [layout, ..]) => {
            let (model, variant, options) = (optional(1), optional(2), optional(3));
            let body = (layout, model, variant, options, CONVERT, INTERACTIVE);
            Ok(proxy.call("SetX11Keyboard", &body)?)
        }
        _ => Err(Error::Usage(USAGE)),
    }
}

fn status(proxy: &Proxy<'_>) -> Result<(), Error> {
    let locale: Vec<String> = proxy.get_property("Locale")?;
    let first = locale.first().map_or("n/a", String::as_str);
    println!("   System Locale: {first}");
    for item in locale.iter().skip(1) {
        println!("                  {item}");
    }
    for (label, property) in [
        ("VC Keymap", "VConsoleKeymap"),
        ("X11 Layout", "X11Layout"),
        ("X11 Model", "X11Model"),
        ("X11 Variant", "X11Variant"),
        ("X11 Options", "X11Options"),
    ] {
        let value = text(proxy, property);
        let value = if value.is_empty() { "(unset)" } else { &value };
        println!("{label:>16}: {value}");
    }
    Ok(())
}

fn list_locales() -> Result<(), Error> {
    let output = Command::new("locale").arg("-a").output();
    let output = output.map_err(|error| Error::Run("locale", error))?;
    let names = String::from_utf8_lossy(&output.stdout);
    for name in names.lines().filter(|name| !matches!(*name, "C" | "POSIX")) {
        println!("{name}");
    }
    Ok(())
}

/// A bare locale name means LANG.
fn assignment(item: &str) -> String {
    if item.contains('=') {
        item.to_string()
    } else {
        format!("LANG={item}")
    }
}
