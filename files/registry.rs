//! Windows registry read helpers for Norton Password Manager Standalone.

pub const APP_KEY: &str = "Software\\Norton\\Norton Password Manager Standalone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Norton Password Manager Standalone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Norton Password Manager Standalone") },
        RegValue { name: "Version",     value: String::from("v1.5.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Norton Password Manager Standalone") },
        RegValue { name: "Publisher",       value: String::from("Norton") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Norton Password Manager Standalone\\uninstall.exe\"") },
    ]
}
