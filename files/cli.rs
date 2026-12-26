//! Minimal command-line interface for the Toad Edge Pro 2 7 helper binary.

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
    "Toad Edge Pro 2 7 v1.8.21 - Windows helper\n\
     \n\
     USAGE:\n\
         toad-edge-pro-2-7-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Toad Edge Pro 2 7\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Toad Edge Pro 2 7 and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
