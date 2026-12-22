//! Windows registry read helpers for Melty Editor.

pub const APP_KEY: &str = "Software\\Melty\\Melty Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Melty Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Melty Editor") },
        RegValue { name: "Version",     value: String::from("v3.8.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Melty Editor") },
        RegValue { name: "Publisher",       value: String::from("Melty") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Melty Editor\\uninstall.exe\"") },
    ]
}
