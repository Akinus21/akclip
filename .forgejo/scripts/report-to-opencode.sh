#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================

REASON="${1:-}"
SHA="${2:-}"
BUILD_LOG="${3:-}"
TEST_LOG="${4:-}"
PUSH_LOG="${5:-}"

# Get URL and trim whitespace
get_url() {
    local val="${OPENCODE_BASE_URL:-http://10.200.200.3:4000}"
    echo "$val" | tr -d ' \t\n\r'
}

BASE=$(get_url)
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"
TARGET_TITLE="Forgejo Pipeline: akclip"

echo "=== REPORTING $REASON ==="
echo "BASE: $BASE"

# Find session ID with retry
find_session() {
    local sessions response session_id
    for i in 1 2 3; do
        sessions=$(curl -s --connect-timeout 5 -u "$AUTH" "$BASE/session" 2>/dev/null)
        if [ -n "$sessions" ] && echo "$sessions" | python3 -c "import sys,json; json.load(sys.stdin)" 2>/dev/null; then
            session_id=$(echo "$sessions" | python3 -c "
import sys, json
try:
    sessions = json.load(sys.stdin)
    for s in sessions:
        if 'Forgejo Pipeline: akclip' in (s.get('title','') or '') or 'forgejo-pipeline-akclip' in (s.get('slug','') or ''):
            print(s['id'])
            break
except: pass
" 2>/dev/null)
            if [ -n "$session_id" ]; then
                echo "$session_id"
                return 0
            fi
        fi
        sleep 1
    done
    return 1
}

SESSION_ID=$(find_session)
if [ -z "$SESSION_ID" ]; then
    echo "ERROR: Could not find session after retries"
    exit 1
fi

echo "Found session: $SESSION_ID"

# Build message - handle all success types
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    TEXT="CI Success | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | CI completed successfully"
else
    TEXT="CI Failure | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Repository: ${GITHUB_REPOSITORY:-} | Build: $BUILD_LOG | Test: $TEST_LOG | Push: $PUSH_LOG"
fi

echo "Sending report..."

# Send message with retry
send_report() {
    local msg="$1"
    local payload
    payload=$(python3 -c "import json,sys; print(json.dumps({'parts':[{'type':'text','text':sys.stdin.read()}]))" <<< "$msg")
    
    for i in 1 2 3; do
        response=$(curl -s --connect-timeout 10 -u "$AUTH" -X POST \
            "$BASE/session/$SESSION_ID/message" \
            -H 'Content-Type: application/json' \
            -d "$payload" 2>/dev/null)
        if [ -n "$response" ]; then
            echo "Response: $response"
            return 0
        fi
        sleep 1
    done
    return 1
}

if send_report "$TEXT"; then
    echo "=== REPORT COMPLETE ==="
else
    echo "=== REPORT FAILED (continuing anyway) ==="
fi
exit 0
