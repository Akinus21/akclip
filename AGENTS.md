# AKClip – Rust Clipboard Utility – Agent Instructions

## Overview
**AKClip** is a lightweight, cross‑platform command‑line tool for reading from and writing to the system clipboard.  
It provides a single binary (`akclip`) that can be installed via Homebrew, Docker, or directly from the compiled release.

## Project Purpose
- **Read** the current clipboard contents and output to stdout.  
- **Write** text supplied via stdin (or a file) to the clipboard.  
- Support macOS, Linux, and Windows (via platform‑specific commands or APIs).  

## Architecture
- **Platform modules** (`src/clipboard/*.rs`) implement `get_clipboard` and `set_clipboard` using native tools (`pbpaste/pbcopy` on macOS, `xclip`/`wl-copy` on Linux, `powershell` on Windows).  
- **CLI entry point** (`src/main.rs`) parses command‑line arguments, selects the appropriate platform module via `#[cfg]`, and forwards data.  
- **Configuration** (e.g., custom clipboard commands) can be overridden via environment variables.

## CI/CD Pipeline — 3-Level Architecture

The pipeline is split across three workflow files, each scoped to one branch layer. Push events route to the right workflow by branch filter; no runtime branch-type detection.

### Level 3 — Issues (`.forgejo/workflows/level3-issues.yml`)
Triggers on `issues: [opened, edited]` and `push.branches: ['issue-*']`.

- **label_check** — only the issues with a `bug` or `enhancement` label are eligible for auto-fix. Returns `relevant=true|false`.
- **triage** — runs only when `label_check.relevant=true`. Sends issue title + body + all comments to Ollama. Expects `{action: fix|comment|skip, branch_name}`.
- **comment** — posts acknowledgement when action is `comment`.
- **create-fix-branch** — when action is `fix`: creates `issue-N` branched off `devops`, sends full issue + codebase context payload (built by `_helpers.py ctx`) to Ollama, applies the AI's `changes` via `_helpers.py apply`. Supports one follow-up round-trip if Ollama asks for more files via `request_files`. Commits with `[release-bot-skip]` and pushes.
- **build-iterate** — runs on push to `issue-*` branches: build + test, AI-fix retry loop (3 attempts) on failure.
- **create-pr** — opens `issue-N → devops` PR (idempotent).

Issue events listened for: `opened`, `edited`, `labeled`, `unlabeled`. Adding/removing a `bug` or `enhancement` label re-runs triage.

### Level 2 — Devops (`.forgejo/workflows/level2-devops.yml`)
Triggers on `push.branches: ['devops']`.

- **build-iterate** — same shape: build + test, 3-attempt AI-fix loop.
- **create-pr** — opens `devops → main` PR.
- **close-merged-issue** — scans commits on this branch for `Fixes #N` / `Closes #N` markers, comments + closes each referenced issue.

### Level 1 — Main (`.forgejo/workflows/level1-main.yml`)
Triggers on `push.branches: ['main']`.

- **build-iterate** — skipped if latest commit has `[release-bot-skip]` (avoids redundant builds on bump commits). Otherwise: build + test, 3-attempt AI-fix loop.
- **release** — needs successful build. **Bumps `Cargo.toml` first, commits + pushes with `[release-bot-skip]`, then cuts the release on the new commit.** This prevents the recursive loop where bump pushes used to trigger another release. Tag format: `v<version>` (e.g. `v0.0.37`), not commit SHA. Homebrew formula updated in the same job, gated by `vars.BREW_TAP_ENABLED == 'true'`.
- **tidy** — needs successful release. Deletes orphaned `issue-*` branches (issue closed, no open PR). Toggles `stale` label on `bug`/`enhancement` issues older than 30 days.

### Shared helper — `.forgejo/workflows/_helpers.py`
Python utility used by all three workflows. Subcommands:
- `parse <resp.json>` — unwraps Ollama `{"response": "..."}` envelope, strips `\`\`\`json` fences, finds balanced JSON.
- `apply <resp.json>` — applies `{"changes": [...]}` to disk; reports `request_files` on stderr if the model asked for more context.
- `ctx [root]` — emits codebase context payload: file tree + inlined small files (under 8 KB by default). Large files listed by path for follow-up `request_files`.

### Recursion guard
The `[release-bot-skip]` marker on commit messages causes:
- `build-iterate` in level 1 to skip entirely.
- `release` in level 1 to skip entirely.

So when level 1's release job pushes the bump commit, the resulting CI run is a no-op for that workflow.

## Key Files & Directories
```
akclip/
├── Cargo.toml                # Crate metadata, version, dependencies
├── README.md                 # User documentation
├── AGENTS.md                 # This file – agent instructions
├── .gitignore                # Excludes /target, *.log, scratch files
├── .forgejo/                 # CI/CD workflows (3-level architecture)
│   └── workflows/
│       ├── level1-main.yml       # Level 1: build, release (bump+cut), tidy
│       ├── level2-devops.yml     # Level 2: build, PR to main, close-merged-issue
│       ├── level3-issues.yml     # Level 3: triage, auto-fix, build, PR to devops
│       └── _helpers.py           # Shared Python helper (parse/apply/ctx)
├── Formula/                  # Homebrew formula (auto-updated by level1-main.yml, in-repo)
└── src/
    ├── main.rs               # CLI entry point
    └── clipboard/
        ├── mod.rs            # Public interface
        ├── macos.rs          # macOS implementation
        ├── linux.rs          # Linux implementation
        └── windows.rs        # Windows implementation
```

## Build System
- **Language:** Rust  
- **Build command:** `cargo build --release`  
- **Binary name:** `akclip`  
- **Binary location after build:** `target/release/akclip`  
- **Version source:** `Cargo.toml` (update the `version = "x.y.z"` field for releases)

### Local Build (for debugging)
```bash
cd /home/akinus/dockge-stacks/dev-stack/projects/akclip
cargo build --release
./target/release/akclip --help
```

> **NOTE:** Do **not** install Rust on the host machine for normal development. CI runs the build automatically. Use the local build only for quick sanity checks.

## CI / Webhook Integration
- **GitHub Actions** runs on every push, executing the build command above.
- **Webhook endpoint:** `https://webhook.akinus21.com/webhook/akclip-build`
- **Webhook secret:** `4d82982b0a0010a706a40cf272f49c9ddfee93162a2c4b714eebc6ded10038f5`
- The CI pipeline posts build status and artifacts to the webhook for downstream deployment (e.g., Homebrew tap update).

## Homebrew Distribution
- **Tap repo:** `akinus/homebrew-akinus21-forge` — that's where users actually install from. Level 1's `release` job pushes the rendered formula to this repo (gated by `vars.BREW_TAP_ENABLED == 'true'` AND `vars.TAP_REPO` being set). If `TAP_REPO` is unset, only the in-repo `Formula/akclip.rb` is updated.
- The in-repo `Formula/akclip.rb` is also regenerated each release for symmetry / single-source-of-truth.
- Users install via:
  ```bash
  brew tap akinus/forgejo https://forge.akinus21.com/akinus/homebrew-akinus21-forge.git
  brew install akinus/forgejo/akclip
  ```

## Git Push Workflow
The `gh` CLI is not authenticated in the CI environment, so use SSH directly with the provided key.

```bash
cd /home/akinus/dockge-stacks/dev-stack/projects/akclip
git add -A
git commit -m "<description>"
GIT_SSH_COMMAND="ssh -i /home/akinus/.ssh/github -o StrictHostKeyChecking=no" \
git push origin main
```

**Always push** after verifying changes; the CI will automatically run the build and webhook steps.

## Secrets & Configuration Management
- **SSH key** for Git operations: `/home/akinus/.ssh/github`
- **Project‑specific secrets** (e.g., API tokens for the webhook) are stored in:
  ```
  /home/akinus/dockge-stacks/dev-stack/.secrets
  ```
  The repository contains a symlink `.secrets` pointing to that location. Do **not** commit real secrets; rely on the symlink.

## Documentation Updates
Whenever you add features, change CLI flags, or modify platform behavior:

1. **Update `README.md`** with:
   - New command‑line options.
   - Example usage for each OS.
   - Installation instructions (Cargo, Homebrew, Docker).
2. **Add or adjust** any relevant comments in `src/clipboard/*.rs` to keep the code self‑documenting.
3. **Run `cargo doc --open`** locally to verify generated docs (optional).

## Conventions & Best Practices
- **Error handling:** Return `Result<(), String>` from clipboard functions; propagate errors to the CLI with clear messages.
- **Logging:** Use `eprintln!` for user‑visible errors; avoid noisy debug prints in release builds.
- **Testing:** Add unit tests under `src/clipboard/tests.rs` using `#[cfg(test)]`. CI runs `cargo test --release`.
- **Formatting:** Run `cargo fmt` before committing.
- **Linting:** Enforce `cargo clippy` warnings as errors in CI (`cargo clippy -- -D warnings`).

---

*End of AGENTS.md*