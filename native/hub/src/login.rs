use crate::FailableDartSignal;
use crate::config::*;
use crate::derive_failable_dart_signal;
use crate::error::*;
use fmt::Display;
use librus_client::{Credentials, LibrusClient, SessionHandle};
use rinf::*;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;
use tokio::sync::Mutex;
use tokio::sync::MutexGuard;

pub type GlobalApi = Mutex<Option<SessionHandle>>;
pub type GlobalApiLock<'a> = MutexGuard<'a, Option<SessionHandle>>;

pub async fn with_api<T: Send, F>(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    function: F,
) -> Result<T, ErrorBox>
where
    F: AsyncFn(&SessionHandle) -> T,
{
    let mut api_lock = global_api.lock().await;

    if let Some(api) = &*api_lock {
        return Ok(function(api).await);
    }

    login(&mut api_lock, &global_config, None, None).await?;

    if let Some(api) = &*api_lock {
        return Ok(function(api).await);
    }

    error("Nie udało się zalogować (•̥̥̥д•̥̥̥)");

    Err(Box::new(LoginError))
}

pub async fn login(
    api_lock: &mut GlobalApiLock<'_>,
    global_config: &GlobalConfig,
    new_login: Option<String>,
    new_password: Option<String>,
) -> Result<(), ErrorBox> {
    let mut config = global_config.lock().await;
    let login = new_login.unwrap_or(config.login.clone());
    let password = new_password.unwrap_or(config.password.clone());

    if login.is_empty() || password.is_empty() {
        return Err(Box::new(LoginError));
    }

    match LibrusClient::login(Credentials::new(login.clone(), password.clone())).await {
        Ok((new_api, _)) => {
            **api_lock = Some(new_api);
            config.login = login.clone();
            config.password = password.clone();
            config.save().await?;
            Ok(())
        }
        Err(x) => Err(Box::new(x)),
    }
}

pub async fn update_login(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
    input: &LoginInput,
) -> Result<LoginOutput, ErrorBox> {
    LoginOutput { result: None }.send_signal_to_dart();

    let mut api_lock = global_api.lock().await;

    if let Err(e) = login(
        &mut api_lock,
        &global_config,
        Some(input.login.clone()),
        Some(input.password.clone()),
    )
    .await
    {
        error(&e.to_string());
        return Ok(LoginOutput {
            result: Some(LoginOutputResult { success: false }),
        });
    }

    Ok(LoginOutput {
        result: Some(LoginOutputResult { success: true }),
    })
}

pub async fn update_logout(
    global_api: &GlobalApi,
    global_config: &GlobalConfig,
) -> Result<ConfigOutput, ErrorBox> {
    let mut config = global_config.lock().await;
    config.login = String::new();
    config.password = String::new();
    config.persistent_outputs = EMPTY_PERSISTENT_OUTPUTS;
    config.save().await?;

    {
        let mut api = global_api.lock().await;
        *api = None;
    }

    Ok(config.make_output())
}

#[derive(Deserialize, DartSignal)]
pub struct LoginInput {
    login: String,
    password: String,
}

#[derive(Serialize, RustSignal)]
pub struct LoginOutput {
    result: Option<LoginOutputResult>,
}

derive_failable_dart_signal!(LoginInput, LoginOutput);
impl Default for LoginOutput {
    fn default() -> Self {
        Self {
            result: Some(LoginOutputResult::default()),
        }
    }
}

#[derive(Serialize, SignalPiece, Default)]
struct LoginOutputResult {
    success: bool,
}

derive_failable_dart_signal!(LogoutInput, ConfigOutput);
#[derive(Deserialize, DartSignal)]
pub struct LogoutInput {}

#[derive(Debug)]
struct LoginError;

impl Display for LoginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "failed to log in")
    }
}

impl Error for LoginError {}
