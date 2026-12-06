use app::jobs::CheckMonitor;
use app::models::{Check, Monitor, MonitorState, User};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn creating_a_monitor_queues_a_check(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .form([
            ("name", "Marketing site"),
            ("url", "https://example.com"),
            ("interval", "one_minute"),
            ("expected_status", "200"),
        ])
        .await
        .assert_redirect();

    queue.assert_pushed_times::<CheckMonitor>(1);

    Ok(())
}

#[laravel::test]
async fn a_matching_status_is_up(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("example.com/health", 204).prevent_stray_requests();
    let monitor = monitor("https://example.com/health", 204).await?;

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| request.url() == "https://example.com/health");

    let check = only_check(monitor.id).await?;
    assert!(check.up);
    assert_eq!(check.status_code, Some(204));
    assert!(check.response_ms.is_some());

    let monitor = Monitor::find(monitor.id).await?.unwrap();
    assert_eq!(monitor.state, MonitorState::Up);
    assert_eq!(monitor.last_status_code, Some(204));
    assert!(monitor.last_checked_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_unexpected_status_is_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/down", 500).prevent_stray_requests();
    let monitor = monitor("https://example.com/down", 200).await?;

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    let check = only_check(monitor.id).await?;
    assert!(!check.up);
    assert_eq!(check.status_code, Some(500));
    assert!(check.response_ms.is_some());

    let monitor = Monitor::find(monitor.id).await?.unwrap();
    assert_eq!(monitor.state, MonitorState::Down);
    assert_eq!(monitor.last_response_ms, check.response_ms);

    Ok(())
}

#[laravel::test]
async fn a_connection_failure_is_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/offline", client::failed_connection())
        .prevent_stray_requests();
    let monitor = monitor("https://example.com/offline", 200).await?;

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    let check = only_check(monitor.id).await?;
    assert!(!check.up);
    assert_eq!(check.status_code, None);
    assert_eq!(check.response_ms, None);

    let monitor = Monitor::find(monitor.id).await?.unwrap();
    assert_eq!(monitor.state, MonitorState::Down);
    assert_eq!(monitor.last_status_code, None);
    assert_eq!(monitor.last_response_ms, None);
    assert!(monitor.last_checked_at.is_some());

    Ok(())
}

async fn monitor(url: &str, expected_status: i64) -> laravel::Result<Monitor> {
    create!(Monitor::factory() {
        url: url,
        expected_status: expected_status,
    })
    .await
}

async fn only_check(monitor_id: u64) -> laravel::Result<Check> {
    Ok(Check::query()
        .filter(Check::monitor_id.eq(monitor_id))
        .first()
        .await?
        .unwrap())
}
