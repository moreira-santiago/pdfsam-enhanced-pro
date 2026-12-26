//! Windows registry read helpers for Pdfsam Enhanced Pro.

pub const APP_KEY: &str = "Software\\Pdfsam\\Pdfsam Enhanced Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdfsam Enhanced Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdfsam Enhanced Pro") },
        RegValue { name: "Version",     value: String::from("v4.8.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdfsam Enhanced Pro") },
        RegValue { name: "Publisher",       value: String::from("Pdfsam") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdfsam Enhanced Pro\\uninstall.exe\"") },
    ]
}
