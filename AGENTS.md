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

The workflows are **language-aware** (Rust / Go / Node / Python) and **configurable** via Forgejo repo variables (Settings → Actions → Variables). See [Configuration](#configuration-via-repo-variables) below.

### Level 3 — Issues (`.forgejo/workflows/level3-issues.yml`)
Triggers on `issues: [opened, edited, labeled, unlabeled]` and `push.branches: ['<ISSUE_PREFIX>*']`.

- **label_check** — only the issues with a `bug` or `enhancement` label are eligible for auto-fix. Returns `relevant=true|false`.
- **triage** — runs only when `label_check.relevant=true`. Sends issue title + body + all comments to Ollama. Expects `{action: fix|comment|skip, branch_name, reason}`.
- **comment** — posts acknowledgement when action is `comment`.
- **skip-notify** — when action is `skip`, posts a comment on the issue with the AI's `reason` so the user understands why nothing happened.
- **create-fix-branch** — when action is `fix`: creates `<ISSUE_PREFIX>N` branched off `<DEVOPS_BRANCH>`, sends full issue + codebase context payload (built by `_helpers.py ctx`) to Ollama, applies the AI's `changes` via `_helpers.py apply`. Supports one follow-up round-trip if Ollama asks for more files via `request_files`. Commits with the configured skip marker and pushes.
- **build-iterate** — runs on push to `<ISSUE_PREFIX>*` branches: build + test, AI-fix retry loop (3 attempts) on failure.
- **create-pr** — opens `<ISSUE_PREFIX>N → <DEVOPS_BRANCH>` PR (idempotent).

### Level 2 — Devops (`.forgejo/workflows/level2-devops.yml`)
Triggers on `push.branches: ['<DEVOPS_BRANCH>']`.

- **detect / build-iterate** — language-aware build + test, 3-attempt AI-fix loop.
- **create-pr** — opens `<DEVOPS_BRANCH> → <MAIN_BRANCH>` PR.
- **close-merged-issue** — scans commits on this branch for `Fixes #N` / `Closes #N` markers, comments + closes each referenced issue.

### Level 1 — Main (`.forgejo/workflows/level1-main.yml`)
Triggers on `push.branches: ['<MAIN_BRANCH>']`.

- **detect** — single source of truth for language / binary name / version. All other jobs depend on it.
- **build-iterate** — skipped if latest commit has the skip marker (avoids redundant builds on bump commits). Otherwise: build + test, 3-attempt AI-fix loop.
- **release** — needs successful build. **Bumps the version file first, commits + pushes with the skip marker, then cuts the release on the new commit.** Tag format: `v<version>` (e.g. `v0.0.37`), not commit SHA.
- **bottles** — needs release. Builds precompiled Linux bottles for `x86_64` (native) and `arm64` (cross-compiled via `gcc-aarch64-linux-gnu`), uploads them as release assets. Only runs for languages with a single binary artifact (Rust, Go).
- **formula-update** — needs release + bottles. Renders `Formula/<bin>.rb` with explicit `root_url` and per-platform sha256s, commits in-repo with the skip marker, optionally syncs to an external tap repo (`vars.BREW_TAP_REPO`).
- **tidy** — needs release + bottles. Deletes orphaned `<ISSUE_PREFIX>*` branches (issue closed, no open PR). Toggles `stale` label on `bug`/`enhancement` issues older than 30 days.

### Shared helper — `.forgejo/workflows/_helpers.py`
Python utility used by all three workflows. Subcommands:
- `parse <resp.json>` — unwraps Ollama `{"response": "..."}` envelope, strips `\`\`\`json` fences, finds balanced JSON.
- `apply <resp.json>` — applies `{"changes": [...]}` to disk; reports `request_files` on stderr if the model asked for more context.
- `ctx [root]` — emits codebase context payload: file tree + inlined small files (under 8 KB by default). Large files listed by path for follow-up `request_files`.
- `ctx [root]` — emits codebase context payload: file tree + inlined small files (under 8 KB by default). Large files listed by path for follow-up `request_files`.

### Recursion guard
The `[release-bot-skip]` marker on commit messages causes:
- `build-iterate` in level 1 to skip entirely.
- `release` in level 1 to skip entirely.

So when level 1's release job pushes the bump commit, the resulting CI run is a no-op for that workflow.

## Configuration via repo variables

All knobs are Forgejo repo variables (Settings → Actions → Variables). Every variable has a sensible default baked into the workflow, so the pipeline runs out-of-the-box with zero configuration.

| Variable | Default | Purpose |
|---|---|---|
| `OLLAMA_BASE_URL` | `https://ollama.akinus21.com/api/generate` | Ollama `/api/generate` endpoint |
| `OLLAMA_MODEL` | `minimax-m2.7:cloud` | Model name |
| `BOT_NAME` | `devops-bot` | Git committer name for bot commits |
| `BOT_EMAIL` | `devops-bot@akinus21.com` | Git committer email |
| `SKIP_MARKER` | `[release-bot-skip]` | Commit message marker that suppresses release/build-iterate (hardcoded; not configurable) |
| `MAIN_BRANCH` | `main` | Production / release branch (templated at install time; not changeable post-install) |
| `DEVOPS_BRANCH` | `devops` | Staging branch (templated at install time) |
| `ISSUE_BRANCH_PREFIX` | `issue-` | Prefix for AI-generated issue branches (templated at install time) |
| `BREW_TAP_ENABLED` | `false` | Enable formula + bottle updates |
| `BREW_TAP_REPO` | _(empty)_ | `owner/name` of your Homebrew tap |
| `BREW_TAP_BRANCH` | `main` | Tap branch |
| `SOURCE_BIN_NAME` | _(auto)_ | Override the auto-detected binary name |

## Reusing the pipeline on another project

The four files plus `install.sh` make the pipeline plug-and-play:

```bash
# Install into an existing local repo
./install.sh /path/to/another-project

# Install into a remote repo (will clone, copy files, commit, push)
./install.sh git@forge.akinus21.com:owner/another-project.git

# Optionally write a Homebrew formula stub
WITH_FORMULA=1 ./install.sh /path/to/another-project

# Customize branch names
DEV_BRANCH=staging MAIN_BRANCH=production ./install.sh /path/to/another-project
```

The installer:
1. Clones (or uses existing) the target repo.
2. Creates `<DEVOPS_BRANCH>` if missing.
3. Copies `.forgejo/workflows/{level1-main,level2-devops,level3-issues,_helpers}.{yml,py}`.
4. Optionally writes a `Formula/<name>.rb` stub (with `WITH_FORMULA=1`).
5. Commits and pushes to `<DEVOPS_BRANCH>`.

After install, configure repo variables and the secret `FORGEJO_TOKEN` in the target repo's Forgejo UI.

### Language support

The workflows auto-detect Rust, Go, Node, and Python from the presence of `Cargo.toml`, `go.mod`, `package.json`, `pyproject.toml` / `setup.py`. For other languages the build steps log a "no build configured" message and skip — add support by extending the `case` statements in `level1-main.yml` (and the matching steps in level2 / level3).

The version-source dispatch reads from:
- Rust: `Cargo.toml`
- Node: `package.json`
- Python: `pyproject.toml`
- Go / other: skipped (no version bump)

Binary name is auto-detected from the same sources.

## Key Files & Directories
```
akclip/
├── Cargo.toml                # Crate metadata, version, dependencies
├── README.md                 # User documentation
├── AGENTS.md                 # This file – agent instructions
├── install.sh                # Installer for reusing the pipeline on other repos
├── .gitignore                # Excludes /target, *.log, scratch files
├── .forgejo/                 # CI/CD workflows (3-level architecture)
│   └── workflows/
│       ├── level1-main.yml       # Level 1: build, release (bump+cut), bottles, formula, tidy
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
(triggered another CI run)
test: verify AGit tap sync fix

## Known Limitations

### External tap sync requires manual intervention

The `formula-update` job includes an optional tap sync that attempts to
update the Homebrew tap repo (`vars.BREW_TAP_REPO`). The push to the tap
repo (whether direct `git push` or AGit `HEAD:refs/for/<branch>/<topic>`)
fails because Forgejo Actions runs all pushes as the `forgejo-actions`
pseudo-user, which:

- Is **not** in the tap repo's collaborators list (so direct `git push`
  returns `pre-receive hook declined`)
- Is **not** authorized to run the `proc-receive` hook (so AGit returns
  `fail to run proc-receive hook`)

**Workarounds:**
1. **Disable tap sync** by setting `BREW_TAP_ENABLED=false`. The in-repo
   `Formula/<bin>.rb` is still auto-updated; the tap must be synced
   manually by a tap maintainer.
2. **Add `forgejo-actions` as a collaborator to the tap repo** with
   write access. This requires admin access to the tap repo. Note that
   this only works for direct `git push`, not AGit.
3. **Run a separate workflow on the tap repo** that polls the akclip
   release API and pulls new releases in. Not implemented yet.
4. **Use a deploy key + SSH** instead of HTTPS token. Not implemented yet.

The workflow step is wrapped in `continue-on-error: true` so a tap push
failure doesn't break the pipeline.

(triggering tap sync test)

(verify TAP_TOKEN sync works)
