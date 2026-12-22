//! Windows registry read helpers for Mastra Ai.

pub const APP_KEY: &str = "Software\\Mastra\\Mastra Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mastra Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mastra Ai") },
        RegValue { name: "Version",     value: String::from("v2.4.14") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mastra Ai") },
        RegValue { name: "Publisher",       value: String::from("Mastra") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mastra Ai\\uninstall.exe\"") },
    ]
}
