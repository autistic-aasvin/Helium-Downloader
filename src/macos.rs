use std::path::{Path, PathBuf};
use tokio::process::Command;

/// Opens a native macOS folder picker dialog and returns the selected path.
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

/// Reveals a downloaded file in macOS Finder (`open -R`), or opens its folder.
pub async fn reveal_in_finder(path: PathBuf) {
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

/// Opens a folder in macOS Finder, creating it first if needed.
pub async fn open_folder(dir: PathBuf) {
    if let Err(err) = tokio::fs::create_dir_all(&dir).await {
        eprintln!("Failed to create folder {}: {err}", dir.display());
        return;
    }
    let _ = Command::new("open").arg(&dir).status().await;
}

/// Opens a URL in the default macOS web browser.
pub async fn open_url(url: String) {
    let _ = Command::new("open").arg(&url).status().await;
}

/// Reads plain text from the macOS clipboard via `pbpaste`.
pub async fn read_clipboard_text() -> Option<String> {
    let output = Command::new("pbpaste").output().await.ok()?;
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

/// Writes text to the macOS clipboard via `pbcopy`.
pub async fn copy_to_clipboard(text: String) {
    use tokio::io::AsyncWriteExt;

    if let Ok(mut child) = Command::new("pbcopy")
        .stdin(std::process::Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes()).await;
        }
        let _ = child.wait().await;
    }
}

/// Formats a path with `~` prefix for compact display in the macOS UI.
pub fn display_compact_path(path: &Path) -> String {
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from)
        && let Ok(rel) = path.strip_prefix(&home)
    {
        return format!("~/{}", rel.display());
    }
    path.display().to_string()
}

/// Updates the live macOS Dock icon and `.app` bundle icon when running from an `.app`.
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
