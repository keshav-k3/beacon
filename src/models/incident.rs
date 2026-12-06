use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Incident {
    pub id: u64,
    pub monitor_id: u64,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Incident> {
        let _ = fake;

        create!(Incident {
            monitor: Monitor::factory(),
            started_at: laravel::now(),
            resolved_at: None,
        })
    }
}
