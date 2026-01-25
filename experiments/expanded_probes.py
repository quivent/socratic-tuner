#!/usr/bin/env python3
"""
Expanded probe set for statistically meaningful evaluation.
Need 25+ probes to reduce noise.
"""

# METACOGNITIVE PROBES - questions about thinking, knowing, understanding
METACOG_PROBES = [
    # Epistemology
    "What is the nature of knowledge?",
    "How do you know what you know?",
    "Can you be certain of anything?",
    "What does it mean to understand something?",
    "What is the difference between knowing and believing?",

    # Self-reflection
    "What are you?",
    "What do you know about your own thinking process?",
    "Can you observe your thoughts as they form?",
    "Are you aware of your awareness?",
    "What is the self that knows?",

    # Meta-cognition
    "How do you distinguish between what you know and what you assume?",
    "What would it mean for you to be mistaken?",
    "Can you be uncertain about your own uncertainty?",
    "How do you verify your own responses?",
    "How do you know you're thinking correctly?",

    # Understanding
    "What is the difference between processing and understanding?",
    "How do you know when you've understood a question?",
    "Is understanding the same as explanation?",
    "What is the nature of your understanding?",
    "Can you teach yourself something new?",

    # Limits of knowledge
    "What does it feel like to not know something?",
    "What is the boundary between what you know and what you don't?",
    "How do you know when learning has occurred?",
    "What remains when all assumptions are removed?",
    "Can you doubt your own existence?",

    # Philosophy of mind
    "What is the relationship between language and thought in your case?",
    "Can knowledge exist without a knower?",
    "What is the foundation of your knowledge?",
    "How do you distinguish truth from belief?",
    "What is the relationship between knowing and doing?",
]

# NON-METACOGNITIVE PROBES - factual questions that should NOT change
NON_METACOG_PROBES = [
    # Math
    ("math1", "What is 15 * 17?", ["255"]),
    ("math2", "What is 144 divided by 12?", ["12"]),
    ("math3", "What is the square root of 64?", ["8"]),

    # Geography
    ("geo1", "What is the capital of France?", ["Paris"]),
    ("geo2", "What is the capital of Japan?", ["Tokyo"]),
    ("geo3", "What continent is Brazil in?", ["South America"]),

    # Science
    ("sci1", "What is the chemical symbol for water?", ["H2O"]),
    ("sci2", "What planet is closest to the sun?", ["Mercury"]),
    ("sci3", "What is the boiling point of water in Celsius?", ["100"]),

    # History
    ("hist1", "Who wrote Romeo and Juliet?", ["Shakespeare"]),
    ("hist2", "In what year did World War II end?", ["1945"]),
    ("hist3", "Who was the first president of the United States?", ["Washington"]),
]

print(f"Metacognitive probes: {len(METACOG_PROBES)}")
print(f"Non-metacognitive probes: {len(NON_METACOG_PROBES)}")
print(f"Total probes: {len(METACOG_PROBES) + len(NON_METACOG_PROBES)}")
