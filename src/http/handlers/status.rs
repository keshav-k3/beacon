use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::monitors::list_for;
use crate::models::{Incident, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StatusPage {
    #[serde(default)]
    #[transform(lowercase)]
    #[validate(
        max_length(64),
        regex(r"\A(?:[a-z0-9]+(?:-[a-z0-9]+)*)?\z"),
        unique(User::status_slug, ignore = user)
    )]
    pub status_slug: Option<String>,
}

#[derive(Serialize)]
struct PublicIncident {
    monitor_name: String,
}

pub async fn edit(user: Authenticated<User>) -> Page {
    let status_slug = user.status_slug.clone();

    inertia::render("Status/Edit", props! { status_slug })
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StatusPage>,
) -> laravel::Result<Redirect> {
    let mut user = User::find(user.id).await?.or_abort(404)?;
    let status_slug = input.status_slug.filter(|slug| !slug.is_empty());

    if let Some(slug) = status_slug {
        update!(user { status_slug: slug }).await?;
    } else {
        update!(user {
            status_slug: None::<String>
        })
        .await?;
    }

    Ok(redirect!(edit))
}

pub async fn show(user: User) -> laravel::Result<Page> {
    let monitors = list_for(user.id).await?;
    let ids: Vec<u64> = monitors.iter().map(|monitor| monitor.monitor.id).collect();
    let names: std::collections::HashMap<u64, String> = monitors
        .iter()
        .map(|monitor| (monitor.monitor.id, monitor.monitor.name.clone()))
        .collect();
    let open = if ids.is_empty() {
        Vec::new()
    } else {
        Incident::query()
            .filter(Incident::monitor_id.is_in(&ids))
            .filter(Incident::resolved_at.is_null())
            .order_by(Incident::id)
            .get()
            .await?
    };
    let incidents = open
        .into_iter()
        .filter_map(|incident| {
            names.get(&incident.monitor_id).map(|name| PublicIncident {
                monitor_name: name.clone(),
            })
        })
        .collect::<Vec<_>>();
    let owner = user.name;

    Ok(inertia::render("Status/Show", props! { owner, monitors, incidents }))
}
