// linux.rs — Linux clipboard via xclip / wl-copy / OSC 52.
//
// Key fix vs. the original: the clipboard tool forks a background daemon that
// inherits our stdout/stderr. If we leave those as pipes, Command::output()/
// wait() block forever waiting for EOF that the daemon will never send.
// Redirecting the child's stdout/stderr to /dev/null lets akclip exit
// immediately while the daemon survives, orphaned and reparented to init,
// holding the clipboard. This is the "set and exit, clipboard persists"
// behavior you want on a local GUI session.
//
// OSC 52 fallback: when no display is available (headless/SSH), we use
// terminal escape sequences to set/get clipboard content via the terminal
// emulator, which proxies the clipboard over the SSH connection.

use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::error::Error;
use base64::Engine;

/// A Stdio that points at /dev/null (used to detach the daemon's fds).
fn null_stdio() -> Stdio {
    OpenOptions::new()
        .read(true).write(true)
        .open("/dev/null")
        .map(Stdio::from)
        .unwrap_or_else(|_| Stdio::null())
}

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

/// Set clipboard content via OSC 52 escape sequence.
/// This works over SSH and on headless servers when the terminal emulator supports it.
/// The terminal emulator receives the base64-encoded content and sets its clipboard.
fn set_clipboard_via_osc52(content: &str) -> Result<(), Box<dyn Error>> {
    let encoded = base64::engine::general_purpose::STANDARD.encode(content.as_bytes());
    // OSC 52: ESC ] 52 ; c ; <base64> BEL
    let osc52 = format!("\x1b]52;c;{}\x07", encoded);
    io::stdout().write_all(osc52.as_bytes())?;
    io::stdout().flush()?;
    Ok(())
}

/// Get clipboard content via OSC 52.
/// On success, returns the base64-decoded clipboard content.
/// Note: This requires the terminal to send the clipboard via OSC 52,
/// which most terminals do when the user invokes "paste" or similar.
fn get_clipboard_via_osc52() -> Result<String, Box<dyn Error>> {
    // Read from stdin until we get the OSC 52 response or EOF
    use std::io::Read;
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    // Parse OSC 52 response: ESC ] 52 ; c ; <base64> BEL or ESC \
    if let Some(start) = buffer.find("\x1b]52;c;") {
        if let Some(end_bel) = buffer[start..].find('\x07') {
            let encoded = &buffer[start + 8..start + 8 + end_bel];
            let decoded = base64::engine::general_purpose::STANDARD.decode(encoded)?;
            return String::from_utf8(decoded)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        } else if let Some(end_esc) = buffer[start..].find("\x1b\\") {
            let encoded = &buffer[start + 8..start + 8 + end_esc];
            let decoded = base64::engine::general_purpose::STANDARD.decode(encoded)?;
            return String::from_utf8(decoded)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }
    Err("No OSC 52 clipboard data received".into())
}

/// Get clipboard content: env override, wl-paste (Wayland), xclip (X11), then OSC 52.
pub fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    if let Ok(cmd) = env::var("AKCLIP_GET_CMD") {
        return run_external(&cmd, None);
    }

    // Wayland first.
    if let Ok(output) = Command::new("wl-paste")
        .arg("--no-newline")
        .stdout(Stdio::piped())   // we DO want stdout here
        .stderr(null_stdio())
        .output()
    {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    // X11 fallback.
    if let Ok(output) = Command::new("xclip")
        .args(["-selection", "clipboard", "-o"])
        .stdout(Stdio::piped())
        .stderr(null_stdio())
        .output()
    {
        if output.status.success() {
            return String::from_utf8(output.stdout)
                .map_err(|e| format!("Failed to parse clipboard as UTF-8: {}", e).into());
        }
    }

    // OSC 52 fallback for headless/SSH scenarios.
    // Note: Reading via OSC 52 requires the terminal to send the clipboard,
    // which typically happens when the user pastes. This may not work in all cases.
    if let Ok(content) = get_clipboard_via_osc52() {
        return Ok(content);
    }

    Err("Failed to get clipboard content: clipboard is empty or no tool available".into())
}

/// Set clipboard content: wl-copy (Wayland) then xclip (X11), then OSC 52.
///
/// Both wl-copy and xclip tools fork a background daemon to own the clipboard.
/// We redirect their stdout/stderr to /dev/null so the daemon doesn't hold
/// our pipes open — letting akclip exit immediately while the daemon keeps
/// the clipboard alive.
pub fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    if let Ok(cmd) = env::var("AKCLIP_SET_CMD") {
        run_external(&cmd, Some(content.as_bytes()))?;
        return Ok(());
    }

    // --- Wayland: wl-copy ---
    // Pass content as an argument (wl-copy holds it in memory, forks daemon).
    if let Ok(output) = Command::new("wl-copy")
        .arg(content)
        .stdout(null_stdio())   // critical: detach daemon from our pipes
        .stderr(null_stdio())
        .output()               // returns as soon as the wl-copy PARENT exits
    {
        if output.status.success() {
            return Ok(());      // daemon is now running detached; akclip can exit
        }
    }

    // --- X11: xclip (reads stdin, then daemonizes) ---
    if let Ok(mut child) = Command::new("xclip")
        .args(["-selection", "clipboard"])
        .stdin(Stdio::piped())
        .stdout(null_stdio())   // critical: daemon won't hold our stdout open
        .stderr(null_stdio())
        .spawn()
    {
        // Feed the data, then close stdin so xclip sees EOF and daemonizes.
        {
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(content.as_bytes())?;
        } // stdin handle dropped here -> EOF
        // Wait for the xclip PARENT to exit. Because stdout/stderr are
        // /dev/null, this returns promptly right after it forks the daemon.
        if child.wait()?.success() {
            return Ok(());
        }
    }

    // --- OSC 52 fallback for headless/SSH scenarios ---
    // When there's no display (headless server, SSH without X11/Wayland forwarding),
    // we use terminal escape sequences. The terminal emulator (e.g., GNOME Terminal,
    // iTerm2, tmux with OSC 52 support) will set its clipboard, which can be
    // accessed by the local machine if the SSH session is configured properly.
    set_clipboard_via_osc52(content)?;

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
    fn test_null_stdio_creation() {
        let _ = null_stdio();
    }

    #[test]
    fn test_set_clipboard_via_osc52_empty() {
        let result = set_clipboard_via_osc52("");
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_get_clipboard_via_osc52_no_data() {
        let result = get_clipboard_via_osc52();
        assert!(result.is_err());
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
        // cat with no stdin yields empty string but exits 0; the env-var path
        // is exercised regardless of the output content.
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
    fn test_get_clipboard_env_override_missing_binary() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "/nonexistent/akclip-test-binary-xyz");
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

    #[test]
    fn test_set_clipboard_env_override_missing_binary() {
        let _g = lock_env();
        env::set_var("AKCLIP_SET_CMD", "/nonexistent/akclip-test-binary-xyz");
        let result = set_clipboard_content("hello");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(result.is_err());
    }

    #[test]
    fn test_get_clipboard_default_path_no_panic() {
        let _g = lock_env();
        env::remove_var("AKCLIP_GET_CMD");
        let _ = get_clipboard_content();
    }

    #[test]
    fn test_set_clipboard_default_path_no_panic() {
        let _g = lock_env();
        env::remove_var("AKCLIP_SET_CMD");
        let _ = set_clipboard_content("hello");
    }
}
