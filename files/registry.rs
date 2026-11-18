//! Windows registry read helpers for Lossless Scaling.

pub const APP_KEY: &str = "Software\\Lossless\\Lossless Scaling";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lossless Scaling";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lossless Scaling") },
        RegValue { name: "Version",     value: String::from("v4.7.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lossless Scaling") },
        RegValue { name: "Publisher",       value: String::from("Lossless") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lossless Scaling\\uninstall.exe\"") },
    ]
}
