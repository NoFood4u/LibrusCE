use crate::FailableDartSignal;
use crate::copy_fields;
use crate::error::ErrorBox;
use crate::{config::*, define_default_output};
use crate::{derive_failable_dart_signal, login::*};
use librus_client::SessionHandle;
use librus_client::resources::inbox as api;
use rinf::*;
use serde::{Deserialize, Serialize};

pub async fn update_announcements(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<AnnouncementsUpdateOutput, ErrorBox> {
    AnnouncementsUpdateOutput { result: None }.send_signal_to_dart();
    let announcements = get_announcements(global_api, global_config).await?;

    let output = AnnouncementsUpdateOutput {
        result: Some(AnnouncementsUpdateOutputResult {
            announcements: announcements,
        }),
    };

    let mut config = global_config.lock().await;
    config.persistent_outputs.AnnouncementsUpdateOutput = Some(output.clone());
    config.save().await?;

    Ok(output)
}

async fn get_announcements(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<Vec<Announcement>, ErrorBox> {
    let announcements = with_api(
        global_api,
        global_config,
        async |api: &SessionHandle| -> Result<Vec<api::Announcement>, ErrorBox> {
            Ok(api.client.inbox().list_announcements().await?)
        },
    )
    .await??;

    Ok(process_data(announcements))
}

fn process_data(announcements: Vec<api::Announcement>) -> Vec<Announcement> {
    announcements
        .into_iter()
        .map(|announcement| copy_fields!(announcement, Announcement, title, user, date, content))
        .collect()
}

#[derive(Deserialize, DartSignal)]
pub struct AnnouncementsUpdateInput {}
derive_failable_dart_signal!(AnnouncementsUpdateInput, AnnouncementsUpdateOutput);

#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct AnnouncementsUpdateOutput {
    result: Option<AnnouncementsUpdateOutputResult>,
}

define_default_output!(
    AnnouncementsUpdateOutput,
    AnnouncementsUpdateOutputResult::default()
);

#[derive(Serialize, Deserialize, SignalPiece, Default, Clone, Debug)]
pub struct AnnouncementsUpdateOutputResult {
    announcements: Vec<Announcement>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct Announcement {
    pub title: String,
    pub user: String,
    pub date: String,
    pub content: String,
}
