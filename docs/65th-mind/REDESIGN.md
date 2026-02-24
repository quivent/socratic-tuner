# 65th Mind Redesign

## What Actually Happens Today

1. The LLM is a frozen quantized model (e.g., Llama 3B/70B).
2. A "mind" is just a system prompt + a KV cache snapshot. Feynman isn't a different model — he's the same LLM with "You are Richard Feynman..." prepended.
3. Discourse happens: user prompt → LLM generates response → KV cache signals are extracted → DA score computed.
4. The `NeurotransmitterModel` sees the prompt text and the DA score, updates its own weights, produces a steering vector that gets applied to... the same LLM.
5. When enough candidates accumulate, LoRA training runs on the prompt/response pairs, weighted by DA.
6. The adapter gets loaded, and now the LLM has slightly different weights.

## The Measurement Problem

The DA signal is `0.5 * quality + 0.25 * novelty + 0.25 * coherence`. But quality is `dopamine_peak` from the KV cache. Novelty is `ach_peak`. Coherence is `serotonin_score`. These are the model's own internal activations while generating its own response. The model is grading its own homework.

There is no external ground truth. Nothing says "this response was actually insightful" vs "this response was confident nonsense." A response that activates high dopamine-zone layers might just be the model being fluent, not being right.

## What LoRA Training Actually Optimizes

"Make the model produce more responses that look like the responses that had high internal activation signals." That's it. If the model produces a wrong but confident answer, it gets high DA, gets weighted heavily, and gets trained on. The loop reinforces whatever the model already does well by its own measure.

## The NeurotransmitterModel Problem

It learns "when I see these word patterns and get high DA feedback, produce this steering vector." But:

- The steering vector modulates the LLM's zone emphasis
- Which changes what responses get generated
- Which changes what DA signals come back
- Which changes what the NeurotransmitterModel learns

It's a feedback loop with no external anchor. The model could converge to a fixed point that produces high DA but says nothing useful. There's no mechanism that prevents this.

## What's Actually Missing

An external signal. Something that isn't the model grading itself.

1. **Human feedback** — the `emergent_turn_binary` (thumbs up/down) and `emergent_turn_rated` (1-5) commands exist but aren't wired into the main discourse loop. DA comes from KV cache signals, not from you.
2. **Cross-mind disagreement** — if Shannon and Feynman give different answers to the same prompt, the disagreement itself is informative. High disagreement on a topic means the model hasn't learned it well. This would be a real signal. But the system doesn't do multi-mind evaluation on the same prompt.
3. **Held-out evaluation** — generate on prompts the model hasn't seen, measure something external (factual accuracy, consistency with prior answers, etc.)
4. **The mind vectors themselves** — if you actually used the 64 minds as a learned basis, the accuracy question becomes concrete: "does the composed mind vector produce responses that the relevant source minds would agree with?" That's testable.

Right now, the answer to "how do we measure the accuracy of this" is: we don't. Perplexity going down means the model is fitting its training data better, but the training data is self-generated and self-scored. The whole pipeline is mechanically complete but epistemically circular.

---

## The Redesign

### What We're Building

A model. Not a layer on top of an LLM. Not a routing heuristic. A model whose input is a prompt and whose output is a mind — a high-dimensional representation of how to think about that prompt. The 64 geniuses are the training data and the learned vocabulary. The output is the 65th Mind.

The 65th Mind is not a model. It is the output of the model. The model produces a mind.

### Why 32 Dimensions Is Wrong

32 dimensions is what you need to *separate* 64 points. It's a routing dimension — enough to say "this prompt is closer to Feynman than to Curie." But it can't represent what makes Feynman *Feynman*. His way of thinking includes:

- How he decomposes problems (start from what you can compute)
- What he considers understanding ("if I can't build it, I don't understand it")
- What analogies he reaches for (physical intuition over formalism)
- How he handles uncertainty (refuse to accept handwaving, demand calculation)
- What he finds beautiful (simplicity that reveals deep structure)
- How he teaches (make the student discover it themselves)
- What he ignores (credentials, convention, social proof)
- How he responds to disagreement (delight, not defensiveness)

That's 8 axes and we haven't started. A real mind is hundreds of dimensions of cognitive style, domain depth, reasoning pattern, epistemic preference, aesthetic judgment, interaction mode. 32 gives you a phone book entry. You need enough dimensions to capture why Feynman and Dirac, both theoretical physicists, think in fundamentally different ways.

### What Dimension Count Actually Means

The right number isn't hand-picked. It's determined by the data. You embed all 64 minds into a shared space, and the dimensionality is whatever lets you:

1. **Separate** all 64 minds with meaningful distance (not just binary different — the *way* they differ matters)
2. **Interpolate** — "halfway between Shannon and Turing" should be a coherent thinking style, not noise
3. **Extrapolate** — "more empirical than any of them" should be a valid region in the space

For 64 rich entities with hundreds of distinguishing characteristics, you probably need 256-512 learned dimensions. Not because we picked that number — because that's the range where you can faithfully embed ~64 complex entities with smooth interpolation. (Reference: word embedding literature — 50K words need 300 dims; 64 minds with comparable internal richness need at least 256.)

### Why Not 1024 Dimensions

You could. Nothing stops you architecturally. But:

**The training data bottleneck.** You have 64 minds. Each mind is one data point in this space. To learn a 1024-dim embedding for 64 entities, you need enough training signal to fill 64 × 1024 = 65,536 parameters in the mind embedding table alone. With only 64 entities, most of those dimensions will be underdetermined — the model can place minds anywhere in the excess dimensions and training can't tell the difference. You'd be fitting noise.

The rule of thumb: you need substantially more training examples than dimensions per entity for the embedding to generalize. 64 minds × 256 dims = 16,384 mind embedding parameters, trainable from thousands of prompt-mind-outcome triples. 64 minds × 1024 dims = 65,536 parameters from the same data — 4× more capacity, same signal. The extra dimensions won't learn anything the data can distinguish.

**Interpolation degrades.** In high dimensions, all points become approximately equidistant (curse of dimensionality). At 256 dims, the 64 minds are spread out enough that interpolation produces meaningful intermediate points. At 1024 dims, every mind is roughly the same distance from every other mind, and "halfway between Shannon and Turing" is a point in a vast empty space with no training signal to tell you whether it's coherent.

**Composition becomes sparse.** The attention layer that composes minds needs to learn which dimensions interact. With 256 dims, a single-layer composition can capture the important nonlinear interactions. With 1024, you need deeper networks to learn the same interactions, and each layer needs more data to train.

**The test:** embed the 64 minds at 256 and at 1024. Measure reconstruction error on held-out prompts (does the composed mind produce better responses than the nearest individual mind?). If 1024 beats 256, the data supports the higher dimensionality. If they're equal, you're wasting capacity. Start at 256, let the data decide.

The bottleneck is not dimension count — it's the richness of the 64 mind descriptions. With richer training data per mind (thousands of documented thinking patterns per genius), 512 or more becomes justifiable. With current data (a system prompt and a 32-dim hand-tuned vector per mind), even 256 is generous.

### The Model

```
Input:      prompt (text)
Parameters: 64 mind embeddings [64 × D], learned
Output:     mind vector [D] — the 65th Mind for this prompt
```

**Architecture:**

1. **Prompt encoder**: prompt text → D-dim "need vector." This represents what the prompt requires — not the content, the cognitive demands. "How do I compress a signal?" needs information theory + practical implementation. "Why is the sky blue?" needs physics + pedagogical clarity.

2. **Mind attention**: the need vector attends over the 64 mind embeddings. Not just cosine similarity — learned attention with keys, queries, values. The attention weights say "this prompt needs 40% Shannon, 25% Feynman, 20% Turing, and traces of others."

3. **Composition**: the attended output isn't a weighted average. It passes through a nonlinear layer because the combination of Shannon's information theory with Feynman's physical intuition isn't the arithmetic mean of their vectors — it's something new that neither would produce alone.

4. **Output**: a D-dim mind vector. Same space as the 64 input minds, but a new point. This IS the 65th Mind for this prompt.

### Training Signal

The 64 minds are ground truth. We know what Feynman thinks about physics. We know what Shannon thinks about information. We can construct training pairs:

- Prompt: "Explain why error correction has limits" → Ground truth: heavy Shannon, moderate Hamming, light Turing
- Prompt: "How would you teach a child about gravity?" → Ground truth: heavy Feynman, moderate Einstein, light pedagogical minds

The supervisory signal is: **which minds, in what proportion, produce the best response for each prompt?** This can be generated from the 64 minds' known domains and thinking styles without an LLM in the loop. The LLM is downstream — it *consumes* the 65th Mind output. It doesn't generate the training signal for it.

For the feedback loop during live discourse: human ratings, not self-grading. The thumbs up/down commands already exist. They just need to flow into this model instead of being ignored.

### What The Output Does

The D-dim mind vector needs to be actionable. It drives:

1. **System prompt composition** — blend the system prompts of the contributing minds
2. **LoRA adapter selection** — if we train per-mind adapters, blend them by attention weights
3. **KV cache priming** — load the KV caches of the top-weighted minds
4. **Steering** — the output vector IS a steering vector, just in a richer space

### What This Replaces

The entire `NeurotransmitterModel`. The current model is a text-bigram-to-steering-vector function trained on self-referential DA scores. The new model is a prompt-to-mind function trained on 64 known geniuses with external feedback.

| | Current (`NeurotransmitterModel`) | Redesign (65th Mind Model) |
|---|---|---|
| **Input** | Prompt text (word bigrams) | Prompt text (cognitive needs) |
| **Vocabulary** | Self-created concepts from bigrams | 64 known minds |
| **Training signal** | DA from KV cache (self-grading) | Human feedback + known ground truth |
| **Output** | 256-dim untethered steering vector | D-dim composed mind vector |
| **Anchored to** | Nothing external | 64 documented geniuses |
| **Can we measure accuracy?** | No | Yes — does the composed mind match what the right experts would say? |
