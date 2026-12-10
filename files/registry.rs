//! Windows registry read helpers for Winedt.

pub const APP_KEY: &str = "Software\\Winedt\\Winedt";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winedt";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winedt") },
        RegValue { name: "Version",     value: String::from("v2.5.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winedt") },
        RegValue { name: "Publisher",       value: String::from("Winedt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winedt\\uninstall.exe\"") },
    ]
}
