use crate::copy_fields;
use crate::derive_failable_dart_signal_with_id;
use crate::error::*;
use crate::ui::FailableDartSignal;
use crate::{config::*, define_default_output};
use crate::{derive_failable_dart_signal, login::*};
use futures::stream::{BoxStream, StreamExt};
use librus_client::SessionHandle;
use librus_client::resources::inbox as api;
use rinf::*;
use serde::{Deserialize, Serialize};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[cfg(target_os = "android")]
static DOWNLOADS_DIR: &str = "/storage/emulated/0/Download/";
#[cfg(not(target_os = "android"))]
static DOWNLOADS_DIR: &str = "";

pub async fn update_messages(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<MessagesUpdateOutput, ErrorBox> {
    MessagesUpdateOutput { result: None }.send_signal_to_dart();
    let messages = get_messages(global_api, global_config).await?;

    let output = MessagesUpdateOutput {
        result: Some(messages),
    };

    let mut config = global_config.lock().await;
    config.persistent_outputs.MessagesUpdateOutput = Some(output.clone());
    config.save().await?;

    Ok(output)
}

pub async fn update_message_details(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    input: &MessageDetailsUpdateInput,
) -> Result<MessageDetailsUpdateOutput, ErrorBox> {
    let event = get_message_details(global_api, global_config, input.id).await?;

    let output = MessageDetailsUpdateOutput {
        result: Some(event),
        id: input.id,
    };

    Ok(output)
}

#[allow(unused)]
pub async fn download_attachment(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    input: &DownloadAttachmentInput,
) -> Result<DownloadAttachmentOutput, ErrorBox> {
    #[cfg(not(target_os = "android"))]
    return Err("downloading not supported on this platform".into());

    let path = input.path.clone();

    let mut stream = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<BoxStream<'static, reqwest::Result<bytes::Bytes>>, ErrorBox> {
            Ok(api.client.get_file(&path).await?)
        },
    )
    .await??;

    let mut file = File::create_new(DOWNLOADS_DIR.to_owned() + &input.filename).await?;

    while let Some(bytes) = stream.next().await {
        file.write_all(bytes?.as_ref()).await?;
    }

    Ok(DownloadAttachmentOutput {
        success: true,
        path: input.path.clone(),
    })
}

async fn get_messages(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<Vec<MessageHeader>, ErrorBox> {
    let calendar = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<Vec<api::MessageHeader>, ErrorBox> {
            Ok(api
                .client
                .inbox()
                .list_messages(librus_client::config::Folder::Received)
                .await?)
        },
    )
    .await??;

    Ok(process_messages(calendar))
}

async fn get_message_details(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    id: i64,
) -> Result<MessageDetails, ErrorBox> {
    let calendar = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<api::Message, ErrorBox> {
            Ok(api
                .client
                .inbox()
                .get_message(librus_client::config::Folder::Received, id)
                .await?)
        },
    )
    .await??;

    Ok(process_message_details(calendar))
}

fn process_message_details(event: api::Message) -> MessageDetails {
    MessageDetails {
        url: event.url,
        content: event.content,
        files: event
            .files
            .into_iter()
            .map(|file| Attachment {
                name: file.name,
                path: file.path,
            })
            .collect(),
    }
}

fn process_messages(data: Vec<api::MessageHeader>) -> Vec<MessageHeader> {
    data.into_iter()
        .filter(|event| {
            !(event.title.starts_with("Odwołane zajęcia")
                || event.title.starts_with("Zastępstwo")
                || event.title.starts_with("Przesunięcie"))
        })
        .map(|event| copy_fields!(event, MessageHeader, id, user, title, date, read))
        .collect()
}

derive_failable_dart_signal!(MessagesUpdateInput, MessagesUpdateOutput);
#[derive(Deserialize, DartSignal)]
pub struct MessagesUpdateInput {}

define_default_output!(MessagesUpdateOutput);
#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct MessagesUpdateOutput {
    result: Option<Vec<MessageHeader>>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct MessageHeader {
    pub id: i64,
    pub user: String,
    pub title: String,
    pub date: String,
    pub read: bool,
}

impl FailableDartSignal<DownloadAttachmentOutput> for DownloadAttachmentInput {
    fn into_fail_signal(self) -> DownloadAttachmentOutput {
        DownloadAttachmentOutput {
            path: self.path,
            success: false,
        }
    }
}
#[derive(Deserialize, DartSignal)]
pub struct DownloadAttachmentInput {
    pub path: String,
    pub filename: String,
}
#[derive(Serialize, RustSignal)]
pub struct DownloadAttachmentOutput {
    pub path: String,
    pub success: bool,
}

derive_failable_dart_signal_with_id!(MessageDetailsUpdateInput, MessageDetailsUpdateOutput);
#[derive(Deserialize, DartSignal)]
pub struct MessageDetailsUpdateInput {
    pub id: i64,
}

#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct MessageDetailsUpdateOutput {
    result: Option<MessageDetails>,
    id: i64,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct MessageDetails {
    pub url: String,
    pub content: String,
    pub files: Vec<Attachment>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct Attachment {
    pub name: String,
    /// Relative path usable with [`Inbox::get_file`] (`wiadomosci/pobierz_zalacznik/...`).
    pub path: String,
}
