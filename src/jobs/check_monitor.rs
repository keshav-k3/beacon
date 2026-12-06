use laravel::queue::{Queueable, job};

use crate::actions::monitors::check;
use crate::models::Monitor;

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor: Monitor,
}

#[job]
impl CheckMonitor {
    pub async fn handle(self) -> laravel::Result<()> {
        check(self.monitor).await
    }
}
