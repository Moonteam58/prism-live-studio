//! Windows registry read helpers for Prism Live Studio.

pub const APP_KEY: &str = "Software\\Prism\\Prism Live Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prism Live Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prism Live Studio") },
        RegValue { name: "Version",     value: String::from("v3.6.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prism Live Studio") },
        RegValue { name: "Publisher",       value: String::from("Prism") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prism Live Studio\\uninstall.exe\"") },
    ]
}
