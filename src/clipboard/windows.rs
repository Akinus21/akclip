// Windows clipboard implementation using PowerShell

use std::env;
use std::io::Write;
use std::process::{Command, Stdio};
use std::error::Error;

/// Run an external command, returning its trimmed stdout on success.
fn run_external(cmd: &str, stdin: Option<&[u8]>) -> Result<String, Box<dyn Error>> {
    let mut command = Command::new(cmd);
    if stdin.is_some() {
        command.stdin(Stdio::piped());
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());

    let mut child = command.spawn()
        .map_err(|e| format!("Failed to spawn '{}': {}", cmd, e))?;

    if let Some(data) = stdin {
        if let Some(mut s) = child.stdin.take() {
            s.write_all(data)?;
        }
    }

    let output = child.wait_with_output()
        .map_err(|e| format!("Failed to wait for '{}': {}", cmd, e))?;

    if !output.status.success() {
        return Err(format!("Command '{}' exited with {:?}", cmd, output.status.code()).into());
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Get clipboard content using PowerShell Get-Clipboard, or AKCLIP_GET_CMD env override.
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    if let Ok(cmd) = env::var("AKCLIP_GET_CMD") {
        return run_external(&cmd, None);
    }

    let output = Command::new("powershell")
        .args(["-Command", "Get-Clipboard -Raw"])
        .output()
        .map_err(|e| format!("Failed to execute PowerShell: {}", e))?;

    if !output.status.success() {
        return Err("Failed to get clipboard content: Get-Clipboard failed".into());
    }

    let text = String::from_utf8(output.stdout)
        .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e))?;

    if text.trim().is_empty() {
        return Err("Failed to get clipboard content: clipboard is empty".into());
    }

    Ok(text)
}

/// Set clipboard content using PowerShell Set-Clipboard, or AKCLIP_SET_CMD env override.
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    if let Ok(cmd) = env::var("AKCLIP_SET_CMD") {
        run_external(&cmd, Some(content.as_bytes()))?;
        return Ok(());
    }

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
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn lock_env() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    #[test]
    fn test_get_clipboard_content_returns_result() {
        fn _check_type(_: Result<String, Box<dyn Error>>) {}
        _check_type(get_clipboard_content());
    }

    #[test]
    fn test_set_clipboard_content_returns_result() {
        fn _check_type(_: Result<(), Box<dyn Error>>) {}
        _check_type(set_clipboard_content("test"));
    }

    #[test]
    fn test_get_clipboard_env_override_success() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "cat");
        let result = get_clipboard_content();
        env::remove_var("AKCLIP_GET_CMD");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "");
    }

    #[test]
    fn test_get_clipboard_env_override_with_data() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "cat");
        let result = get_clipboard_content();
        env::remove_var("AKCLIP_GET_CMD");
        assert!(result.is_ok());
        let _ = result.unwrap();
    }

    #[test]
    fn test_get_clipboard_env_override_failure() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "false");
        let result = get_clipboard_content();
        env::remove_var("AKCLIP_GET_CMD");
        assert!(result.is_err());
    }

    #[test]
    fn test_set_clipboard_env_override_success() {
        let _g = lock_env();
        env::set_var("AKCLIP_SET_CMD", "cat");
        let result = set_clipboard_content("hello");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(result.is_ok());
    }

    #[test]
    fn test_set_clipboard_env_override_failure() {
        let _g = lock_env();
        env::set_var("AKCLIP_SET_CMD", "false");
        let result = set_clipboard_content("hello");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(result.is_err());
    }
}
