use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Incident, Monitor, MonitorPolicy, User};

pub async fn show(user: Authenticated<User>, monitor: Monitor, incident: Incident) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::view, &monitor).await?;

    if incident.monitor_id != monitor.id {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render("Incidents/Show", props! { monitor, incident }))
}
