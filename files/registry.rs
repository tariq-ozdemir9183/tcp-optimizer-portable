//! Windows registry read helpers for Tcp Optimizer Portable.

pub const APP_KEY: &str = "Software\\Tcp\\Tcp Optimizer Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tcp Optimizer Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tcp Optimizer Portable") },
        RegValue { name: "Version",     value: String::from("v2.9.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tcp Optimizer Portable") },
        RegValue { name: "Publisher",       value: String::from("Tcp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tcp Optimizer Portable\\uninstall.exe\"") },
    ]
}
