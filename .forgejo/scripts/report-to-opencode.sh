#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================

REASON="${1:-}"
SHA="${2:-}"
BUILD_LOG="${3:-}"
TEST_LOG="${4:-}"
PUSH_LOG="${5:-}"

BASE=$(echo "${OPENCODE_BASE_URL:-http://10.200.200.3:4000}" | tr -d ' \t\n\r')
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"
TARGET_TITLE="Forgejo Pipeline: akclip"
JOB_URL="${GITHUB_SERVER_URL:-https://forge.akinus21.com}/akinus/akclip/actions/runs/${GITHUB_RUN_ID:-unknown}"

echo "=== REPORTING $REASON ==="
echo "BASE: $BASE"

# Find session
SESSION_ID=""
for i in 1 2 3 4 5; do
    echo "Session lookup $i..."
    SESSIONS=$(curl -s --connect-timeout 10 -u "$AUTH" "$BASE/session")
    if [ -n "$SESSIONS" ]; then
        SESSION_ID=$(echo "$SESSIONS" | python3 -c "
import sys, json
try:
    for s in json.load(sys.stdin):
        if 'Forgejo Pipeline: akclip' in (s.get('title','') or ''):
            print(s['id'])
            break
except: pass
")
        if [ -n "$SESSION_ID" ]; then
            echo "Found session: $SESSION_ID"
            break
        fi
    fi
    sleep 2
done

if [ -z "$SESSION_ID" ]; then
    echo "ERROR: No session found"
    exit 0
fi

# Build message - write to temp file
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    echo "CI Success | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Job: $JOB_URL | CI completed successfully" > /tmp/msg_text.txt
else
    echo "CI Failure | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Job: $JOB_URL" > /tmp/msg_text.txt
fi

# Create JSON payload using Python
python3 <<PYEOF
import json
with open('/tmp/msg_text.txt') as f:
    text = f.read().strip()
payload = {"parts": [{"type": "text", "text": text}]}
with open('/tmp/opencode_payload.json', 'w') as f:
    json.dump(payload, f)
PYEOF

# Send message
for i in 1 2 3 4 5; do
    echo "Send attempt $i..."
    if [ -f /tmp/opencode_payload.json ]; then
        RESPONSE=$(curl -s --connect-timeout 15 -u "$AUTH" -X POST \
            "$BASE/session/$SESSION_ID/message" \
            -H 'Content-Type: application/json' \
            --data-binary @/tmp/opencode_payload.json)
        CURL_CODE=$?
        echo "Curl code: $CURL_CODE"
        if [ $CURL_CODE -eq 0 ] && [ -n "$RESPONSE" ]; then
            echo "Success! Response: ${RESPONSE:0:100}"
            exit 0
        fi
    fi
    echo "Retry $i..."
    sleep 2
done

echo "=== REPORT FAILED ==="
exit 0
