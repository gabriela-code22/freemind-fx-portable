//! Windows registry read helpers for Freemind Fx Portable.

pub const APP_KEY: &str = "Software\\Freemind\\Freemind Fx Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Freemind Fx Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Freemind Fx Portable") },
        RegValue { name: "Version",     value: String::from("v1.2.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Freemind Fx Portable") },
        RegValue { name: "Publisher",       value: String::from("Freemind") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Freemind Fx Portable\\uninstall.exe\"") },
    ]
}
