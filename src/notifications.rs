use laravel::mail::Mailable;
use laravel::notification;

use crate::mail::{MonitorDownEmail, MonitorRecoveredEmail};
use crate::models::User;

pub struct MonitorDown {
    pub monitor_name: String,
    pub url: String,
}

#[notification]
impl MonitorDown {
    fn mail(&self, user: &User) -> impl Mailable {
        MonitorDownEmail {
            name: user.name.clone(),
            monitor_name: self.monitor_name.clone(),
            url: self.url.clone(),
        }
    }
}

pub struct MonitorRecovered {
    pub monitor_name: String,
    pub url: String,
}

#[notification]
impl MonitorRecovered {
    fn mail(&self, user: &User) -> impl Mailable {
        MonitorRecoveredEmail {
            name: user.name.clone(),
            monitor_name: self.monitor_name.clone(),
            url: self.url.clone(),
        }
    }
}
