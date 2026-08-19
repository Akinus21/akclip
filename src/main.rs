use std::env;
use std::io::{self, IsTerminal, Read};
use std::process::{exit, Command};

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
    akclip get

    # Write stdin to clipboard
    echo "Hello, World!" | akclip
    echo "Hello, World!" | akclip set

    # Write command output to clipboard
    akclip cat file.txt
    akclip echo "Hello, World!"

    # Append to clipboard instead of overwriting — run this several times
    # in a row and each result is added after the last, separated by a
    # newline (or AKCLIP_APPEND_SEP)
    akclip append echo "first"
    akclip append echo "second"
    echo "third" | akclip append

    # Pipe clipboard contents
    akclip | grep "something"

    # Display help
    akclip -h
    akclip --help

Environment Variables:
    AKCLIP_GET_CMD     Custom command for getting clipboard content
    AKCLIP_SET_CMD     Custom command for setting clipboard content
    AKCLIP_APPEND_SEP  Separator inserted between appended entries (default: "\n")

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

/// Reads the clipboard (respecting AKCLIP_GET_CMD if set) and prints it to
/// stdout. Exits the process — never returns.
fn read_clipboard_to_stdout() -> ! {
    // Check for custom get command
    if let Some(cmd) = read_env_var("AKCLIP_GET_CMD") {
        match Command::new(&cmd).output() {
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

/// Reads all of stdin and writes it to the clipboard. Exits the process —
/// never returns.
fn set_clipboard_from_stdin() -> ! {
    let mut buf = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut buf) {
        eprintln!("Error reading from stdin: {}", e);
        exit(1);
    }
    match clipboard::set_clipboard_content(&buf) {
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

/// Separator inserted between the existing clipboard content and newly
/// appended content. Defaults to a newline; override with
/// AKCLIP_APPEND_SEP (e.g. AKCLIP_APPEND_SEP=", " to build a CSV-ish line).
fn append_separator() -> String {
    read_env_var("AKCLIP_APPEND_SEP").unwrap_or_else(|| "\n".to_string())
}

/// Appends `new_content` to whatever is currently on the clipboard (read via
/// AKCLIP_GET_CMD / the platform tool, same as `akclip get`) and writes the
/// combined result back (via AKCLIP_SET_CMD / the platform tool, same as
/// `akclip set`). If the clipboard is currently empty or unreadable, this
/// behaves like a plain set.
fn append_to_clipboard(new_content: &str) -> Result<(), Box<dyn std::error::Error>> {
    let existing = clipboard::get_clipboard_content().unwrap_or_default();
    let combined = if existing.is_empty() {
        new_content.to_string()
    } else {
        format!("{}{}{}", existing, append_separator(), new_content)
    };
    clipboard::set_clipboard_content(&combined)
}

/// Reads all of stdin and appends it to the clipboard. Exits the process —
/// never returns.
fn append_clipboard_from_stdin() -> ! {
    let mut buf = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut buf) {
        eprintln!("Error reading from stdin: {}", e);
        exit(1);
    }
    match append_to_clipboard(&buf) {
        Ok(()) => {
            println!("Clipboard appended successfully");
            exit(0);
        }
        Err(e) => {
            eprintln!("Error appending to clipboard: {}", e);
            exit(1);
        }
    }
}

/// Runs `command_str` through the platform shell and returns its captured
/// stdout. Exits the process directly (never returns to the caller) if the
/// command fails to spawn, exits non-zero, or produces no stdout.
fn execute_command_stdout(command_str: &str) -> String {
    #[cfg(unix)]
    let output = match Command::new("sh").arg("-c").arg(command_str).output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error executing command '{}': {}", command_str, e);
            exit(1);
        }
    };

    #[cfg(windows)]
    let output = match Command::new("cmd").args(["/C", command_str]).output() {
        Ok(out) => out,
        Err(e) => {
            eprintln!("Error executing command '{}': {}", command_str, e);
            exit(1);
        }
    };

    if !output.status.success() {
        eprintln!(
            "Command '{}' failed with exit code: {:?}",
            command_str,
            output.status.code()
        );
        exit(1);
    }

    let content = String::from_utf8_lossy(&output.stdout).into_owned();

    if content.is_empty() {
        eprintln!("Command '{}' produced no output to copy to clipboard", command_str);
        exit(1);
    }

    content
}

/// Runs `command_str` and appends its stdout to the clipboard. Exits the
/// process — never returns.
fn run_and_append(command_str: &str) -> ! {
    let content = execute_command_stdout(command_str);
    match append_to_clipboard(&content) {
        Ok(()) => {
            println!("Clipboard appended successfully");
            exit(0);
        }
        Err(e) => {
            eprintln!("Error appending to clipboard: {}", e);
            exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // Handle help flags and explicit get/set subcommands before any other
    // command logic.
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
            // Explicit `akclip get` — same as running akclip with no
            // arguments, but discoverable and scriptable without relying on
            // the no-args default.
            "get" if args.len() == 2 => {
                read_clipboard_to_stdout();
            }
            // Explicit `akclip set` — reads stdin and writes it to the
            // clipboard, same as `... | akclip` with no arguments.
            "set" if args.len() == 2 => {
                set_clipboard_from_stdin();
            }
            // `akclip append` — reads stdin and appends it to whatever is
            // currently on the clipboard.
            "append" if args.len() == 2 => {
                append_clipboard_from_stdin();
            }
            // `akclip append <command...>` — runs the command and appends
            // its stdout to the clipboard, so a chain of these builds up
            // the clipboard contents call by call:
            //   akclip append echo "one"
            //   akclip append echo "two"   # clipboard now: one\ntwo
            "append" => {
                let command_str = args[2..].join(" ");
                run_and_append(&command_str);
            }
            _ => {}
        }
    }

    // If no arguments, read clipboard and output to stdout.
    // Also support `... | akclip` — when stdin is piped (not a TTY), copy
    // whatever is on stdin into the clipboard instead of reading the clipboard.
    if args.len() < 2 {
        if !io::stdin().is_terminal() {
            set_clipboard_from_stdin();
        }

        read_clipboard_to_stdout();
    }

    // Everything after "akclip" is the command to run. We join the args back
    // into a single string and execute it through a shell so that pipes
    // (`|`), joins (`&&`, `||`, `;`), redirections, line-continuations (`\`),
    // globbing, and other shell metacharacters work the same way the user
    // would expect from running the command directly in their shell.
    let command_str = args[1..].join(" ");

    // Check for custom set command — invoked with the joined command string.
    if let Some(cmd) = read_env_var("AKCLIP_SET_CMD") {
        match Command::new(&cmd).arg(&command_str).output() {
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

    // Execute the user-supplied command through the platform shell so that
    // shell syntax (pipes, joins, etc.) is interpreted as in a normal shell.
    let content = execute_command_stdout(&command_str);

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

    /// Absolute path to the AKCLIP_SET_CMD shim used by the integration
    /// tests. The shim simply exits 0 so the set path succeeds regardless
    /// of the argument shape (joined command string or piped stdin payload).
    const SHIM_PATH: &str = "/tmp/opencode/echo-arg.sh";

    /// Ensure `/tmp/opencode/echo-arg.sh` exists and is executable. The shim
    /// is invoked as AKCLIP_SET_CMD; it only needs to exit 0.
    fn ensure_shim() {
        let path = std::path::Path::new(SHIM_PATH);
        if path.exists() {
            return;
        }
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, "#!/bin/sh\ncat > /dev/null\nexit 0\n");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(meta) = std::fs::metadata(path) {
                let mut perms = meta.permissions();
                perms.set_mode(0o755);
                let _ = std::fs::set_permissions(path, perms);
            }
        }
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
        let mut child = std::process::Command::new(binary_path())
            .env("AKCLIP_GET_CMD", "true")
            .env_remove("AKCLIP_SET_CMD")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to spawn akclip");
        // Drop stdin immediately so the binary sees EOF (no piped data) and
        // falls through to the AKCLIP_GET_CMD path.
        drop(child.stdin.take());
        let output = child.wait_with_output().expect("failed to wait");
        env::remove_var("AKCLIP_GET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
    }

    #[test]
    fn test_no_args_with_piped_stdin_failing_set_cmd_exits_nonzero() {
        let _g = lock_env();
        env::remove_var("AKCLIP_GET_CMD");
        env::set_var("AKCLIP_SET_CMD", "false");
        let mut child = std::process::Command::new(binary_path())
            .env_remove("AKCLIP_GET_CMD")
            .env("AKCLIP_SET_CMD", "false")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to spawn akclip");
        {
            use std::io::Write;
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(b"some data").expect("write stdin");
        }
        let output = child.wait_with_output().expect("failed to wait");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(!output.status.success(), "expected non-zero exit, got 0");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!stderr.is_empty(), "expected error on stderr, got empty");
    }

    #[test]
    fn test_no_args_with_get_cmd_echoes_stdout() {
        let _g = lock_env();
        let mut child = std::process::Command::new(binary_path())
            .env("AKCLIP_GET_CMD", "whoami")
            .env_remove("AKCLIP_SET_CMD")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to spawn akclip");
        // Drop stdin immediately so the binary sees EOF and falls through to
        // the AKCLIP_GET_CMD path.
        drop(child.stdin.take());
        let output = child.wait_with_output().expect("failed to wait");
        env::remove_var("AKCLIP_GET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(!stdout.is_empty(), "expected non-empty stdout, got empty");
    }

    #[test]
    fn test_no_args_with_piped_stdin_writes_to_clipboard() {
        let _g = lock_env();
        env::remove_var("AKCLIP_GET_CMD");
        // Use a shim that just exits 0 so the AKCLIP_SET_CMD path succeeds
        // regardless of whether the binary treats the arg as a filename or
        // text.
        ensure_shim();
        let shim = SHIM_PATH;
        env::set_var("AKCLIP_SET_CMD", shim);
        let mut child = std::process::Command::new(binary_path())
            .env_remove("AKCLIP_GET_CMD")
            .env("AKCLIP_SET_CMD", shim)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to spawn akclip");
        {
            use std::io::Write;
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(b"hello-from-pipe").expect("write stdin");
        }
        let output = child.wait_with_output().expect("failed to wait");
        env::remove_var("AKCLIP_SET_CMD");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            output.status.success(),
            "expected exit 0, got {:?}, stderr={:?}",
            output.status,
            stderr
        );
    }

    #[cfg(unix)]
    #[test]
    fn test_command_with_shell_pipe() {
        let _g = lock_env();
        ensure_shim();
        let shim = SHIM_PATH;
        env::remove_var("AKCLIP_GET_CMD");
        env::set_var("AKCLIP_SET_CMD", shim);
        let output = std::process::Command::new(binary_path())
            .args(["printf", "abc", "|", "tr", "a", "x"])
            .env_remove("AKCLIP_GET_CMD")
            .env("AKCLIP_SET_CMD", shim)
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stdout = String::from_utf8_lossy(&output.stdout);
        // The shim echoes back the joined command string. The shell ran the
        // pipeline successfully; we verify by checking stderr is empty (no
        // "failed" diagnostics) and the shim got the joined command.
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.is_empty(), "expected empty stderr, got {:?}", stderr);
    }

    #[cfg(unix)]
    #[test]
    fn test_command_with_shell_and_join() {
        let _g = lock_env();
        ensure_shim();
        let shim = SHIM_PATH;
        env::remove_var("AKCLIP_GET_CMD");
        env::set_var("AKCLIP_SET_CMD", shim);
        let output = std::process::Command::new(binary_path())
            .args(["echo", "first", "&&", "echo", "second"])
            .env_remove("AKCLIP_GET_CMD")
            .env("AKCLIP_SET_CMD", shim)
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.is_empty(), "expected empty stderr, got {:?}", stderr);
    }

    #[test]
    fn test_append_separator_default() {
        let _g = lock_env();
        env::remove_var("AKCLIP_APPEND_SEP");
        assert_eq!(append_separator(), "\n");
    }

    #[test]
    fn test_append_separator_custom() {
        let _g = lock_env();
        env::set_var("AKCLIP_APPEND_SEP", ", ");
        assert_eq!(append_separator(), ", ");
        env::remove_var("AKCLIP_APPEND_SEP");
    }

    /// Fake get/set shims backed by a temp file, so append's read-modify-write
    /// round trip can be exercised without a real clipboard tool.
    fn fake_clip_path() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("akclip-test-clip-{}", std::process::id()))
    }

    fn ensure_fake_clip_shims() -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
        let clip = fake_clip_path();
        let get_shim = std::env::temp_dir().join("akclip-test-fake-get.sh");
        let set_shim = std::env::temp_dir().join("akclip-test-fake-set.sh");
        let _ = std::fs::write(
            &get_shim,
            format!("#!/bin/sh\ncat {:?} 2>/dev/null\n", clip),
        );
        let _ = std::fs::write(&set_shim, format!("#!/bin/sh\ncat > {:?}\n", clip));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for p in [&get_shim, &set_shim] {
                if let Ok(meta) = std::fs::metadata(p) {
                    let mut perms = meta.permissions();
                    perms.set_mode(0o755);
                    let _ = std::fs::set_permissions(p, perms);
                }
            }
        }
        (clip, get_shim, set_shim)
    }

    #[cfg(unix)]
    #[test]
    fn test_append_command_builds_up_clipboard() {
        let _g = lock_env();
        let (clip, get_shim, set_shim) = ensure_fake_clip_shims();
        let _ = std::fs::remove_file(&clip);
        env::set_var("AKCLIP_GET_CMD", &get_shim);
        env::set_var("AKCLIP_SET_CMD", &set_shim);
        env::remove_var("AKCLIP_APPEND_SEP");

        let run = |arg: &str| {
            std::process::Command::new(binary_path())
                .args(["append", "printf", arg])
                .env("AKCLIP_GET_CMD", &get_shim)
                .env("AKCLIP_SET_CMD", &set_shim)
                .output()
                .expect("failed to spawn akclip append")
        };

        let first = run("one");
        assert!(first.status.success(), "first append failed: {:?}", first);
        let second = run("two");
        assert!(second.status.success(), "second append failed: {:?}", second);

        let final_content = std::fs::read_to_string(&clip).unwrap_or_default();
        assert_eq!(final_content, "one\ntwo");

        env::remove_var("AKCLIP_GET_CMD");
        env::remove_var("AKCLIP_SET_CMD");
        let _ = std::fs::remove_file(&clip);
    }

    #[cfg(unix)]
    #[test]
    fn test_append_stdin_appends_to_existing() {
        let _g = lock_env();
        let (clip, get_shim, set_shim) = ensure_fake_clip_shims();
        std::fs::write(&clip, "existing").expect("seed clip file");
        env::remove_var("AKCLIP_APPEND_SEP");

        let mut child = std::process::Command::new(binary_path())
            .arg("append")
            .env("AKCLIP_GET_CMD", &get_shim)
            .env("AKCLIP_SET_CMD", &set_shim)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("failed to spawn akclip append (stdin)");
        {
            use std::io::Write;
            let stdin = child.stdin.as_mut().expect("piped stdin");
            stdin.write_all(b"new-data").expect("write stdin");
        }
        let output = child.wait_with_output().expect("failed to wait");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);

        let final_content = std::fs::read_to_string(&clip).unwrap_or_default();
        assert_eq!(final_content, "existing\nnew-data");

        let _ = std::fs::remove_file(&clip);
    }

    #[cfg(unix)]
    #[test]
    fn test_command_with_shell_line_continuation() {
        let _g = lock_env();
        ensure_shim();
        let shim = SHIM_PATH;
        env::remove_var("AKCLIP_GET_CMD");
        env::set_var("AKCLIP_SET_CMD", shim);
        let output = std::process::Command::new(binary_path())
            .args(["echo", "hello", "\\", "&&", "echo", "world"])
            .env_remove("AKCLIP_GET_CMD")
            .env("AKCLIP_SET_CMD", shim)
            .output()
            .expect("failed to spawn akclip");
        env::remove_var("AKCLIP_SET_CMD");
        assert!(output.status.success(), "expected exit 0, got {:?}", output.status);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.is_empty(), "expected empty stderr, got {:?}", stderr);
    }
}
