//! Windows registry read helpers for Eventide H910.

pub const APP_KEY: &str = "Software\\Eventide\\Eventide H910";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eventide H910";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eventide H910") },
        RegValue { name: "Version",     value: String::from("v2.2.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eventide H910") },
        RegValue { name: "Publisher",       value: String::from("Eventide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eventide H910\\uninstall.exe\"") },
    ]
}
