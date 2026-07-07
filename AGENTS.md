# Pipeline Orchestration

opencode is the CI/CD orchestrator. The workflow YAML is a thin bootstrap that runs this script; opencode does everything else.

## Repo-Specific Instructions

**READ THIS FILE FIRST** after checking out the code. This file may contain overrides or additions specific to this repo.

---

## Triggers

- **Push** to `main`, `devops`, or `issue-*`
- **Issues** with `bug` or `enhancement` label (opened or labeled)
- **@forgejo-actions** mention in issue/PR comments

---

## Step 1: Read AGENTS.md

After checking out the code, READ THIS FILE. If it contains custom instructions, follow them.

---

## Step 2: Detect Language

Set these variables based on what files exist:
- Rust: `Cargo.toml` → `LANG=rust`, `BIN=name from Cargo.toml`, `VF=Cargo.toml`
- Go: `go.mod` → `LANG=go`, `BIN=module name`, `VF=go.mod`
- Node: `package.json` → `LANG=node`, `BIN=name from package.json`, `VF=package.json`
- Python: `pyproject.toml` → `LANG=python`, `BIN=name`, `VF=pyproject.toml`
- Other: → `LANG=other`, `BIN=unknown`, `VF=`

---

## Stay within the detected language

Once LANG is detected in Step 2, do not attempt build commands for other
languages as a fallback (e.g. do not try `go build` on a Rust project).
If a build step fails for the detected language, troubleshoot within that
language's toolchain — don't guess across languages.

## Step 3: Build + Test

Run the appropriate command:
- Rust: `cargo build --release && cargo test --release`
- Go: `go build ./... && go test ./...`
- Node: `npm ci && npm test`
- Python: `pip install -e . -q && python -m pytest`
- Other: `echo "No build configured"`

**If build fails:** Run opencode to fix (up to 3 times):
opencode run "Fix the build error in /tmp/build.log. Read the source code, make the minimal fix, run the build again."
After each fix, commit: `git add -A && git commit -m "fix(ci): iteration N"`

Never write a plausible-looking placeholder value (an ID, a UUID, a made-up
hash) into any file when the real value isn't available yet. If a required
value can't be computed, stop and report the error rather than substituting
something that merely looks correct.

---

## Step 4: Branch-Specific Action

### Issue with bug/enhancement label
1. `git checkout -b issue-N devops`
2. Run opencode to implement the fix
3. Verify build+test pass
4. `git push -u origin issue-N`
5. Create PR to devops via API
6. Exit 0

### Push to main
1. If commit has `[issue]` tag: skip to tidy (came from issue fix)
2. **BEFORE BUMPING VERSION** find the highest numbered tag that already exists. You will increment that number by 1, and that becomes the new version. Use that version number anywhere a new version must be recorded. 
3. **Bump version by exactly 1** (e.g. 0.0.92 → 0.0.93):
   - Read current version from VF
   - Parse MAJOR.MINOR.PATCH
   - NEW_VERSION="${MAJOR}.${MINOR}.$((PATCH + 1))"
   - Update VF with new version
   - `git add -A && git commit -m "chore: bump version to $NEW_VERSION"`
   - `git tag "v$NEW_VERSION"`
4. Build release artifact
5. `git log --oneline -30 > /tmp/notes.txt`
6. Create release via API (tag vN, body from notes.txt)
7. Upload artifact to release
8. If rust/go AND BREW_TAP_ENABLED=true: build bottles (x86_64 + arm64), pack, shasum, upload
9. If BREW_TAP_ENABLED=true: update Formula/ with new version + shas, push to tap repo
10. Run tidy
11. Exit 0

### Push to devops with `[issue]`
1. Build+test must pass
2. Create PR to main via API
3. Run tidy
4. Exit 0

### Push to devops without `[issue]` (trusted)
1. Build+test must pass
2. Fetch main: `git fetch origin main`
3. Merge: `git checkout main && git merge --no-ff origin/devops && git push origin main`
4. (Main pipeline fires automatically for release)
5. Run tidy
6. Exit 0

### @forgejo-actions mention
1. Parse command from comment body
2. Execute the requested action
3. Post reply comment
4. Exit 0

---

## Git Setup (REQUIRED before any git operation)

```bash
git config --global user.email "$BOT_EMAIL"
git config --global user.name "$BOT_NAME"
```

When pushing with SSH:
```bash
export GIT_SSH_COMMAND="ssh -i /home/akinus/.ssh/github -o StrictHostKeyChecking=no"
```

---

## API Reference

Base: `$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY`
Auth: `-H "Authorization: token $GITHUB_TOKEN"`

| Action | Command |
|--------|---------|
| Create release | `POST /releases` with `{"tag_name":"vN","name":"vN","body":"..."}` |
| Upload asset | `POST /releases/tags/vN/assets?name=FILENAME` with binary body |
| Create PR | `POST /pulls` with `{"head":"SRC","base":"DST","title":"..."}` |
| Delete branch | `DELETE /branches/NAME` |
| Post comment | `POST /issues/N/comments` with `{"body":"..."}` |

---

## Bottle Building (rust/go only, when BREW_TAP_ENABLED=true)

1. Build: `cargo build --release --target x86_64-unknown-linux-gnu` (and arm64)
2. Create dir: `mkdir -p /tmp/bottles/$NAME/$VERSION/bin`
3. Copy binary to that dir
4. Pack: `tar czf /tmp/NAME-VERSION.x86_64.bottle.tar.gz -C /tmp/bottles/NAME/VERSION .`
5. **Compute real shasums and capture them into variables — do not skip this
   step or leave it as a bare `shasum` call with nothing done with the
   output:**
```bash
   X86_64_SHA=$(shasum -a 256 /tmp/NAME-VERSION.x86_64.bottle.tar.gz | cut -d' ' -f1)
   ARM64_SHA=$(shasum -a 256 /tmp/NAME-VERSION.arm64.bottle.tar.gz | cut -d' ' -f1)
```
   Each must be exactly 64 lowercase hex characters (`[0-9a-f]{64}`). If
   either variable doesn't match that pattern after computing it, stop —
   do not proceed to the formula-update step with a bad value.
6. Upload to release assets

---

## Homebrew Formula (when BREW_TAP_ENABLED=true)

1. Clone tap repo: `git clone https://$TAP_TOKEN@forge.akinus21.com/$BREW_TAP_REPO.git /tmp/tap`
2. Update the formula file (`Formula/*.rb`) with the new version and the
   **real** bottle shasums computed in the Bottle Building step. The sha256
   fields in the `bottle do` block must be actual output of `shasum -a 256`
   — 64 lowercase hex characters, no dashes, no release/asset IDs, no
   placeholders of any kind. A field in this format is WRONG and must never
   be written:
sha256 cellar: :any_skip_relocation, x86_64_linux: "db677f38-84d8-4ecb-9113-bddf52ed83b8"
   That's a UUID, not a hash — Homebrew will reject it with "Invalid sha256
   hash" (with nothing shown after the colon, since it isn't parseable as a
   digest at all). Use exact, targeted substitution against the known
   formula structure:
```bash
   FORMULA_PATH=$(ls Formula/*.rb | head -1)

   sed -i "s/^  version \".*\"/  version \"$VERSION\"/" "$FORMULA_PATH"
   sed -i "s|^  url \".*\"|  url \"https://forge.akinus21.com/$GITHUB_REPOSITORY/releases/download/v$VERSION/$BIN-v$VERSION\"|" "$FORMULA_PATH"

   SOURCE_SHA=$(curl -sL "https://forge.akinus21.com/$GITHUB_REPOSITORY/releases/download/v$VERSION/$BIN-v$VERSION" | shasum -a 256 | cut -d' ' -f1)
   sed -i "s/^  sha256 \"[^\"]*\"/  sha256 \"$SOURCE_SHA\"/" "$FORMULA_PATH"

   sed -i "s/x86_64_linux: \"[^\"]*\"/x86_64_linux: \"$X86_64_SHA\"/" "$FORMULA_PATH"
   sed -i "s/arm64_linux:  \"[^\"]*\"/arm64_linux:  \"$ARM64_SHA\"/" "$FORMULA_PATH"
```
   Note the formula's actual whitespace matters for the sed pattern to
   match (e.g. two spaces after `arm64_linux:` in some formulas, one
   elsewhere) — check the target file's real formatting before assuming
   the pattern above matches verbatim.
3. Commit and push: `git push https://$TAP_TOKEN@forge.akinus21.com/$BREW_TAP_REPO.git main`

### Homebrew Formula Example (with bottle block):
```ruby
class Akclip < Formula
  desc "Command-line utility"
  homepage "https://forge.akinus21.com/akinus/akclip"
  url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.95/akclip-v0.0.95"
  version "0.0.95"
  sha256 "b03cd898c521b5218a993de3f7b9199682c941ab41683ed20dfa87113e1075bc"
  license "MIT"
  bottle do
    root_url "https://forge.akinus21.com/akinus/akclip/releases/download/v0.0.95"
    sha256 cellar: :any_skip_relocation, x86_64_linux: "<64-char hex sha256 of the x86_64 bottle tarball>"
    sha256 cellar: :any_skip_relocation, arm64_linux:  "<64-char hex sha256 of the arm64 bottle tarball>"
  end
  def install
    bin.install "akclip"
  end
  test do
    assert_match version.to_s, shell_output("#{bin}/akclip --version")
  end
end
```

---

## Before moving to the tidy step, run through this checklist:
1. Language detected and maintained throughout the build
2. Code compiled correctly
3. All unit tests passed
4. Scanned highest tag or found highest version existing release, and bumped that version number by 1 to use for this build's version number
5. Bottles built correctly (if applicable)
6. SHA's for brew formula download targets are correctly calculated and used for the homebrew formula (if applicable)
7. Homebrew formula in the BREW_TAP_REPO has been updated and is formatted correctly (if applicable)
8. Versioning file (ie: rust versioning file = Cargo.toml) has been updated to the new version.
9. All changes are committed and pushed to the originating branch.
10. PRs are created (if applicable)

## Tidy

- Delete orphaned issue branches whose issues are closed
- Mark stale bug/enhancement issues (no activity in 30 days)
- If program is a rust program, ensure that the version in Cargo.toml was incremented by +1 from when the run started. This is important to prevent new releases from being stifled because one with the same version number already exists.

---

## Devops Loop

The **Devops Loop** is the iterative process between me (opencode) and the Forgejo CI workflow:

1. **Issue created** with `bug` or `enhancement` label → CI sends issue details to me
2. **I fix the code** → push to `devops` branch with `fix(ci):` message
3. **Verify job runs** on `devops` → build + test only (no release)
4. If **fails** → reports to me → I fix again → push to `devops` → loop until success
5. If **succeeds** → I push to `main` → orchestrate job runs (full release pipeline)

### Branch Purposes
- **`devops`** = development branch for the Devops Loop. Verify job runs here. ALWAYS has working code during loop.
- **`main`** = production branch. Orchestrate job runs here. ALWAYS has working code. Bump version, create release, bottles, update homebrew.
- **`issue-*`** branches = obsolete. Deleted when their issues close.

### Workflow Jobs
- **`verify`** (devops branch): Build + test, report to opencode. No release.
- **`orchestrate`** (main branch): Full CI/CD - build, test, bump version, release, bottles, homebrew.
- **`handle-issue`** (bug/enhancement issues): Send issue details to opencode to start loop.

## Session Context (Persists Across Sessions)

### Architecture
This is a **persistent agent** CI orchestration setup. The architecture is two-layer:
1. **Forgejo workflow**: Thin bootstrap - runs jobs (verify, orchestrate, handle-issue), reports results to opencode via `report-to-opencode.sh` and `send-to-opencode.sh`.
2. **opencode (me)**: Receives CI reports, fixes code, pushes back to devops, merges to main when ready.

### Communication
- **Forgejo API base**: `https://forge.akinus21.com/api/v1/repos/akinus/akclip`
- **Auth token**: `4ff9cdc1f2fa47461a7b1a5484a27ffb0028f8b4` (FORGEJOBOT_TOKEN from `~/.env`)
- **Opencode session**: `Forgejo Pipeline: akclip` (persistent session for all CI ↔ opencode communication)

### Project Details
- **Repo**: `akinus/akclip` on forge.akinus21.com
- **Language**: Rust (Cargo.toml at root)
- **Binary**: `akclip` — lightweight cross-platform clipboard utility
- **Branches**: main (production), devops (development/verify)
- **BREW_TAP_ENABLED**: true (Homebrew bottles and formula updates enabled)

### Workflow Triggers
- Push to `devops` → runs `verify` job
- Push to `main` → runs `orchestrate` job
- Issues with `bug` or `enhancement` label → runs `handle-issue` job (starts Devops Loop)

## Exit Codes

- `0` = success
- `1` = unrecoverable / AI-fix exhausted