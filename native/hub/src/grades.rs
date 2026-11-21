use crate::FailableDartSignal;
use crate::error::ErrorBox;
use crate::{config::*, define_default_output};
use crate::{derive_failable_dart_signal, login::*};
use librus_client::SessionHandle;
use librus_client::resources::info as api;
use rinf::*;
use serde::{Deserialize, Serialize};

pub async fn update_grades(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<GradesUpdateOutput, ErrorBox> {
    GradesUpdateOutput { result: None }.send_signal_to_dart();
    let grades = get_grades(global_api, global_config).await?;

    let output = GradesUpdateOutput {
        result: Some(GradesUpdateOutputResult { grades: grades }),
    };

    let mut config = global_config.lock().await;
    config.persistent_outputs.GradesUpdateOutput = Some(output.clone());
    config.save().await?;

    Ok(output)
}

async fn get_grades(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<Vec<SubjectGrades>, ErrorBox> {
    let grades = with_api(
        global_api,
        global_config,
        async |api: &SessionHandle| -> Result<Vec<api::SubjectGrades>, ErrorBox> {
            Ok(api.client.info().get_grades().await?)
        },
    )
    .await??;

    Ok(process_data(grades))
}

fn process_data(subjects: Vec<api::SubjectGrades>) -> Vec<SubjectGrades> {
    let length = subjects.len();
    subjects
        .into_iter()
        .take(length - 4)
        .filter(|subject| subject.name != "K")
        .map(|subject| SubjectGrades {
            name: subject.name,
            semesters: subject
                .semesters
                .into_iter()
                .map(|semester| SemesterGrades {
                    grades: semester
                        .grades
                        .into_iter()
                        .map(|grade| GradeEntry {
                            value: grade.value,
                            info: get_rid_of_html(grade.info),
                        })
                        .collect(),
                    average: semester.average,
                    temp_average: semester.temp_average,
                })
                .collect(),
            temp_average: subject.temp_average,
            average: subject.average,
        })
        .collect()
}

fn get_rid_of_html(html: String) -> String {
    String::from(html.replace("<br/>", "\n").replace("\n\n", "\n").trim())
}

#[derive(Deserialize, DartSignal)]
pub struct GradesUpdateInput {}
derive_failable_dart_signal!(GradesUpdateInput, GradesUpdateOutput);

#[derive(Serialize, Deserialize, RustSignal, Clone, Debug)]
pub struct GradesUpdateOutput {
    result: Option<GradesUpdateOutputResult>,
}

define_default_output!(GradesUpdateOutput, GradesUpdateOutputResult::default());

#[derive(Serialize, Deserialize, SignalPiece, Default, Clone, Debug)]
pub struct GradesUpdateOutputResult {
    grades: Vec<SubjectGrades>,
}

#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct SubjectGrades {
    pub name: String,
    pub semesters: Vec<SemesterGrades>,
    pub temp_average: Option<f64>,
    pub average: Option<f64>,
}
#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct SemesterGrades {
    pub grades: Vec<GradeEntry>,
    pub temp_average: Option<f64>,
    pub average: Option<f64>,
}
#[derive(Serialize, Deserialize, SignalPiece, Debug, Clone)]
pub struct GradeEntry {
    pub info: String,
    pub value: String,
}
