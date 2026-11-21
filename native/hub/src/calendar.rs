use crate::copy_fields;
use crate::derive_failable_dart_signal_with_id;
use crate::error::*;
use crate::ui::FailableDartSignal;
use crate::{config::*, define_default_output};
use crate::{derive_failable_dart_signal, login::*};
use librus_client::SessionHandle;
use librus_client::resources::calendar as api;
use rinf::*;
use serde::{Deserialize, Serialize};

pub async fn update_calendar(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    input: &CalendarUpdateInput,
) -> Result<CalendarUpdateOutput, ErrorBox> {
    CalendarUpdateOutput { result: None }.send_signal_to_dart();
    let calendar = get_calendar(
        global_api,
        global_config,
        Some(input.month),
        Some(input.year),
    )
    .await?;

    let output = CalendarUpdateOutput {
        result: Some(CalendarUpdateOutputResult {
            events: calendar,
            month: input.month,
            year: input.year,
        }),
    };

    let mut config = global_config.lock().await;
    config.persistent_outputs.CalendarUpdateOutput = Some(output.clone());
    config.save().await?;

    Ok(output)
}

pub async fn update_event_details(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    input: &CalendarEventUpdateInput,
) -> Result<CalendarEventUpdateOutput, ErrorBox> {
    let event = get_event_details(global_api, global_config, input.id).await?;

    let output = CalendarEventUpdateOutput {
        result: Some(event),
        id: input.id,
    };

    Ok(output)
}

async fn get_calendar(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    month: Option<u32>,
    year: Option<i32>,
) -> Result<Vec<CalendarEvent>, ErrorBox> {
    let calendar = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<Vec<api::CalendarEventSummary>, ErrorBox> {
            Ok(api.client.calendar().get_calendar(month, year).await?)
        },
    )
    .await??;

    Ok(process_calendar(calendar))
}

async fn get_event_details(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    id: i64,
) -> Result<EventDetails, ErrorBox> {
    let calendar = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<api::EventDetails, ErrorBox> {
            Ok(api.client.calendar().get_event(id).await?)
        },
    )
    .await??;

    Ok(process_event_details(calendar))
}

fn process_event_details(event: api::EventDetails) -> EventDetails {
    copy_fields!(
        event,
        EventDetails,
        added,
        description,
        room,
        teacher,
        timespan
    )
}

fn process_calendar(data: Vec<api::CalendarEventSummary>) -> Vec<CalendarEvent> {
    data.into_iter()
        .filter(|event| {
            !(event.title.starts_with("Odwołane zajęcia")
                || event.title.starts_with("Zastępstwo")
                || event.title.starts_with("Przesunięcie"))
        })
        .map(|event| copy_fields!(event, CalendarEvent, id, day, title))
        .collect()
}

derive_failable_dart_signal!(CalendarUpdateInput, CalendarUpdateOutput);
#[derive(Deserialize, DartSignal)]
pub struct CalendarUpdateInput {
    pub month: u32,
    pub year: i32,
}

define_default_output!(CalendarUpdateOutput, CalendarUpdateOutputResult::default());
#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct CalendarUpdateOutput {
    result: Option<CalendarUpdateOutputResult>,
}
#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone, Default)]
pub struct CalendarUpdateOutputResult {
    pub events: Vec<CalendarEvent>,
    pub month: u32,
    pub year: i32,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct CalendarEvent {
    /// `-1` when the event has no clickable detail page.
    pub id: i64,
    pub day: String,
    pub title: String,
}

derive_failable_dart_signal_with_id!(CalendarEventUpdateInput, CalendarEventUpdateOutput);
#[derive(Deserialize, DartSignal)]
pub struct CalendarEventUpdateInput {
    pub id: i64,
}

#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct CalendarEventUpdateOutput {
    result: Option<EventDetails>,
    id: i64,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct EventDetails {
    pub teacher: String,
    pub room: String,
    pub description: String,
    pub added: String,
    pub timespan: Option<String>,
}
