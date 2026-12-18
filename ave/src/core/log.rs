//! Boilerplate wrapper for fern.
//!
//! Designed for RAVE's purposes.

use std::thread;

use fern::{
    Dispatch,
    colors::{Color, ColoredLevelConfig},
};
use log::kv::Key;

const SCRIPT_TARGET: &str = "GLUA_TARGET";

fn formatter(
    out: fern::FormatCallback<'_>,
    message: &std::fmt::Arguments<'_>,
    record: &log::Record<'_>,
    colors: ColoredLevelConfig,
) {
    let level = colors.color(record.level());

    if record.target() == SCRIPT_TARGET {
        let file = record.key_values().get(Key::from("file")).unwrap();
        let line = record.key_values().get(Key::from("line")).unwrap();

        out.finish(format_args!("[{} {}:{}] {}", level, file, line, message))
    } else {
        if cfg!(debug_assertions) {
            out.finish(format_args!(
                "[{}({}) {}:{}] {}",
                level,
                thread::current().name().unwrap_or("?"),
                record.file().unwrap_or(record.target()),
                record.line().unwrap_or(0),
                message
            ))
        } else {
            out.finish(format_args!(
                "[{}({}) {}] {}",
                level,
                thread::current().name().unwrap_or("?"),
                record.target(),
                message
            ))
        }
    }
}

pub fn apply_logger(forced_level: impl Into<Option<log::Level>>) -> anyhow::Result<()> {
    let level = if let Some(level) = forced_level.into() {
        level
    } else if cfg!(debug_assertions) {
        log::Level::Debug
    } else {
        log::Level::Info
    };

    let colors = ColoredLevelConfig::new()
        .error(Color::BrightRed)
        .warn(Color::BrightYellow)
        .info(Color::BrightBlue)
        .debug(Color::BrightMagenta)
        .trace(Color::BrightBlack);

    Dispatch::new()
        .format(move |out, message, record| {
            formatter(out, message, record, colors);
        })
        .filter(move |metadata| metadata.level() <= level)
        .chain(std::io::stdout())
        .apply()?;

    Ok(())
}
