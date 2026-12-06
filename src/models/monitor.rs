use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Check, Incident, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorState {
    Pending,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CheckInterval {
    OneMinute,
    FiveMinutes,
    FifteenMinutes,
    OneHour,
}

impl CheckInterval {
    pub fn seconds(self) -> i64 {
        match self {
            Self::OneMinute => 60,
            Self::FiveMinutes => 300,
            Self::FifteenMinutes => 900,
            Self::OneHour => 3_600,
        }
    }
}

#[model]
pub struct Monitor {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub url: String,
    pub interval: CheckInterval,
    pub expected_status: i64,
    #[default]
    pub state: MonitorState,
    pub last_status_code: Option<i64>,
    pub last_response_ms: Option<i64>,
    pub last_checked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub checks: HasMany<Check>,
    #[has_many]
    pub incidents: HasMany<Incident>,
}

pub struct MonitorPolicy;

#[policy]
impl MonitorPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, monitor: &Monitor) -> Access {
        Self::owns(user, monitor)
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, monitor: &Monitor) -> Access {
        Self::owns(user, monitor)
    }

    pub fn delete(user: &User, monitor: &Monitor) -> Access {
        Self::owns(user, monitor)
    }
}

impl MonitorPolicy {
    fn owns(user: &User, monitor: &Monitor) -> Access {
        if user.id == monitor.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        create!(Monitor {
            name: fake.sentence(),
            url: fake.url(),
            interval: CheckInterval::FiveMinutes,
            expected_status: 200,
            user: User::factory(),
        })
    }
}
