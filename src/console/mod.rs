use laravel::schedule::{self, Schedule};

use crate::actions::monitors::dispatch_due;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(dispatch_due).every_minute();
}
