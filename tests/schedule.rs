use app::actions::monitors::dispatch_due;
use app::jobs::CheckMonitor;
use app::models::{CheckInterval, Monitor};
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unchecked_monitors_are_dispatched(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    Monitor::factory().create().await?;
    Monitor::factory().create().await?;

    dispatch_due().await?;

    queue.assert_pushed_times::<CheckMonitor>(2);

    Ok(())
}

#[laravel::test]
async fn monitors_are_dispatched_on_their_own_interval(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let mut recent = create!(Monitor::factory() {
        interval: CheckInterval::OneMinute,
    })
    .await?;
    let mut waiting = create!(Monitor::factory() {
        interval: CheckInterval::FiveMinutes,
    })
    .await?;
    let mut due = create!(Monitor::factory() {
        interval: CheckInterval::OneMinute,
    })
    .await?;

    let checked_at = laravel::now().minus(1.minutes());

    update!(recent {
        last_checked_at: laravel::now()
    })
    .await?;
    update!(waiting {
        last_checked_at: checked_at.clone()
    })
    .await?;
    update!(due {
        last_checked_at: checked_at
    })
    .await?;

    dispatch_due().await?;

    queue.assert_pushed_times::<CheckMonitor>(1);
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor.id == due.id);

    Ok(())
}
