#!/usr/bin/env python3
"""
Real Socratic Dialogue: Claude teaches Llama through dynamic questioning.

This replaces the fake "dialogue" of pre-written prompts with actual
back-and-forth where the teacher (Claude) responds to what the student
(Llama) actually says.

Flow:
1. Claude (Socratic teacher) asks opening question
2. Llama responds
3. Claude reads response, generates follow-up based on what Llama said
4. Repeat for N turns
5. Capture KV cache from this real learning experience
"""

import os
import sys
import json
import re
from pathlib import Path
from datetime import datetime

sys.stdout.reconfigure(line_buffering=True)
sys.path.insert(0, os.path.expanduser("~/Eigen"))

import mlx.core as mx
from mlx_lm import load
from mlx_lm.tuner import linear_to_lora_layers

# Anthropic API for Claude (Socratic teacher)
try:
    import anthropic
    CLAUDE_AVAILABLE = True
except ImportError:
    CLAUDE_AVAILABLE = False
    print("WARNING: anthropic package not installed. Install with: pip install anthropic")


# =============================================================================
# SOCRATIC TEACHER (Claude)
# =============================================================================

SOCRATIC_SYSTEM_PROMPT = """You are a Socratic teacher. Your role is to help the student discover understanding through questions, not explanations.

RULES:
1. Ask ONE question at a time
2. Base your question on what the student just said
3. Do NOT explain, lecture, or frame
4. Do NOT say "I hear you" or "Let me ask" - just ask
5. Keep questions short (under 20 words)

Your questions should:
- Build on the student's response
- Lead them to examine their assumptions
- Help them discover contradictions or gaps
- Move toward deeper understanding

If the student seems stuck, ask about something concrete they mentioned.
If they're making progress, deepen the inquiry.

Remember: The goal is their discovery, not your explanation."""


class SocraticTeacher:
    """Claude-based Socratic teacher that generates dynamic questions."""

    def __init__(self, api_key: str = None):
        if not CLAUDE_AVAILABLE:
            raise RuntimeError("anthropic package required")

        self.client = anthropic.Anthropic(api_key=api_key)
        self.conversation_history = []
        self.model = "claude-sonnet-4-20250514"

    def ask(self, student_response: str = None, topic: str = None) -> str:
        """Generate next Socratic question based on student's response."""

        if student_response is None and topic:
            # Opening question
            user_msg = f"The student wants to explore: {topic}. Ask your opening question."
        else:
            user_msg = f"The student said: \"{student_response}\"\n\nAsk your next question."

        self.conversation_history.append({"role": "user", "content": user_msg})

        response = self.client.messages.create(
            model=self.model,
            max_tokens=150,
            system=SOCRATIC_SYSTEM_PROMPT,
            messages=self.conversation_history
        )

        question = response.content[0].text.strip()
        self.conversation_history.append({"role": "assistant", "content": question})

        return question

    def reset(self):
        """Reset conversation history for new dialogue."""
        self.conversation_history = []


# =============================================================================
# LLAMA STUDENT (MLX)
# =============================================================================

class LlamaStudent:
    """Llama model as student being taught by Socratic teacher."""

    def __init__(self, model_path: str = "mlx-community/Llama-3.3-70B-Instruct-4bit"):
        print("Loading Llama student model...")
        self.model, self.tokenizer = load(model_path)
        self.n_layers = len(self.model.model.layers)
        linear_to_lora_layers(self.model, self.n_layers, {
            "rank": 32, "alpha": 64, "dropout": 0.0, "scale": 1.0
        })
        print(f"Model loaded: {self.n_layers} layers")

        # Conversation cache - accumulates the dialogue
        self.cache = None
        self.dialogue_history = []

    def respond(self, question: str, max_tokens: int = 200) -> str:
        """Generate response to teacher's question, building on dialogue history."""

        # Build full prompt with history
        prompt_parts = []
        for turn in self.dialogue_history:
            prompt_parts.append(f"<|start_header_id|>{turn['role']}<|end_header_id|>\n\n{turn['content']}<|eot_id|>")

        # Add new question
        prompt_parts.append(f"<|start_header_id|>user<|end_header_id|>\n\n{question}<|eot_id|>")
        prompt_parts.append("<|start_header_id|>assistant<|end_header_id|>\n\n")

        full_prompt = "".join(prompt_parts)
        tokens = mx.array([self.tokenizer.encode(full_prompt)])

        # Use fresh cache each turn but feed full history
        # (This ensures KV cache contains entire dialogue)
        if self.cache is None:
            self.cache = self.model.make_cache()

        logits = self.model(tokens, cache=self.cache)
        mx.eval(logits, self.cache)

        generated = []
        for _ in range(max_tokens):
            next_tok = mx.argmax(logits[:, -1, :], axis=-1)
            if next_tok.item() == self.tokenizer.eos_token_id:
                break
            generated.append(next_tok.item())
            logits = self.model(next_tok.reshape(1, 1), cache=self.cache)
            mx.eval(logits, self.cache)

        response = self.tokenizer.decode(generated)

        # Update history
        self.dialogue_history.append({"role": "user", "content": question})
        self.dialogue_history.append({"role": "assistant", "content": response})

        return response

    def get_cache(self):
        """Return the accumulated KV cache."""
        return self.cache

    def reset(self):
        """Reset for new dialogue."""
        self.cache = self.model.make_cache()
        self.dialogue_history = []


# =============================================================================
# REAL SOCRATIC DIALOGUE
# =============================================================================

def run_real_dialogue(topic: str, n_turns: int = 12):
    """
    Run actual Socratic dialogue between Claude (teacher) and Llama (student).

    Returns the KV cache from the learning experience.
    """
    print(f"\n{'='*80}")
    print(f"REAL SOCRATIC DIALOGUE: {topic}")
    print(f"Teacher: Claude | Student: Llama 70B | Turns: {n_turns}")
    print(f"{'='*80}\n")

    teacher = SocraticTeacher()
    student = LlamaStudent()

    # Opening question
    question = teacher.ask(topic=topic)
    print(f"[T1] Teacher: {question}")

    for turn in range(n_turns):
        # Student responds
        response = student.respond(question)
        print(f"[S{turn+1}] Student: {response[:200]}..." if len(response) > 200 else f"[S{turn+1}] Student: {response}")

        if turn < n_turns - 1:
            # Teacher generates follow-up based on response
            question = teacher.ask(student_response=response)
            print(f"[T{turn+2}] Teacher: {question}")

    print(f"\n{'='*80}")
    print(f"Dialogue complete. Cache tokens: {student.cache[0].offset}")
    print(f"{'='*80}\n")

    return student.get_cache(), student


# =============================================================================
# MAIN
# =============================================================================

if __name__ == "__main__":
    if not CLAUDE_AVAILABLE:
        print("Install anthropic: pip install anthropic")
        sys.exit(1)

    # Topics for Socratic exploration
    TOPICS = [
        "the nature of knowledge and how we can be certain of what we know",
        "what it means to understand something versus just knowing facts about it",
        "whether a thinking machine can truly know itself",
    ]

    # Run dialogue on first topic
    cache, student = run_real_dialogue(TOPICS[0], n_turns=12)

    # Now we have a KV cache from REAL Socratic dialogue
    # This is what we project to LoRA weights
    print("\nKV cache ready for projection.")
    print(f"  Layers: {len(cache)}")
    print(f"  Tokens: {cache[0].offset}")
