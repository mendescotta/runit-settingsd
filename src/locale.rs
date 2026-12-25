// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::auth;
use crate::context::Context;
use crate::error::Error;
use crate::files;
use settings_core::xkb::Keyboard;
use settings_core::{assignments, keymap, locale};
use std::process::Command;
use std::sync::Arc;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

const LOCALE_CONF: &str = "/etc/locale.conf";
const RC_CONF: &str = "/etc/rc.conf";
const VCONSOLE_CONF: &str = "/etc/vconsole.conf";
const X11_FILES: [&str; 2] = [
    "/etc/X11/xorg.conf.d/00-keyboard.conf",
    "/etc/X11/xorg.conf.d/30-keyboard.conf",
];

const SET_LOCALE: &str = "org.freedesktop.locale1.set-locale";
const SET_KEYBOARD: &str = "org.freedesktop.locale1.set-keyboard";

pub(crate) struct Locale(pub(crate) Arc<Context>);

#[expect(
    clippy::too_many_arguments,
    reason = "the interface sets the signatures"
)]
#[interface(name = "org.freedesktop.locale1")]
impl Locale {
    #[zbus(property)]
    fn locale(&self) -> Vec<String> {
        self.0.touch();
        let text = self.0.text(LOCALE_CONF);
        let set = |key| assignments::get(&text, key).filter(|value| !value.is_empty());
        locale::VARIABLES
            .iter()
            .filter_map(|key| set(key).map(|value| format!("{key}={value}")))
            .collect()
    }

    #[zbus(property, name = "VConsoleKeymap")]
    fn vconsole_keymap(&self) -> String {
        assignments::get(&self.0.text(RC_CONF), "KEYMAP")
            .unwrap_or_else(|| self.0.value(VCONSOLE_CONF, "KEYMAP"))
    }

    #[zbus(property, name = "VConsoleKeymapToggle")]
    fn vconsole_keymap_toggle(&self) -> String {
        String::new()
    }

    #[zbus(property, name = "X11Layout")]
    fn x11_layout(&self) -> String {
        self.keyboard().layout
    }

    #[zbus(property, name = "X11Model")]
    fn x11_model(&self) -> String {
        self.keyboard().model
    }

    #[zbus(property, name = "X11Variant")]
    fn x11_variant(&self) -> String {
        self.keyboard().variant
    }

    #[zbus(property, name = "X11Options")]
    fn x11_options(&self) -> String {
        self.keyboard().options
    }

    async fn set_locale(
        &self,
        locale: Vec<String>,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_LOCALE, interactive).await?;
        self.save_locale(&locale)?;
        Ok(self.locale_changed(&emitter).await?)
    }

    #[zbus(name = "SetVConsoleKeyboard")]
    async fn set_vconsole_keyboard(
        &self,
        keymap: String,
        _keymap_toggle: String,
        convert: bool,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_KEYBOARD, interactive).await?;
        self.save_keymap(&keymap)?;
        self.v_console_keymap_changed(&emitter).await?;
        if let Some(keyboard) = keymap::to_xkb(&keymap).filter(|_| convert) {
            self.save_keyboard(&keyboard)?;
            self.emit_x11_changed(&emitter).await?;
        }
        Ok(())
    }

    #[zbus(name = "SetX11Keyboard")]
    async fn set_x11_keyboard(
        &self,
        layout: String,
        model: String,
        variant: String,
        options: String,
        convert: bool,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_KEYBOARD, interactive).await?;
        let keyboard = Keyboard {
            layout,
            model,
            variant,
            options,
        };
        self.save_keyboard(&keyboard)?;
        self.emit_x11_changed(&emitter).await?;
        if let Some(keymap) = keymap::from_xkb(&keyboard).filter(|_| convert) {
            self.save_keymap(keymap)?;
            self.v_console_keymap_changed(&emitter).await?;
        }
        Ok(())
    }
}

impl Locale {
    /// Variables that are not listed are removed.
    fn save_locale(&self, items: &[String]) -> Result<(), Error> {
        let wanted = locale::parse(items)?;
        if self.0.is_live() {
            check_generated(&wanted)?;
        }
        let value_of = |key| {
            let found = wanted.iter().find(|(name, _)| *name == key);
            found.map(|(_, value)| *value).filter(|v| !v.is_empty())
        };
        let changes = locale::VARIABLES.map(|key| (key, value_of(key)));
        files::assign_all(&self.0.path(LOCALE_CONF), &changes)
    }

    fn save_keymap(&self, name: &str) -> Result<(), Error> {
        keymap::check(name)?;
        self.0.assign(RC_CONF, "KEYMAP", name)
    }

    fn keyboard(&self) -> Keyboard {
        let path = self.keyboard_file();
        Keyboard::parse(&self.0.text(path))
    }

    fn save_keyboard(&self, keyboard: &Keyboard) -> Result<(), Error> {
        keyboard.check()?;
        let path = self.0.path(self.keyboard_file());
        if keyboard.is_empty() {
            files::remove(&path)
        } else {
            files::write(&path, &keyboard.render())
        }
    }

    /// The first file that exists, so an installed one is reused.
    fn keyboard_file(&self) -> &'static str {
        let exists = |path: &&str| self.0.path(path).exists();
        X11_FILES.into_iter().find(exists).unwrap_or(X11_FILES[0])
    }

    async fn emit_x11_changed(&self, emitter: &SignalEmitter<'_>) -> zbus::Result<()> {
        self.x11_layout_changed(emitter).await?;
        self.x11_model_changed(emitter).await?;
        self.x11_variant_changed(emitter).await?;
        self.x11_options_changed(emitter).await
    }
}

/// LANGUAGE is a list of preferences, which may name missing locales.
fn check_generated(wanted: &[(&str, &str)]) -> Result<(), Error> {
    // musl has no such command and accepts any name.
    let Ok(output) = Command::new("locale").arg("-a").output() else {
        return Ok(());
    };
    let generated = String::from_utf8_lossy(&output.stdout);
    for (key, name) in wanted {
        let is_known = *key == "LANGUAGE"
            || locale::is_builtin(name)
            || generated.lines().any(|line| locale::is_same(line, name));
        if !is_known {
            return Err(Error::LocaleNotGenerated((*name).to_string()));
        }
    }
    Ok(())
}
