mod announcements;
mod calendar;
mod config;
mod error;
mod grades;
mod helpers;
mod login;
mod messages;
mod timetable;
mod ui;

use calendar::*;
use config::*;
use error::*;
use grades::*;
use login::*;
use messages::*;
use rinf::*;
use timetable::*;
use tokio::spawn;
use tokio::sync::Mutex;
use ui::*;

use crate::announcements::{AnnouncementsUpdateInput, update_announcements};

write_interface!();

#[tokio::main(flavor = "current_thread")]
async fn main() {
    static GLOBAL_API: GlobalApi = Mutex::const_new(Api {
        handle: None,
        last_used: None,
    });
    static GLOBAL_CONFIG: GlobalConfig = Mutex::const_new(DEFAULT_CONFIG);

    if let Err(e) = errorable_setup(&GLOBAL_CONFIG).await {
        error(&e.to_string());
    }

    spawn_listeners(&GLOBAL_API, &GLOBAL_CONFIG).await;

    dart_shutdown().await;
}

async fn errorable_setup(global_config: &GlobalConfig) -> Result<(), ErrorBox> {
    Config::load(&global_config).await?;
    let config = global_config.lock().await;
    config.send_to_dart();
    config.persistent_outputs.send_all();

    Ok(())
}

async fn spawn_listeners(global_api: &'static GlobalApi, global_config: &'static GlobalConfig) {
    macro_rules! spawn_listener {
        ($function:ident, $input_struct:ident) => {
            spawn(make_listener(async move |_: &$input_struct| {
                $function(global_api, global_config).await
            }))
        };
        ($function:ident) => {
            spawn(make_listener(async move |input| {
                $function(global_api, global_config, input).await
            }))
        };
    }
    spawn_listener!(download_attachment);
    spawn_listener!(update_announcements, AnnouncementsUpdateInput);
    spawn_listener!(update_calendar);
    spawn_listener!(update_event_details);
    spawn_listener!(update_grades, GradesUpdateInput);
    spawn_listener!(update_login);
    spawn_listener!(update_logout, LogoutInput);
    spawn_listener!(update_message_details);
    spawn_listener!(update_messages, MessagesUpdateInput);
    spawn_listener!(update_timetable, TimetableUpdateInput);
}
