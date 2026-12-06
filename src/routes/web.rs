use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{incidents, monitors, registered_users, sessions, status};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registered_users::create);
        route.post("/register", registered_users::store);
    });

    route.get("/status/{user:status_slug}", status::show);

    route.middleware(Authenticate).group(|route| {
        route.get("/", monitors::index);
        route.get("/monitors/create", monitors::create);
        route.post("/monitors", monitors::store);
        route.get("/monitors/{monitor}/edit", monitors::edit);
        route.put("/monitors/{monitor}", monitors::update);
        route.delete("/monitors/{monitor}", monitors::destroy);
        route.get("/monitors/{monitor}/incidents/{incident}", incidents::show);
        route.get("/monitors/{monitor}", monitors::show);
        route.get("/status-page", status::edit);
        route.put("/status-page", status::update);
        route.post("/logout", sessions::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
