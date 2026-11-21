use rinf::*;
use serde::Serialize;
use std::error::Error;

pub type ErrorBox = Box<dyn Error + Send + Sync>;

#[derive(Serialize, RustSignal)]
struct ErrorOutput {
    message: String,
}

pub fn error(message: &str) {
    ErrorOutput {
        message: String::from(message),
    }
    .send_signal_to_dart();
}
