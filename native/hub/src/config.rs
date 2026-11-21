#![allow(non_snake_case)]

use crate::announcements::AnnouncementsUpdateOutput;
use crate::calendar::CalendarUpdateOutput;
use crate::error::ErrorBox;
use crate::grades::GradesUpdateOutput;
use crate::messages::MessagesUpdateOutput;
use crate::timetable::TimetableUpdateOutput;
use rinf::*;
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tokio::task::spawn_blocking;

macro_rules! define_persistent_outputs {
  ($($output:ident), *) => {
    #[derive(Serialize, Deserialize, Clone, Debug)]
    pub struct PersistentOutputs {
      $(
        pub $output: Option<$output>,
      )*
    }
    impl PersistentOutputs {
      pub fn send_all(&self) {
        $(
          self.$output.clone().map(|o| o.send_signal_to_dart());
        )*
      }
    }
    pub const EMPTY_PERSISTENT_OUTPUTS: PersistentOutputs = PersistentOutputs {
      $(
        $output: None,
      )*
    };
  };
}

#[derive(Serialize, RustSignal, Default)]
pub struct ConfigOutput {
    pub login: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub login: String,
    pub password: String,
    pub persistent_outputs: PersistentOutputs,
}

define_persistent_outputs![
    GradesUpdateOutput,
    TimetableUpdateOutput,
    CalendarUpdateOutput,
    MessagesUpdateOutput,
    AnnouncementsUpdateOutput
];

impl Default for Config {
    fn default() -> Self {
        DEFAULT_CONFIG
    }
}

pub const DEFAULT_CONFIG: Config = Config {
    login: String::new(),
    password: String::new(),
    persistent_outputs: EMPTY_PERSISTENT_OUTPUTS,
};

pub type GlobalConfig = Mutex<Config>;

impl Config {
    #[allow(dead_code)]
    pub async fn load(global_config: &GlobalConfig) -> Result<(), ErrorBox> {
        let mut lock = global_config.lock().await;
        let config = spawn_blocking(move || -> Result<Config, ErrorBox> {
            #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
            {
                Ok(confy::load(APP_NAME, None)?)
            }
            #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
            {
                Ok(confy::load_path(
                    ANDROID_FILEPATH.to_owned() + "config.toml",
                )?)
            }
        })
        .await??;
        *lock = config;
        Ok(())
    }
    pub async fn save(&self) -> Result<(), ErrorBox> {
        let config = self.clone();
        config.send_to_dart();
        spawn_blocking(move || -> Result<(), ErrorBox> {
            #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
            {
                confy::store(APP_NAME, None, config)?;
            }
            #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
            {
                confy::store_path(ANDROID_FILEPATH.to_owned() + "config.toml", config)?;
            }
            Ok(())
        })
        .await??;
        Ok(())
    }
    pub fn send_to_dart(&self) {
        self.make_output().send_signal_to_dart()
    }
    pub fn make_output(&self) -> ConfigOutput {
        ConfigOutput {
            login: self.login.clone(),
            password: self.password.clone(),
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub const APP_NAME: &str = "librus_catboy_edition";
#[cfg(target_os = "android")]
pub const ANDROID_FILEPATH: &str = "/data/data/com.example.librus_catboy_edition/files/";
