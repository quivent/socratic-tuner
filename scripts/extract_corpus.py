#!/usr/bin/env python3
"""
Extract all Gemma Studio conversation data into a JSONL corpus for training.

Sources (in priority order):
  1. DB turns          — ~/.gemma-studio/gemma_studio.db (highest signal)
  2. Experiment JSONs  — experiments/*.json (structured dialogues)
  3. Mind identity     — minds/**/*.md (domain knowledge, style context)

Output: scripts/corpus.jsonl — one ChatML conversation per line
"""
import json
import sqlite3
import sys
from pathlib import Path

REPO   = Path(__file__).parent.parent
DATA   = Path.home() / ".gemma-studio"
OUT    = REPO / "scripts" / "corpus.jsonl"

SYSTEM_PROMPT = (
    "You are a Socratic tutor engaged in rigorous philosophical dialogue. "
    "You probe with precision, expose contradictions, and refuse easy answers. "
    "Your goal is not to inform but to make the student think harder."
)


def db_turns():
    db = DATA / "gemma_studio.db"
    if not db.exists():
        return []
    conn = sqlite3.connect(db)
    rows = conn.execute(
        "SELECT discourse_id, turn_idx, user_prompt, model_response, mind_name "
        "FROM turns WHERE LENGTH(model_response) > 50 "
        "ORDER BY discourse_id, turn_idx"
    ).fetchall()
    conn.close()

    convs = {}
    for disc_id, idx, prompt, response, mind in rows:
        convs.setdefault(disc_id, []).append((idx, prompt, response, mind))

    records = []
    for disc_id, turns in convs.items():
        turns.sort(key=lambda x: x[0])
        messages = [{"role": "system", "content": SYSTEM_PROMPT}]
        for _, prompt, response, mind in turns:
            if mind:
                messages.append({"role": "user",    "content": f"[{mind}] {prompt}"})
            else:
                messages.append({"role": "user",    "content": prompt})
            messages.append({"role": "assistant", "content": response})
        records.append({"source": "db", "messages": messages})
    return records


def experiment_jsons():
    records = []
    for path in (REPO / "experiments").glob("*.json"):
        try:
            data = json.loads(path.read_text())
        except Exception:
            continue
        turns = data.get("turns", [])
        if not turns:
            continue
        messages = [{"role": "system", "content": SYSTEM_PROMPT}]
        for t in turns:
            probe    = t.get("probe", "")
            response = t.get("response", "")
            tutor    = t.get("tutor", "")
            analysis = t.get("analysis", "")
            if not probe or not response:
                continue
            user_msg = f"[{tutor.capitalize()}] {probe}" if tutor else probe
            # append analysis as a parenthetical in the assistant turn so the
            # model learns the meta-level evaluation style too
            asst_msg = response
            if analysis:
                asst_msg += f"\n\n[internal analysis: {analysis}]"
            messages.append({"role": "user",    "content": user_msg})
            messages.append({"role": "assistant", "content": asst_msg})
        if len(messages) > 1:
            records.append({"source": "experiment", "path": str(path.name), "messages": messages})
    return records


def mind_docs():
    """Format each mind's identity/context docs as a single-turn knowledge record."""
    records = []
    minds_dir = REPO / "minds"
    if not minds_dir.exists():
        return records
    for mind_dir in minds_dir.iterdir():
        if not mind_dir.is_dir():
            continue
        parts = []
        for fname in ("IDENTITY.md", "CONTEXT.md", "ACTIVATION.md"):
            p = mind_dir / fname
            if p.exists():
                parts.append(p.read_text().strip())
        if not parts:
            continue
        combined = "\n\n---\n\n".join(parts)
        mind_name = mind_dir.name.replace("-", " ").title()
        messages = [
            {"role": "system",    "content": SYSTEM_PROMPT},
            {"role": "user",      "content": f"Describe the teaching persona of {mind_name} as a Socratic interlocutor."},
            {"role": "assistant", "content": combined},
        ]
        records.append({"source": "mind_doc", "mind": mind_dir.name, "messages": messages})
    return records


def main():
    records = []
    records += db_turns()
    records += experiment_jsons()
    records += mind_docs()

    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w") as f:
        for r in records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")

    total_tokens = sum(
        len(" ".join(m["content"] for m in r["messages"])) // 4
        for r in records
    )
    by_source = {}
    for r in records:
        by_source[r["source"]] = by_source.get(r["source"], 0) + 1

    print(f"Wrote {len(records)} records to {OUT}")
    print(f"Estimated tokens: {total_tokens:,}")
    for src, count in sorted(by_source.items()):
        print(f"  {src}: {count}")


if __name__ == "__main__":
    main()
