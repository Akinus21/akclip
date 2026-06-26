// Windows clipboard implementation using PowerShell

use std::process::Command;
use std::error::Error;

/// Get clipboard content using PowerShell Get-Clipboard
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    let output = Command::new("powershell")
        .args(["-Command", "Get-Clipboard -Raw"])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    if !output.status.success() {
        return Err("Failed to get clipboard content: Get-Clipboard failed".into());
    }

    let text = String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e))?;

    // Get-Clipboard returns empty string if clipboard is empty, which is not an error
    // But we should check if it actually contains something meaningful
    if text.trim().is_empty() {
        return Err("Failed to get clipboard content: clipboard is empty".into());
    }

    Ok(text)
}

/// Set clipboard content using PowerShell Set-Clipboard
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    let output = Command::new("powershell")
        .args(["-Command", &format!("Set-Clipboard -Value '{}'", content.replace("'", "''"))])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    if !output.status.success() {
        return Err("Failed to set clipboard content: Set-Clipboard failed".into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_clipboard_content_returns_result() {
        // Test that get_clipboard_content returns a Result (type check)
        fn _check_type(_: Result<String, Box<dyn Error>>) {}
        _check_type(get_clipboard_content());
    }

    #[test]
    fn test_set_clipboard_content_returns_result() {
        // Test that set_clipboard_content returns a Result (type check)
        fn _check_type(_: Result<(), Box<dyn Error>>) {}
        _check_type(set_clipboard_content("test"));
    }
}
