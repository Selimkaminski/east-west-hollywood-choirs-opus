//! Windows registry read helpers for East West Hollywood Choirs Opus.

pub const APP_KEY: &str = "Software\\East\\East West Hollywood Choirs Opus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\East West Hollywood Choirs Opus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\East West Hollywood Choirs Opus") },
        RegValue { name: "Version",     value: String::from("v3.0.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("East West Hollywood Choirs Opus") },
        RegValue { name: "Publisher",       value: String::from("East") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\East West Hollywood Choirs Opus\\uninstall.exe\"") },
    ]
}
