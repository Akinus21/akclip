#!/usr/bin/env python3
"""
Shared helpers for the Forgejo AI workflow.

Used by:
  - .forgejo/workflows/issue-handler.yml  (triage + apply-fixes)
  - .forgejo/workflows/build.yml          (AI-fix on build failure)

Two responsibilities:
  1. Parse an Ollama response file into a JSON object, tolerating:
       - markdown fences (```json ... ```)
       - leading/trailing prose around the JSON object
       - the raw {"response": "..."} envelope from /api/generate
  2. Apply a "changes" list of {file, operation, content} to disk.
"""

import json
import os
import re
import sys


def parse_ollama_response(path):
    """Return the parsed dict from an Ollama /api/generate response file.

    Ollama's wire format wraps the model output as
        {"response": "<model text>", ...}
    The model often wraps its JSON in ```json fences and adds prose.
    We peel all of that off and return the inner object.
    """
    try:
        with open(path, "r", encoding="utf-8") as f:
            raw = f.read()
    except OSError as e:
        print(f"parse_ollama_response: cannot read {path}: {e}", file=sys.stderr)
        return None

    try:
        envelope = json.loads(raw)
    except json.JSONDecodeError as e:
        print(f"parse_ollama_response: invalid JSON envelope: {e}", file=sys.stderr)
        return None

    if isinstance(envelope, dict) and "error" in envelope and "response" not in envelope:
        print(f"parse_ollama_response: Ollama returned error: {envelope['error']}",
              file=sys.stderr)
        return None

    text = envelope.get("response", "") if isinstance(envelope, dict) else ""
    if not isinstance(text, str) or not text.strip():
        return None

    return _extract_json_object(text)


def _extract_json_object(text):
    """Find the first balanced {...} in text and parse it as JSON."""
    text = text.strip()

    # Strip markdown fences if present.
    fence = re.match(r"^```(?:json)?\s*\n?(.*?)\n?```\s*$", text, re.DOTALL)
    if fence:
        text = fence.group(1).strip()

    # Fast path: the whole thing parses.
    try:
        return json.loads(text)
    except json.JSONDecodeError:
        pass

    # Slow path: scan for a balanced top-level object.
    start = text.find("{")
    while start != -1:
        depth = 0
        in_str = False
        escape = False
        for i in range(start, len(text)):
            c = text[i]
            if in_str:
                if escape:
                    escape = False
                elif c == "\\":
                    escape = True
                elif c == '"':
                    in_str = False
            else:
                if c == '"':
                    in_str = True
                elif c == "{":
                    depth += 1
                elif c == "}":
                    depth -= 1
                    if depth == 0:
                        candidate = text[start:i + 1]
                        try:
                            return json.loads(candidate)
                        except json.JSONDecodeError:
                            break
        start = text.find("{", start + 1)

    print("parse_ollama_response: no balanced JSON object found", file=sys.stderr)
    return None


def apply_changes(changes):
    """Apply a list of {file, operation, content} dicts to disk.

    operation ∈ {"create", "modify", "delete"}

    Returns (applied_count, skipped_count).
    """
    applied = 0
    skipped = 0

    if not isinstance(changes, list):
        print(f"apply_changes: expected list, got {type(changes).__name__}",
              file=sys.stderr)
        return 0, 0

    for idx, change in enumerate(changes):
        if not isinstance(change, dict):
            print(f"apply_changes: change #{idx} is not an object, skipping",
                  file=sys.stderr)
            skipped += 1
            continue

        fp = (change.get("file") or "").strip()
        op = (change.get("operation") or "").strip().lower()

        if not fp:
            print(f"apply_changes: change #{idx} missing 'file', skipping",
                  file=sys.stderr)
            skipped += 1
            continue

        if op == "delete":
            if os.path.exists(fp):
                os.remove(fp)
                print(f"deleted: {fp}")
                applied += 1
            else:
                print(f"delete skipped (not found): {fp}")
                skipped += 1
        elif op in ("create", "modify"):
            content = change.get("content", "")
            if not isinstance(content, str):
                content = str(content)
            parent = os.path.dirname(fp)
            if parent:
                os.makedirs(parent, exist_ok=True)
            with open(fp, "w", encoding="utf-8") as f:
                f.write(content)
            print(f"{op}: {fp} ({len(content)} bytes)")
            applied += 1
        else:
            print(f"apply_changes: change #{idx} unknown operation '{op}', skipping",
                  file=sys.stderr)
            skipped += 1

    return applied, skipped


def main():
    """CLI entry: python3 _workflow_helpers.py parse <response.json>
                  python3 _workflow_helpers.py apply <response.json>
    """
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(2)

    cmd = sys.argv[1]

    if cmd == "parse":
        path = sys.argv[2] if len(sys.argv) > 2 else "/tmp/ollama.json"
        obj = parse_ollama_response(path)
        if obj is None:
            sys.exit(1)
        print(json.dumps(obj))
        sys.exit(0)

    if cmd == "apply":
        path = sys.argv[2] if len(sys.argv) > 2 else "/tmp/ollama.json"
        obj = parse_ollama_response(path)
        if obj is None:
            sys.exit(1)
        applied, skipped = apply_changes(obj.get("changes", []))
        print(f"applied={applied} skipped={skipped}")
        sys.exit(0 if applied > 0 else 1)

    print(f"unknown command: {cmd}", file=sys.stderr)
    sys.exit(2)


if __name__ == "__main__":
    main()