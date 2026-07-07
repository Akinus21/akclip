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
    echo "WARNING: Could not find session, skipping report"
    exit 0
fi

echo "Found session: $SESSION_ID"

# Build message
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    TEXT="CI Success | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | CI completed successfully"
else
    TEXT="CI Failure | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Repository: ${GITHUB_REPOSITORY:-} | Build: $BUILD_LOG | Test: $TEST_LOG | Push: $PUSH_LOG"
fi

# Write Python script to temp file to avoid bash variable expansion issues
cat > /tmp/send_report.py <<'PYEOF'
import json, subprocess, sys, os

text = sys.argv[1] if len(sys.argv) > 1 else os.environ.get('TEXT', '')
auth = os.environ.get('AUTH', '')
base = os.environ.get('BASE', '')
session = os.environ.get('SESSION_ID', '')

payload = json.dumps({'parts': [{'type': 'text', 'text': text}]})

result = subprocess.run(
    ['curl', '-s', '-u', auth, '-X', 'POST',
     f'{base}/session/{session}/message',
     '-H', 'Content-Type: application/json', '-d', payload],
    capture_output=True, text=True
)
print('Response:', result.stdout[:200] if result.stdout else 'empty')
PYEOF

AUTH="$AUTH" BASE="$BASE" SESSION_ID="$SESSION_ID" TEXT="$TEXT" python3 /tmp/send_report.py "$TEXT"

echo "=== Report complete ==="
