use crate::FailableDartSignal;
use crate::error::ErrorBox;
use crate::{config::*, define_default_output};
use crate::{derive_failable_dart_signal, login::*};
use chrono::{Datelike, Duration, Local, NaiveDate};
use librus_client::SessionHandle;
use librus_client::resources::calendar as api;
use rinf::*;
use serde::{Deserialize, Serialize};

pub async fn update_timetable(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<TimetableUpdateOutput, ErrorBox> {
    TimetableUpdateOutput { result: None }.send_signal_to_dart();
    let timetable = get_timetable(global_api, global_config).await?;

    let output = TimetableUpdateOutput {
        result: Some(timetable),
    };

    let mut config = global_config.lock().await;
    config.persistent_outputs.TimetableUpdateOutput = Some(output.clone());
    config.save().await?;

    Ok(output)
}

async fn get_timetable(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<Timetable, ErrorBox> {
    let (date_from, date_to) = current_week();
    let timetable = with_api(
        global_api,
        global_config,
        async move |api: &SessionHandle| -> Result<api::Timetable, ErrorBox> {
            Ok(api
                .client
                .calendar()
                .get_timetable(Some(date_from), Some(date_to))
                .await?)
        },
    )
    .await??;

    Ok(process_data(timetable))
}

fn current_week() -> (NaiveDate, NaiveDate) {
    let today = Local::now().date_naive() + Duration::days(2);
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64);
    let sunday = monday + Duration::days(6);
    (monday, sunday)
}

fn process_data(data: api::Timetable) -> Timetable {
    let process_day = |day: Vec<Option<api::Lesson>>| {
        day.into_iter()
            .filter_map(|opt: Option<api::Lesson>| {
                opt.map(|lesson| Lesson {
                    subject: lesson.subject,
                    teacher: lesson.teacher,
                    room: lesson.room,
                    time: lesson.time,
                    status: lesson.status.into(),
                })
            })
            .collect()
    };
    macro_rules! process_days {
        ($($day:ident), *) => {
            vec![$( process_day(data.days.$day), )*]
        };
    }
    Timetable {
        days: process_days![
            monday, tuesday, wednesday, thursday, friday, saturday, sunday
        ]
        .into_iter()
        .filter(|day: &Vec<Lesson>| !day.is_empty())
        .collect(),
    }
}

#[derive(Deserialize, DartSignal)]
pub struct TimetableUpdateInput {}
derive_failable_dart_signal!(TimetableUpdateInput, TimetableUpdateOutput);

#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct TimetableUpdateOutput {
    result: Option<Timetable>,
}

define_default_output!(TimetableUpdateOutput, Timetable::default());

#[derive(Serialize, Deserialize, SignalPiece, Default, Clone, Debug)]
pub struct Timetable {
    pub days: Vec<Vec<Lesson>>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct Lesson {
    pub subject: String,
    pub teacher: String,
    pub room: Option<String>,
    pub time: String,
    #[serde(default)]
    pub status: LessonStatus,
    // #[serde(default, skip_serializing_if = "Option::is_none")]
    // pub new_lesson_number: Option<String>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone, Default)]
pub enum LessonStatus {
    #[default]
    Normal,
    Cancelled,
    Substitution,
    Moved,
}

macro_rules! make_enum_converter {
    ($($field:ident), *) => {
        impl From<api::LessonStatus> for LessonStatus {
            fn from(status: api::LessonStatus) -> LessonStatus {
                match status {
                    $(api::LessonStatus::$field => LessonStatus::$field,)*
                }
            }
        }
    };
}

make_enum_converter!(Normal, Cancelled, Substitution, Moved);
