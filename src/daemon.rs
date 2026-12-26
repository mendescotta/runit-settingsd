// SPDX-License-Identifier: LGPL-2.1-or-later
use crate::context::Context;
use crate::hostname::Hostname;
use crate::locale::Locale;
use crate::options::{Bus, Options};
use crate::timedate::Timedate;
use std::sync::Arc;
use std::time::Duration;
use zbus::connection::Builder;

const IDLE_LIMIT: Duration = Duration::from_secs(60);
const IDLE_CHECK: Duration = Duration::from_secs(5);

/// Serves the three interfaces until nobody has used them for a while.
pub fn run(options: Options) -> zbus::Result<()> {
    async_io::block_on(serve(Arc::new(Context::new(options))))
}

async fn serve(context: Arc<Context>) -> zbus::Result<()> {
    let builder = match context.options.bus {
        Bus::System => Builder::system()?,
        Bus::Session => Builder::session()?,
    };
    let _connection = builder
        .name("org.freedesktop.hostname1")?
        .name("org.freedesktop.timedate1")?
        .name("org.freedesktop.locale1")?
        .serve_at("/org/freedesktop/hostname1", Hostname(context.clone()))?
        .serve_at("/org/freedesktop/timedate1", Timedate(context.clone()))?
        .serve_at("/org/freedesktop/locale1", Locale(context.clone()))?
        .build()
        .await?;
    while context.options.persist || context.idle() <= IDLE_LIMIT {
        async_io::Timer::after(IDLE_CHECK).await;
    }
    Ok(())
}
