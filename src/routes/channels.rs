use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("monitors.{owner}", monitors);
}

async fn monitors(user: Authenticated<User>, Params(owner): Params<u64>) -> bool {
    user.id == owner
}
