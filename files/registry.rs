//! Windows registry read helpers for Toad Edge Pro 2 7.

pub const APP_KEY: &str = "Software\\Toad\\Toad Edge Pro 2 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toad Edge Pro 2 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toad Edge Pro 2 7") },
        RegValue { name: "Version",     value: String::from("v1.8.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toad Edge Pro 2 7") },
        RegValue { name: "Publisher",       value: String::from("Toad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toad Edge Pro 2 7\\uninstall.exe\"") },
    ]
}
