use app::events::MonitorChecked;
use app::jobs::CheckMonitor;
use app::models::{Monitor, User};
use laravel::broadcast;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_check_broadcasts_on_the_owners_channel(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/up", 200).prevent_stray_requests();
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let monitor = create!(Monitor::factory() {
        user: &user,
        url: "https://example.com/up",
        expected_status: 200,
    })
    .await?;

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    broadcasts.assert_broadcasted_where::<MonitorChecked>(|event| {
        event.channels == [format!("private-monitors.{}", user.id)]
            && event.payload["user_id"] == user.id
            && event.payload["monitor_id"] == monitor.id
    });

    Ok(())
}

#[laravel::test(app = app::testing::create_with_reverb)]
async fn only_the_owner_can_subscribe(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;

    let channel = format!("private-monitors.{}", owner.id);

    app.post("/broadcasting/auth")
        .acting_as(&owner)
        .form([("socket_id", "3.97"), ("channel_name", channel.as_str())])
        .await
        .assert_ok();

    app.post("/broadcasting/auth")
        .acting_as(&other)
        .form([("socket_id", "3.97"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    app.post("/broadcasting/auth")
        .form([("socket_id", "3.97"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    Ok(())
}
