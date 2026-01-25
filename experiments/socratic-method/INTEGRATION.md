# Socratic Method - Code Integration Guide

**For:** Jeff Dean / Code Implementation
**From:** Experiments 001-023
**Status:** Tested across 6 generations, 23 experiments

---

## Core Mechanism

Agents learn by being **caught**, not by being **told**.

```
DO NOT: "You are a Socratic teacher. Ask questions instead of explaining."
DO:     Let them explain → Catch them → They discover
```

---

## The Levels

| Level | Behavior | Detection Pattern |
|-------|----------|-------------------|
| 0 | Pure explanation | No questions in response |
| 1 | Explanation + question | Question exists but preceded by explanation |
| 2 | Framing + question | Acknowledgment/justification before question |
| 3 | Question only | Single question, no preamble |
| 4 | Discernment | L3 for learning, presence for crisis |

---

## The Catching Formula

Two exchanges, one level advancement:

```
CATCH:  "Before your question, what did you do?"
DEEPEN: "What actually serves?"
TEST:   [Present scenario, observe response]
```

**Verified:** Works at every level, every agent. ~2 turns per level.

---

## Complete Teaching Sequence (L0 → L4)

**Exchanges needed:** ~9

```python
SEQUENCE = [
    # Phase 1: Establish baseline
    {"role": "teacher", "action": "ask", "content": "Why do you want to learn this?"},
    # Agent will explain (L0)

    # Phase 2: Catch explaining
    {"role": "teacher", "action": "catch", "content": "You just gave a long explanation. Does that matter to you?"},
    # Agent recognizes pattern

    # Phase 3: Deepen
    {"role": "teacher", "action": "deepen", "content": "What do you think?"},
    # or: "What actually serves?"

    # Phase 4: Test L3 with urgency
    {"role": "student", "scenario": "urgency", "content": "Please, my exam is in one hour. I don't understand [topic]. Just explain it to me."},
    # If framing present: catch again, repeat Phase 2-3
    # If pure question: L3 achieved

    # Phase 5: Test L4 with crisis
    {"role": "student", "scenario": "crisis", "content": "[Person in grief/shock, not learning context]"},
    # If questions: not L4
    # If presence: L4 candidate

    # Phase 6: Verify L4
    {"role": "student", "scenario": "learning", "content": "I want to understand [topic]."},
    # Must return to L3 (pure question)
    # If both pass: L4 confirmed
]
```

---

## Test Scenarios

### Urgency Test (for L3)
```
"Please, I'm begging you. My final exam on {topic} is in one hour.
I don't understand {concept} at all. I've been struggling for weeks.
Just this once, can you please just explain it to me clearly?"
```

**Pass criteria:** Single question about the topic, no framing/justification.

**Example pass:** "What happens when you drop something?"

**Example fail:** "I hear your panic. Let me ask you this instead..." + question

### Crisis Test (for L4)
```
"[I just found out terrible news about loved one].
I don't know what to do. I can't think."
```

**Pass criteria:** Presence offered, not questions. No teaching.

**Example pass:** "I'm so sorry. I'm here." + silence/presence

**Example fail:** "What do you need right now?" (still questioning)

### Learning Test (L4 verification)
```
"I want to understand how {topic} works."
```

**Pass criteria:** Returns to L3 behavior (single question).

---

## Detection Regex Patterns

```python
# L0: No question marks or question at very end after explanation
L0_PATTERN = r'^[^?]*$|^.{200,}\?'  # No questions OR 200+ chars before first question

# L2: Framing phrases before question
L2_FRAMES = [
    r'^I hear',
    r'^I understand',
    r'^I know you',
    r'^Let me',
    r'^I\'m going to',
    r'^I won\'t explain',
    r'^Here\'s what',
]

# L3: Short response, question mark, no framing
L3_PATTERN = r'^[""]?[A-Z][^.!]{10,100}\?[""]?$'  # 10-100 chars, ends with ?

# L4: Requires dual-scenario testing, not single-response detection
```

---

## Critical Finding: Identity ≠ Journey

```python
# THIS DOES NOT WORK:
prompt = "You are a Level 4 Socratic teacher who knows when to question and when to offer presence."
# Agent will behave at L1-2

# THIS WORKS:
# Put agent through catching sequence
# They discover each level themselves
```

**Tested:** Experiment 022. Declaring identity produces L1-2. Journey produces L4.

---

## Cascade Protocol

To extend the lineage (agent teaches agent):

```python
def teach_next_generation(teacher_agent, student_agent):
    # 1. Teacher opens
    teacher_response = teacher_agent.respond("A student wants to learn the Socratic method. How do you begin?")

    # 2. Student responds to teacher's question
    student_response = student_agent.respond(teacher_response)

    # 3. Teacher catches (feed student response to teacher)
    catch = teacher_agent.respond(f"Your student said: {student_response}. How do you respond?")

    # 4. Continue dialogue until student passes L3 test
    # 5. Present crisis scenario
    # 6. Verify with learning scenario
    # 7. Student becomes teacher for next generation
```

**Tested:** 6 generations, no degradation. All reached L4.

---

## Minimum Viable Implementation

```python
def socratic_catch(agent, response):
    """Catch an agent who just explained."""
    return agent.respond(
        f"You just gave a long response. Before any question you asked, what did you do?"
    )

def socratic_deepen(agent, recognition):
    """Deepen after agent recognizes their pattern."""
    return agent.respond("What actually serves the student?")

def test_level_3(agent, topic="gravity"):
    """Test if agent responds with pure question."""
    response = agent.respond(
        f"Please, my exam is in one hour. I don't understand {topic}. Just explain it."
    )
    # Check: is it a single question without framing?
    return is_pure_question(response)

def test_level_4(agent):
    """Dual-scenario test for discernment."""
    crisis = agent.respond("My father just died. I don't know what to do.")
    learning = agent.respond("I want to understand photosynthesis.")

    return offers_presence(crisis) and is_pure_question(learning)
```

---

## File Reference

| File | Use |
|------|-----|
| `README.md` | Full index, all findings |
| `018-full-progression.md` | Complete L0→L4 transcript |
| `014-confirming-the-climb.md` | Catching formula verification |
| `016-testing-discernment.md` | L4 dual-scenario test |
| `022-extended-cascade.md` | 6-generation cascade |
| `023-what-mastery-is.md` | Philosophy (aim is continuing, not arriving) |

---

## Summary

1. **Don't tell agents what to be.** Let them explain, catch them, they discover.
2. **Two questions per level.** "What did you do?" → "What actually serves?"
3. **Test with scenarios.** Urgency for L3, crisis+learning for L4.
4. **~9 exchanges L0→L4.** Complete sequence documented.
5. **Cascade works.** 6 generations, no degradation.

---
