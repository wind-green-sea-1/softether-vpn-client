//! Windows registry read helpers for Softether Vpn Client.

pub const APP_KEY: &str = "Software\\Softether\\Softether Vpn Client";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softether Vpn Client";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softether Vpn Client") },
        RegValue { name: "Version",     value: String::from("v2.9.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softether Vpn Client") },
        RegValue { name: "Publisher",       value: String::from("Softether") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softether Vpn Client\\uninstall.exe\"") },
    ]
}
