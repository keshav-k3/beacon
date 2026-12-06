use app::models::{Incident, Monitor, MonitorState, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_can_publish_and_clear_a_status_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mut monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    update!(monitor {
        state: MonitorState::Down
    })
    .await?;
    create!(Incident {
        monitor: &monitor,
        started_at: laravel::now(),
        resolved_at: None,
    })
    .await?;

    app.get("/status-page").await.assert_redirect_to("/login");

    app.put("/status-page")
        .acting_as(&user)
        .from("/status-page")
        .form([("status_slug", "Acme")])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "id": user.id, "status_slug": "acme" }))
        .await;

    app.put("/status-page")
        .acting_as(&user)
        .from("/status-page")
        .form([("status_slug", "acme")])
        .await
        .assert_redirect();

    app.put("/status-page")
        .acting_as(&other)
        .from("/status-page")
        .form([("status_slug", "acme")])
        .await
        .assert_redirect_back_with_errors(&["status_slug"]);

    app.put("/status-page")
        .acting_as(&user)
        .from("/status-page")
        .form([("status_slug", "Not a slug")])
        .await
        .assert_redirect_back_with_errors(&["status_slug"]);

    app.get("/status/acme")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Status/Show")
        .equals("owner", user.name.clone())
        .equals("monitors.0.name", monitor.name.clone())
        .equals("monitors.0.state", "down")
        .equals("incidents.0.monitor_name", monitor.name.clone());

    app.get("/status/missing").await.assert_not_found();

    app.put("/status-page")
        .acting_as(&user)
        .from("/status-page")
        .form([("status_slug", "")])
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("users", json!({ "id": user.id, "status_slug": null }))
        .await;
    app.get("/status/acme").await.assert_not_found();

    Ok(())
}
