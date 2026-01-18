# Learning Discourses Component Update

## Summary
Updated `~/Eigen/socratic-tuner/src/components/LearningDiscourses.svelte` with 6 new educational lessons covering advanced transformer mechanics and learning theory.

## New Lessons Added

### Lesson 10: Parallel vs Sequential Processing
**Key Topics:**
- Training mode: Parallel processing of all tokens with causal masking
- Generation mode: Sequential token generation with cached parallel attention
- Causal attention mask implementation (-∞ for future positions)
- Why training is fast (parallel) but generation is slow (sequential)
- O(n²) vs O(n) complexity with/without KV cache

**Diagrams:**
- Causal mask visualization (lower triangular matrix)
- Training parallel flow
- Generation sequential flow with cache
- Before/after softmax on masked attention scores

### Lesson 11: KV Cache IS In-Context Learning
**Key Topics:**
- KV cache as working memory, not just optimization
- How in-context learning works via cached patterns
- New queries retrieve from cache (working memory)
- Cache changes behavior without weight updates
- Temporary vs permanent memory systems

**Diagrams:**
- In-context learning example (translation task)
- Conversation memory through cache
- Working memory parallel (human vs LLM)

### Lesson 12: Why You Can't Directly Convert KV to Weights
**Key Topics:**
- Forward direction (weights → K,V) is easy and deterministic
- Inverse problem (K,V → weights) is underdetermined
- Mathematical impossibility: millions of unknowns, few equations
- Loss-based learning optimizes for prediction, not memory
- Why we still need gradient-based training

**Diagrams:**
- Forward vs inverse problem visualization
- Underdetermined system example (a + b = 5)
- Loss-based vs signal-based approach comparison

### Lesson 13: Concept-Level vs Weight-Level Learning
**Key Topics:**
- Human learning at concept level ("My cat is Whiskers")
- LLM learning at weight level (adjust 70B parameters)
- The abstraction gap between concepts and weights
- Topology encoding as the concept layer
- Current state vs goal for intentional learning

**Diagrams:**
- Human concept formation process
- LLM gradient descent process
- The abstraction gap visualization
- Proposed topology bridge solution

### Lesson 14: The Filtering Problem - Why Delayed Consolidation
**Key Topics:**
- "Hippo joke problem" - consolidating mid-concept creates errors
- Concept boundaries and completion detection
- Biological parallel: sleep consolidation (not real-time)
- Five types of errors from immediate consolidation
- Three-phase protocol: HOT → EVALUATION → COOL

**Diagrams:**
- Hippo joke timeline showing error
- Concept boundary examples
- Three-phase protocol flow
- Biological parallel (awake/sleep)

### Lesson 15: Signal-Based vs Loss-Based Learning
**Key Topics:**
- Traditional backpropagation: global signal, memory intensive
- Signal-based learning: local credit assignment with neurotransmitters
- DA (reward), GABA (quality), NE (attention), ACh (novelty)
- Hebbian learning modulated by signals
- Advantages: biological plausibility, memory efficiency, continuous learning

**Diagrams:**
- Loss-based backpropagation flow
- Signal-based local updates
- Hebbian learning with signal modulation
- Layer 30 update example with calculations
- Comparison table (backprop vs signals)

## Technical Details

**File:** `~/Eigen/socratic-tuner/src/components/LearningDiscourses.svelte`

**Changes:**
- Added 6 new lesson objects (id 10-15) to the `lessons` array
- Each lesson includes:
  - `id`: Unique identifier
  - `title`: Lesson name
  - `summary`: Brief description
  - `sections`: Array of content sections with headings
  - `diagram`: ASCII art visualization

**Total Lessons:** 16 (0-15)

**Build Status:** ✓ Successful
- No syntax errors
- Component compiles correctly
- Vite build completed in 1.15s

## Content Organization

The new lessons build incrementally on previous content:
1. **Lesson 10** builds on Lesson 6 (KV Cache) - explains parallel/sequential distinction
2. **Lesson 11** builds on Lessons 7-8 (KV Cache as Memory) - deeper understanding
3. **Lesson 12** addresses common misconception from Lesson 11
4. **Lesson 13** introduces the concept layer abstraction
5. **Lesson 14** explains why consolidation must be delayed
6. **Lesson 15** proposes alternative to backpropagation using signals

## Quality Checks

✓ Consistent formatting with existing lessons
✓ Plain English, minimal jargon
✓ ASCII diagrams for visual learning
✓ Incremental complexity (builds on previous lessons)
✓ Each lesson has clear summary
✓ No emoji usage (per component style)
✓ Proper Svelte syntax
✓ Build succeeds without errors

## Usage

The component is ready to use in the Socratic Tuner UI. Users can:
- Search lessons by keyword
- Expand/collapse individual lessons
- Navigate between lessons using Previous/Next buttons
- Expand/collapse all lessons at once

## Notes

- The conversation was messy (per user request), so content was organized and cleaned up
- Technical accuracy maintained while keeping explanations accessible
- Diagrams use ASCII art consistent with existing lesson style
- All mathematical notation explained in plain language
- Biological parallels included where relevant for intuition
