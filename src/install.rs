// Per-user installation. Never touch the finance data folder.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    core::{Interface, HSTRING},
    Win32::{
        System::Com::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn folder(id: &windows::core::GUID) -> Result<PathBuf> {
    unsafe {
        let s = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
        let value = s.to_string();
        CoTaskMemFree(Some(s.0.cast()));
        Ok(value?.into())
    }
}
pub(crate) fn exe() -> Result<PathBuf> {
    Ok(folder(&FOLDERID_LocalAppData)?
        .join("Programs")
        .join("My Finance")
        .join("My-Finance.exe"))
}
fn shortcut(start: bool) -> Result<PathBuf> {
    Ok(folder(if start {
        &FOLDERID_Startup
    } else {
        &FOLDERID_Programs
    })?
    .join("My Finance.lnk"))
}
fn link(start: bool, target: &Path) -> Result<()> {
    let file = shortcut(start)?;
    fs::create_dir_all(file.parent().unwrap())?;
    let dst = target.to_owned();
    std::thread::spawn(move || -> std::result::Result<(), String> {
        let make = || -> windows::core::Result<()> {
            unsafe {
                CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
                let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                l.SetPath(&HSTRING::from(dst.as_os_str()))?;
                l.SetWorkingDirectory(&HSTRING::from(dst.parent().unwrap().as_os_str()))?;
                if start {
                    l.SetArguments(&HSTRING::from("--sign-in"))?;
                }
                let persist: IPersistFile = l.cast()?;
                persist.Save(&HSTRING::from(file.as_os_str()), true)?;
            }
            Ok(())
        };
        let result = make().map_err(|e| e.to_string());
        unsafe { CoUninitialize() };
        result
    })
    .join()
    .map_err(|_| "Shortcut creation interrupted")??;
    Ok(())
}
pub fn enabled() -> bool {
    shortcut(true).is_ok_and(|p| p.exists())
}
pub fn change(on: bool) -> Result<()> {
    let dst = exe()?;
    if !dst.exists() {
        return Err("Application installation missing".into());
    }
    if on {
        link(true, &dst)?;
    } else if enabled() {
        fs::remove_file(shortcut(true)?)?;
    }
    fs::write(dst.with_extension("startup"), if on { "on" } else { "off" })?;
    Ok(())
}
pub fn prepare() -> Result<bool> {
    let src = std::env::current_exe()?;
    let dst = exe()?;
    if src == dst || (dst.exists() && src.canonicalize()? == dst.canonicalize()?) {
        return Ok(false);
    }
    fs::create_dir_all(dst.parent().unwrap())?;
    if !dst.exists() || fs::read(&src)? != fs::read(&dst)? {
        let temp = dst.with_extension("installing");
        fs::copy(&src, &temp)?;
        fs::rename(temp, &dst)
            .map_err(|e| format!("Close any running copy of My Finance and retry. {e}"))?;
    }
    link(false, &dst)?;
    if !dst.with_extension("startup").exists() {
        change(true)?
    }
    Command::new(dst).spawn()?;
    Ok(true)
}
pub fn warning(s: &str) {
    unsafe {
        let _ = MessageBoxW(
            None,
            &HSTRING::from(s),
            &HSTRING::from("My Finance"),
            MB_OK | MB_ICONWARNING,
        );
    }
}
