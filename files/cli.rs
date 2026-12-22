//! Minimal command-line interface for the Tokyo Dawn Labs Tdr Molotok helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Tokyo Dawn Labs Tdr Molotok v3.3.28 - Windows helper\n\
     \n\
     USAGE:\n\
         tokyo-dawn-labs-tdr-molotok-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Tokyo Dawn Labs Tdr Molotok\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Tokyo Dawn Labs Tdr Molotok and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
