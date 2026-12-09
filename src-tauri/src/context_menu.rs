#[cfg(target_os = "windows")]
mod imp {
    use winreg::enums::*;
    use winreg::RegKey;

    const SHELL_SUBKEY: &str = r"Software\Classes\*\shell\UploadTo7DataBin";

    pub fn is_installed() -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey(SHELL_SUBKEY).is_ok()
    }

    pub fn install() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy().into_owned();

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(SHELL_SUBKEY)
            .map_err(|e| format!("Failed to create registry key: {e}"))?;
        key.set_value("", &"Upload to 7DataBin")
            .map_err(|e| e.to_string())?;
        key.set_value("Icon", &format!("{exe_str},0"))
            .map_err(|e| e.to_string())?;

        let (cmd_key, _) = key
            .create_subkey("command")
            .map_err(|e| format!("Failed to create command subkey: {e}"))?;
        cmd_key
            .set_value("", &format!("\"{exe_str}\" \"%1\""))
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn uninstall() -> Result<(), String> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        match hkcu.delete_subkey_all(SHELL_SUBKEY) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("Failed to remove registry key: {e}")),
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    fn desktop_entry_path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".local/share/applications/7databin-upload.desktop"))
    }

    fn nautilus_script_path() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".local/share/nautilus/scripts/Upload to 7DataBin"))
    }

    pub fn is_installed() -> bool {
        desktop_entry_path().map(|p| p.exists()).unwrap_or(false)
    }

    pub fn install() -> Result<(), String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_str = exe.to_string_lossy();

        if let Some(path) = desktop_entry_path() {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let content = format!(
                "[Desktop Entry]\nType=Application\nName=Upload to 7DataBin\nExec=\"{exe_str}\" %F\nNoDisplay=true\nMimeType=application/octet-stream;\n"
            );
            fs::write(&path, content).map_err(|e| e.to_string())?;
        }

        if let Some(script_path) = nautilus_script_path() {
            if let Some(parent) = script_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let script = format!("#!/bin/sh\n\"{exe_str}\" \"$@\"\n");
            if fs::write(&script_path, script).is_ok() {
                let _ = fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755));
            }
        }
        Ok(())
    }

    pub fn uninstall() -> Result<(), String> {
        if let Some(path) = desktop_entry_path() {
            let _ = fs::remove_file(path);
        }
        if let Some(script_path) = nautilus_script_path() {
            let _ = fs::remove_file(script_path);
        }
        Ok(())
    }
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
mod imp {
    pub fn is_installed() -> bool {
        false
    }
    pub fn install() -> Result<(), String> {
        Err("Context menu integration is currently supported on Windows and Linux.".to_string())
    }
    pub fn uninstall() -> Result<(), String> {
        Ok(())
    }
}

pub fn is_context_menu_installed() -> bool {
    imp::is_installed()
}

pub fn set_context_menu_installed(enabled: bool) -> Result<bool, String> {
    if enabled {
        imp::install()?;
    } else {
        imp::uninstall()?;
    }
    Ok(imp::is_installed())
}
