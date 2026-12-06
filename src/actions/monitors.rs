use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::jobs::CheckMonitor;
use crate::models::{Check, Monitor, MonitorState};

pub async fn dispatch_due() -> laravel::Result<()> {
    let monitors = Monitor::query().get().await?;

    for monitor in monitors {
        if due(&monitor) {
            CheckMonitor { monitor }.dispatch().await?;
        }
    }

    Ok(())
}

fn due(monitor: &Monitor) -> bool {
    match &monitor.last_checked_at {
        None => true,
        Some(checked) => !checked.plus(monitor.interval.seconds().seconds()).is_future(),
    }
}

pub async fn check(mut monitor: Monitor) -> laravel::Result<()> {
    let started = std::time::Instant::now();
    let outcome = client::get(&monitor.url).timeout(10.seconds()).await;

    let (up, status_code, response_ms) = match outcome {
        Ok(response) => {
            let status_code = i64::from(response.status().as_u16());
            let response_ms = i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX);

            (
                status_code == monitor.expected_status,
                Some(status_code),
                Some(response_ms),
            )
        }
        Err(_error) => (false, None, None),
    };

    let checked_at = laravel::now();
    let last_checked_at = checked_at.clone();

    create!(Check {
        monitor: &monitor,
        status_code,
        response_ms,
        up,
        checked_at,
    })
    .await?;

    update!(monitor {
        state: if up { MonitorState::Up } else { MonitorState::Down },
        last_status_code: status_code,
        last_response_ms: response_ms,
        last_checked_at,
    })
    .await?;

    Ok(())
}
