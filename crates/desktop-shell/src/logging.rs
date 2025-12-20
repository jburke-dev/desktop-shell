use std::{
    fs::{File, OpenOptions, create_dir_all},
    path::PathBuf,
};

use log::SetLoggerError;
use simplelog::{CombinedLogger, Config, ConfigBuilder, TermLogger, WriteLogger};

fn get_term_logger(config: Config) -> Box<TermLogger> {
    TermLogger::new(
        log::LevelFilter::Info,
        config,
        simplelog::TerminalMode::Mixed,
        simplelog::ColorChoice::Auto,
    )
}

fn log_config() -> Config {
    ConfigBuilder::new()
        .set_time_offset_to_local()
        .unwrap()
        .build()
}

fn file_logger(config: Config) -> Box<WriteLogger<File>> {
    // TODO: handle this better
    let state_dir = std::env::var("XDG_STATE_HOME").unwrap();
    let log_path = PathBuf::from(state_dir).join("chesurah-shell");
    create_dir_all(&log_path).unwrap();
    let log_file = PathBuf::from(log_path).join("log.txt");
    WriteLogger::new(
        log::LevelFilter::Info,
        config,
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(log_file)
            .unwrap(),
    )
}

pub fn init_logging() -> Result<(), SetLoggerError> {
    let log_conf = log_config();
    CombinedLogger::init(vec![
        get_term_logger(log_conf.clone()),
        file_logger(log_conf),
    ])
}
