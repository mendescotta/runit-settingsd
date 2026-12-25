// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::context::Context;
use std::collections::HashMap;
use zbus::message::Header;
use zbus::zvariant::Value;
use zbus::{Connection, fdo};

const ALLOW_INTERACTION: u32 = 1;

type Details = HashMap<String, String>;

/// Asks polkit whether the caller may perform `action`.
pub(crate) async fn check(
    context: &Context,
    connection: &Connection,
    header: &Header<'_>,
    action: &str,
    interactive: bool,
) -> fdo::Result<()> {
    context.touch();
    if context.options.read_only {
        let text = "runit-settingsd is running in read-only mode";
        return Err(fdo::Error::NotSupported(text.into()));
    }
    if context.options.no_auth {
        return Ok(());
    }
    let Some(sender) = header.sender() else {
        return Err(fdo::Error::AccessDenied("no sender".into()));
    };
    let subject = HashMap::from([("name", Value::from(sender.as_str()))]);
    let flags = if interactive { ALLOW_INTERACTION } else { 0 };
    let reply = connection
        .call_method(
            Some("org.freedesktop.PolicyKit1"),
            "/org/freedesktop/PolicyKit1/Authority",
            Some("org.freedesktop.PolicyKit1.Authority"),
            "CheckAuthorization",
            &(
                ("system-bus-name", subject),
                action,
                Details::new(),
                flags,
                "",
            ),
        )
        .await
        .map_err(|error| fdo::Error::AuthFailed(format!("polkit: {error}")))?;
    let (is_authorized, _, _): (bool, bool, Details) = reply
        .body()
        .deserialize()
        .map_err(|error| fdo::Error::AuthFailed(format!("polkit reply: {error}")))?;
    if is_authorized {
        Ok(())
    } else {
        let text = format!("Not authorized to perform {action}");
        Err(fdo::Error::AccessDenied(text))
    }
}
