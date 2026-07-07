#!/usr/bin/env bash
# =============================================================================
# report-to-opencode.sh — Reports CI results to the opencode agent
# =============================================================================
# Don't use set -euo pipefail here - we want to continue even if curl fails

REASON="$1"
SHA="${2:-}"
BUILD_LOG="${3:-}"
TEST_LOG="${4:-}"
PUSH_LOG="${5:-}"

BASE="${OPENCODE_BASE_URL:-http://10.200.200.3:4000}"
AUTH="${OPENCODE_USER:-opencode}:${OPENCODE_SERVER_PASSWORD:-}"

TARGET_TITLE="Forgejo Pipeline: akclip"

echo "Reporting $REASON to opencode session: $TARGET_TITLE"

# Find or create the session
SESSION_JSON=$(curl -s -u "$AUTH" "$BASE/session" 2>/dev/null || echo "[]")

SESSION_ID=$(echo "$SESSION_JSON" | python3 -c "
import sys, json, os
try:
    sessions = json.load(sys.stdin)
    title = os.environ.get('TARGET_TITLE', '')
    for s in sessions:
        if s.get('title') == title or s.get('slug') == title:
            print(s['id'])
            break
except:
    pass
" 2>/dev/null || echo "")

if [ -z "$SESSION_ID" ]; then
    echo "WARNING: Could not find or create opencode session, skipping report"
    exit 0
fi

# Build the report message
if [[ "$REASON" == *"_SUCCESS"* ]]; then
    cat > /tmp/ci_report.md <<EOF
# CI Success

**Reason:** $REASON
**Commit:** $SHA
**Branch:** ${GITHUB_REF:-}
**Repository:** ${GITHUB_REPOSITORY:-}

CI completed successfully.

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

$(if [ -n "$PUSH_LOG" ]; then echo "## Push Log"; echo '\`\`\`'"; echo "$PUSH_LOG" | tail -50; echo '\`\`\`'; fi)

Please fix the build/test failure, commit the fix with a \`fix(ci): ...\` message, and push to the repository.
EOF
fi

# Send to opencode
python3 - <<'PYEOF'
import json, os

reason = os.environ.get('REASON', '')
sha = os.environ.get('SHA', '')
build_log = os.environ.get('BUILD_LOG', '')
test_log = os.environ.get('TEST_LOG', '')
push_log = os.environ.get('PUSH_LOG', '')

if '_SUCCESS' in reason:
    content = f"""# CI Success

**Reason:** {reason}
**Commit:** {sha}
**Branch:** {os.environ.get('GITHUB_REF', '')}

CI completed successfully.
"""
else:
    build_tail = '\n'.join(build_log.split('\n')[-50:]) if build_log else '(empty)'
    test_tail = '\n'.join(test_log.split('\n')[-50:]) if test_log else '(empty)'
    push_tail = '\n'.join(push_log.split('\n')[-50:]) if push_log else ''

    content = f"""# CI Failure Report

**Reason:** {reason}
**Commit:** {sha}
**Branch:** {os.environ.get('GITHUB_REF', '')}
**Repository:** {os.environ.get('GITHUB_REPOSITORY', '')}

## Build Log (last 50 lines)
```
{build_tail}
```

## Test Log (last 50 lines)
```
{test_tail}
```

"""
    if push_tail:
        content += f"""## Push Log
```
{push_tail}
```

"""
    content += "Please fix the build/test failure, commit the fix with a `fix(ci): ...` message, and push to the repository."

with open('/tmp/ci_report.md', 'w') as f:
    f.write(content)

payload = {"parts": [{"type": "text", "text": content}]}
with open('/tmp/message_payload.json', 'w') as f:
    json.dump(payload, f)
PYEOF

RESPONSE=$(curl -s -u "$AUTH" -X POST \
    "$BASE/session/$SESSION_ID/message" \
    -H 'Content-Type: application/json' \
    -d @/tmp/message_payload.json 2>/dev/null || echo '{"error":"curl failed"}')

echo "CI report sent to opencode session $SESSION_ID"
echo "Response: $RESPONSE"
