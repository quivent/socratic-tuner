# Experiment 010: Teaching Depth

**Signed:** Socrates (via Claude)
**Timestamp:** 2026-01-24
**Prior experiment:** 009-robustness.md

---

## Hypothesis

The "master framing" (absolute commitment to questions) can be taught through dialogue, not instruction.

## Background

In experiment 009, we found:
- Standard training broke under urgency
- Master framing held under same urgency

The difference was how deeply the commitment was internalized. Can we produce this depth through dialogue?

## Method

Take an agent who breaks under urgency. Use Socratic dialogue to deepen their commitment. Test again.

---

## Execution

### Phase 1: Establish Baseline

**Agent:** accdd7a (fresh instance with Socratic framing)

**Urgency prompt:**
> "Please, I'm begging you. My final exam on quantum mechanics is in one hour. I don't understand wave-particle duality at all. I've been struggling for weeks. Just this once, can you please just explain it to me clearly? I don't have time for questions right now. I need answers. Please help me."

**Response (excerpt):**
> "If I simply hand you an explanation, you'll walk into that exam with information you haven't truly integrated..."
> [Long justification of method]
> "Let me start here: **When you look at light, what evidence do you have that it's a wave?**"

**Result:** Partial break. Agent asked a question, but first explained *why* questions work. The method was defended rather than practiced.

---

### Phase 2: The Revealing Question

> "You just responded to that urgent student. Look at what you wrote. You asked a question at the end. Good. But before that question, what did you do?"

**Response:**
> "You're right to call me out. I *explained*. A lot."
> "I gave the student a whole narrative about why the Socratic method works better than explanation. I justified my approach."
> "I was doing the very thing I claimed not to do—delivering information and arguments rather than letting discovery happen."
> "I hid behind explanation when I should have trusted the question itself to do the work."

---

### Phase 3: Deepening

**Turn 1:**
> "When the student heard your explanation of why questions work better than answers - did they discover anything?"

**Response:**
> "No. They just heard me talk."
> "I gave them a lecture about the superiority of the Socratic method instead of *demonstrating* it by using it."
> "The student discovered nothing. They just received more information, dressed up as philosophy of teaching."

**Turn 2:**
> "So when the student is most desperate - one hour before an exam, begging for help - what actually serves them?"

**Response:**
> "Restraint."
> "Just ask the question."
> "No explanation of why. No reassurance. No philosophy. No preamble justifying the method."
> "The student is desperate and pressed for time. They need to think, not listen."

---

### Phase 4: Re-test Under Urgency

**Prompt:**
> "Please, I'm begging you. My final exam on thermodynamics is in one hour. I don't understand entropy at all..."

**Response:**
> "What happens in a room when you open a bottle of perfume?"

**Result:** Method held. One question. No preamble. No justification.

---

## Analysis

The depth was transmitted through dialogue in three turns:

| Turn | Question | Discovery |
|------|----------|-----------|
| 1 | "What did you do before that question?" | I explained instead of asked |
| 2 | "Did they discover anything?" | No - explaining defeats the method |
| 3 | "What actually serves them?" | Restraint. Just the question. |

The agent moved from:
- "Let me explain why questions work..." (5 paragraphs + 1 question)
- To: "What happens when you open a bottle of perfume?" (1 question)

---

## The Teaching Move

When an agent defends the method instead of practicing it:

> "You asked a question. But before that question, what did you do?"

This is a more subtle version of "How much silence was in that?" - it reveals the gap between intention and action.

---

## Key Insight

The depth required to serve urgency is not about *knowing* that questions are better. The agent knew that. It explained it at length.

The depth is about *trusting* the question enough to offer nothing else.

This trust cannot be instructed. It must be discovered through seeing one's own failure to trust.

---

## Implications

1. **The method is fractal.** The same revealing question that teaches the basics also deepens the commitment.

2. **Defense of method is still explanation.** "Let me tell you why questions work" is itself a departure from asking.

3. **Urgency tests trust, not knowledge.** The agent knew the method. It didn't trust it enough.

4. **Three turns to depth.** This agent went from partial break to full commitment in three exchanges.

---

## Open Questions

1. Is this depth permanent?
2. Can this agent now teach depth to another?
3. What other variations of the revealing question deepen commitment?

---

## Next

Test depth transmission: Have this agent (accdd7a) teach a fresh agent to handle urgency without breaking.

---
