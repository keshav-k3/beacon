use laravel::broadcast::Channel;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::monitors::{list_for, summary_for};
use crate::events::MonitorChecked;
use crate::jobs::CheckMonitor;
use crate::models::{CheckInterval, Incident, Monitor, MonitorPolicy, User};

#[laravel::input(fills = Monitor)]
#[validate(authorize(MonitorPolicy::create))]
pub struct StoreMonitor {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(required)]
    pub interval: CheckInterval,
    #[validate(required, min_value(100), max_value(599))]
    pub expected_status: i64,
}

#[laravel::input(fills = Monitor)]
#[validate(authorize(MonitorPolicy::update, route("monitor")))]
pub struct UpdateMonitor {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(required)]
    pub interval: CheckInterval,
    #[validate(required, min_value(100), max_value(599))]
    pub expected_status: i64,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::view_any, ()).await?;

    let user_id = user.id;

    Ok(inertia::render(
        "Monitors/Index",
        props! {
            monitors => inertia::lazy(move || async move { list_for(user_id).await })
            .live(inertia::on_channel::<MonitorChecked>(Channel::private(format!("monitors.{user_id}"))?)),
        },
    ))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::create, ()).await?;

    Ok(inertia::render("Monitors/Create", props! {}))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreMonitor>,
) -> laravel::Result<Redirect> {
    let monitor = create!(Monitor { user: &user, ..input }).await?;

    CheckMonitor {
        monitor: monitor.clone(),
    }
    .dispatch()
    .await?;

    Ok(redirect!(show, &monitor))
}

pub async fn show(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::view, &monitor).await?;

    let user_id = user.id;
    let monitor_id = monitor.id;

    Ok(inertia::render(
        "Monitors/Show",
        props! {
            monitor => inertia::lazy(move || async move {
                Monitor::find(monitor_id).await?.or_abort(404)
            })
            .live(inertia::on_channel::<MonitorChecked>(Channel::private(format!("monitors.{user_id}"))?)),
            summary => inertia::lazy(move || async move { summary_for(monitor_id).await })
            .live(inertia::on_channel::<MonitorChecked>(Channel::private(format!("monitors.{user_id}"))?)),
            incidents => inertia::lazy(move || async move {
                Incident::query()
                    .filter(Incident::monitor_id.eq(monitor_id))
                    .order_by(Incident::started_at.desc())
                    .order_by(Incident::id.desc())
                    .get()
                    .await
            })
            .live(inertia::on_channel::<MonitorChecked>(Channel::private(format!("monitors.{user_id}"))?)),
        },
    ))
}

pub async fn edit(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::update, &monitor).await?;

    Ok(inertia::render("Monitors/Edit", props! { monitor }))
}

pub async fn update(mut monitor: Monitor, Valid(input): Valid<UpdateMonitor>) -> laravel::Result<Redirect> {
    update!(monitor { ..input }).await?;

    Ok(redirect!(show, &monitor))
}

pub async fn destroy(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::delete, &monitor).await?;

    monitor.delete().await?;

    Ok(redirect!(index))
}
