use app::models::{Check, Monitor, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ZonedDateTime;

#[laravel::test]
async fn uptime_uses_the_24_hour_and_7_day_windows(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    check(&monitor, true, Some(80), laravel::now().minus(2.hours())).await?;
    check(&monitor, false, Some(400), laravel::now().minus(2.days())).await?;
    check(&monitor, true, Some(90), laravel::now().minus(8.days())).await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Index")
        .equals("monitors.0.uptime_day", 100.0)
        .equals("monitors.0.uptime_week", 50.0)
        .equals("monitors.0.response_ms", json!([400, 80]));

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("summary.uptime_day", 100.0)
        .equals("summary.uptime_week", 50.0)
        .equals("summary.response_ms", json!([400, 80]));

    Ok(())
}

#[laravel::test]
async fn a_monitor_with_no_checks_has_no_uptime(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Monitor::factory().for_(Monitor::user, &user).create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("monitors.0.uptime_day", json!(null))
        .equals("monitors.0.uptime_week", json!(null))
        .equals("monitors.0.response_ms", json!([]));

    Ok(())
}

async fn check(
    monitor: &Monitor,
    up: bool,
    response_ms: Option<i64>,
    checked_at: ZonedDateTime,
) -> laravel::Result<Check> {
    create!(Check {
        monitor: monitor,
        status_code: Some(if up { 200 } else { 500 }),
        response_ms: response_ms,
        up: up,
        checked_at: checked_at,
    })
    .await
}
