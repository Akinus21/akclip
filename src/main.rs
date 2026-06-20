use std::env;
use std::process::exit;
use std::error::Error;
use arboard::Clipboard;

pub struct ClipboardManager {
    clipboard: Clipboard,
}

impl ClipboardManager {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let clipboard = Clipboard::new().map_err(|e| format!("Failed to initialize clipboard: {}", e))?;
        Ok(ClipboardManager { clipboard })
    }

    pub fn get_content(&mut self) -> Result<String, Box<dyn Error>> {
        let content = self.clipboard.get_text().map_err(|e| format!("Failed to get clipboard content: {}", e))?;
        Ok(content)
    }

    pub fn set_content(&mut self, content: &str) -> Result<(), Box<dyn Error>> {
        self.clipboard.set_text(content).map_err(|e| format!("Failed to set clipboard content: {}", e))?;
        Ok(())
    }
}

fn get_clipboard_content() -> Result<String, Box<dyn Error>> {
    let mut manager = ClipboardManager::new()?;
    manager.get_content()
}

fn set_clipboard_content(content: &str) -> Result<(), Box<dyn Error>> {
    let mut manager = ClipboardManager::new()?;
    manager.set_content(content)
}

fn read_env_var(name: &str) -> Option<String> {
    env::var(name).ok()
}

fn print_help() {
    println!(r#"AKClip - A lightweight cross-platform clipboard utility

Usage:
    akclip [OPTIONS] <command> [arguments]

Commands:
    get              Read and output clipboard contents to stdout
    set <content>    Write text to the clipboard
    help             Display this help message

Options:
    -h, --help       Show this help message
    -v, --version    Show version information

Description:
    AKClip is a fast, minimal clipboard utility that provides a simple
    interface to interact with your system's clipboard directly from
    the terminal. It supports reading clipboard contents and writing
    text to the clipboard across macOS, Linux, and Windows.

Examples:
    # Read clipboard contents
    akclip get

    # Write text to clipboard
    akclip set "Hello, World!"

    # Read clipboard and pipe to another command
    akclip get | grep "something"

    # Write file contents to clipboard
    akclip set "$(cat file.txt)"

    # Display help
    akclip -h
    akclip --help
    akclip help

Environment Variables:
    AKCLIP_GET_CMD   Custom command for getting clipboard content
    AKCLIP_SET_CMD   Custom command for setting clipboard content

Platform-Specific Details:
    macOS: Uses native pbpaste and pbcopy commands
    Linux: Supports xclip or wl-copy (Wayland)
    Windows: Uses PowerShell commands for clipboard operations

For more information, visit: https://github.com/Akinus21/akclip
"#);
}

fn print_version() {
    println!("akclip version {}", env!("CARGO_PKG_VERSION"));
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        print_help();
        exit(1);
    }

    let command = &args[1];

    match command.as_str() {
        "help" | "-h" | "--help" => {
            print_help();
        }
        "version" | "-v" | "--version" => {
            print_version();
        }
        "get" => {
            match get_clipboard_content() {
                Ok(content) => println!("{}", content),
                Err(e) => {
                    eprintln!("Error reading clipboard: {}", e);
                    exit(1);
                }
            }
        }
        "set" => {
            if args.len() < 3 {
                eprintln!("Usage: akclip set <content>");
                exit(1);
            }
            let content = &args[2];
            match set_clipboard_content(content) {
                Ok(()) => println!("Clipboard set successfully"),
                Err(e) => {
                    eprintln!("Error setting clipboard: {}", e);
                    exit(1);
                }
            }
        }
        _ => {
            eprintln!("Unknown command: {}. Use 'get' or 'set'", command);
            exit(1);
        }
    }
}
