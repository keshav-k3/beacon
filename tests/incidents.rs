use app::jobs::CheckMonitor;
use app::mail::{MonitorDownEmail, MonitorRecoveredEmail};
use app::models::{Incident, Monitor, User};
use app::notifications::{MonitorDown, MonitorRecovered};
use laravel::http::client;
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_failing_check_opens_an_incident_and_emails_the_owner(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/down", 500).prevent_stray_requests();
    let (user, monitor) = owned("https://example.com/down").await?;
    let notifications = notification::fake();

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    app.assert_database_count("incidents", 1).await;
    let incident = Incident::query().first().await?.unwrap();
    assert!(incident.resolved_at.is_none());
    assert_eq!(incident.monitor_id, monitor.id);

    notifications.assert_sent_to_where::<MonitorDown>(&user, |sent| {
        sent.queued()
            && sent.mailable::<MonitorDownEmail>().is_some_and(|mail| {
                mail.monitor_name == monitor.name && mail.url == monitor.url && mail.name == user.name
            })
    });
    notifications.assert_not_sent::<MonitorRecovered>();

    app.get(format!("/monitors/{}/incidents/{}", monitor.id, incident.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Incidents/Show")
        .equals("monitor.name", monitor.name.clone());

    let other = User::factory().create().await?;

    app.get(format!("/monitors/{}/incidents/{}", monitor.id, incident.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    let own = Monitor::factory().for_(Monitor::user, &other).create().await?;

    app.get(format!("/monitors/{}/incidents/{}", own.id, incident.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_healthy_check_does_not_email(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/up", 200).prevent_stray_requests();
    let (user, monitor) = owned("https://example.com/up").await?;
    let notifications = notification::fake();

    app.job(CheckMonitor { monitor }).await.assert_succeeded();

    app.assert_database_count("incidents", 0).await;
    notifications.assert_not_sent_to::<MonitorDown>(&user);
    notifications.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn staying_down_does_not_open_another_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/down", client::sequence().push(500).push(500))
        .prevent_stray_requests();
    let (user, monitor) = owned("https://example.com/down").await?;
    let notifications = notification::fake();

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();
    app.job(CheckMonitor { monitor }).await.assert_succeeded();

    app.assert_database_count("incidents", 1).await;
    notifications.assert_sent_times::<MonitorDown>(1);
    notifications.assert_not_sent_to::<MonitorRecovered>(&user);

    Ok(())
}

#[laravel::test]
async fn recovery_closes_the_incident_and_emails_the_owner(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("example.com/flaky", client::sequence().push(500).push(200))
        .prevent_stray_requests();
    let (user, monitor) = owned("https://example.com/flaky").await?;
    let notifications = notification::fake();

    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();
    app.job(CheckMonitor {
        monitor: monitor.clone(),
    })
    .await
    .assert_succeeded();

    let incident = Incident::query().first().await?.unwrap();
    assert!(incident.resolved_at.is_some());

    notifications.assert_sent_times::<MonitorDown>(1);
    notifications.assert_sent_to_where::<MonitorRecovered>(&user, |sent| {
        sent.queued()
            && sent
                .mailable::<MonitorRecoveredEmail>()
                .is_some_and(|mail| mail.monitor_name == monitor.name)
    });

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("incidents.0.id", incident.id);

    Ok(())
}

async fn owned(url: &str) -> laravel::Result<(User, Monitor)> {
    let user = User::factory().create().await?;
    let monitor = create!(Monitor::factory() {
        user: &user,
        url: url,
        expected_status: 200,
    })
    .await?;

    Ok((user, monitor))
}
