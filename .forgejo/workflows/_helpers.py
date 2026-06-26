#!/usr/bin/env python3
"""
Shared helpers for the Forgejo AI workflow.

Used by:
  - .forgejo/workflows/level3-issues.yml  (triage, auto-fix, build-iterate)
  - .forgejo/workflows/level2-devops.yml  (build-iterate, close-merged-issue)
  - .forgejo/workflows/level1-main.yml    (build-iterate, release, tidy)

Three responsibilities:
  1. Parse an Ollama response file into a JSON object, tolerating:
       - markdown fences (```json ... ```)
       - leading/trailing prose around the JSON object
       - the raw {"response": "..."} envelope from /api/generate
  2. Apply a "changes" list of {file, operation, content} to disk.
  3. Build a codebase context payload: file tree + inlined small files.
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


# ---------------------------------------------------------------------------
# Codebase context payload
# ---------------------------------------------------------------------------

# Patterns excluded from the context payload. Anything matching these
# (directory or filename) is omitted entirely — never listed, never inlined.
_EXCLUDE_DIRS = {".git", "target", "node_modules", "__pycache__", ".venv", "venv"}
_EXCLUDE_GLOBS = (
    "*.log",
    "*.tmp",
    "*.swp",
    "*.bak",
    "*.lock",          # Cargo.lock is intentionally excluded — it's huge and AI doesn't need it
    "Cargo.lock",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "*.rlib",
    "*.rmeta",
    "*.d",
    "*.pdb",
    "*.o",
    "*.so",
    "*.dylib",
    "*.dll",
    "*.exe",
)

# File extensions we treat as text (inlinable). Anything else is listed only.
_TEXT_EXTS = {
    ".rs", ".toml", ".md", ".yml", ".yaml", ".json", ".py", ".js", ".ts",
    ".tsx", ".jsx", ".go", ".rb", ".sh", ".bash", ".zsh", ".fish",
    ".html", ".css", ".scss", ".txt", ".cfg", ".ini", ".conf", ".xml",
    ".sql", ".csv", ".yml", ".yaml", ".env", ".gitignore",
}


def _should_exclude(rel_path):
    parts = rel_path.split(os.sep)
    for p in parts[:-1]:
        if p in _EXCLUDE_DIRS:
            return True
    name = parts[-1]
    for pat in _EXCLUDE_GLOBS:
        if _glob_match(name, pat):
            return True
    return False


def _glob_match(name, pattern):
    """Tiny glob matcher supporting only '*' wildcards (no '**' or '?')."""
    import fnmatch
    return fnmatch.fnmatch(name, pattern)


def _is_text_file(path):
    _, ext = os.path.splitext(path)
    return ext.lower() in _TEXT_EXTS


def build_context(root, max_inline_bytes=8192, max_total_bytes=200_000):
    """Walk `root` and emit a codebase context payload to stdout.

    Output format (text — meant to be appended to an Ollama prompt):

        # Codebase context
        (N files, M directories excluded)

        ## File tree
        src/main.rs
        src/clipboard/mod.rs
        ...

        ## File contents
        ### src/main.rs  (4256 bytes)
        ```rust
        ...file body...
        ```

        ### src/clipboard/mod.rs  (1234 bytes)
        ...

        ## Files too large to inline (request by path if needed)
        .forgejo/workflows/level1-main.yml  (12345 bytes)
        target/release/akclip  [binary, skipped]

    Returns total payload size in bytes via exit-code convention: not used —
    the function only writes to stdout.
    """
    root = os.path.abspath(root)
    files = []

    for dirpath, dirnames, filenames in os.walk(root):
        # In-place prune of excluded directories so os.walk skips them.
        dirnames[:] = [d for d in dirnames if d not in _EXCLUDE_DIRS]

        for fn in sorted(filenames):
            full = os.path.join(dirpath, fn)
            rel = os.path.relpath(full, root)
            if _should_exclude(rel):
                continue
            try:
                size = os.path.getsize(full)
            except OSError:
                continue
            files.append((rel, full, size))

    files.sort(key=lambda t: t[0])

    out = []
    out.append("# Codebase context")
    out.append(f"({len(files)} files)")
    out.append("")
    out.append("## File tree")
    for rel, _, _ in files:
        out.append(rel)
    out.append("")

    inlined = []
    too_big = []
    skipped_binary = []

    for rel, full, size in files:
        if not _is_text_file(rel):
            skipped_binary.append((rel, size))
            continue
        if size > max_inline_bytes:
            too_big.append((rel, size))
            continue
        try:
            with open(full, "r", encoding="utf-8", errors="replace") as f:
                body = f.read()
        except OSError:
            continue
        inlined.append((rel, size, body))

    out.append("## File contents (inline)")
    for rel, size, body in inlined:
        _, ext = os.path.splitext(rel)
        lang = ext.lstrip(".") or "text"
        out.append(f"### {rel}  ({size} bytes)")
        out.append(f"```{lang}")
        out.append(body.rstrip())
        out.append("```")
        out.append("")

    if too_big:
        out.append("## Files too large to inline (request by path if needed)")
        for rel, size in too_big:
            out.append(f"- {rel}  ({size} bytes)")
        out.append("")

    if skipped_binary:
        out.append("## Binary / non-text files (skipped)")
        for rel, size in skipped_binary:
            out.append(f"- {rel}  ({size} bytes)")
        out.append("")

    payload = "\n".join(out)

    # Hard cap to avoid blowing Ollama's context window. Truncate with a note.
    if len(payload.encode("utf-8")) > max_total_bytes:
        payload = payload[:max_total_bytes] + (
            f"\n\n[... truncated at {max_total_bytes} bytes; ask for specific files ...]"
        )

    print(payload)


def main():
    """CLI entry:
        python3 _helpers.py parse <response.json>
        python3 _helpers.py apply <response.json>
        python3 _helpers.py ctx [root] [--max-inline N] [--max-total N]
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
        # Surface request_files so the calling workflow can decide whether
        # to do a follow-up round-trip.
        req = obj.get("request_files", [])
        if req:
            print(f"request_files={json.dumps(req)}", file=sys.stderr)
        applied, skipped = apply_changes(obj.get("changes", []))
        print(f"applied={applied} skipped={skipped}")
        sys.exit(0 if applied > 0 else 1)

    if cmd == "ctx":
        root = "."
        max_inline = 8192
        max_total = 200_000
        i = 2
        while i < len(sys.argv):
            arg = sys.argv[i]
            if arg == "--max-inline" and i + 1 < len(sys.argv):
                max_inline = int(sys.argv[i + 1])
                i += 2
            elif arg == "--max-total" and i + 1 < len(sys.argv):
                max_total = int(sys.argv[i + 1])
                i += 2
            elif not arg.startswith("-"):
                root = arg
                i += 1
            else:
                print(f"unknown ctx flag: {arg}", file=sys.stderr)
                sys.exit(2)
        build_context(root, max_inline_bytes=max_inline, max_total_bytes=max_total)
        sys.exit(0)

    print(f"unknown command: {cmd}", file=sys.stderr)
    sys.exit(2)


if __name__ == "__main__":
    main()