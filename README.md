# AKClip

A lightweight, cross-platform command-line tool for reading from and writing to the system clipboard.

## Description

**AKClip** is a fast, minimal clipboard utility that provides a simple interface to interact with your system's clipboard directly from the terminal. It supports reading clipboard contents and writing text to the clipboard across macOS, Linux, and Windows.

### Features

- **Cross-platform support**: Works on macOS, Linux, and Windows
- **Simple CLI interface**: Easy-to-use `get` and `set` commands
- **Zero dependencies at runtime**: Single binary distribution
- **Fast and efficient**: Built in Rust for performance and safety

## Installation

### macOS / Linux

#### Homebrew (Recommended)

```bash
# Add the tap
brew tap Akinus21/homebrew-tap

# Install akclip
brew install akclip
```

#### From Source

```bash
# Clone the repository
git clone https://github.com/Akinus21/akclip.git
cd akclip

# Build release
cargo build --release

# The binary will be at target/release/akclip
```

### Windows

#### From Release

Download the pre-built binary from the [Releases page](https://github.com/Akinus21/akclip/releases) and add it to your PATH.

#### From Source

```powershell
# Clone the repository
git clone https://github.com/Akinus21/akclip.git
cd akclip

# Build release
cargo build --release
```

## Usage

AKClip provides two primary commands: `get` to read clipboard contents and `set` to write text to the clipboard.

### Get Clipboard Contents

Read the current clipboard content and output to stdout:

```bash
akclip get
```

**Example:**
```bash
$ akclip get
Hello, World!
```

### Set Clipboard Contents

Write text to the clipboard:

```bash
akclip set <content>
```

**Example:**
```bash
$ akclip set "Hello, World!"
Clipboard set successfully
```

### Command-Line Options

| Command | Description |
|---------|-------------|
| `akclip get` | Read and output clipboard contents |
| `akclip set <text>` | Write `<text>` to the clipboard |
| `akclip help` | Display help information |

## Platform-Specific Details

### macOS

AKClip uses the native `pbcopy` and `pbpaste` commands under the hood for optimal performance and integration with the macOS clipboard system.

### Linux

AKClip supports `xclip` or `wl-copy` (Wayland) for clipboard operations. Ensure one of these tools is installed on your system.

### Windows

AKClip uses PowerShell commands for clipboard operations on Windows systems.

## Configuration

### Environment Variables

AKClip respects the following environment variables for customization:

| Variable | Description |
|----------|-------------|
| `AKCLIP_GET_CMD` | Custom command for getting clipboard content |
| `AKCLIP_SET_CMD` | Custom command for setting clipboard content |

## Troubleshooting

### "Clipboard is empty" error on Linux

Ensure you have `xclip` or `wl-copy` installed:

```bash
# For xclip (X11)
sudo apt install xclip    # Debian/Ubuntu
sudo dnf install xclip    # Fedora

# For wl-copy (Wayland)
sudo apt install wl-copy  # Debian/Ubuntu
sudo dnf install wl-copy  # Fedora
```

### Build errors

Make sure you have Rust installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then retry the build:

```bash
cargo build --release
```

## Development

### Building from Source

```bash
# Clone the repository
git clone https://github.com/Akinus21/akclip.git
cd akclip

# Build in debug mode
cargo build

# Run tests
cargo test

# Build release binary
cargo build --release
```

### Code Format

```bash
cargo fmt
```

### Linting

```bash
cargo clippy -- -D warnings
```

## License

MIT License

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
