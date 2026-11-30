use std::path::{Path, PathBuf};
use tokio::process::Command;

/// Opens a native folder picker dialog and returns the selected path.
pub async fn pick_output_folder(initial: PathBuf) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new().set_title("Choose Download Folder");
    if initial.exists() {
        dialog = dialog.set_directory(&initial);
    } else if let Some(parent) = initial.parent()
        && parent.exists()
    {
        dialog = dialog.set_directory(parent);
    }
    dialog.pick_folder().await.map(|handle| handle.path().to_path_buf())
}

/// Reveals a downloaded file in the OS file manager (Finder / Explorer).
pub async fn reveal_in_file_manager(path: PathBuf) {
    #[cfg(target_os = "macos")]
    {
        if path.is_file() {
            let _ = Command::new("open").arg("-R").arg(&path).status().await;
        } else if path.exists() {
            let _ = Command::new("open").arg(&path).status().await;
        } else if let Some(parent) = path.parent()
            && parent.exists()
        {
            let _ = Command::new("open").arg(parent).status().await;
        }
    }

    #[cfg(target_os = "windows")]
    {
        if path.is_file() {
            let arg = format!("/select,{}", path.display());
            let _ = Command::new("explorer.exe").arg(arg).status().await;
        } else if path.exists() {
            let _ = Command::new("explorer.exe").arg(&path).status().await;
        } else if let Some(parent) = path.parent()
            && parent.exists()
        {
            let _ = Command::new("explorer.exe").arg(parent).status().await;
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let target = if path.is_file() {
            path.parent().unwrap_or(&path).to_path_buf()
        } else {
            path
        };
        let _ = Command::new("xdg-open").arg(target).status().await;
    }
}

/// Opens a folder in the OS file manager, creating it first if needed.
pub async fn open_folder(dir: PathBuf) {
    if let Err(err) = tokio::fs::create_dir_all(&dir).await {
        eprintln!("Failed to create folder {}: {err}", dir.display());
        return;
    }

    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(&dir).status().await;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer.exe").arg(&dir).status().await;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = Command::new("xdg-open").arg(&dir).status().await;
    }
}

/// Opens a URL in the default web browser.
pub async fn open_url(url: String) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(&url).status().await;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("cmd")
            .args(["/C", "start", "", &url])
            .status()
            .await;
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = Command::new("xdg-open").arg(&url).status().await;
    }
}

/// Reads plain text from the OS clipboard.
pub async fn read_clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    let output = Command::new("pbpaste").output().await.ok()?;

    #[cfg(target_os = "windows")]
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-Command", "Get-Clipboard -Raw"])
        .output()
        .await
        .ok()?;

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let output = Command::new("xclip")
        .args(["-o", "-selection", "clipboard"])
        .output()
        .await
        .ok()?;

    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Writes text to the OS clipboard.
pub async fn copy_to_clipboard(text: String) {
    use tokio::io::AsyncWriteExt;

    #[cfg(target_os = "macos")]
    let cmd_res = Command::new("pbcopy")
        .stdin(std::process::Stdio::piped())
        .spawn();

    #[cfg(target_os = "windows")]
    let cmd_res = Command::new("clip.exe")
        .stdin(std::process::Stdio::piped())
        .spawn();

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let cmd_res = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(std::process::Stdio::piped())
        .spawn();

    if let Ok(mut child) = cmd_res {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes()).await;
        }
        let _ = child.wait().await;
    }
}

/// Formats a path with `~` prefix for compact display.
pub fn display_compact_path(path: &Path) -> String {
    if let Some(home) = home_dir()
        && let Ok(rel) = path.strip_prefix(&home)
    {
        return if cfg!(target_os = "windows") {
            format!("~\\{}", rel.display())
        } else {
            format!("~/{}", rel.display())
        };
    }
    path.display().to_string()
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Updates the live macOS Dock icon and `.app` bundle icon when running on macOS.
#[cfg(target_os = "macos")]
pub fn set_app_icon(png_bytes: &[u8]) {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
    use objc2_foundation::{NSData, NSString};

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(png_bytes);
    let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
        return;
    };

    let app = NSApplication::sharedApplication(mtm);
    unsafe {
        app.setApplicationIconImage(Some(&image));
    }

    if let Some(bundle_path) = current_app_bundle_path()
        && let Some(path_str) = bundle_path.to_str()
    {
        let ws = NSWorkspace::sharedWorkspace();
        let ns_path = NSString::from_str(path_str);
        let _ = ws.setIcon_forFile_options(
            Some(&image),
            &ns_path,
            NSWorkspaceIconCreationOptions::empty(),
        );
    }
}

#[cfg(not(target_os = "macos"))]
pub fn set_app_icon(_png_bytes: &[u8]) {}

#[cfg(target_os = "macos")]
fn current_app_bundle_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let macos_dir = exe.parent()?;
    if macos_dir.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let bundle_dir = contents_dir.parent()?;
    if bundle_dir.extension()?.to_str()? == "app" {
        Some(bundle_dir.to_path_buf())
    } else {
        None
    }
}

/// Relaunches Helium after a brief delay so the caller can exit cleanly.
pub fn schedule_relaunch() {
    #[cfg(target_os = "macos")]
    {
        if let Some(bundle_path) = current_app_bundle_path() {
            let escaped = bundle_path.display().to_string().replace('\'', "'\\''");
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg(format!("sleep 0.35 && open -n '{escaped}'"))
                .spawn();
        } else if let Ok(exe) = std::env::current_exe() {
            let escaped = exe.display().to_string().replace('\'', "'\\''");
            let _ = std::process::Command::new("sh")
                .arg("-c")
                .arg(format!("sleep 0.35 && '{escaped}'"))
                .spawn();
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new("cmd")
                .args([
                    "/C",
                    "timeout",
                    "/T",
                    "1",
                    "/NOBREAK",
                    ">nul",
                    "&",
                    "start",
                    "",
                    &exe.display().to_string(),
                ])
                .spawn();
        }
    }
}
