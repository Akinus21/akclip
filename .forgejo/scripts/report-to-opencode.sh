#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================
set -euo pipefail

REASON="$1"
SHA="${2:-}"
BUILD_LOG="${3:-}"
TEST_LOG="${4:-}"
PUSH_LOG="${5:-}"

BASE="${OPENCODE_BASE_URL:-http://10.200.200.3:4000}"
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"

# Use the persistent session - search by title or slug
TARGET_TITLE="Forgejo Pipeline: akclip"

echo "Reporting $REASON to opencode session: $TARGET_TITLE"

# Find or create the session
SESSION_JSON=$(curl -s -u "$AUTH" "$BASE/session")

# Debug: print available sessions
echo "Available sessions: $SESSION_JSON" >> /tmp/session_debug.log

printf '%s\n' 'import sys, json, os' 'sessions = json.load(sys.stdin)' 'title = os.environ.get("TARGET_TITLE", "")' 'for s in sessions:' '    if s.get("title") == title or s.get("slug") == title:' '        print(s["id"])' '        break' > /tmp/find_session.py

SESSION_ID=$(echo "$SESSION_JSON" | TARGET_TITLE="$TARGET_TITLE" python3 /tmp/find_session.py 2>/dev/null || echo "")

if [ -z "$SESSION_ID" ]; then
    echo "No session found, creating new one..."
    SESSION_JSON=$(curl -s -u "$AUTH" -X POST "$BASE/session" \
        -H 'Content-Type: application/json' \
        -d "{\"title\":\"$TARGET_TITLE\"}")
    SESSION_ID=$(echo "$SESSION_JSON" | python3 -c "import sys,json; print(json.load(sys.stdin)['id'])" 2>/dev/null || echo "")
fi

if [ -z "$SESSION_ID" ]; then
    echo "ERROR: Could not find or create opencode session"
    exit 1
fi

# Build the report message
if [ "$REASON" = "BUILD_SUCCESS" ]; then
    cat > /tmp/ci_report.md <<EOF
# CI Build Success

**Commit:** $SHA
**Branch:** ${GITHUB_REF:-}
**Repository:** ${GITHUB_REPOSITORY:-}

Build and tests passed successfully.

EOF
else
    cat > /tmp/ci_report.md <<EOF
# CI Failure Report

**Reason:** $REASON
**Commit:** $SHA
**Branch:** ${GITHUB_REF:-}
**Repository:** ${GITHUB_REPOSITORY:-}

## Build Log (last 50 lines)
\`\`\`
$(echo "$BUILD_LOG" | tail -50)
\`\`\`

## Test Log (last 50 lines)
\`\`\`
$(echo "$TEST_LOG" | tail -50)
\`\`\`

Please fix the build/test failure, commit the fix with a \`fix(ci): ...\` message, and push to the repository.
EOF
fi

# Send to opencode
printf '%s\n' 'import json' 'with open("/tmp/ci_report.md", "r") as f:' '    prompt = f.read()' 'with open("/tmp/message_payload.json", "w") as f:' '    json.dump({"parts": [{"type": "text", "text": prompt}]}, f)' > /tmp/build_payload.py
python3 /tmp/build_payload.py

RESPONSE=$(curl -s -u "$AUTH" -X POST \
    "$BASE/session/$SESSION_ID/message" \
    -H 'Content-Type: application/json' \
    -d @/tmp/message_payload.json)

echo "CI report sent to opencode session $SESSION_ID"
echo "Response: $RESPONSE"
