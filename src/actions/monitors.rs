use laravel::http::client;
use laravel::model::{create, update};
use laravel::notification;
use laravel::prelude::*;
use laravel::time::ZonedDateTime;

use crate::events::MonitorChecked;
use crate::jobs::CheckMonitor;
use crate::models::{Check, Incident, Monitor, MonitorState};
use crate::notifications::{MonitorDown, MonitorRecovered};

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

    record_transition(&mut monitor, up, &checked_at).await?;

    create!(Check {
        monitor: &monitor,
        status_code,
        response_ms,
        up,
        checked_at: checked_at.clone(),
    })
    .await?;

    update!(monitor {
        state: if up { MonitorState::Up } else { MonitorState::Down },
        last_status_code: status_code,
        last_response_ms: response_ms,
        last_checked_at: checked_at,
    })
    .await?;

    MonitorChecked {
        user_id: monitor.user_id,
        monitor_id: monitor.id,
    }
    .dispatch()
    .await?;

    Ok(())
}

async fn record_transition(monitor: &mut Monitor, up: bool, at: &ZonedDateTime) -> laravel::Result<()> {
    let opened = !up && monitor.state != MonitorState::Down;
    let recovered = up && monitor.state == MonitorState::Down;

    if !opened && !recovered {
        return Ok(());
    }

    monitor.load(Monitor::user).await?;

    if opened {
        create!(Incident {
            monitor: &*monitor,
            started_at: at.clone(),
        })
        .await?;

        notification::to(&monitor.user)
            .queue(MonitorDown {
                monitor_name: monitor.name.clone(),
                url: monitor.url.clone(),
            })
            .await?;
    }

    if recovered {
        let Some(mut incident) = Incident::query()
            .filter(Incident::monitor_id.eq(monitor.id))
            .filter(Incident::resolved_at.is_null())
            .order_by(Incident::id)
            .first()
            .await?
        else {
            return Ok(());
        };

        update!(incident {
            resolved_at: at.clone()
        })
        .await?;

        notification::to(&monitor.user)
            .queue(MonitorRecovered {
                monitor_name: monitor.name.clone(),
                url: monitor.url.clone(),
            })
            .await?;
    }

    Ok(())
}
