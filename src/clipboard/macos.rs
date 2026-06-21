// macOS clipboard implementation using native pbpaste/pbcopy commands

use std::process::Command;
use std::error::Error;

/// Get clipboard content using pbpaste
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    let output = Command::new("pbpaste")
        .output()
        .map_err(|e| format!("Failed to execute pbpaste: {}", e))?;

    if !output.status.success() {
        return Err("Failed to get clipboard content: pbpaste failed".into());
    }

    String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into())
}

/// Set clipboard content using pbcopy
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    let mut child = Command::new("pbcopy")
        .stdin(Command::Stdin::piped())
        .spawn()
        .map_err(|e| format!("Failed to execute pbcopy: {}", e))?;

    use std::io::Write;
    if let Some(ref mut stdin) = child.stdin {
        stdin.write_all(content.as_bytes())
            .map_err(|e| format!("Failed to write to pbcopy: {}", e))?;
    }

    let status = child.wait()
        .map_err(|e| format!("Failed to wait for pbcopy: {}", e))?;

    if !status.success() {
        return Err("Failed to set clipboard content: pbcopy failed".into());
    }

    Ok(())
}
