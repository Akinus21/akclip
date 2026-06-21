// Linux clipboard implementation using native tools

use std::process::{Command, Stdio};
use std::error::Error;

/// Get clipboard content using wl-paste (Wayland) or xclip (X11)
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    // Try Wayland first (wl-paste)
    if let Ok(output) = Command::new("wl-paste").arg("--no-newline").output() {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    // Try xclip as fallback
    if let Ok(output) = Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .output()
    {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    Err("Failed to get clipboard content: clipboard is empty or not available".into())
}

/// Set clipboard content using wl-copy (Wayland) or xclip (X11)
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    // Try Wayland first (wl-copy)
    if let Ok(mut child) = Command::new("wl-copy")
        .stdin(Stdio::piped())
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            if stdin.write_all(content.as_bytes()).is_ok() {
                drop(stdin); // Ensure stdin is dropped to close the pipe
                if child.wait().map(|s| s.success()).unwrap_or(false) {
                    return Ok(());
                }
            }
        }
    }

    // Try xclip as fallback
    if let Ok(mut child) = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .spawn()
    {
        use std::io::Write;
        if let Some(ref mut stdin) = child.stdin {
            stdin.write_all(content.as_bytes())?;
            drop(stdin); // Explicitly drop stdin to close the pipe before waiting
        }
        if child.wait()?.success() {
            return Ok(());
        }
    }

    Err("Failed to set clipboard content: no suitable clipboard tool found".into())
}
