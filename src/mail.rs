use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "{monitor_name} is down")]
pub struct MonitorDownEmail {
    pub name: String,
    pub monitor_name: String,
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "{monitor_name} has recovered")]
pub struct MonitorRecoveredEmail {
    pub name: String,
    pub monitor_name: String,
    pub url: String,
}
