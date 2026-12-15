//! Windows registry read helpers for Pianoteq U4 Upright.

pub const APP_KEY: &str = "Software\\Pianoteq\\Pianoteq U4 Upright";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pianoteq U4 Upright";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pianoteq U4 Upright") },
        RegValue { name: "Version",     value: String::from("v1.1.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pianoteq U4 Upright") },
        RegValue { name: "Publisher",       value: String::from("Pianoteq") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pianoteq U4 Upright\\uninstall.exe\"") },
    ]
}
