use laravel::event::Event;

#[derive(Event)]
#[event(broadcast(private = "monitors.{user_id}"))]
pub struct MonitorChecked {
    pub user_id: u64,
    pub monitor_id: u64,
}
