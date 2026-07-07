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
BASE=$(echo "$BASE" | tr -d ' ')
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"

echo "=== REPORTING $REASON ==="
echo "BASE: $BASE"
echo "AUTH: $AUTH"

# Find session ID
echo "Fetching sessions..."
SESSIONS=$(curl -s -u "$AUTH" "$BASE/session" 2>/dev/null)
echo "Sessions response: $SESSIONS"

SESSION_ID=$(echo "$SESSIONS" | python3 -c "
import sys, json
try:
    sessions = json.load(sys.stdin)
    print(f'Found {len(sessions)} sessions', file=sys.stderr)
    for s in sessions:
        title = s.get('title', '')
        slug = s.get('slug', '')
        sid = s.get('id', '')
        print(f'  Session: title={title!r} slug={slug!r} id={sid!r}', file=sys.stderr)
        if 'Forgejo Pipeline: akclip' in title or 'forgejo-pipeline-akclip' in slug:
            print(sid)
            break
except Exception as e:
    print(f'ERROR parsing: {e}', file=sys.stderr)
    print(f'Raw input: {sys.stdin.read()}', file=sys.stderr)
")

echo "SESSION_ID: $SESSION_ID"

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

# Write Python script to temp file
cat > /tmp/send_report.py <<'PYEOF'
import json, subprocess, sys, os

text = sys.argv[1] if len(sys.argv) > 1 else os.environ.get('TEXT', '')
auth = os.environ.get('AUTH', '')
base = os.environ.get('BASE', '')
session = os.environ.get('SESSION_ID', '')

print(f"Sending to {base}/session/{session}/message", file=sys.stderr)
payload = json.dumps({'parts': [{'type': 'text', 'text': text}]})
print(f"Payload: {payload[:200]}", file=sys.stderr)

result = subprocess.run(
    ['curl', '-s', '-u', auth, '-X', 'POST',
     f'{base}/session/{session}/message',
     '-H', 'Content-Type: application/json', '-d', payload],
    capture_output=True, text=True
)
print('Response:', result.stdout[:500] if result.stdout else 'empty', file=sys.stderr)
print('Stderr:', result.stderr[:200] if result.stderr else 'none', file=sys.stderr)
PYEOF

AUTH="$AUTH" BASE="$BASE" SESSION_ID="$SESSION_ID" TEXT="$TEXT" python3 /tmp/send_report.py "$TEXT"

echo "=== REPORT COMPLETE ==="
