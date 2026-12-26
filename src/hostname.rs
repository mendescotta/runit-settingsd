// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::auth;
use crate::context::{self, Context};
use crate::error::Error;
use crate::files;
use settings_core::hostname;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use zbus::message::Header;
use zbus::object_server::SignalEmitter;
use zbus::{Connection, fdo, interface};

const HOSTNAME: &str = "/etc/hostname";
const MACHINE_INFO: &str = "/etc/machine-info";
const KERNEL: &str = "/proc/sys/kernel";

const SET_HOSTNAME: &str = "org.freedesktop.hostname1.set-hostname";
const SET_STATIC_HOSTNAME: &str = "org.freedesktop.hostname1.set-static-hostname";
const SET_MACHINE_INFO: &str = "org.freedesktop.hostname1.set-machine-info";

pub(crate) struct Hostname(pub(crate) Arc<Context>);

#[expect(
    clippy::too_many_arguments,
    reason = "the interface sets the signatures"
)]
#[interface(name = "org.freedesktop.hostname1")]
impl Hostname {
    #[zbus(property)]
    fn hostname(&self) -> String {
        self.0.touch();
        let running = kernel("hostname");
        if self.0.is_live() && !running.is_empty() {
            running
        } else {
            self.static_name()
        }
    }

    #[zbus(property)]
    fn static_hostname(&self) -> String {
        self.0.touch();
        self.static_name()
    }

    #[zbus(property)]
    fn pretty_hostname(&self) -> String {
        self.0.value(MACHINE_INFO, "PRETTY_HOSTNAME")
    }

    #[zbus(property)]
    fn icon_name(&self) -> String {
        let name = self.0.value(MACHINE_INFO, "ICON_NAME");
        if name.is_empty() {
            hostname::icon_for(&self.chassis())
        } else {
            name
        }
    }

    #[zbus(property)]
    fn chassis(&self) -> String {
        let chassis = self.0.value(MACHINE_INFO, "CHASSIS");
        if chassis.is_empty() {
            hostname::chassis_from_dmi(&self.dmi("chassis_type")).into()
        } else {
            chassis
        }
    }

    #[zbus(property)]
    fn deployment(&self) -> String {
        self.0.value(MACHINE_INFO, "DEPLOYMENT")
    }

    #[zbus(property)]
    fn location(&self) -> String {
        self.0.value(MACHINE_INFO, "LOCATION")
    }

    #[zbus(property)]
    fn kernel_name(&self) -> String {
        kernel("ostype")
    }

    #[zbus(property)]
    fn kernel_release(&self) -> String {
        kernel("osrelease")
    }

    #[zbus(property)]
    fn operating_system_pretty_name(&self) -> String {
        self.os_release("PRETTY_NAME")
    }

    #[zbus(property)]
    fn hardware_vendor(&self) -> String {
        self.dmi("sys_vendor")
    }

    #[zbus(property)]
    fn hardware_model(&self) -> String {
        self.dmi("product_name")
    }

    #[zbus(property)]
    fn home_url(&self) -> String {
        self.os_release("HOME_URL")
    }

    async fn set_hostname(
        &self,
        hostname: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_HOSTNAME, interactive).await?;
        check_name(&hostname)?;
        if self.0.is_live() {
            let name = if hostname.is_empty() {
                self.static_name()
            } else {
                hostname
            };
            set_kernel_hostname(&name)?;
        }
        Ok(self.hostname_changed(&emitter).await?)
    }

    async fn set_static_hostname(
        &self,
        hostname: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(
            &self.0,
            connection,
            &header,
            SET_STATIC_HOSTNAME,
            interactive,
        )
        .await?;
        check_name(&hostname)?;
        let path = self.0.path(HOSTNAME);
        if hostname.is_empty() {
            files::remove(&path)?;
        } else {
            files::write(&path, &format!("{hostname}\n"))?;
        }
        Ok(self.static_hostname_changed(&emitter).await?)
    }

    async fn set_pretty_hostname(
        &self,
        hostname: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_MACHINE_INFO, interactive).await?;
        self.0.assign(MACHINE_INFO, "PRETTY_HOSTNAME", &hostname)?;
        Ok(self.pretty_hostname_changed(&emitter).await?)
    }

    async fn set_icon_name(
        &self,
        icon: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_MACHINE_INFO, interactive).await?;
        self.0.assign(MACHINE_INFO, "ICON_NAME", &icon)?;
        Ok(self.icon_name_changed(&emitter).await?)
    }

    async fn set_chassis(
        &self,
        chassis: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_MACHINE_INFO, interactive).await?;
        hostname::check_chassis(&chassis).map_err(Error::from)?;
        self.0.assign(MACHINE_INFO, "CHASSIS", &chassis)?;
        Ok(self.chassis_changed(&emitter).await?)
    }

    async fn set_deployment(
        &self,
        deployment: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_MACHINE_INFO, interactive).await?;
        self.0.assign(MACHINE_INFO, "DEPLOYMENT", &deployment)?;
        Ok(self.deployment_changed(&emitter).await?)
    }

    async fn set_location(
        &self,
        location: String,
        interactive: bool,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        auth::check(&self.0, connection, &header, SET_MACHINE_INFO, interactive).await?;
        self.0.assign(MACHINE_INFO, "LOCATION", &location)?;
        Ok(self.location_changed(&emitter).await?)
    }
}

impl Hostname {
    fn static_name(&self) -> String {
        hostname::parse(&self.0.text(HOSTNAME)).to_string()
    }

    fn dmi(&self, name: &str) -> String {
        let text = self.0.text(&format!("/sys/class/dmi/id/{name}"));
        text.trim().to_string()
    }

    fn os_release(&self, key: &str) -> String {
        let local = "/etc/os-release";
        if self.0.path(local).exists() {
            self.0.value(local, key)
        } else {
            self.0.value("/usr/lib/os-release", key)
        }
    }
}

/// An empty name is valid here: it means "go back to the default".
fn check_name(name: &str) -> Result<(), Error> {
    if name.is_empty() {
        Ok(())
    } else {
        Ok(hostname::check(name)?)
    }
}

/// Always the running kernel's value, also with a test root.
fn kernel(name: &str) -> String {
    let text = context::read_or_report(&Path::new(KERNEL).join(name));
    text.trim_end().to_string()
}

fn set_kernel_hostname(name: &str) -> Result<(), Error> {
    let path = Path::new(KERNEL).join("hostname");
    fs::write(&path, name).map_err(|source| Error::File { path, source })
}
