//! Windows registry read helpers for Readcube Papers.

pub const APP_KEY: &str = "Software\\Readcube\\Readcube Papers";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Readcube Papers";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Readcube Papers") },
        RegValue { name: "Version",     value: String::from("v4.5.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Readcube Papers") },
        RegValue { name: "Publisher",       value: String::from("Readcube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Readcube Papers\\uninstall.exe\"") },
    ]
}
