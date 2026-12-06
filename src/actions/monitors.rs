use laravel::http::client;
use laravel::model::{create, update};
use laravel::notification;
use laravel::prelude::*;
use laravel::time::ZonedDateTime;
use serde::Serialize;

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

#[derive(Serialize)]
pub struct MonitorSummary {
    pub uptime_day: Option<f64>,
    pub uptime_week: Option<f64>,
    pub response_ms: Vec<i64>,
}

#[derive(Serialize)]
pub struct ListedMonitor {
    #[serde(flatten)]
    pub monitor: Monitor,
    pub uptime_day: Option<f64>,
    pub uptime_week: Option<f64>,
    pub response_ms: Vec<i64>,
}

pub async fn list_for(user_id: u64) -> laravel::Result<Vec<ListedMonitor>> {
    let monitors = Monitor::query()
        .filter(Monitor::user_id.eq(user_id))
        .order_by(Monitor::name)
        .order_by(Monitor::id)
        .get()
        .await?;
    let summaries = summaries(&monitors).await?;

    Ok(monitors
        .into_iter()
        .zip(summaries)
        .map(|(monitor, summary)| ListedMonitor {
            monitor,
            uptime_day: summary.uptime_day,
            uptime_week: summary.uptime_week,
            response_ms: summary.response_ms,
        })
        .collect())
}

pub async fn summary_for(monitor_id: u64) -> laravel::Result<MonitorSummary> {
    let checks = recent_checks(&[monitor_id]).await?;

    Ok(summarize(&checks))
}

async fn summaries(monitors: &[Monitor]) -> laravel::Result<Vec<MonitorSummary>> {
    let ids: Vec<u64> = monitors.iter().map(|monitor| monitor.id).collect();
    let checks = recent_checks(&ids).await?;

    Ok(monitors
        .iter()
        .map(|monitor| {
            let own: Vec<Check> = checks
                .iter()
                .filter(|check| check.monitor_id == monitor.id)
                .cloned()
                .collect();

            summarize(&own)
        })
        .collect())
}

async fn recent_checks(ids: &[u64]) -> laravel::Result<Vec<Check>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    Check::query()
        .filter(Check::monitor_id.is_in(ids))
        .filter(Check::checked_at.ge(laravel::now().minus(7.days())))
        .order_by(Check::checked_at)
        .order_by(Check::id)
        .get()
        .await
}

fn summarize(checks: &[Check]) -> MonitorSummary {
    let day = checks
        .iter()
        .filter(|check| !check.checked_at.plus(24.hours()).is_past())
        .map(|check| check.up)
        .collect::<Vec<_>>();
    let week = checks.iter().map(|check| check.up).collect::<Vec<_>>();
    let mut response_ms: Vec<i64> = checks.iter().filter_map(|check| check.response_ms).collect();

    if response_ms.len() > 24 {
        response_ms.drain(0..response_ms.len() - 24);
    }

    MonitorSummary {
        uptime_day: percent(&day),
        uptime_week: percent(&week),
        response_ms,
    }
}

fn percent(flags: &[bool]) -> Option<f64> {
    if flags.is_empty() {
        return None;
    }

    let up = flags.iter().filter(|up| **up).count();

    Some((up as f64 / flags.len() as f64 * 1000.0).round() / 10.0)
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
