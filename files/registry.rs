//! Windows registry read helpers for Huggingface Tgi.

pub const APP_KEY: &str = "Software\\Huggingface\\Huggingface Tgi";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Huggingface Tgi";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Huggingface Tgi") },
        RegValue { name: "Version",     value: String::from("v4.2.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Huggingface Tgi") },
        RegValue { name: "Publisher",       value: String::from("Huggingface") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Huggingface Tgi\\uninstall.exe\"") },
    ]
}
