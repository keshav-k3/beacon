use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Check {
    pub id: u64,
    pub monitor_id: u64,
    pub status_code: Option<i64>,
    pub response_ms: Option<i64>,
    pub up: bool,
    pub checked_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(Check)]
pub struct CheckFactory;

impl CheckFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Check> {
        let _ = fake;

        create!(Check {
            monitor: Monitor::factory(),
            status_code: Some(200),
            response_ms: Some(40),
            up: true,
            checked_at: laravel::now(),
        })
    }
}
