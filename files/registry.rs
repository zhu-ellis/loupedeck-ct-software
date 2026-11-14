//! Windows registry read helpers for Loupedeck Ct Software.

pub const APP_KEY: &str = "Software\\Loupedeck\\Loupedeck Ct Software";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Loupedeck Ct Software";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Loupedeck Ct Software") },
        RegValue { name: "Version",     value: String::from("v1.5.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Loupedeck Ct Software") },
        RegValue { name: "Publisher",       value: String::from("Loupedeck") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Loupedeck Ct Software\\uninstall.exe\"") },
    ]
}
