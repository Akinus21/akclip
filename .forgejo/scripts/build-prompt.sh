#!/usr/bin/env bash
# =============================================================================
# build-prompt.sh — Generates /tmp/pipeline_prompt.md for opencode orchestrator
# =============================================================================
set -euo pipefail

# --- Helpers ---
is_issue()   { [[ "${ISSUE_NUMBER:-}" != "" ]]; }
is_comment() { [[ "${COMMENT_BODY:-}" != "" ]]; }

# --- Build comment_context if @forgejo-actions mentioned ---
comment_context=""
if is_comment && [[ "$COMMENT_BODY" == *@forgejo-actions* ]]; then
    comment_context=$(python3 -c "
import os
body   = os.environ.get('COMMENT_BODY', '')
number = os.environ.get('ISSUE_NUMBER', '')
pr_num = os.environ.get('PR_NUMBER', '')
print('# Comment Command\n')
print(f'**Body:** {body}\n')
print(f'**Issue:** {number or \"N/A\"}\n')
print(f'**PR:** {pr_num or \"N/A\"}\n')
" 2>/dev/null)
fi

# --- Build event context ---
if is_issue; then
    context=$(python3 -c "
import os, json
title  = os.environ.get('ISSUE_TITLE', '')
body   = os.environ.get('ISSUE_BODY', '')
number = os.environ.get('ISSUE_NUMBER', '0')
labels = os.environ.get('ISSUE_LABELS', '')
try:
    comments = json.load(open('/tmp/comments.json'))
    cmts = '\n'.join('--- ' + c.get('user',{}).get('login','?') + ' ---\n' + c.get('body','') for c in comments if c.get('body')) or '(no comments)'
except:
    cmts = '(no comments)'
print('# Issue Context\n')
print(f'**Issue #{number}**  |  **Labels:** {labels}\n')
print(f'**Title:** {title}\n')
print(f'**Body:**\n{body or \"(empty)\"}\n')
print(f'**Comments:**\n{cmts}\n')
" 2>/dev/null)
    ALL_CONTEXT="${context}${comment_context}"
else
    context=$(python3 -c "
import os
ref = os.environ.get('GITHUB_REF', '')
sha = os.environ.get('GITHUB_SHA', '')[:8]
msg = os.environ.get('COMMIT_MESSAGE', '')
print('# Push Context\n')
print(f'**Ref:** {ref}\n')
print(f'**Commit:** {sha}\n')
print(f'**Message:** {msg}\n')
" 2>/dev/null)
    ALL_CONTEXT="${context}${comment_context}"
fi

# --- Generate prompt ---
cat > /tmp/pipeline_prompt.md <<'PROMPT_EOF'
# Pipeline Orchestration

You are the CI/CD orchestrator. opencode does everything — detect language, build, test, AI-fix failures, release, bottles, formula-update, PRs, tidy. The workflow YAML is just a thin bootstrap that runs this script.

## Environment
GITHUB_SERVER_URL=GITHUB_SERVER_URL
GITHUB_REPOSITORY=GITHUB_REPOSITORY
BOT_NAME=BOT_NAME
BOT_EMAIL=BOT_EMAIL
MAIN_BRANCH=MAIN_BRANCH
DEVOPS_BRANCH=DEVOPS_BRANCH
ISSUE_BRANCH_PREFIX=ISSUE_BRANCH_PREFIX
BREW_TAP_ENABLED=BREW_TAP_ENABLED
BREW_TAP_REPO=BREW_TAP_REPO
BREW_TAP_BRANCH=BREW_TAP_BRANCH
SOURCE_BIN_NAME=SOURCE_BIN_NAME
OPENCODE_MODEL=OPENCODE_MODEL
PLATFORM=PLATFORM
LANG=<detect this>
BIN=<detect this>
VERSION=<detect this>
VF=<detect this>

__CONTEXT__

## Git Identity (REQUIRED — set before every git operation)

```bash
git config --global user.email "$BOT_EMAIL"
git config --global user.name "$BOT_NAME"
```

IMPORTANT: You MUST set git identity BEFORE every `git commit`, `git tag`, `git push`, `git checkout -b`, or `git merge`. The runner has no git identity by default.

## SSH for Git Push

When pushing with SSH:
```bash
export GIT_SSH_COMMAND="ssh -i /home/akinus/.ssh/github -o StrictHostKeyChecking=no"
```

## FIRST: Read AGENTS.md for Repo-Specific Instructions

Before doing ANYTHING else, run this command to read repo-specific instructions:

```bash
cat AGENTS.md
```

AGENTS.md may contain:
- Custom build/test commands specific to this repo
- Per-repo environment variables or secrets
- Special handling instructions for this specific project
- Override instructions for any step below

If AGENTS.md exists and contains instructions, FOLLOW THEM. They take precedence over the generic instructions below.

## Never Substitute Placeholder Values

Never write a plausible-looking placeholder — a release ID, an asset ID, a
UUID, a made-up string — into any file when the real computed value isn't
available yet. This applies especially to checksums, hashes, and version
strings. If a required value can't be computed at the point it's needed,
stop and report the error rather than filling in something that merely
looks correct. A wrong-shaped value (e.g. a UUID where a sha256 is expected)
is worse than no value, because it fails silently until a consumer
(like Homebrew) tries to use it.

## Detect Language

Detect the project language and set these variables:
- If `Cargo.toml` exists → `LANG=rust`, `BIN=$(grep '^name = ' Cargo.toml | cut -d'"' -f2)`, `VERSION=$(grep '^version = ' Cargo.toml | cut -d'"' -f2)`, `VF=Cargo.toml`
- If `go.mod` exists → `LANG=go`, `BIN=$(basename $(dirname $(head -1 go.mod)))`, `VERSION=$(grep '^version ' go.mod | cut -d' ' -f2)`, `VF=go.mod`
- If `package.json` exists → `LANG=node`, `BIN=$(node -p "require('./package.json').name")`, `VERSION=$(node -p "require('./package.json').version")`, `VF=package.json`
- If `pyproject.toml` exists → `LANG=python`, `BIN=$(grep '^name = ' pyproject.toml | cut -d'"' -f2)`, `VERSION=$(grep '^version = ' pyproject.toml | cut -d'"' -f2)`, `VF=pyproject.toml`
- Otherwise → `LANG=other`, `BIN=unknown`, `VERSION=0.0.1`, `VF=`

## Build + Test with AI-Fix Loop

Run the appropriate build command and save output:

```bash
# Rust
cargo build --release 2>&1 | tee /tmp/build.log
cargo test --release 2>&1 | tee /tmp/test.log

# Go
go build ./... 2>&1 | tee /tmp/build.log
go test ./... 2>&1 | tee /tmp/test.log

# Node
npm ci 2>&1 | tee /tmp/build.log
npm test 2>&1 | tee /tmp/test.log

# Python
pip install -e . -q 2>&1 | tee /tmp/build.log
python -m pytest 2>&1 | tee /tmp/test.log

# Other
echo "No build configured"
```

**If build or test fails:**
1. Run: `opencode run "Fix the build/test error. Read the source code, make the minimal fix, run the build and test again to confirm."`
2. Re-run the build/test
3. Repeat up to 3 times
4. If still failing after 3 attempts, `exit 1`

**If build succeeds:** Commit any AI fixes:
```bash
git add -A && git commit -m "fix(ci): AI build-fix iteration N"
```

## Branch-Specific Actions

### If ISSUE with bug/enhancement label:

1. `git checkout -b issue-$ISSUE_NUMBER devops`
2. Run opencode to implement the fix:
opencode run "Implement a fix for issue #ISSUE_NUMBER. Title: $ISSUE_TITLE. Body: $ISSUE_BODY. After fixing, push the branch and open a PR to the devops branch."
3. Re-run build+test to verify
4. `git push -u origin issue-$ISSUE_NUMBER`
5. Create PR via API:
```bash
curl -s -X POST \
  "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/pulls" \
  -H "Authorization: token $GITHUB_TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"head\":\"issue-$ISSUE_NUMBER\",\"base\":\"devops\",\"title\":\"Fix #$ISSUE_NUMBER\",\"body\":\"Fixes #$ISSUE_NUMBER\"}"
```
6. Exit 0

### If PUSH to main:

1. If commit message contains `[issue]` tag: skip to step 7 (this commit came from an issue fix, proceed directly to release)
2. IMPORTANT: Increment the version by EXACTLY 1 (e.g. 0.0.92 → 0.0.93):
```bash
# Read current version from the version file (VF)
VERSION=$(grep '^version = ' "$VF" | cut -d'"' -f2)  # e.g. "0.0.92"

# Increment the PATCH number by 1 (last segment)
MAJOR=$(echo "$VERSION" | cut -d. -f1)
MINOR=$(echo "$VERSION" | cut -d. -f2)
PATCH=$(echo "$VERSION" | cut -d. -f3)
NEW_VERSION="${MAJOR}.${MINOR}.$((PATCH + 1))"  # e.g. "0.0.93"

# Update the version file (VF)
sed -i "s/^version = .*/version = \"$NEW_VERSION\"/" "$VF"
git add -A && git commit -m "chore: bump version to $NEW_VERSION"
git tag "v$NEW_VERSION"
```
3. Build release artifact:
```bash
# Rust
cargo build --release
cargo test --release
ARTIFACT="target/release/$BIN"

# Go
go build ./...
ARTIFACT="dist/$BIN"

# Node
npm ci && npm run build
ARTIFACT="dist/index.js"

# Python
pip install build && python -m build
ARTIFACT="dist/"
```
4. Generate release notes:
```bash
git log --oneline -30 > /tmp/notes.txt
```
5. Create release via API:
```bash
curl -s -X POST \
  "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/releases" \
  -H "Authorization: token $GITHUB_TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"tag_name\":\"v$NEW_VERSION\",\"name\":\"v$NEW_VERSION\",\"body\":\"$(cat /tmp/notes.txt)\"}"
```
6. Upload artifact to release:
```bash
UPLOAD_URL=$(curl -s "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/releases/tags/v$NEW_VERSION" \
  -H "Authorization: token $GITHUB_TOKEN" | python3 -c "import sys,json; print(json.load(sys.stdin)['upload_url'].replace('{?name,label}',''))")
curl -s -X POST \
  "$UPLOAD_URL?name=$BIN-v$NEW_VERSION" \
  -H "Authorization: token $GITHUB_TOKEN" \
  -H "Content-Type: application/octet-stream" \
  --data-binary "@$ARTIFACT"
```
7. If LANG is rust or go AND BREW_TAP_ENABLED is true: build bottles (see Bottle Building section below)
8. Run tidy (see Tidy section)
9. Exit 0

### If PUSH to devops WITH `[issue]` in commit message:

1. Build+test must pass
2. Create PR to main via API:
```bash
curl -s -X POST \
  "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/pulls" \
  -H "Authorization: token $GITHUB_TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"head\":\"devops\",\"base\":\"main\",\"title\":\"Merge devops into main\",\"body\":\"Merge devops into main\"}"
```
3. Run tidy
4. Exit 0

### If PUSH to devops WITHOUT `[issue]` (trusted direct push):

1. Build+test must pass
2. Fetch latest main:
```bash
git fetch origin main
```
3. Merge devops into main:
```bash
git checkout main
git merge --no-ff origin/devops
```
4. Push main (this triggers the main pipeline automatically):
```bash
export GIT_SSH_COMMAND="ssh -i /home/akinus/.ssh/github -o StrictHostKeyChecking=no"
git push origin main
```
5. Run tidy
6. Exit 0

### If @forgejo-actions MENTION in comment:

1. Parse the command from the comment body
2. Execute the requested action
3. Post a reply comment:
```bash
curl -s -X POST \
  "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/issues/$ISSUE_NUMBER/comments" \
  -H "Authorization: token $GITHUB_TOKEN" \
  -H "Content-Type: application/json" \
  -d "{\"body\":\"@$COMMENT_AUTHOR executed the command.\"}"
```
4. Exit 0

## Tidy

Delete orphaned issue branches whose issues are closed:
```bash
# Get list of closed issues with bug/enhancement labels
CLOSED_ISSUES=$(curl -s -H "Authorization: token $GITHUB_TOKEN" \
  "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/issues?state=closed&labels=bug,enhancement" \
  | python3 -c "import sys,json; print('\n'.join('issue-'+str(i['number']) for i in json.load(sys.stdin) if any(l['name'] in ('bug','enhancement') for l in i.get('labels',[]))))")

# Delete each orphaned branch
for branch in $CLOSED_ISSUES; do
  curl -s -X DELETE \
    "$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY/branches/$branch" \
    -H "Authorization: token $GITHUB_TOKEN"
done
```

Mark stale bug/enhancement issues (no activity in 30 days) as stale.

## Bottle Building (rust/go only, when BREW_TAP_ENABLED=true)

1. Detect bottle name from Formula/:
```bash
BOTTLE_NAME=$(grep ' Bottle "' Formula/*.rb 2>/dev/null | head -1 | grep -oP '(?<=name ").*(?=")' || echo "$BIN")
```

2. Build for x86_64 and arm64:
```bash
# Rust
cargo build --release --target x86_64-unknown-linux-gnu 2>&1 | tail -5
cargo build --release --target aarch64-unknown-linux-gnu 2>&1 | tail -5

# Go
CGO_ENABLED=1 GOOS=linux GOARCH=amd64 go build -o dist/$BIN .
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o dist/$BIN .
```

3. Create bottle directory structure:
```bash
mkdir -p /tmp/bottles/$BOTTLE_NAME/$VERSION/bin
cp dist/$BIN /tmp/bottles/$BOTTLE_NAME/$VERSION/bin/
```

4. Pack bottles:
```bash
tar czf /tmp/$BOTTLE_NAME-$VERSION.x86_64.bottle.tar.gz -C /tmp/bottles/$BOTTLE_NAME/$VERSION .
tar czf /tmp/$BOTTLE_NAME-$VERSION.arm64.bottle.tar.gz -C /tmp/bottles/$BOTTLE_NAME/$VERSION .
```

5. Calculate shasums and CAPTURE them into variables — do not just print
   them and move on, they must be used in the Homebrew Formula step below:
```bash
X86_64_SHA=$(shasum -a 256 /tmp/$BOTTLE_NAME-$VERSION.x86_64.bottle.tar.gz | cut -d' ' -f1)
ARM64_SHA=$(shasum -a 256 /tmp/$BOTTLE_NAME-$VERSION.arm64.bottle.tar.gz | cut -d' ' -f1)
echo "x86_64 sha256: $X86_64_SHA"
echo "arm64 sha256: $ARM64_SHA"
```
Each must be exactly 64 lowercase hex characters. If either fails that
check, stop and report the error rather than proceeding to the formula
update with a bad value.

6. Upload bottles to release (use same upload URL as artifact):
```bash
for bottle in /tmp/$BOTTLE_NAME-$VERSION.*.bottle.tar.gz; do
  basename "$bottle"
  curl -s -X POST \
    "$UPLOAD_URL?name=$(basename $bottle)" \
    -H "Authorization: token $GITHUB_TOKEN" \
    -H "Content-Type: application/octet-stream" \
    --data-binary "@$bottle"
done
```

## Homebrew Formula Update (when BREW_TAP_ENABLED=true)

1. Clone tap repo:
```bash
git clone "https://$TAP_TOKEN@forge.akinus21.com/$BREW_TAP_REPO.git" /tmp/tap 2>/dev/null || \
git clone "https://forge.akinus21.com/$BREW_TAP_REPO.git" /tmp/tap
cd /tmp/tap
git config user.email "$BOT_EMAIL"
git config user.name "$BOT_NAME"
```

2. Update the formula file with the new version and the REAL bottle shasums
   computed in the Bottle Building step ($X86_64_SHA, $ARM64_SHA — never a
   release ID, asset ID, UUID, or any other placeholder). A bottle sha256
   field must always be 64 lowercase hex characters with no dashes:

```bash
FORMULA_PATH=$(ls Formula/*.rb | head -1)

# Update version
sed -i "s/^  version \".*\"/  version \"$VERSION\"/" "$FORMULA_PATH"

# Update source url + top-level sha256 (the source tarball's own hash,
# not a bottle hash)
sed -i "s|^  url \".*\"|  url \"https://forge.akinus21.com/$GITHUB_REPOSITORY/releases/download/v$VERSION/$BIN-v$VERSION\"|" "$FORMULA_PATH"
SOURCE_SHA=$(curl -sL "https://forge.akinus21.com/$GITHUB_REPOSITORY/releases/download/v$VERSION/$BIN-v$VERSION" | shasum -a 256 | cut -d' ' -f1)
sed -i "s/^  sha256 \"[^\"]*\"/  sha256 \"$SOURCE_SHA\"/" "$FORMULA_PATH"

# Update bottle shas — inspect the formula's actual whitespace/format
# before assuming this pattern matches verbatim; adjust spacing if needed
sed -i "s/x86_64_linux: \"[^\"]*\"/x86_64_linux: \"$X86_64_SHA\"/" "$FORMULA_PATH"
sed -i "s/arm64_linux:\s*\"[^\"]*\"/arm64_linux:  \"$ARM64_SHA\"/" "$FORMULA_PATH"
```

3. Verify before committing — every sha256 field in the formula must match
   64 lowercase hex characters:
```bash
grep -oP 'sha256[^"]*"[^"]*"' "$FORMULA_PATH"
# Manually confirm each captured hash is 64 hex chars before proceeding.
# If any is wrong-shaped, stop rather than pushing a broken formula.
```

4. Commit and push:
```bash
git add Formula/
git commit -m "Update $BIN to v$VERSION"
git push https://$TAP_TOKEN@forge.akinus21.com/$BREW_TAP_REPO.git main
```

## API Reference

Base: `$GITHUB_SERVER_URL/api/v1/repos/$GITHUB_REPOSITORY`

Auth header: `Authorization: token $GITHUB_TOKEN`

| Endpoint | Method | Purpose |
|---|---|---|
| `/releases` | POST | Create release |
| `/releases/tags/:tag/assets` | POST | Upload release asset |
| `/pulls` | POST | Create PR |
| `/branches/:branch` | DELETE | Delete branch |
| `/issues/:number/comments` | POST | Post comment |
| `/issues?state=closed` | GET | List closed issues |

## Artifact Paths

| Language | Path |
|---|---|
| rust | `target/release/$BIN` |
| go | `dist/$BIN` |
| node | `dist/index.js` |
| python | `dist/*.whl` or `dist/*.tar.gz` |

## Exit

- Success: `exit 0`
- Unrecoverable / AI-fix exhausted: `exit 1`
PROMPT_EOF

# --- Replace placeholders ---
python3 - <<'PYEOF'
import os
with open('/tmp/pipeline_prompt.md') as f:
    content = f.read()
replacements = {
    '__GITHUB_SERVER_URL__':   os.environ.get('GITHUB_SERVER_URL',''),
    '__GITHUB_REPOSITORY__':   os.environ.get('GITHUB_REPOSITORY',''),
    '__BOT_NAME__':            os.environ.get('BOT_NAME',''),
    '__BOT_EMAIL__':           os.environ.get('BOT_EMAIL',''),
    '__MAIN_BRANCH__':         os.environ.get('MAIN_BRANCH',''),
    '__DEVOPS_BRANCH__':       os.environ.get('DEVOPS_BRANCH',''),
    '__ISSUE_BRANCH_PREFIX__': os.environ.get('ISSUE_BRANCH_PREFIX',''),
    '__BREW_TAP_ENABLED__':   os.environ.get('BREW_TAP_ENABLED',''),
    '__BREW_TAP_REPO__':       os.environ.get('BREW_TAP_REPO',''),
    '__BREW_TAP_BRANCH__':     os.environ.get('BREW_TAP_BRANCH',''),
    '__SOURCE_BIN_NAME__':     os.environ.get('SOURCE_BIN_NAME',''),
    '__OPENCODE_MODEL__':      os.environ.get('OPENCODE_MODEL',''),
    '__PLATFORM__':            os.environ.get('PLATFORM',''),
    '__CONTEXT__':             os.environ.get('ALL_CONTEXT',''),
}
for k, v in replacements.items():
    content = content.replace(k, v)
with open('/tmp/pipeline_prompt.md', 'w') as f:
    f.write(content)
PYEOF