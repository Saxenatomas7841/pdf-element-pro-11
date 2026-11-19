//! Windows registry read helpers for Pdf Element Pro 11.

pub const APP_KEY: &str = "Software\\Pdf\\Pdf Element Pro 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pdf Element Pro 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pdf Element Pro 11") },
        RegValue { name: "Version",     value: String::from("v2.7.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pdf Element Pro 11") },
        RegValue { name: "Publisher",       value: String::from("Pdf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pdf Element Pro 11\\uninstall.exe\"") },
    ]
}
