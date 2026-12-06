use app::models::{Monitor, User};
use laravel::http::client;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_monitors(app: Application) {
    app.get("/monitors/create").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_create_a_monitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = client::fake().with("example.com", 200).prevent_stray_requests();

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

    app.assert_database_has(
        "monitors",
        json!({
            "user_id": user.id,
            "name": "Marketing site",
            "url": "https://example.com",
            "interval": "one_minute",
            "expected_status": 200,
        }),
    )
    .await;

    let monitor = Monitor::query()
        .filter(Monitor::user_id.eq(user.id))
        .first()
        .await?
        .unwrap();

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Index")
        .equals("monitors.0.name", "Marketing site");

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("monitor.url", "https://example.com")
        .equals("monitor.state", "up");

    http.assert_sent(|request| request.url().starts_with("https://example.com"));

    Ok(())
}

#[laravel::test]
async fn invalid_monitors_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .from("/monitors/create")
        .form([
            ("name", ""),
            ("url", "not a url"),
            ("interval", "weekly"),
            ("expected_status", "99"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "url", "interval", "expected_status"]);

    app.assert_database_count("monitors", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_only_see_their_own_monitors(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &owner).create().await?;

    app.get("/")
        .acting_as(&other)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("monitors", 0);

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&other)
        .json(json!({
            "name": "Taken over",
            "url": "https://example.com",
            "interval": "one_minute",
            "expected_status": 200,
        }))
        .await
        .assert_not_found();

    app.delete(format!("/monitors/{}", monitor.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    app.assert_database_has("monitors", json!({ "id": monitor.id, "user_id": owner.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn owners_can_update_and_delete_a_monitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    let edit = format!("/monitors/{}/edit", monitor.id);

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .from(&edit)
        .form([
            ("name", "Status"),
            ("url", "https://example.com/health"),
            ("interval", "one_hour"),
            ("expected_status", "204"),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "monitors",
        json!({
            "id": monitor.id,
            "name": "Status",
            "url": "https://example.com/health",
            "interval": "one_hour",
            "expected_status": 204,
        }),
    )
    .await;

    app.delete(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/");

    app.assert_database_missing("monitors", json!({ "id": monitor.id }))
        .await;

    Ok(())
}
