# Pipeline Orchestration (opencode)

opencode is the orchestrator. The workflow YAML is a thin bootstrap that passes context; opencode does everything else.

## Trigger

- **Push** to `main`, `devops`, or `issue-*`
- **Issues** with `bug` or `enhancement` label (opened or labeled)

## What opencode Does

### 1. Detect Language

Check for `Cargo.toml` (rust), `go.mod` (go), `package.json` (node), `pyproject.toml`/`setup.py` (python). Set `LANG`, `BIN`, `VERSION`.

### 2. Build + Test (with AI-fix on failure)

Run build, save output to `/tmp/build.log`:
- rust: `cargo build --release && cargo test --release`
- go: `go build ./... && go test ./...`
- node: `npm ci && npm test`
- python: `pip install -e . -q && python -m pytest`
- other: `echo "No build configured"`

If build fails, run opencode to fix (up to 3 iterations):
```
opencode run "Fix the build error in /tmp/build.log. Read the source code, make the minimal fix, run the build again to confirm."
```

Commit each fix: `git add -A && git commit -m "fix(ci): AI build-fix iteration N"`

### 3. Branch-Specific Action

**If issue with bug/enhancement label:**
1. `git checkout -b issue-N devops`
2. Implement the fix for the issue
3. Verify build+test pass (use AI-fix loop if needed)
4. `git push -u origin issue-N`
5. Create PR to devops via API
6. Exit 0

**If push to main:**
1. Bump version: PATCH+1 in version file
2. `git add -A && git commit -m "chore: bump version to N"`
3. Build release artifact to `dist/`
4. Generate release notes via opencode from `git log --oneline -30`
5. Create release via API with tag `vN` and notes
6. Upload artifact to release
7. If rust/go: build x86_64+arm64 bottles, pack as `.tar.gz`, upload
8. If `BREW_TAP_ENABLED=true`: render Formula/, commit+push, sync to tap repo
9. Run tidy

**If push to devops:**
1. Build+test (must pass)
2. Create PR to main via API
3. Run tidy

### 4. Tidy

- Delete orphaned issue branches whose issues are closed
- Mark stale bug/enhancement issues (no activity in 30 days)

## Git

```
GIT_SSH_COMMAND="ssh -i /home/akinus/.ssh/github -o StrictHostKeyChecking=no"
git config user.name "$BOT_NAME"
git config user.email "$BOT_EMAIL"
```

No skip marker needed — the thin bootstrap runs opencode inside a single job; recursion is impossible.

## API

Base: `$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY`
Use `github.token` for in-repo ops. For homebrew tap: `TAP_TOKEN` env var.

## Artifact Paths

- rust: `target/release/$BIN`
- go: `dist/$BIN`
- node: `dist/index.js`
- python: `dist/*.whl` or `dist/*.tar.gz`

## Bottle Layout

```
$BOTTLE_NAME/$VERSION/bin/$BIN
```
Tar: `tar czf /tmp/$NAME-$VERSION.$ARCH.bottle.tar.gz $BOTTLE_NAME`

## Exit

- Success: `exit 0`
- Unrecoverable / AI-fix exhausted: `exit 1`
