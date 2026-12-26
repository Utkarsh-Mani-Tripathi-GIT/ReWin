//! Read-only Windows detection, and opening links and Settings pages.
//!
//! All `unsafe` code in ReWin is in this file. None of these calls change system settings.
#![allow(unsafe_code)]

use std::{env, path::PathBuf};

use windows::{
    Wdk::System::SystemServices::RtlGetVersion,
    Win32::{
        System::{
            SystemInformation::{
                IMAGE_FILE_MACHINE, IMAGE_FILE_MACHINE_AMD64, IMAGE_FILE_MACHINE_ARM64,
                OSVERSIONINFOW,
            },
            Threading::{GetCurrentProcess, IsWow64Process2},
        },
        UI::{
            Shell::{IsUserAnAdmin, ShellExecuteW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

use crate::catalog::{Architecture, HttpsUrl, SettingsPage};

const WINDOWS_11_BUILD: u32 = 22000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemInfo {
    pub build: u32,
    /// `None` when the processor type is one ReWin does not know.
    pub architecture: Option<Architecture>,
    pub elevated: bool,
    pub winget_available: bool,
}

impl SystemInfo {
    pub fn detect() -> Self {
        Self {
            build: windows_build(),
            architecture: native_architecture(),
            // SAFETY: takes no arguments and only inspects the current process token.
            elevated: unsafe { IsUserAnAdmin() }.as_bool(),
            winget_available: winget_path().is_some(),
        }
    }

    pub fn describe(&self) -> String {
        let name = if self.build >= WINDOWS_11_BUILD {
            "Windows 11 or later"
        } else {
            "Windows 10 or earlier"
        };
        let architecture = self.architecture.map_or("unknown", Architecture::label);
        format!("{name}, build {}, {architecture}", self.build)
    }

    #[cfg(test)]
    pub fn for_tests() -> Self {
        Self {
            build: 26100,
            architecture: Some(Architecture::X64),
            elevated: false,
            winget_available: true,
        }
    }
}

/// `RtlGetVersion` reports the real version, unlike `GetVersionEx`, which depends on the manifest.
fn windows_build() -> u32 {
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid structure whose size field is set, as the call requires.
    let status = unsafe { RtlGetVersion(&mut info) };
    if status.is_ok() {
        info.dwBuildNumber
    } else {
        0
    }
}

/// The PC's own architecture, even when ReWin runs under x64 emulation on ARM.
fn native_architecture() -> Option<Architecture> {
    let mut process = IMAGE_FILE_MACHINE::default();
    let mut native = IMAGE_FILE_MACHINE::default();
    // SAFETY: both pointers refer to live locals, and the pseudo-handle is always valid.
    unsafe { IsWow64Process2(GetCurrentProcess(), &mut process, Some(&mut native)) }.ok()?;
    match native {
        IMAGE_FILE_MACHINE_AMD64 => Some(Architecture::X64),
        IMAGE_FILE_MACHINE_ARM64 => Some(Architecture::Arm64),
        _ => None,
    }
}

fn local_app_data() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
}

/// The folder for ReWin's own history and log files.
pub fn data_dir() -> Option<PathBuf> {
    Some(local_app_data()?.join("ReWin"))
}

/// The full path to winget. Starting it by name alone would also search the folder ReWin runs
/// from, where a downloaded `winget.exe` could take its place.
pub fn winget_path() -> Option<PathBuf> {
    let path = local_app_data()?.join(r"Microsoft\WindowsApps\winget.exe");
    // The file is an app execution alias, which `Path::exists` cannot follow.
    path.symlink_metadata().is_ok().then_some(path)
}

/// Something ReWin can show the user outside its own window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Website(HttpsUrl),
    Settings(SettingsPage),
}

pub fn open(target: &Target) -> Result<(), String> {
    let address = match target {
        Target::Website(url) => url.as_str(),
        Target::Settings(page) => page.uri(),
    };
    // SAFETY: every string is null-terminated and outlives the call. `address` is either a
    // checked https URL or a fixed ms-settings URI, so this cannot start a program by path.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(address),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecuteW reports success as a value greater than 32.
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("Windows could not open {address}"))
    }
}
