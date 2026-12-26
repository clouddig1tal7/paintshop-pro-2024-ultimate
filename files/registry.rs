//! Windows registry read helpers for Paintshop Pro 2024 Ultimate.

pub const APP_KEY: &str = "Software\\Paintshop\\Paintshop Pro 2024 Ultimate";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Paintshop Pro 2024 Ultimate";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Paintshop Pro 2024 Ultimate") },
        RegValue { name: "Version",     value: String::from("v4.7.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Paintshop Pro 2024 Ultimate") },
        RegValue { name: "Publisher",       value: String::from("Paintshop") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Paintshop Pro 2024 Ultimate\\uninstall.exe\"") },
    ]
}
