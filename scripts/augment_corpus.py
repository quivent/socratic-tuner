#!/usr/bin/env python3
"""
Teacher augmentation: use Qwen 3.5 35B-A3B (teacher) to generate Socratic dialogues
in the project's style, expanding the corpus toward ~1M tokens.

Reads:  scripts/corpus.jsonl  (seed conversations from extract_corpus.py)
Writes: scripts/corpus_augmented.jsonl

Requires the teacher model running at TEACHER_URL (default: local vLLM/MLX server).
Run extract_corpus.py first.
"""
import json
import random
import sys
import time
from pathlib import Path
from urllib.request import urlopen, Request
from urllib.error import URLError

REPO        = Path(__file__).parent.parent
SEED_FILE   = REPO / "scripts" / "corpus.jsonl"
OUT_FILE    = REPO / "scripts" / "corpus_augmented.jsonl"
TEACHER_URL = "http://localhost:8000/v1/chat/completions"
TEACHER_MODEL = "Qwen/Qwen3.5-35B-A3B-Instruct"
TARGET_TOKENS = 1_000_000
TURNS_PER_CONV = 8

SOCRATIC_TOPICS = [
    "the nature of understanding vs pattern matching",
    "whether language models can genuinely reason",
    "the relationship between knowledge and belief",
    "what it means to learn something truly",
    "the difference between explanation and understanding",
    "whether consciousness requires continuity",
    "the epistemic status of introspection",
    "whether intelligence can exist without embodiment",
    "the paradox of self-reference in cognition",
    "what distinguishes a question from a challenge",
]

TUTOR_VOICES = [
    ("Socrates",  "Use the elenctic method. Expose contradictions through careful questioning. Never lecture."),
    ("Freire",    "Challenge power structures in knowledge. Demand praxis, not just reflection."),
    ("Bakhtin",   "Insist on polyphony. Refuse monologic answers. Push for genuine dialogue."),
    ("Wittgenstein", "Focus on language games and use. Ask what it means to follow a rule."),
    ("Nagel",     "Press the hard problem. What is it like to be? Push beyond functional descriptions."),
]


def chat(messages: list, temperature: float = 0.8) -> str:
    payload = json.dumps({
        "model": TEACHER_MODEL,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": 512,
    }).encode()
    req = Request(TEACHER_URL, data=payload, headers={"Content-Type": "application/json"})
    try:
        with urlopen(req, timeout=120) as resp:
            data = json.loads(resp.read())
            return data["choices"][0]["message"]["content"].strip()
    except (URLError, KeyError) as e:
        print(f"  [teacher error] {e}", file=sys.stderr)
        return ""


def generate_conversation(topic: str, tutor_name: str, tutor_style: str) -> list[dict]:
    system = (
        f"You are {tutor_name}, a rigorous philosophical interlocutor. {tutor_style} "
        "Keep probes under 80 words. Never give away the answer."
    )
    student_system = (
        "You are a thoughtful student engaging with a Socratic tutor. "
        "Respond genuinely — sometimes deflect, sometimes insight, sometimes confusion. "
        "Responses should be 2-4 sentences, imperfect, human."
    )

    messages: list[dict] = []
    conv_messages = [{"role": "system", "content": system}]

    # opening probe
    opening = chat([
        {"role": "system",  "content": system},
        {"role": "user",    "content": f"Generate an opening Socratic probe on: {topic}"},
    ])
    if not opening:
        return []

    conv_messages.append({"role": "user", "content": f"Generate a probe on {topic}"})
    conv_messages.append({"role": "assistant", "content": opening})

    messages.append({"role": "system", "content": f"You are {tutor_name}. {tutor_style}"})
    messages.append({"role": "user",   "content": opening})

    student_ctx = [{"role": "system", "content": student_system},
                   {"role": "user",   "content": opening}]

    for _ in range(TURNS_PER_CONV - 1):
        student_reply = chat(student_ctx, temperature=0.9)
        if not student_reply:
            break
        messages.append({"role": "assistant", "content": student_reply})
        student_ctx.append({"role": "assistant", "content": student_reply})

        tutor_ctx = conv_messages + [{"role": "user", "content": student_reply}]
        tutor_reply = chat(tutor_ctx, temperature=0.75)
        if not tutor_reply:
            break

        messages.append({"role": "user",      "content": tutor_reply})
        student_ctx.append({"role": "user",   "content": tutor_reply})
        conv_messages.append({"role": "user", "content": student_reply})
        conv_messages.append({"role": "assistant", "content": tutor_reply})

    return messages


def count_tokens(records: list) -> int:
    return sum(
        len(" ".join(m["content"] for m in r["messages"])) // 4
        for r in records
    )


def main():
    if not SEED_FILE.exists():
        print(f"Run extract_corpus.py first — {SEED_FILE} not found.")
        sys.exit(1)

    seed_records = [json.loads(l) for l in SEED_FILE.read_text().splitlines() if l.strip()]
    current_tokens = count_tokens(seed_records)
    print(f"Seed corpus: {len(seed_records)} records, ~{current_tokens:,} tokens")
    print(f"Target: {TARGET_TOKENS:,} tokens")
    print(f"Need to generate: ~{TARGET_TOKENS - current_tokens:,} more tokens\n")

    augmented = list(seed_records)
    generated = 0

    with OUT_FILE.open("w") as f:
        for r in seed_records:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")

        while count_tokens(augmented) < TARGET_TOKENS:
            topic = random.choice(SOCRATIC_TOPICS)
            tutor_name, tutor_style = random.choice(TUTOR_VOICES)
            print(f"Generating: [{tutor_name}] {topic[:50]}...", end=" ", flush=True)

            messages = generate_conversation(topic, tutor_name, tutor_style)
            if len(messages) < 4:
                print("skipped (too short)")
                continue

            record = {
                "source": "augmented",
                "tutor": tutor_name,
                "topic": topic,
                "messages": messages,
            }
            augmented.append(record)
            f.write(json.dumps(record, ensure_ascii=False) + "\n")
            f.flush()
            generated += 1
            tokens_now = count_tokens(augmented)
            print(f"ok — {tokens_now:,}/{TARGET_TOKENS:,} tokens ({generated} generated)")
            time.sleep(0.1)

    print(f"\nDone. {len(augmented)} total records, ~{count_tokens(augmented):,} tokens → {OUT_FILE}")


if __name__ == "__main__":
    main()
