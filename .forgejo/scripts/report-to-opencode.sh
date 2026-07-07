#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================

REASON="${1:-}"
SHA="${2:-}"
BUILD_LOG="${3:-}"
TEST_LOG="${4:-}"
PUSH_LOG="${5:-}"

BASE="${OPENCODE_BASE_URL:-http://10.200.200.3:4000}"
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"
TARGET_TITLE="Forgejo Pipeline: akclip"

echo "=== Reporting $REASON to opencode ==="

# Find session ID
SESSIONS=$(curl -s -u "$AUTH" "$BASE/session" 2>/dev/null || echo "[]")
SESSION_ID=$(echo "$SESSIONS" | python3 -c "
import sys, json
try:
    sessions = json.load(sys.stdin)
    for s in sessions:
        if s.get('title') == 'Forgejo Pipeline: akclip' or s.get('slug') == 'Forgejo Pipeline: akclip':
            print(s['id'])
            break
except: pass
" 2>/dev/null)

if [ -z "$SESSION_ID" ]; then
    echo "ERROR: Could not find session"
    exit 1
fi

echo "Found session: $SESSION_ID"

# Build message
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    MSG="CI Success | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | CI completed successfully"
else
    BUILD_TAIL=$(echo "$BUILD_LOG" | tail -30 2>/dev/null || echo "(empty)")
    TEST_TAIL=$(echo "$TEST_LOG" | tail -30 2>/dev/null || echo "(empty)")
    PUSH_TAIL=$(echo "$PUSH_LOG" | tail -30 2>/dev/null || echo "(empty)")
    MSG="CI Failure | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Repository: ${GITHUB_REPOSITORY:-} | Build: $BUILD_TAIL | Test: $TEST_TAIL | Push: $PUSH_TAIL"
fi

echo "Message: $MSG"

# Create payload
python3 <<PYEOF
import json, subprocess, os

msg = """${MSG}"""

payload = {"parts": [{"type": "text", "text": msg}]}
with open('/tmp/msg.json', 'w') as f:
    json.dump(payload, f)

auth = "${AUTH}"
base = "${BASE}"
session = "${SESSION_ID}"

result = subprocess.run([
    'curl', '-s', '-u', auth,
    '-X', 'POST',
    f'{base}/session/{session}/message',
    '-H', 'Content-Type: application/json',
    '-d', '@/tmp/msg.json'
], capture_output=True, text=True)

print(f"Response: {result.stdout[:200] if result.stdout else 'empty'}")
print(f"Stderr: {result.stderr[:100] if result.stderr else 'none'}")
PYEOF

echo "=== Report complete ==="
