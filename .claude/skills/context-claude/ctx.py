#!/usr/bin/env python3
"""Report context usage for a Claude Code session.

The session's JSONL transcript records the `usage` field returned by
the API for each assistant response.

Usage:
    ctx.py [--cwd PATH] [--transcript FILE] [--json]
"""

import argparse
import json
import os
import re
import sys
from pathlib import Path

PROJECTS = Path.home() / ".claude" / "projects"
SETTINGS = Path.home() / ".claude" / "settings.json"

# The harness triggers auto-compaction when usage exceeds this ratio.
# This observed value is undocumented and can be overridden.
COMPACT_RATIO = float(os.environ.get("CTX_COMPACT_RATIO", "0.92"))


def slug(path: str) -> str:
    return re.sub(r"[^a-zA-Z0-9]", "-", path)


def find_transcript(cwd: str | None, explicit: str | None) -> Path:
    if explicit:
        return Path(explicit)
    candidates: list[Path] = []
    if cwd:
        d = PROJECTS / slug(cwd)
        if d.is_dir():
            candidates = list(d.glob("*.jsonl"))
    if not candidates:
        candidates = list(PROJECTS.glob("*/*.jsonl"))
    if not candidates:
        sys.exit("No transcript found under ~/.claude/projects/")
    return max(candidates, key=lambda p: p.stat().st_mtime)


def read(path: Path) -> list[dict]:
    out = []
    with path.open() as fh:
        for line in fh:
            line = line.strip()
            if not line:
                continue
            try:
                out.append(json.loads(line))
            except json.JSONDecodeError:
                pass
    return out


def window_for(model: str) -> tuple[int, str]:
    """Return the context window in tokens and its source label."""
    configured = ""
    try:
        configured = json.load(SETTINGS.open()).get("model", "") or ""
    except Exception:
        pass
    for src, name in ((configured, "settings.json"), (model, "transcript")):
        if "[1m]" in src:
            return 1_000_000, f"{name}: {src}"
    return 200_000, f"default (model {model or 'unknown'})"


def assistants(rows: list[dict]) -> list[dict]:
    """Return assistant responses with transcript duplicates removed."""
    seen, out = set(), []
    for r in rows:
        if r.get("type") != "assistant":
            continue
        msg = r.get("message") or {}
        if not msg.get("usage"):
            continue
        key = msg.get("id") or r.get("messageId") or r.get("requestId") or r.get("uuid")
        if key in seen:
            continue
        seen.add(key)
        out.append(r)
    return out


def occupied(usage: dict) -> int:
    return (
        usage.get("input_tokens", 0)
        + usage.get("cache_read_input_tokens", 0)
        + usage.get("cache_creation_input_tokens", 0)
    )


def estimate_split(rows: list[dict]) -> dict[str, int]:
    """Estimate the conversation breakdown in tokens (~3.7 characters per token)."""
    buckets = {"messages utilisateur": 0, "reponses assistant": 0,
               "resultats d'outils": 0, "pieces jointes": 0}

    def size(obj) -> int:
        return len(json.dumps(obj, ensure_ascii=False)) if not isinstance(obj, str) else len(obj)

    for r in rows:
        t = r.get("type")
        if t == "attachment":
            buckets["pieces jointes"] += size(r.get("attachment", ""))
        elif t == "user":
            if r.get("toolUseResult") is not None:
                buckets["resultats d'outils"] += size(r["toolUseResult"])
            else:
                buckets["messages utilisateur"] += size((r.get("message") or {}).get("content", ""))
        elif t == "assistant":
            buckets["reponses assistant"] += size((r.get("message") or {}).get("content", ""))
    return {k: int(v / 3.7) for k, v in buckets.items()}


def bar(ratio: float, width: int = 40) -> str:
    filled = min(width, int(round(ratio * width)))
    return "█" * filled + "░" * (width - filled)


def human(n: int) -> str:
    return f"{n/1000:.1f}k" if n >= 1000 else str(n)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cwd", default=os.environ.get("CLAUDE_PROJECT_DIR") or os.getcwd())
    ap.add_argument("--transcript")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()

    path = find_transcript(a.cwd, a.transcript)
    rows = read(path)
    turns = assistants(rows)
    if not turns:
        sys.exit(f"No assistant response with usage data in {path}")

    last = turns[-1]["message"]
    used = occupied(last["usage"])
    model = last.get("model", "")
    win, win_src = window_for(model)
    limit = int(win * COMPACT_RATIO)

    baseline = occupied(turns[0]["message"]["usage"])
    split = estimate_split(rows)
    out_total = sum(t["message"]["usage"].get("output_tokens", 0) for t in turns)

    data = {
        "transcript": str(path),
        "session": turns[-1].get("sessionId"),
        "model": model,
        "window": win,
        "window_source": win_src,
        "used": used,
        "used_pct": round(100 * used / win, 1),
        "compact_at": limit,
        "margin": limit - used,
        "turns": len(turns),
        "baseline_overhead": baseline,
        "output_total": out_total,
        "split_estimate": split,
    }

    if a.json:
        print(json.dumps(data, indent=2, ensure_ascii=False))
        return

    print(f"Session   {data['session']}  ({len(turns)} turns, model {model})")
    print(f"Window    {human(win)} tokens  [{win_src}]")
    print()
    print(f"  {bar(used / win)}  {data['used_pct']}%")
    print(f"  {human(used)} / {human(win)} used")
    print()
    print(f"Auto-compaction at ~{human(limit)} ({int(COMPACT_RATIO*100)}%)"
          f"  ->  remaining margin {human(max(0, limit - used))}")
    if used >= limit:
        print("  /!\\ Threshold reached. Compaction may run on the next turn.")
    print()
    print("Breakdown")
    print(f"  baseline overhead (system + tools + CLAUDE.md + memory)  ~{human(baseline)}"
          "   [MESURÉ on first call]")
    # Keep the existing split_estimate JSON keys.
    split_labels = {
        "messages utilisateur": "user messages",
        "reponses assistant": "assistant responses",
        "resultats d'outils": "tool results",
        "pieces jointes": "attachments",
    }
    for k, v in sorted(split.items(), key=lambda kv: -kv[1]):
        if v:
            print(f"  {split_labels[k]:<52} ~{human(v)}   [estimated]")
    print()
    print(f"Total tokens generated (outside context): {human(out_total)}")


if __name__ == "__main__":
    main()
