use std::env;
use std::process::exit;

mod clipboard;

fn read_env_var(name: &str) -> Option<String> {
    env::var(name).ok()
}

fn print_help() {
    println!(r#"AKClip - A lightweight cross-platform clipboard utility

Usage:
    akclip [command [arguments...]]

Description:
    Without arguments: Read and output clipboard contents to stdout.
    With arguments: Run the command and copy its stdout to clipboard.

Examples:
    # Read clipboard contents
    akclip

    # Write command output to clipboard
    akclip cat file.txt
    akclip echo "Hello, World!"

    # Pipe clipboard contents
    akclip | grep "something"

    # Display help
    akclip -h
    akclip --help

Environment Variables:
    AKCLIP_GET_CMD   Custom command for getting clipboard content
    AKCLIP_SET_CMD   Custom command for setting clipboard content

Platform-Specific Details:
    macOS: Uses native pbpaste and pbcopy commands
    Linux: Supports wl-copy/wl-paste (Wayland) or xclip (X11)
    Windows: Uses PowerShell commands for clipboard operations

For more information, visit: https://github.com/Akinus21/akclip
"#);
}

fn print_version() {
    println!("akclip version {}", env!("CARGO_PKG_VERSION"));
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // Handle help flags before any command logic
    if args.len() > 1 {
        let first_arg = &args[1];
        match first_arg.as_str() {
            "-h" | "--help" | "help" => {
                print_help();
                exit(0);
            }
            "-v" | "--version" | "version" => {
                print_version();
                exit(0);
            }
            _ => {}
        }
    }

    // If no arguments, read clipboard and output to stdout
    if args.len() < 2 {
        // Check for custom get command
        if let Some(cmd) = read_env_var("AKCLIP_GET_CMD") {
            match std::process::Command::new(&cmd).output() {
                Ok(output) => {
                    if output.status.success() {
                        print!("{}", String::from_utf8_lossy(&output.stdout));
                        exit(0);
                    }
                }
                Err(_) => {}
            }
        }

        match clipboard::get_clipboard_content() {
            Ok(content) => {
                print!("{}", content);
                exit(0);
            }
            Err(e) => {
                eprintln!("Error reading clipboard: {}", e);
                exit(1);
            }
        }
    }

    // Everything after "akclip" is the command to run
    // Run the command and put its stdout into the clipboard
    let command = &args[1];
    let command_args = if args.len() > 2 { &args[2..] } else { &[] };

    // Check for custom set command
    if let Some(cmd) = read_env_var("AKCLIP_SET_CMD") {
        let full_command = if command_args.is_empty() {
            command.clone()
        } else {
            format!("{} {}", command, command_args.join(" "))
        };
        match std::process::Command::new(&cmd).arg(&full_command).output() {
            Ok(output) => {
                if output.status.success() {
                    println!("Clipboard set successfully");
                    exit(0);
                } else {
                    eprintln!(
                        "Custom set command '{}' failed with exit code: {:?}",
                        cmd,
                        output.status.code()
                    );
                    exit(1);
                }
            }
            Err(e) => {
                eprintln!("Failed to execute custom set command '{}': {}", cmd, e);
                exit(1);
            }
        }
    }

    // Run the command and capture stdout
    let output = match std::process::Command::new(command)
        .args(command_args)
        .output()
    {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error executing command '{}': {}", command, e);
            exit(1);
        }
    };

    if !output.status.success() {
        eprintln!("Command '{}' failed with exit code: {:?}", command, output.status.code());
        exit(1);
    }

    let content = String::from_utf8_lossy(&output.stdout);

    // If command produced no stdout output, treat as error
    if content.is_empty() {
        eprintln!("Command '{}' produced no output to copy to clipboard", command);
        exit(1);
    }

    match clipboard::set_clipboard_content(&content) {
        Ok(()) => {
            println!("Clipboard set successfully");
            exit(0);
        }
        Err(e) => {
            eprintln!("Error setting clipboard: {}", e);
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn lock_env() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Path to the compiled test binary so we can exec it and capture output.
    /// We resolve it by walking up from the test binary to `target/release/`
    /// where the `akclip` binary lives.
    fn binary_path() -> std::path::PathBuf {
        if let Ok(p) = std::env::var("CARGO_BIN_EXE_akclip") {
            return std::path::PathBuf::from(p);
        }
        let exe = std::env::current_exe().expect("current_exe");
        // test binary lives at <target>/release/deps/akclip-<hash>
        let deps = exe.parent().expect("deps parent");
        let release = deps.parent().expect("release parent");
        release.join("akclip")
    }

    #[test]
    fn test_read_env_var_some() {
        let _g = lock_env();
        env::set_var("AKCLIP_TEST_VAR", "test_value");
        let result = read_env_var("AKCLIP_TEST_VAR");
        assert_eq!(result, Some("test_value".to_string()));
        env::remove_var("AKCLIP_TEST_VAR");
    }

    #[test]
    fn test_read_env_var_none() {
        let _g = lock_env();
        env::remove_var("AKCLIP_NONEXISTENT_VAR");
        let result = read_env_var("AKCLIP_NONEXISTENT_VAR");
        assert_eq!(result, None);
    }

    #[test]
    fn test_print_version_includes_name() {
        let output = std::process::Command::new(binary_path())
            .arg("--version")
            .env_remove("AKCLIP_GET_CMD")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip --version");
        assert!(output.status.success(), "--version did not exit 0");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(stdout.contains("akclip"), "--version output missing 'akclip': {:?}", stdout);
        assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "--version missing version: {:?}", stdout);
    }

    #[test]
    fn test_print_help_non_empty_output() {
        let output = std::process::Command::new(binary_path())
            .arg("--help")
            .env_remove("AKCLIP_GET_CMD")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip --help");
        assert!(output.status.success(), "--help did not exit 0");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.is_empty(), "--help produced empty stdout");
        assert!(stdout.contains("Usage"), "--help output missing 'Usage': {:?}", stdout);
    }

    #[test]
    fn test_print_version_non_empty_output() {
        let output = std::process::Command::new(binary_path())
            .arg("--version")
            .env_remove("AKCLIP_GET_CMD")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip --version");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.is_empty(), "--version produced empty stdout");
    }

    #[test]
    fn test_no_args_with_get_cmd_empty_output_exits_zero() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "true");
        env::remove_var("AKCLIP_SET_CMD");
        let output = std::process::Command::new(binary_path())
            .env("AKCLIP_GET_CMD", "true")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_GET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(stdout, "", "expected empty stdout, got {:?}", stdout);
    }

    #[test]
    fn test_no_args_with_get_cmd_failure_exits_nonzero() {
        let _g = lock_env();
        env::set_var("AKCLIP_GET_CMD", "false");
        env::remove_var("AKCLIP_SET_CMD");
        let output = std::process::Command::new(binary_path())
            .env("AKCLIP_GET_CMD", "false")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_GET_CMD");
        assert!(!output.status.success(), "expected non-zero exit, got 0");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.is_empty(), "expected error on stderr, got empty");
    }

    #[test]
    fn test_no_args_with_get_cmd_echoes_stdout() {
        let _g = lock_env();
        let output = std::process::Command::new(binary_path())
            .env("AKCLIP_GET_CMD", "whoami")
            .env_remove("AKCLIP_SET_CMD")
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_GET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.is_empty(), "expected non-empty stdout, got empty");
    }
}
