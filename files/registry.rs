//! Windows registry read helpers for Reshade For Cyberpunk2077.

pub const APP_KEY: &str = "Software\\Reshade\\Reshade For Cyberpunk2077";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reshade For Cyberpunk2077";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reshade For Cyberpunk2077") },
        RegValue { name: "Version",     value: String::from("v1.1.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reshade For Cyberpunk2077") },
        RegValue { name: "Publisher",       value: String::from("Reshade") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reshade For Cyberpunk2077\\uninstall.exe\"") },
    ]
}
