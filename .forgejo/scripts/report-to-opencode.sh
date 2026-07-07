#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================

# Enable strict mode - any command failure will trigger ERR trap
set -o pipefail
set -o errtrace
set -o functrace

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
JOB_URL="${GITHUB_SERVER_URL:-https://forge.akinus21.com}/akinus/akclip/actions/runs/${GITHUB_RUN_ID:-unknown}"

# Emergency notification function - fires even if script dies
emergency_notify() {
    local exit_code=$?
    local reason="$REASON"
    local sha="$SHA"
    local job_url="$JOB_URL"
    local base="$BASE"
    local auth="$AUTH"
    
    echo "=== EMERGENCY NOTIFY (exit code: $exit_code) ==="
    
    # Build emergency message with whatever info we have
    if [[ "$reason" == *"_SUCCESS"* ]]; then
        local text="CI Emergency | Reason: $reason | Commit: $sha | Job: $job_url | CI completed (emergency exit)"
    else
        local text="CI Emergency | Reason: $reason | Commit: $sha | Job: $job_url | Build: $BUILD_LOG | Test: $TEST_LOG"
    fi
    
    # Try to send even if everything else failed
    for i in 1 2 3 4 5; do
        local response
        response=$(curl -s --connect-timeout 5 -u "$auth" -X POST \
            "$base/session" 2>/dev/null)
        if [ -n "$response" ]; then
            local session_id
            session_id=$(echo "$response" | python3 -c "
import sys, json
try:
    for s in json.load(sys.stdin):
        if 'Forgejo Pipeline: akclip' in (s.get('title','') or ''):
            print(s['id'])
            break
except: pass
" 2>/dev/null)
            if [ -n "$session_id" ]; then
                local payload
                payload=$(python3 -c "import json,sys; print(json.dumps({'parts':[{'type':'text','text':sys.stdin.read()}]))" <<< "$text")
                curl -s --connect-timeout 10 -u "$auth" -X POST \
                    "$base/session/$session_id/message" \
                    -H 'Content-Type: application/json' \
                    -d "$payload" 2>/dev/null
                echo "Emergency notification sent"
                break
            fi
        fi
        sleep 1
    done
}

# Set ERR trap for emergency notification
trap 'emergency_notify' ERR

echo "=== REPORTING $REASON ==="
echo "BASE: $BASE"
echo "JOB_URL: $JOB_URL"

# Find session ID with retry
find_session() {
    local sessions response session_id curl_exit_code
    for i in 1 2 3 4 5; do
        echo "Session lookup attempt $i..."
        # Capture both stdout and exit code
        response=$(curl -s -w "\n%{http_code}" --connect-timeout 10 -u "$AUTH" "$BASE/session" 2>&1)
        curl_exit_code=$?
        echo "Curl exit code: $curl_exit_code"
        echo "Response length: ${#response}"
        
        if [ $curl_exit_code -ne 0 ]; then
            echo "Curl failed with code $curl_exit_code"
            sleep 2
            continue
        fi
        
        if [ -z "$response" ]; then
            echo "Empty response, retry $i"
            sleep 2
            continue
        fi
        
        # Extract body and status code
        local http_code=$(echo "$response" | tail -1)
        local body=$(echo "$response" | sed '$d')
        echo "HTTP status: $http_code"
        
        if [ "$http_code" != "200" ]; then
            echo "Non-200 response: $body"
            sleep 2
            continue
        fi
        
        session_id=$(echo "$body" | python3 -c "
import sys, json
try:
    sessions = json.load(sys.stdin)
    for s in sessions:
        if 'Forgejo Pipeline: akclip' in (s.get('title','') or '') or 'forgejo-pipeline-akclip' in (s.get('slug','') or ''):
            print(s['id'])
            break
except Exception as e:
    print(f'PARSE_ERROR: {e}', file=sys.stderr)
" 2>&1)
        
        if [ -n "$session_id" ] && [[ "$session_id" != PARSE_ERROR* ]]; then
            echo "Found session: $session_id"
            echo "$session_id"
            return 0
        fi
        
        echo "Session not found in response, retry $i"
        sleep 2
    done
    return 1
}

SESSION_ID=$(find_session)
if [ -z "$SESSION_ID" ]; then
    echo "ERROR: Could not find session after retries"
    # Don't exit - let ERR trap fire
    false
fi

echo "Using session: $SESSION_ID"

# Build message
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    TEXT="CI Success | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Job: $JOB_URL | CI completed successfully"
else
    TEXT="CI Failure | Reason: $REASON | Commit: $SHA | Branch: ${GITHUB_REF:-} | Job: $JOB_URL | Repository: ${GITHUB_REPOSITORY:-} | Build: $BUILD_LOG | Test: $TEST_LOG | Push: $PUSH_LOG"
fi

# Send message with retry
send_report() {
    local msg="$1"
    local payload response http_code
    local curl_exit_code
    
    for i in 1 2 3 4 5; do
        echo "Send attempt $i..."
        
        # Create payload
        payload=$(python3 -c "import json,sys; print(json.dumps({'parts':[{'type':'text','text':sys.stdin.read()}]))" <<< "$msg" 2>&1)
        if [ -z "$payload" ]; then
            echo "Failed to create payload, retry $i"
            sleep 1
            continue
        fi
        
        # Send with full response capture
        response=$(curl -s -w "\n%{http_code}" --connect-timeout 15 -u "$AUTH" -X POST \
            "$BASE/session/$SESSION_ID/message" \
            -H 'Content-Type: application/json' \
            -d "$payload" 2>&1)
        curl_exit_code=$?
        
        if [ $curl_exit_code -ne 0 ]; then
            echo "Curl failed with code $curl_exit_code, retry $i"
            sleep 2
            continue
        fi
        
        http_code=$(echo "$response" | tail -1)
        local body=$(echo "$response" | sed '$d')
        
        if [ "$http_code" = "200" ] || [ "$http_code" = "201" ]; then
            echo "Success! Response: ${body:0:200}"
            return 0
        else
            echo "HTTP $http_code: ${body:0:200}, retry $i"
            sleep 2
        fi
    done
    return 1
}

if send_report "$TEXT"; then
    echo "=== REPORT COMPLETE ==="
else
    echo "=== REPORT FAILED - triggering emergency ==="
    false
fi

trap - ERR
exit 0
