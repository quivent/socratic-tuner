<script>
  /**
   * Learning Discourses - Educational conversations about transformer mechanics
   * Builds understanding incrementally through structured lessons
   */

  import { writable } from 'svelte/store';

  // Lesson state management
  let currentLesson = writable(0);
  let expandedLessons = writable(new Set([0])); // First lesson expanded by default
  let searchQuery = '';

  // Lesson definitions
  const lessons = [
    {
      id: 0,
      title: "Words to Tokens to Vectors",
      summary: "How text becomes numbers the model can process",
      sections: [
        {
          heading: "The Three Steps",
          content: `Text doesn't go directly into the transformer. It takes three transformations:

1. **Text to Tokens**: "Hello world" → ["Hello", " world"] → [15496, 1917]
2. **Tokens to IDs**: Each token has a unique integer ID (0-128,255)
3. **IDs to Vectors**: Each ID looks up a row in the embedding matrix → 8192 numbers`
        },
        {
          heading: "What is a Vector?",
          content: `A vector is just a list of numbers. For Llama 3.3 70B, each token becomes 8192 numbers.

Think of it like coordinates in an 8192-dimensional space. Similar words end up near each other in this space:
- "cat" and "dog" are close (both animals)
- "cat" and "quantum" are far (different domains)

These 8192 numbers capture the MEANING of the token in a way the model can compute with.`
        },
        {
          heading: "Why 8192?",
          content: `The dimension size (8192 for 70B) is called "hidden size" or "d_model". Why this number?

- **More dimensions = more capacity** to represent meaning
- **But also = more computation** (memory, speed costs)
- Different model sizes use different dimensions:
  - 1B models: 2048 dimensions
  - 3B models: 3072 dimensions
  - 70B models: 8192 dimensions

It's a design choice balancing capability vs. efficiency.`
        },
        {
          heading: "The Shape of Data",
          content: `When processing text, the shape looks like:

**[batch_size, sequence_length, 8192]**

- batch_size: how many sequences at once (usually 1 during chat)
- sequence_length: how many tokens in the input (could be 10, 100, 2000...)
- 8192: the hidden dimension (same for every token)

Example: "Hello world" (2 tokens) → [1, 2, 8192]
Example: 50-token prompt → [1, 50, 8192]`
        },
        {
          heading: "Code Example",
          code: `# Pseudocode
text = "Hello world!"
tokens = tokenizer.encode(text)  # [15496, 1917, 0]
embedding_matrix = model.get_embedding_layer()  # [128256, 8192]

vectors = []
for token_id in tokens:
    vector = embedding_matrix[token_id]  # Get row for this token
    vectors.append(vector)  # 8192 numbers

# Result: 3 tokens × 8192 dimensions = [3, 8192] tensor`
        }
      ],
      diagram: `
INPUT TEXT: "The cat sat"
     │
     ▼
TOKENIZER
     │
     ▼
TOKEN IDs: [791, 8415, 7731]
     │
     ▼
EMBEDDING MATRIX [128256 × 8192]
     │
     ├─► Row 791  → [0.023, -0.145, 0.891, ..., 0.234]  ← "The"
     ├─► Row 8415 → [0.156, 0.023, -0.456, ..., 0.091]  ← "cat"
     └─► Row 7731 → [0.891, -0.234, 0.567, ..., -0.123] ← "sat"
          │
          ▼
     OUTPUT: [3, 8192] tensor ready for Layer 0`
    },
    {
      id: 1,
      title: "What Flows Through the Model",
      summary: "Understanding parameters vs activations",
      sections: [
        {
          heading: "Two Types of Data",
          content: `There are TWO fundamentally different types of data in a neural network:

**1. Parameters/Weights**: The learned knowledge
- 70 billion numbers in "70B"
- FIXED during inference
- Stored in safetensors files on disk
- Changed only during training/finetuning

**2. Activations**: The flowing data
- Computed fresh for each input
- Temporary (exists only during this forward pass)
- Different for "Hello" vs "Goodbye"
- This is what we call "hidden states"`
        },
        {
          heading: "Hidden State = Activation",
          content: `When people say "hidden state", they mean activations - the intermediate values flowing through the model RIGHT NOW.

NOT weights. NOT parameters.

The hidden state is what the model is "thinking" for this specific input.

Example:
- Input: "The cat" → Hidden state after Layer 5 → [2, 8192] of temporary numbers
- Input: "Quantum physics" → Different hidden state after Layer 5
- But the WEIGHTS in Layer 5 are the same for both!`
        },
        {
          heading: "The 8192 Numbers",
          content: `Each token's vector (8192 numbers) flows through the model and gets transformed:

**After embedding**: [0.23, -0.45, 0.89, ...]
**After Layer 0**: [0.15, -0.23, 1.45, ...]  ← Changed by Layer 0's weights
**After Layer 1**: [0.34, 0.12, -0.67, ...]  ← Changed by Layer 1's weights
...
**After Layer 79**: [2.34, -1.23, 0.45, ...]  ← Final hidden state

The weights transform the activations layer by layer.`
        },
        {
          heading: "Why This Matters",
          content: `Understanding this distinction is critical:

**Weights are knowledge**: What the model learned during training
- Stored permanently
- Shared across all inputs
- Updated during finetuning

**Activations are computation**: What the model is thinking right now
- Temporary scratch work
- Different for each input
- KV cache stores some activations (Keys and Values)

When we measure "neurotransmitter signals", we're measuring properties of ACTIVATIONS (specifically in the KV cache), NOT weights.`
        }
      ],
      diagram: `
WEIGHTS (Parameters)           ACTIVATIONS (Hidden States)
───────────────────           ────────────────────────────
Stored in files               Computed in RAM
70B numbers total             Varies by input length
Fixed during inference        Fresh each forward pass
Universal (same for all)      Specific (unique per input)

FLOW:
Input "Hello"
     │
     ▼
[Embedding] ──weights──► Hidden State [1,1,8192]
     │
     ▼
[Layer 0] ──weights──► Hidden State [1,1,8192] ← Different numbers now!
     │
     ▼
[Layer 1] ──weights──► Hidden State [1,1,8192] ← Changed again!
     │
   (repeat 80 times)
     │
     ▼
Output probabilities`
    },
    {
      id: 2,
      title: "The 80 Layers",
      summary: "Identical structure, different learned behavior",
      sections: [
        {
          heading: "Stack of Identical Blocks",
          content: `Llama 3.3 70B has 80 transformer blocks, each with IDENTICAL architecture:

**Each layer contains:**
1. Multi-head attention (split into 64 query heads, 8 KV heads)
2. Feed-forward network (MLP with gate, up, down projections)
3. Layer normalization (before each sub-block)
4. Residual connections (skip connections)

The CODE for Layer 0 is the same as Layer 79.
But the WEIGHTS are different (learned during training).`
        },
        {
          heading: "Input/Output Shape",
          content: `Every layer has the same input/output shape:

**Input**: [batch, seq_len, 8192]
**Output**: [batch, seq_len, 8192]

This means layers can stack perfectly:
- Layer 0 outputs [?, ?, 8192]
- Layer 1 expects input [?, ?, 8192]
- Layer 1 outputs [?, ?, 8192]
- Layer 2 expects input [?, ?, 8192]
- ... and so on

The 8192 dimension stays constant through all 80 layers.
Only the VALUES change, not the shape.`
        },
        {
          heading: "The Sequence",
          content: `Data flows sequentially through all 80 layers:

**Embedding output** → Layer 0 input
**Layer 0 output** → Layer 1 input
**Layer 1 output** → Layer 2 input
...
**Layer 78 output** → Layer 79 input
**Layer 79 output** → Vocabulary projection

Each layer refines the representation, building up more abstract features.`
        },
        {
          heading: "What Each Layer Learns",
          content: `Although all layers have identical structure, they learn different things through training:

**Early layers (0-20)**:
- Syntax, grammar, token relationships
- "Is this a noun or verb?"
- "What's the subject of this sentence?"

**Middle layers (20-60)**:
- Semantics, meaning, concepts
- "What topic is this about?"
- "What's the relationship between these ideas?"

**Late layers (60-80)**:
- Task-specific behavior
- "What response style should I use?"
- "What token should I predict next?"`
        },
        {
          heading: "Observed Layer Zones",
          content: `During Socratic finetuning experiments, we observed different layers change by different amounts:

**Layers 0-10**: +1.6% delta (input encoding - "Glutamate zone")
**Layers 11-20**: -2.5% delta (NEGATIVE! Inhibition - "GABA zone")
**Layers 21-50**: +26.2% delta (processing/learning - "ACh zone")
**Layers 51-70**: +38.4% delta (amplification - "NE zone")
**Layers 71-80**: +36.2% delta (behavioral output - "DA zone")

These are OBSERVATIONS from experiments, not architectural design choices.
The zones emerge from learning, not from different code.`
        }
      ],
      diagram: `
LAYER STRUCTURE (all 80 are identical):

┌──────────────────────────────────┐
│  Layer N (N = 0 to 79)           │
├──────────────────────────────────┤
│  Input: [batch, seq, 8192]       │
│          │                       │
│          ▼                       │
│  ┌─────────────────┐             │
│  │ Layer Norm      │             │
│  └────────┬────────┘             │
│           │                      │
│           ▼                      │
│  ┌─────────────────┐             │
│  │ Multi-Head      │             │
│  │ Attention       │ ◄─── KV Cache lives here!
│  │ (64Q, 8KV)      │             │
│  └────────┬────────┘             │
│           │                      │
│           ▼                      │
│  ┌─────────────────┐             │
│  │ Add & Norm      │             │
│  └────────┬────────┘             │
│           │                      │
│           ▼                      │
│  ┌─────────────────┐             │
│  │ Feed-Forward    │             │
│  │ (MLP)           │             │
│  └────────┬────────┘             │
│           │                      │
│           ▼                      │
│  ┌─────────────────┐             │
│  │ Add & Norm      │             │
│  └────────┬────────┘             │
│           │                      │
│  Output: [batch, seq, 8192]      │
└──────────────────────────────────┘

80 of these, stacked sequentially`
    },
    {
      id: 3,
      title: "Attention Heads - Splitting the Work",
      summary: "Parallel specialists looking for different patterns",
      sections: [
        {
          heading: "Why Split?",
          content: `Instead of one giant attention operation with 8192 dimensions, we split into multiple smaller "heads":

**Without heads**: One 8192-dim attention
**With heads**: 64 parallel 128-dim attentions

Why?
- Different heads can specialize in different patterns
- One head might focus on grammar
- Another on semantic relationships
- Another on long-range dependencies

It's like having 64 specialists instead of 1 generalist.`
        },
        {
          heading: "The Math",
          content: `For Llama 3.3 70B:

**Hidden dimension**: 8192
**Number of heads**: 64 query heads, 8 KV heads
**Dimension per head**: 8192 ÷ 64 = 128

Each head works with 128 dimensions:
- Smaller matrices (faster computation)
- More specialization (better performance)
- Same total capacity (64 × 128 = 8192)

After all heads compute attention, their outputs are concatenated back to 8192 dimensions.`
        },
        {
          heading: "Grouped Query Attention (GQA)",
          content: `Llama 3 uses an optimization called GQA:

**Standard Multi-Head Attention**:
- 64 Query heads
- 64 Key heads
- 64 Value heads
- Memory: 3 × 64 = 192 head-sized tensors in KV cache

**Grouped Query Attention**:
- 64 Query heads
- 8 Key heads (each shared by 8 Query heads)
- 8 Value heads (each shared by 8 Query heads)
- Memory: 64 + 8 + 8 = 80 head-sized tensors in KV cache

GQA saves ~60% of KV cache memory with minimal quality loss!`
        },
        {
          heading: "How Sharing Works",
          content: `With 8 KV heads serving 64 Q heads:

**KV Head 0** serves Query heads 0-7
**KV Head 1** serves Query heads 8-15
**KV Head 2** serves Query heads 16-23
...
**KV Head 7** serves Query heads 56-63

Each group of 8 Q heads shares the same K and V, but has its own Q.

This means:
- 8x less memory for Keys and Values in KV cache
- Still 64 different "viewpoints" (Q heads)
- Only slight reduction in model quality`
        }
      ],
      diagram: `
MULTI-HEAD ATTENTION SPLIT:

Input [8192]
     │
     ▼
┌────────────────────────────────────────────────────┐
│  Split into 64 heads (128 dim each)                │
└────────────────────────────────────────────────────┘
     │
     ├─► Head 0  [128] ──┐
     ├─► Head 1  [128] ──┤
     ├─► Head 2  [128] ──├─► Process in parallel
     ├─► Head 3  [128] ──┤
     │   ...            ──┤
     └─► Head 63 [128] ──┘
          │
          ▼
     Concat all heads
          │
          ▼
     Output [8192]

GROUPED QUERY ATTENTION:

64 Q heads:  [H0][H1][H2][H3][H4][H5][H6][H7]...[H63]
              │   │   │   │   │   │   │   │
              └───┴───┴───┴───┴───┴───┴───┘
                          │
8 KV heads:          [KV0][KV1][KV2]...[KV7]
                      ↑
                      Each KV head shared by 8 Q heads`
    },
    {
      id: 4,
      title: "Query, Key, Value - The Library Analogy",
      summary: "Understanding the three projections in attention",
      sections: [
        {
          heading: "The Library Metaphor",
          content: `Think of attention like searching a library:

**Query (Q)**: "What am I looking for?"
- Like a search query: "books about neural networks"
- Represents what the current token needs

**Key (K)**: "What do I contain?"
- Like a book's index card: "This book is about: neural networks, AI, machine learning"
- Represents what each past token advertises about itself

**Value (V)**: "Here's my actual content"
- Like the book's actual pages
- The information to retrieve if the Key matches the Query

The model searches through all Keys, finds matches for the Query, then retrieves the corresponding Values.`
        },
        {
          heading: "The Process",
          content: `For each new token, attention does this:

1. **Create Query**: "What information do I need?"
   - Current token's vector → Q projection → Query vector

2. **Check all Keys**: "Which past tokens have relevant info?"
   - Compare Query to all past tokens' Keys
   - Get similarity scores (attention scores)

3. **Retrieve Values**: "Get content from relevant tokens"
   - Use attention scores as weights
   - Take weighted average of all Values
   - This becomes the "attended information"

It's like asking "show me all relevant past context for understanding this token."`
        },
        {
          heading: "The Math",
          content: `Q, K, V are computed using learned weight matrices:

**Q = X @ W_q**
- X is the input hidden state [seq_len, 8192]
- W_q is the query projection matrix [8192, 8192]
- Result: Q [seq_len, 8192] (split into heads)

**K = X @ W_k**
- W_k is the key projection matrix [8192, 1024] (smaller for GQA!)
- Result: K [seq_len, 1024] (split into 8 heads of 128 each)

**V = X @ W_v**
- W_v is the value projection matrix [8192, 1024]
- Result: V [seq_len, 1024] (split into 8 heads of 128 each)

These are the WEIGHTS (parameters) that are learned during training.`
        },
        {
          heading: "Example in Practice",
          content: `Sentence: "The cat sat on the mat. It was soft."

When processing "soft" (the current token):

**Query (from "soft")**: [0.23, -0.45, 0.12, ...]
  → "I need info about what 'it' refers to and what property I'm describing"

**Keys (from all previous tokens)**:
  - "The": [0.01, 0.02, ...]
  - "cat": [0.89, 0.34, ...]  ← HIGH similarity to query!
  - "sat": [0.12, -0.23, ...]
  - "mat": [0.45, 0.67, ...]  ← Some similarity
  - "It": [0.78, 0.29, ...]   ← HIGH similarity to query!

**Attention scores**: How much to attend to each
  - "cat": 0.35 (35% attention)
  - "mat": 0.15 (15% attention)
  - "It": 0.40 (40% attention)
  - Others: 0.10 (10% total)

**Values** (retrieved proportionally):
  - Get 35% of cat's content
  - Get 15% of mat's content
  - Get 40% of It's content
  - Weighted sum = "soft describes the cat"`
        }
      ],
      diagram: `
ATTENTION MECHANISM:

Token: "soft" (current position)
     │
     ├─► Q projection ──► Query [128]
     │                     "What do I need?"
     │
Previous tokens: ["The", "cat", "sat", "on", "the", "mat"]
     │
     ├─► K projection ──► Keys [6, 128]
     │                     "What we contain"
     │
     └─► V projection ──► Values [6, 128]
                           "Our actual content"

MATCHING:
Query [128] @ Keys^T [128, 6]
     │
     ▼
Scores: [0.1, 0.35, 0.05, 0.02, 0.08, 0.15]
     │          ↑                       ↑
     │         "cat"                  "mat"
     ▼
Softmax (normalize to probabilities)
     │
     ▼
Weights: [0.02, 0.35, 0.01, 0.01, 0.01, 0.15, 0.40, 0.05]
     │
     ▼
Weights @ Values
     │
     ▼
Output: Weighted combination of all Values
        (mostly from "cat", "mat", "It")`
    },
    {
      id: 5,
      title: "The Attention Math",
      summary: "The actual computation step by step",
      sections: [
        {
          heading: "The Full Formula",
          content: `The complete attention formula is:

**Attention(Q, K, V) = softmax(Q @ K^T / √d_k) @ V**

Let's break down each part:
1. Q @ K^T: Compute similarity between Query and all Keys
2. / √d_k: Scale by square root of head dimension (prevents large values)
3. softmax: Convert scores to probabilities (sum to 1)
4. @ V: Use probabilities as weights to combine Values`
        },
        {
          heading: "Step 1: Compute Scores",
          content: `**Q @ K^T**

If we have 3 past tokens and processing token 4:

Q shape: [1, 128] (query for current token)
K shape: [3, 128] (keys for all past tokens)
K^T shape: [128, 3] (transposed)

Q @ K^T = [1, 128] @ [128, 3] = [1, 3]

Result: [4.5, 12.3, 2.1]
- Score with token 0: 4.5
- Score with token 1: 12.3 (highest - most relevant!)
- Score with token 2: 2.1

Higher score = more similar = more relevant.`
        },
        {
          heading: "Step 2: Scale Scores",
          content: `**Divide by √d_k**

Why? Without scaling, scores can get very large (since we're summing 128 products).
Large scores → extreme softmax → gradient problems.

d_k = 128 (head dimension)
√d_k = √128 ≈ 11.31

Scaled scores:
- 4.5 / 11.31 = 0.398
- 12.3 / 11.31 = 1.088
- 2.1 / 11.31 = 0.186

This keeps values in a reasonable range for softmax.`
        },
        {
          heading: "Step 3: Softmax",
          content: `**softmax converts scores to probabilities**

Input: [0.398, 1.088, 0.186]

Softmax formula: e^x_i / sum(e^x_j)

e^0.398 = 1.489
e^1.088 = 2.968
e^0.186 = 1.204

Sum = 1.489 + 2.968 + 1.204 = 5.661

Probabilities:
- 1.489 / 5.661 = 0.263 (26.3%)
- 2.968 / 5.661 = 0.524 (52.4%)
- 1.204 / 5.661 = 0.213 (21.3%)

Sum = 1.0 (always!)

Interpretation: Pay 52% attention to token 1, 26% to token 0, 21% to token 2.`
        },
        {
          heading: "Step 4: Apply to Values",
          content: `**Weighted average of Values**

Attention weights: [0.263, 0.524, 0.213]
Values:
- V_0 = [0.2, -0.5, 0.8, ..., 0.3]
- V_1 = [0.9, 0.3, -0.2, ..., 0.7]
- V_2 = [-0.3, 0.6, 0.4, ..., -0.1]

Output = 0.263 * V_0 + 0.524 * V_1 + 0.213 * V_2

Result is a weighted combination - mostly V_1 (52%), some V_0 and V_2.

This is the "attended information" - what the model extracted from past context.`
        },
        {
          heading: "Why This Works",
          content: `Attention is LEARNED LOOKUP:

- Training teaches Q and K what patterns to look for
- If "soft" usually needs info about nouns, Q and K learn to match nouns
- V learns what information is useful to pass forward
- All three (W_q, W_k, W_v) are trained together

It's differentiable search - the model learns what to search for and what to retrieve.

This is why transformers are so powerful: they learn to selectively route information based on context.`
        }
      ],
      diagram: `
ATTENTION COMPUTATION:

Q [1, 128]  current token's query
K [3, 128]  past tokens' keys
V [3, 128]  past tokens' values

Step 1: Similarity scores
─────────────────────────
Q @ K^T = [1, 128] @ [128, 3] = [1, 3]
Result: [4.5, 12.3, 2.1]  (raw scores)

Step 2: Scale by √128 ≈ 11.31
──────────────────────────────
[4.5, 12.3, 2.1] / 11.31 = [0.398, 1.088, 0.186]

Step 3: Softmax (to probabilities)
───────────────────────────────────
softmax([0.398, 1.088, 0.186]) = [0.263, 0.524, 0.213]
                                    ↑     ↑       ↑
                                   26%   52%     21%

Step 4: Weight the Values
──────────────────────────
[0.263, 0.524, 0.213] @ V [3, 128]
                          ↓
                    Output [1, 128]

The output is a weighted combination of all past Values,
with weights determined by Query-Key similarity.`
    },
    {
      id: 6,
      title: "KV Cache",
      summary: "The memory optimization that makes generation fast",
      sections: [
        {
          heading: "The Problem",
          content: `Without caching, generation is incredibly wasteful:

**Generating token 1**: Compute Q, K, V for token 0
**Generating token 2**: Compute Q, K, V for tokens 0, 1 (recompute token 0!)
**Generating token 3**: Compute Q, K, V for tokens 0, 1, 2 (recompute everything!)
**Generating token 100**: Compute for all 100 tokens (99 are duplicates!)

For a 100-token response:
- Token 0 computed: 100 times
- Token 50 computed: 50 times
- Token 99 computed: 1 time

This is O(n²) redundant computation!`
        },
        {
          heading: "The Solution",
          content: `KV Cache: Store the Key and Value vectors for all past tokens.

**When generating token N:**
1. Load cached K and V for tokens 0 to N-1
2. Compute NEW Q, K, V only for token N
3. Append new K and V to cache
4. Compute attention using all K and V (mix of cached + new)

Now each token's K and V are computed exactly ONCE.

Why cache K and V but not Q?
- Q is only needed for the current token (no reuse)
- K and V are needed for ALL future tokens (reuse many times)`
        },
        {
          heading: "Cache Structure",
          content: `For Llama 3.3 70B:

**Shape per layer**: [num_heads, sequence_length, head_dim]
                     [8, seq_len, 128]

**Total cache**: 80 layers × 2 (K and V) × 8 heads × seq_len × 128 × 2 bytes (fp16)

**At 2K context**:
  80 × 2 × 8 × 2048 × 128 × 2 = ~655 MB

**At 8K context**:
  80 × 2 × 8 × 8192 × 128 × 2 = ~2.6 GB

The cache grows linearly with sequence length!`
        },
        {
          heading: "Generation Flow",
          content: `**Prefill phase** (processing prompt):
- Input: "The cat sat on the mat. What happened?"
- Compute K, V for ALL tokens in parallel
- Store in cache: [80 layers, 8 heads, 9 tokens, 128 dim]
- Generate first response token: "The"

**Generation phase** (each new token):
Token 1: "The"
  - Compute Q, K, V for "The" only
  - Append K, V to cache (now 10 tokens cached)
  - Attention uses all 10 tokens

Token 2: "cat"
  - Compute Q, K, V for "cat" only
  - Append K, V to cache (now 11 tokens cached)
  - Attention uses all 11 tokens

And so on... Each token sees ALL previous context efficiently.`
        },
        {
          heading: "Why It's Fast",
          content: `**Without cache** (100 tokens):
- Total K, V computations: 1 + 2 + 3 + ... + 100 = 5,050
- Quadratic growth: O(n²)

**With cache** (100 tokens):
- Total K, V computations: 100 (one per token)
- Linear growth: O(n)

For long responses, this is 50x faster!

The tradeoff:
- Speed: 50x faster generation
- Memory: Need RAM for cache (~2.6 GB at 8K context for 70B)

This is why context length is often limited by memory, not computation.`
        }
      ],
      diagram: `
WITHOUT CACHE (wasteful):
─────────────────────────
Token 1: [Compute K,V for: 0        ]
Token 2: [Compute K,V for: 0, 1     ] ← Recomputed 0!
Token 3: [Compute K,V for: 0, 1, 2  ] ← Recomputed 0, 1!

WITH CACHE (efficient):
───────────────────────
Token 1: [Compute: 1] [Cache: 0, 1            ]
Token 2: [Compute: 2] [Cache: 0, 1, 2         ]
Token 3: [Compute: 3] [Cache: 0, 1, 2, 3      ]

KV CACHE STRUCTURE:
───────────────────
Layer 0:  K [8, seq_len, 128]  V [8, seq_len, 128]
Layer 1:  K [8, seq_len, 128]  V [8, seq_len, 128]
  ...
Layer 79: K [8, seq_len, 128]  V [8, seq_len, 128]

DURING GENERATION:
Token "soft" (position 9)
     │
     ├─► Compute Q, K, V for position 9
     │
     ├─► Append K[9], V[9] to cache
     │
     └─► Attention:
          Q[9] @ K[0:10]^T  (use ALL cached keys)
          weights @ V[0:10]  (retrieve from ALL cached values)

Result: Full context attention with O(1) new computation`
    },
    {
      id: 7,
      title: "KV Cache as Memory",
      summary: "How in-context learning actually works",
      sections: [
        {
          heading: "The Realization",
          content: `The KV cache isn't just an optimization trick - it IS the model's working memory.

When you add examples to the prompt:
"Translate to French:
Hello → Bonjour
Goodbye → Au revoir
Thank you → ?"

Those examples are encoded in the KV cache.
When processing "Thank you", attention retrieves patterns from the cached examples.
The model "learns" from the examples BY RETRIEVING FROM THE CACHE.

This is in-context learning.`
        },
        {
          heading: "How It Works",
          content: `**Example in cache**:
"Hello → Bonjour" creates cached K and V vectors that contain:
- Pattern: English word followed by arrow and French word
- Semantic meaning: greeting
- Translation relationship

**New input**:
"Thank you → ?"

**What happens**:
1. "Thank you" creates a new Query
2. Query searches through cached Keys
3. Finds high similarity with "Hello" (both greetings)
4. Retrieves corresponding Values (translation pattern, French style)
5. Model outputs "Merci" by following the retrieved pattern

The model behavior CHANGED based on what's in the cache.
This is temporary "learning" - session-only, no weight updates.`
        },
        {
          heading: "Cache = Context",
          content: `The KV cache contains the model's entire working context:

- Previous turns in a conversation
- Examples in a few-shot prompt
- A document to analyze
- Code to debug

ALL of this is encoded in K and V vectors.

When you ask a new question:
- New Q searches through all cached K
- Retrieves relevant V from anywhere in context
- Model's response is informed by the entire cache

This is why "context window" matters - it's the cache size limit.`
        },
        {
          heading: "Limitations",
          content: `KV cache memory has fundamental limits:

**1. Temporary**: Cleared when the session ends
- No persistence across conversations
- Every new chat starts fresh

**2. Literal**: Contains exact token sequences
- Can't compress or summarize (without reprocessing)
- 8K context = 8K tokens in cache, no shortcuts

**3. Bounded**: Fixed maximum size
- 8K, 32K, 128K token limits
- Beyond that, must truncate or forget

**4. Not trainable**: It's data, not weights
- Patterns in cache don't become permanent knowledge
- Model can't practice and improve (without finetuning)

This is why we need finetuning for permanent learning.`
        },
        {
          heading: "Signals in the Cache",
          content: `When we measure "neurotransmitter signals", we're analyzing the KV cache:

**Glutamate** = mean(|V values|)
  → How much activation is happening

**GABA** = 1.0 / (entropy + variance of V)
  → How clear/coherent vs noisy the cached values are

**Dopamine** = change in cache patterns over time
  → Improvement trajectory

**Acetylcholine** = distant_attention / recent_attention
  → How much the model is retrieving from early context

The cache is where the model's "thinking" happens.
It's working memory, not long-term memory.`
        }
      ],
      diagram: `
KV CACHE AS MEMORY:

CONVERSATION CONTEXT (all in cache):
┌─────────────────────────────────────┐
│ User: "What is topology?"           │ ← Cached as K₀, V₀
│ AI: "Topology studies shape..."     │ ← Cached as K₁, V₁
│ User: "How does it relate to AI?"   │ ← Cached as K₂, V₂
│ AI: "In transformers, attention..." │ ← Cached as K₃, V₃
│ User: "What about memory?"          │ ← NEW! Creates Q₄
└─────────────────────────────────────┘
                ↓
       Q₄ searches K₀, K₁, K₂, K₃
                ↓
    Finds relevance in K₃ (attention)
           and K₀ (topology)
                ↓
    Retrieves V₃ and V₀ with high weight
                ↓
    Response informed by cached context

IN-CONTEXT LEARNING:
────────────────────
Prompt:
  "dog → chien
   cat → chat
   bird → ?"

Cache contains pattern: [English] → [French]
New Q for "bird" retrieves translation pattern from cache
Model outputs: "oiseau"

NO WEIGHTS CHANGED!
Memory is entirely in the cache.
Next session: Pattern is gone (unless in new prompt).`
    },
    {
      id: 8,
      title: "Weights vs Cache - Temporary vs Permanent Memory",
      summary: "Understanding the two types of memory in transformers",
      sections: [
        {
          heading: "Two Memory Systems",
          content: `Transformers have two completely different memory systems:

**KV CACHE** = Working memory
- Temporary (session-only)
- Fast to write (just append)
- Fast to read (attention mechanism)
- Limited capacity (context window)
- Literal (exact tokens)

**WEIGHTS** = Long-term memory
- Permanent (survives across sessions)
- Slow to write (requires training)
- Fast to read (inference)
- Massive capacity (70 billion parameters)
- Compressed (patterns, not examples)

This mirrors biological memory systems!`
        },
        {
          heading: "Working Memory (Cache)",
          content: `The KV cache is like your mental scratchpad:

**Properties**:
- Holds current conversation, recent examples
- Cleared when session ends
- Can't be expanded beyond context limit
- Changes behavior temporarily

**Examples**:
- "Earlier you said X..." (references cache)
- Few-shot examples in prompt (cached patterns)
- Ongoing conversation (all in cache)

**Analogy**:
Like remembering a phone number for a few seconds while dialing.
Once you hang up, it's gone.`
        },
        {
          heading: "Long-term Memory (Weights)",
          content: `The model weights are like learned skills and knowledge:

**Properties**:
- Contains everything from training
- Persists forever (until retrained)
- Can grow (through finetuning)
- Changes behavior permanently

**Examples**:
- "Paris is the capital of France" (learned fact)
- "Questions usually end with ?" (learned pattern)
- Writing style, reasoning ability (learned skills)

**Analogy**:
Like knowing how to ride a bike.
Once learned (trained), you can always do it.`
        },
        {
          heading: "The Conversion Problem",
          content: `The core question of Socratic finetuning:

**How do we convert cache patterns into weight updates?**

During a Socratic session:
1. Good teaching fills the cache with useful patterns
2. Model generates improved responses (visible in behavior)
3. Those patterns exist ONLY in cache (temporary)
4. When session ends, improvements are LOST

To make learning permanent:
- Detect which cache patterns led to improvement
- Derive weight deltas that recreate those patterns
- Apply deltas to LoRA adapters
- Now the pattern is in weights (permanent)

This is the KV-to-weight transformation problem.`
        },
        {
          heading: "What Finetuning Does",
          content: `Finetuning updates weights based on examples:

**Standard finetuning**:
- Show example: "Translate: hello → bonjour"
- Compute loss: how wrong was the model?
- Backpropagate gradients
- Update weights to reduce loss

**Socratic finetuning hypothesis**:
- Track KV cache patterns during good interactions
- Identify patterns correlated with improvement (DA spikes)
- Convert those patterns into weight updates
- Apply updates when GABA indicates clarity (consolidation)

The goal: Make temporary cache improvements permanent in weights.`
        }
      ],
      diagram: `
TWO MEMORY SYSTEMS:

KV CACHE (Working Memory)
─────────────────────────
Scope:      This session only
Write:      O(1) - just append
Read:       O(n) - attention over all tokens
Capacity:   Limited (context window)
Persistence: Cleared on exit
Content:    Literal tokens and their K,V vectors
Purpose:    Current task, active context

    [Session 1]: "Topology is..." → cache
    [Session 2]: (empty) ← forgot everything!


WEIGHTS (Long-term Memory)
──────────────────────────
Scope:      All sessions, forever
Write:      O(n) - training/finetuning (slow!)
Read:       O(1) - parameter lookup (fast!)
Capacity:   Massive (70B parameters)
Persistence: Permanent (until retrained)
Content:    Compressed patterns, skills, facts
Purpose:    General knowledge, learned behavior

    [Session 1]: (weight update from training)
    [Session 2]: Same weights, same knowledge ✓


THE CONVERSION:
───────────────
Cache pattern (temporary)
     │
     ├─ Detect improvement (DA spike)
     ├─ Wait for clarity (GABA threshold)
     └─ Derive weight delta
          │
          ▼
     Weight update (permanent)


ANALOGY:
────────
Cache:   Short-term memory (phone number while dialing)
Weights: Long-term memory (knowing your own phone number)`
    },
    {
      id: 9,
      title: "Layer Zones - Observed, Not Architectural",
      summary: "Different layers change differently during finetuning",
      sections: [
        {
          heading: "The Architecture",
          content: `IMPORTANT: All 80 layers have IDENTICAL code and structure.

There's nothing in Llama 3's architecture that says:
- "Layer 10 is for inhibition"
- "Layer 50 is for amplification"

The architecture is uniform - every layer is the same transformer block.

So why do we talk about "zones"?

Because TRAINING causes different layers to learn different functions.
The zones are EMERGENT BEHAVIOR, not architectural design.`
        },
        {
          heading: "Observed During Finetuning",
          content: `During Socratic finetuning experiments, we measured how much each layer's weights changed:

**Layers 0-10**: +1.6% average delta
**Layers 11-20**: -2.5% average delta (NEGATIVE!)
**Layers 21-50**: +26.2% average delta
**Layers 51-70**: +38.4% average delta
**Layers 71-80**: +36.2% average delta

These are OBSERVATIONS from training runs.
Different layers changed by different amounts.
The pattern was consistent across multiple experiments.`
        },
        {
          heading: "Why We Call Them Zones",
          content: `The pattern resembles biological neurotransmitter functions:

**Glutamate zone (0-10)**: Small positive delta
- Early encoding layers
- Basic input processing
- Slight adjustment (+1.6%)

**GABA zone (10-20)**: NEGATIVE delta
- Signal filtering, inhibition
- Reducing noise
- ONLY zone with negative change (-2.5%)

**Acetylcholine zone (20-50)**: Large positive delta
- Learning, memory formation
- Semantic processing
- Major changes (+26.2%)

**Norepinephrine zone (50-70)**: Largest positive delta
- Amplification, salience
- Abstract reasoning
- Maximum change (+38.4%)

**Dopamine zone (70-80)**: Large positive delta
- Output behavior, decisions
- Task-specific adaptation
- Strong change (+36.2%)

This is a HYPOTHESIS, not proven fact!`
        },
        {
          heading: "What This Might Mean",
          content: `Possible interpretations:

**Early layers** (0-10):
- Already well-trained on basic features
- Input encoding is mostly universal
- Less task-specific change needed

**GABA zone** (10-20):
- NEGATIVE delta might mean "unlearning" noise
- Removing incorrect patterns
- Sharpening signal by reducing irrelevant activations

**Middle layers** (20-50):
- Where most semantic learning happens
- Task-specific knowledge gets encoded here
- Largest volume of change (30 layers × 26%)

**Late layers** (50-80):
- Highest per-layer change
- Behavior and output style
- Where "personality" and task behavior live

But these are interpretations of observed data, not proven mechanisms!`
        },
        {
          heading: "What NOT to Conclude",
          content: `DO NOT conclude:
- "Layer 15 is THE GABA layer" (it's a zone, not a single layer)
- "This is how Meta designed it" (it's emergent, not designed)
- "This always happens" (only observed in our experiments)
- "Other models have same zones" (might differ!)

DO conclude:
- Different layers have different training sensitivity
- Negative deltas exist (not all learning is additive)
- Later layers change more (behavioral vs semantic)
- There are patterns worth investigating

This is RESEARCH FINDINGS, not established science.
We're observing phenomena and proposing explanations.`
        }
      ],
      diagram: `
LAYER ZONES (emergent, not architectural):

Layer  │ Delta  │ Hypothesized Function
───────┼────────┼──────────────────────────
0-10   │ +1.6%  │ GLUTAMATE - Input encoding
       │        │ Basic features, syntax
───────┼────────┼──────────────────────────
11-20  │ -2.5%  │ GABA - Signal filtering
       │  ↑     │ Inhibition, noise reduction
       │  ONLY NEGATIVE ZONE!
───────┼────────┼──────────────────────────
21-50  │ +26.2% │ ACETYLCHOLINE - Learning
       │        │ Semantic processing
       │        │ Memory formation
───────┼────────┼──────────────────────────
51-70  │ +38.4% │ NOREPINEPHRINE - Amplification
       │  ↑     │ Abstract reasoning
       │  HIGHEST!  Focus, salience
───────┼────────┼──────────────────────────
71-80  │ +36.2% │ DOPAMINE - Behavior
       │        │ Output decisions
       │        │ Task-specific style

ALL LAYERS HAVE IDENTICAL ARCHITECTURE!
Zones emerge from TRAINING, not design.

EVIDENCE:
─────────
✓ Consistent pattern across experiments
✓ Matches biological neurotransmitter roles
✓ Negative delta only in "inhibition" zone

UNKNOWNS:
─────────
? Do other models show same zones?
? Are zones task-dependent?
? Can we target specific zones for efficiency?

This is HYPOTHESIS-GENERATING data, not proof.`
    },
    {
      id: 10,
      title: "Parallel vs Sequential Processing",
      summary: "How training differs from generation in processing tokens",
      sections: [
        {
          heading: "Two Different Modes",
          content: `Transformers process tokens differently depending on whether they're training or generating:

**TRAINING** = Parallel processing
**GENERATION** = Sequential (with cached parallel attention)`
        },
        {
          heading: "During Training: Full Parallelism",
          content: `When training on a sequence like "The cat sat on the mat":

**All tokens processed simultaneously**:
- Input: all 6 tokens at once → [6, 8192]
- Compute Q, K, V for ALL tokens in one matrix operation
- Apply attention masks (prevent seeing future)
- Forward pass processes entire sequence in parallel

This is FAST because GPUs excel at matrix operations.

Example:
- Embedding for all 6 tokens: [6, 8192]
- W_q @ X for all tokens: [8192, 8192] @ [6, 8192]^T = [8192, 6]^T
- Single matrix multiply, all tokens at once!`
        },
        {
          heading: "The Causal Mask",
          content: `How does parallel processing prevent "seeing the future"?

**Answer**: The causal attention mask.

It's a lower triangular matrix of 1s and -infinity:

Token 0 can see: [0]
Token 1 can see: [0, 1]
Token 2 can see: [0, 1, 2]
...

Implementation:
1. Compute attention scores for ALL token pairs
2. Set future positions to -infinity (masked positions)
3. Apply softmax (e^(-inf) = 0)
4. Future tokens get zero attention weight

This way all tokens compute in parallel, but each only "sees" its causal past.`
        },
        {
          heading: "During Generation: Sequential with Cache",
          content: `When generating new tokens, it's different:

**For each new token**:
1. Compute Q, K, V for ONLY the new token
2. Use cached K, V from all previous tokens
3. Attention is still parallel (over all cached tokens)
4. But we generate ONE token at a time

Example - generating token 7:
- New Q, K, V: [1, 8192] (just this token)
- Cached K, V: [6, 8192] (tokens 0-5)
- Attention: Q[1, 8192] @ K[7, 8192]^T
- Still parallel attention, but only one new token

Why sequential?
- Can't generate token 8 until we know what token 7 is
- Each new token depends on seeing all previous tokens
- Generation is inherently sequential (causality!)

But attention over past is still parallel (cached).`
        },
        {
          heading: "Why This Matters",
          content: `Understanding parallel vs sequential:

**Training is fast**:
- 1000-token sequence processed in one forward pass
- Parallel matrix operations
- GPU utilization is high

**Generation is slow**:
- 1000 tokens = 1000 sequential steps
- Each step is fast (cached attention)
- But must wait for each token to generate next
- This is why generation takes seconds, not milliseconds

**Cache makes generation feasible**:
- Without cache: O(n²) computation per token
- With cache: O(n) computation per token
- Still sequential, but each step is fast`
        }
      ],
      diagram: `
TRAINING (Parallel):
────────────────────
Input: "The cat sat on the mat"

All tokens at once: [6, 8192]
     │
     ▼
Compute Q,K,V for ALL tokens (one matrix op)
     │
     ▼
Apply causal mask:
     Position:  0    1    2    3    4    5
              ┌────┬────┬────┬────┬────┬────┐
     Token 0  │ ✓  │ -∞ │ -∞ │ -∞ │ -∞ │ -∞ │
     Token 1  │ ✓  │ ✓  │ -∞ │ -∞ │ -∞ │ -∞ │
     Token 2  │ ✓  │ ✓  │ ✓  │ -∞ │ -∞ │ -∞ │
     Token 3  │ ✓  │ ✓  │ ✓  │ ✓  │ -∞ │ -∞ │
     Token 4  │ ✓  │ ✓  │ ✓  │ ✓  │ ✓  │ -∞ │
     Token 5  │ ✓  │ ✓  │ ✓  │ ✓  │ ✓  │ ✓  │
              └────┴────┴────┴────┴────┴────┘
              Can attend to positions (✓ = allowed)

GENERATION (Sequential):
────────────────────────
Prompt: "The cat sat" (cached: tokens 0-2)

Generate token 3:
     │
     ├─► Compute Q,K,V for token 3 only
     ├─► Load cached K,V for tokens 0-2
     └─► Attention: Q[3] @ K[0:3]^T
          │
          ▼
     Output: "on"

Generate token 4:
     │
     ├─► Compute Q,K,V for token 4 only
     ├─► Load cached K,V for tokens 0-3
     └─► Attention: Q[4] @ K[0:4]^T
          │
          ▼
     Output: "the"

Each token is SEQUENTIAL (can't parallelize generation)
But attention is PARALLEL (over all cached tokens)

CAUSAL MASK (Training):
───────────────────────
Before softmax, attention scores look like:

     [4.5  -∞   -∞   -∞ ]  ← Token 0
     [2.1  8.3  -∞   -∞ ]  ← Token 1
     [1.2  4.5  6.7  -∞ ]  ← Token 2
     [0.9  3.2  5.1  9.2]  ← Token 3

After softmax:
     [1.0  0.0  0.0  0.0]  ← Token 0 only sees self
     [0.1  0.9  0.0  0.0]  ← Token 1 sees 0,1
     [0.05 0.15 0.8  0.0]  ← Token 2 sees 0,1,2
     [0.02 0.08 0.2  0.7]  ← Token 3 sees all

The -∞ becomes 0.0 after softmax (e^(-∞) = 0)`
    },
    {
      id: 11,
      title: "KV Cache IS In-Context Learning",
      summary: "Understanding the KV cache as working memory, not just optimization",
      sections: [
        {
          heading: "The Common Misconception",
          content: `Many people think:
- "KV cache is just a speed optimization"
- "It's implementation detail, not part of learning"
- "Real learning only happens in weights"

**This is wrong.**

The KV cache IS the mechanism of in-context learning.
It's not "brainless" - it's working memory.`
        },
        {
          heading: "How In-Context Learning Works",
          content: `When you provide examples in a prompt:

**Prompt**:
"Translate to French:
dog → chien
cat → chat
bird → ?"

**What happens**:
1. "dog → chien" gets encoded in KV cache
2. "cat → chat" gets encoded in KV cache
3. These cached K,V vectors contain the pattern
4. "bird" creates a new Query
5. Query retrieves the pattern from cache
6. Model outputs "oiseau" based on retrieved pattern

The model "learned" the translation pattern.
But the learning is IN THE CACHE, not in weights.

This is exactly how humans use working memory!`
        },
        {
          heading: "New Questions = New Queries",
          content: `Each new input creates new Query vectors:

**First question**: "What is topology?"
- Creates Q₁
- Retrieves from pretrained knowledge (weights)
- Answer cached as K₁, V₁

**Second question**: "How does that relate to memory?"
- Creates Q₂
- Retrieves from BOTH weights AND cached K₁, V₁
- Can reference the previous answer!
- Answer cached as K₂, V₂

**Third question**: "Can you explain more?"
- Creates Q₃
- Retrieves from K₀, K₁, K₂ (entire conversation)
- Model behavior has changed based on conversation history

This IS learning - temporary, session-based learning.`
        },
        {
          heading: "Cache Changes Behavior",
          content: `The same model produces different outputs depending on cache contents:

**Empty cache**:
Q: "What should I do about this?"
A: "I need more context about what 'this' refers to."

**With context in cache**:
Earlier: "My cat is sick. She won't eat and seems lethargic."
Q: "What should I do about this?"
A: "For your sick cat, I recommend seeing a veterinarian immediately..."

SAME MODEL. SAME WEIGHTS.
Different behavior because cache is different.

The cache SHAPES the model's response by providing retrievable context.
This is literally how memory works.`
        },
        {
          heading: "Temporary vs Permanent",
          content: `KV cache memory is real, but limited:

**Strengths**:
- Immediate: Available right after seeing it
- Flexible: Any pattern, any content
- Exact: Preserves literal token sequences

**Limitations**:
- Temporary: Cleared when session ends
- Bounded: Limited by context window
- Literal: Can't compress (without reprocessing)
- Session-only: Can't transfer to new conversations

**Weights** provide permanent memory:
- Survives across sessions
- Compressed patterns (not literal)
- Requires training to update
- Universal (same for all conversations)

Both are necessary:
- Cache = working memory (immediate, flexible, temporary)
- Weights = long-term memory (permanent, compressed, universal)`
        },
        {
          heading: "Why This Understanding Matters",
          content: `For Socratic finetuning, this is critical:

**During a teaching session**:
1. Good examples go into KV cache
2. Model behavior improves (visible immediately)
3. Improvement is REAL but TEMPORARY
4. When session ends, improvement is LOST

**The challenge**:
How do we convert these temporary cache patterns into permanent weight updates?

**Not the challenge**:
"The cache is brainless, real learning is elsewhere"

The cache IS where active learning happens.
We need to capture what worked in the cache and write it to weights.

This is the KV-to-weight consolidation problem.`
        }
      ],
      diagram: `
IN-CONTEXT LEARNING VIA CACHE:
──────────────────────────────

PROMPT: "dog → chien\\ncat → chat\\nbird → ?"

Cache after encoding prompt:
┌───────────────────────────────────┐
│ K[0], V[0]: "dog"                 │ ← Contains word + context
│ K[1], V[1]: "→"                   │ ← Contains relation marker
│ K[2], V[2]: "chien"               │ ← Contains translation
│ K[3], V[3]: "cat"                 │ ← Contains word + context
│ K[4], V[4]: "→"                   │ ← Contains relation marker
│ K[5], V[5]: "chat"                │ ← Contains translation
│ K[6], V[6]: "bird"                │ ← Contains word + context
│ K[7], V[7]: "→"                   │ ← Contains relation marker
└───────────────────────────────────┘

Generating next token:
     Q[8] = "What should come next?"
          │
          ├─► Search K[0:8] for pattern
          ├─► High similarity: K[2], K[5] (translations)
          ├─► High similarity: K[1], K[4], K[7] (after arrow)
          └─► Retrieve V[2], V[5] (French words)
               │
               ▼
          Output: "oiseau"

PATTERN LEARNED (temporarily) FROM CACHE!

CONVERSATION EXAMPLE:
─────────────────────

Turn 1:
  User: "I have a cat named Whiskers"
  Cache: K₀,V₀ (user), K₁,V₁ (response)

Turn 2:
  User: "Is she friendly?"

  Q₂ @ K[0:2]^T:
       ↓
  Finds K₀ ("cat named Whiskers")
  Retrieves V₀ (context about cat)
       ↓
  Response: "Whiskers sounds lovely! Is she friendly with..."

  MODEL REMEMBERED THE NAME!
  Not because it's in weights (it's not).
  Because it's in the cache (working memory).

CACHE = WORKING MEMORY:
───────────────────────

Human working memory:
  "The number is 555-1234"
  → Hold in mind for a few seconds
  → Use it, then forget
  → Temporary, exact, immediate

LLM KV cache:
  [K,V vectors encoding "555-1234"]
  → Hold for duration of session
  → Retrieved when needed
  → Temporary, exact, immediate

SAME CONCEPT, different implementation!`
    },
    {
      id: 12,
      title: "Why You Can't Directly Convert KV to Weights",
      summary: "Understanding the mathematical impossibility and what that means",
      sections: [
        {
          heading: "The Tempting Idea",
          content: `When you see good patterns in the KV cache, it's tempting to think:

"Just solve for the weights that would produce these K and V vectors!"

**K = X @ W_k**
If we know K and X, can't we just solve for W_k?

This seems logical. But it doesn't work.`
        },
        {
          heading: "The Forward Direction",
          content: `Weights → K,V is DETERMINISTIC and EASY:

**Given**:
- Input X: [seq_len, 8192]
- Weights W_k: [8192, 1024]

**Compute**:
K = X @ W_k

This is straightforward matrix multiplication.
One set of weights → one set of K vectors.

Example:
X = [1.0, 2.0, 3.0]
W_k = [0.5, 0.2]^T
K = X @ W_k = (1.0×0.5 + 2.0×0.2 + 3.0×?) = ...

Clear, deterministic, fast.`
        },
        {
          heading: "The Inverse Problem",
          content: `K,V → Weights is UNDERDETERMINED and HARD:

**Given**:
- K: [seq_len, 1024]
- X: [seq_len, 8192]

**Solve for**: W_k: [8192, 1024]

**The problem**:
- We have seq_len equations (one per token)
- We have 8192 × 1024 = 8.4 million unknowns
- If seq_len < 8192, we have fewer equations than unknowns!

This is an UNDERDETERMINED SYSTEM.
Infinite solutions exist.

Even if seq_len ≥ 8192:
- Solution might not generalize
- Might be numerically unstable
- Doesn't account for other inputs (only this sequence)`
        },
        {
          heading: "Why Many Solutions Exist",
          content: `Multiple different weight matrices could produce similar K,V:

**W_k version 1**: Focus on dimensions 0-1000
- Produces K that works for this input
- Might fail on different inputs

**W_k version 2**: Focus on dimensions 1000-2000
- Also produces K that works for this input
- Different internal representation

**W_k version 3**: Balanced across all dimensions
- Also produces similar K
- Better generalization

Which one should we choose?
We can't know without testing on OTHER inputs.

This is why training uses MANY examples:
- Show model thousands of inputs
- Find weights that work for ALL of them
- Not just one cached sequence`
        },
        {
          heading: "The Deeper Problem: Loss Functions",
          content: `Even if we COULD solve for weights, we'd still have a problem:

**Standard training**:
- Objective: Minimize prediction error (loss function)
- Result: Weights optimized for next-token prediction
- Side effect: Model predicts well but doesn't retain concepts

**What we want**:
- Objective: Encode retrievable memories
- Result: Weights that enable recall of concepts
- Side effect: Might increase prediction error slightly

Loss-based learning is oriented toward PREDICTION.
We want learning oriented toward MEMORY.

These are different objectives!
Solving K = X @ W_k still gives us prediction-oriented weights.`
        },
        {
          heading: "What This Means for Socratic Finetuning",
          content: `We CAN'T:
- Directly invert KV cache to weights
- Skip the gradient descent process
- Avoid showing multiple examples

We CAN:
- Identify which cache patterns correlated with improvement
- Create training examples that encourage those patterns
- Use signals (DA, GABA) to select what to consolidate
- Apply gradients intelligently (when GABA high, not constantly)

**The approach**:
Not KV → weights directly.
Instead: KV analysis → select examples → smart training → weight updates.

Signals help us choose WHAT and WHEN to learn.
But we still need gradient-based learning to find the weights.`
        }
      ],
      diagram: `
FORWARD (Easy):
───────────────

Weights → K,V

W_k [8192, 1024]  (known)
  │
  ├─► X @ W_k
  │
K [seq_len, 1024]  (computed)

One weight matrix → One K output
Deterministic. Fast. Always works.


INVERSE (Hard):
───────────────

K,V → Weights

K [seq_len, 1024]  (known)
  │
  ├─► Solve X @ W_k = K
  │      ↓
  │   8,388,608 unknowns (8192 × 1024)
  │   seq_len equations
  │      ↓
  │   UNDERDETERMINED (if seq_len < 8192)
  │      ↓
W_k [8192, 1024]  (infinite solutions!)

Many weight matrices could produce similar K.
Which one generalizes? Unknown.


EXAMPLE - UNDERDETERMINED SYSTEM:
─────────────────────────────────

Equation: a + b = 5

Unknowns: a, b (2 unknowns)
Equations: 1 (fewer than unknowns!)

Solutions:
  a=0, b=5  ✓
  a=1, b=4  ✓
  a=2, b=3  ✓
  a=2.5, b=2.5  ✓
  ... infinite solutions

For K = X @ W_k with small seq_len:
  Similar problem, but with millions of unknowns.


THE REAL PROBLEM:
─────────────────

Even if we solve for weights...

Loss-based approach:
  ┌────────────┐
  │ Forward    │
  │ Compute    │
  │ Loss       │  ← Optimizes for PREDICTION
  │ Backprop   │
  │ Update W   │
  └────────────┘

What we need:
  ┌────────────┐
  │ Forward    │
  │ Signal     │  ← Detect MEMORY formation
  │ Analysis   │
  │ Selective  │  ← Only consolidate good patterns
  │ Update W   │
  └────────────┘

Different objectives require different approaches.
Signals guide us to the right patterns.
Then we train (gradient-based) to encode them.`
    },
    {
      id: 13,
      title: "Concept-Level vs Weight-Level Learning",
      summary: "The abstraction gap between human learning and LLM training",
      sections: [
        {
          heading: "How Humans Learn",
          content: `When you tell a human "Your cat is named Whiskers":

**What they learn**: A CONCEPT
- "My cat" = Whiskers
- Relationship: ownership, naming
- Context: this specific cat, this name

**How they encode it**: Unknown (neuroscience doesn't fully know!)
- Probably distributed across neurons
- Probably includes context associations
- Definitely NOT by adjusting billions of individual connection strengths

**Result**: Durable, retrievable memory
- Can recall days later: "What's my cat's name?"
- Can use in reasoning: "Should I buy food for Whiskers?"
- Can reference in conversation: "Whiskers would love that toy"`
        },
        {
          heading: "How LLMs Learn (Currently)",
          content: `When you train an LLM on "Your cat is named Whiskers":

**What it learns**: WEIGHT ADJUSTMENTS
- Change 70 billion individual numbers
- Minimize prediction error on this sequence
- Distributed pattern across all parameters

**How it encodes it**: Gradient descent
- Compute loss: How wrong was the next token prediction?
- Backpropagate: Which weights contributed to error?
- Update: Adjust weights by tiny amounts (learning rate)
- Repeat: Process thousands of examples

**Result**: Statistical prediction ability
- Might predict "Whiskers" after "Your cat" in similar contexts
- But no guaranteed retrievable memory of the concept
- Pattern is compressed, generalized, not literal`
        },
        {
          heading: "The Abstraction Gap",
          content: `The problem:

**Humans operate at concept level**:
- "Remember this fact"
- "This is important"
- "This relates to that"

**LLMs operate at weight level**:
- Adjust θ₁₂₃₄₅₆₇ by -0.0001
- Adjust θ₂₃₄₅₆₇₈ by +0.0003
- Across 70 billion parameters

There's no direct mapping:
- Concept "My cat is Whiskers" → Which weights to change?
- We can't just "write to memory address X"
- Must rely on gradient descent to distribute the pattern

This is like trying to program by adjusting individual transistor voltages instead of writing code.`
        },
        {
          heading: "What We Need: A Concept Layer",
          content: `The solution hypothesis:

**Topology encoding IS the concept layer**:

Instead of:
  Observation → Gradient descent → Weight updates

We want:
  Observation → Concept formation → Weight updates
              ↑
         Topology encoding

**Example**:
Observation: "Socratic sessions improve model responses"

Concept formation:
{
  concept: "socratic_teaching",
  properties: ["iterative", "question-based", "corrective"],
  relationships: ["improves → response_quality", "requires → patience"],
  evidence: [session_123, session_456]
}

Weight updates:
- Derive gradients that strengthen these relationships
- Target specific layers where concepts should live
- Apply when consolidation signals indicate readiness

The topology provides the WHAT (concept structure).
Signals provide the WHEN (consolidation timing).
Gradients provide the HOW (weight updates).`
        },
        {
          heading: "Current State vs Goal",
          content: `**Current LLM learning**:
- Input: Text sequences
- Process: Minimize prediction loss
- Output: Weight updates (opaque, statistical)
- Memory: Implicit, unreliable, unpredictable

**Goal with topology + signals**:
- Input: Experiences (sessions, corrections, examples)
- Process: Form concepts, detect learning moments
- Output: Targeted weight updates
- Memory: Explicit, retrievable, verifiable

**Key difference**:
Current: "Show me 10,000 examples, I'll adjust weights somehow"
Goal: "This is important (DA spike), this is clear (GABA high), encode this specific concept now"

Human-like: Intentional, conceptual, one-shot or few-shot learning.
Not: Statistical averaging over massive datasets.`
        }
      ],
      diagram: `
HUMAN LEARNING (Concept-Level):
───────────────────────────────

Experience: "Your cat is named Whiskers"
     │
     ▼
Concept Formation:
  ┌─────────────────────────┐
  │ Entity: cat             │
  │ Property: owned by you  │
  │ Property: named Whiskers│
  │ Type: episodic memory   │
  └─────────────────────────┘
     │
     ▼
Neural Encoding: (unknown mechanism)
  - Distributed pattern
  - Hippocampus → Cortex consolidation
  - Accessible for recall
     │
     ▼
Retrievable Memory:
  Q: "What's my cat's name?"
  A: "Whiskers" ✓


LLM LEARNING (Weight-Level):
────────────────────────────

Training example: "Your cat is named Whiskers"
     │
     ▼
Gradient Descent:
  Forward: Predict each token
  Loss: Sum of prediction errors
  Backward: ∂L/∂θ for all 70B parameters
     │
     ▼
Weight Updates:
  θ₁ = θ₁ - α × ∂L/∂θ₁
  θ₂ = θ₂ - α × ∂L/∂θ₂
  ...
  θ₇₀₀₀₀₀₀₀₀₀₀ = θ₇₀₀₀₀₀₀₀₀₀₀ - α × ∂L/∂θ₇₀₀₀₀₀₀₀₀₀₀
     │
     ▼
Statistical Pattern:
  Q: "What's my cat's name?"
  A: (depends on if pattern was encoded)
     (needs many examples)
     (not guaranteed to remember)


THE ABSTRACTION GAP:
────────────────────

Concept Level:         "Remember: cat = Whiskers"
                              ↕
                        ???  GAP  ???
                              ↕
Weight Level:          θ₁₂₃₄₅₆₇ -= 0.0001
                       θ₂₃₄₅₆₇₈ += 0.0003
                       (×70 billion)


PROPOSED SOLUTION (Topology Bridge):
────────────────────────────────────

Experience → Concept Formation → Topology Update → Weight Derivation
                                       ↓
                              Track relationships:
                              {
                                cat: {
                                  name: "Whiskers",
                                  owner: "you",
                                  type: "pet"
                                }
                              }
                                       ↓
                              Signals detect importance:
                              DA ↑ (learning moment)
                              GABA ↑ (clear, ready to consolidate)
                                       ↓
                              Derive weight updates:
                              Target layers 20-50 (semantic)
                              Strengthen associations
                              Apply when ready

RESULT: Concept-driven, intentional learning
        Not just statistical pattern averaging`
    },
    {
      id: 14,
      title: "The Filtering Problem - Why Delayed Consolidation",
      summary: "Why we can't consolidate mid-concept and must wait for completion",
      sections: [
        {
          heading: "The Hippo Joke Problem",
          content: `Consider this conversation:

**Turn 1**: "My mother is a hippo"
**Turn 2**: "Just kidding! She's actually very graceful"

If we consolidated immediately after Turn 1:
- Write to weights: "User's mother = hippo"
- Permanent memory: WRONG FACT
- Can't easily undo (weights don't have "delete")

**The issue**: We consolidated MID-CONCEPT.
The complete concept spans both turns.
Turn 1 was setup. Turn 2 was the actual point.

We need to wait for CONCEPT COMPLETION before consolidating.`
        },
        {
          heading: "What is a Concept Boundary?",
          content: `A concept boundary is where a complete thought ends:

**Example 1** - Clear boundary:
  "Paris is the capital of France."
  ← Complete concept, ready to consolidate

**Example 2** - Mid-concept:
  "The capital of France is..."
  ← Incomplete! Don't consolidate yet

**Example 3** - Multi-turn:
  "What's the capital of France?"
  "Paris."
  ← Complete concept spans question + answer

**Detecting boundaries**:
- Syntactic: End of sentence, paragraph
- Semantic: Topic change, new question
- Pragmatic: Conversational turn completion
- Signal-based: GABA spike (clarity/coherence achieved)

We must wait for the full concept before deciding to consolidate.`
        },
        {
          heading: "Biological Parallel: Sleep Consolidation",
          content: `Humans don't consolidate in real-time either:

**During the day (awake)**:
- Experiences accumulate in working memory
- Hippocampus holds temporary patterns
- NO immediate consolidation to cortex

**During sleep**:
- Review accumulated experiences
- Replay important patterns
- Consolidate to long-term cortical storage
- Filter out noise, incomplete fragments

**Why delay?**
- Can't tell what's important mid-experience
- Need full context to filter noise from signal
- Sleep provides safe time to consolidate (no new input)

LLMs need similar delayed consolidation:
- HOT phase = awake (accumulate in KV cache)
- COOL phase = sleep (review and consolidate to weights)`
        },
        {
          heading: "What Could Go Wrong",
          content: `**Immediate consolidation risks**:

**1. Incomplete concepts**:
  "The key to success is..."
  → Consolidate this? It's half a thought!

**2. Sarcasm/Humor**:
  "Oh sure, because that worked SO WELL last time"
  → Literal: "That worked well" ← WRONG
  → Actual: "That failed" ← RIGHT

**3. Hypotheticals**:
  "Imagine if cats could fly..."
  → Don't encode "cats can fly" as fact!

**4. Corrections**:
  "Paris is in Germany... wait, no, France"
  → First part is wrong, don't consolidate it

**5. Multi-step reasoning**:
  "First, we... then we... therefore..."
  → Each step depends on others
  → Can't consolidate step 1 without seeing conclusion`
        },
        {
          heading: "The Three-Phase Protocol",
          content: `To handle this, we need phases:

**HOT PHASE** (Encoding):
- KV cache accumulates
- Signals logged (DA, GABA, NE, ACh)
- NO weight updates
- Like: Experiencing the day, hippocampus active

**EVALUATION PHASE** (Filtering):
- Detect concept boundaries
- Review accumulated signals
- Apply filters:
  • Completeness: Is the concept fully expressed?
  • Consistency: Do later parts contradict earlier parts?
  • Literalness: Is this sarcasm, humor, hypothetical?
  • Verification: Was this corrected later?
  • Importance: Did DA spike? Is it worth remembering?

**COOL PHASE** (Consolidation):
- Only complete, filtered concepts → weights
- Apply accumulated gradients for approved patterns
- Clear transient cache patterns
- Like: Sleep consolidation, hippocampus → cortex transfer

This prevents encoding incomplete or incorrect patterns.`
        }
      ],
      diagram: `
THE HIPPO JOKE PROBLEM:
──────────────────────

Timeline:
  t=0  User: "My mother is a hippo"
       Cache: [user utterance] → K₀, V₀

       ❌ If we consolidate NOW:
          Weights learn: "user's mother = hippo"
          WRONG! Permanent mistake!

  t=1  User: "Just kidding! She's actually very graceful"
       Cache: [user utterance] → K₁, V₁

       ✓ Full context reveals: Was a joke
       ✓ Actual meaning: Mother is graceful
       ✓ ONLY NOW is concept complete

Lesson: MUST WAIT for concept completion!


CONCEPT BOUNDARIES:
───────────────────

Incomplete (don't consolidate):
  ┌────────────────────┐
  │ "The capital of    │ ← Mid-sentence
  │  France is...      │
  └────────────────────┘
        ❌ WAIT

Complete (ready to consolidate):
  ┌────────────────────┐
  │ "Paris is the      │ ← Full statement
  │  capital of France"│
  └────────────────────┘
        ✓ READY

Multi-turn (wait for full concept):
  ┌────────────────────┐
  │ Q: "Capital of     │ ← Turn 1
  │     France?"       │
  ├────────────────────┤
  │ A: "Paris."        │ ← Turn 2
  └────────────────────┘
        ✓ NOW complete


THREE-PHASE PROTOCOL:
─────────────────────

HOT PHASE (Encoding):
  Session active
       │
       ├─► Cache accumulates
       ├─► Signals logged
       ├─► NO consolidation
       └─► Like: Waking hours

EVALUATION PHASE (Filtering):
  Concept boundary detected
       │
       ├─► Review signals
       ├─► Check completeness  ✓/❌
       ├─► Check consistency   ✓/❌
       ├─► Check literalness   ✓/❌
       ├─► Check importance    ✓/❌
       └─► Decide: Keep or discard?

COOL PHASE (Consolidation):
  Only approved concepts
       │
       ├─► Derive weight updates
       ├─► Apply to LoRA adapters
       ├─► Clear transient cache
       └─► Like: Sleep consolidation


BIOLOGICAL PARALLEL:
────────────────────

AWAKE (Hippocampus):
  ┌─────────────────────┐
  │ New experiences     │
  │ Working memory      │
  │ Temporary storage   │
  │ NO consolidation    │
  └─────────────────────┘

SLEEP (Consolidation):
  ┌─────────────────────┐
  │ Review patterns     │
  │ Filter noise        │
  │ Hippocampus → Cortex│
  │ Long-term storage   │
  └─────────────────────┘

Same three-phase pattern:
1. Accumulate (awake)
2. Evaluate (sleep review)
3. Consolidate (sleep storage)`
    },
    {
      id: 15,
      title: "Signal-Based vs Loss-Based Learning",
      summary: "How neurotransmitter signals could replace backpropagation",
      sections: [
        {
          heading: "Traditional Loss-Based Learning",
          content: `Standard neural network training:

**Forward pass**:
1. Input → Hidden states → Output
2. Compare output to target
3. Compute loss (error)

**Backward pass**:
4. Backpropagate: ∂Loss/∂Weight for ALL weights
5. Update weights: W = W - α × ∂Loss/∂W

**The issue**:
- GLOBAL signal (loss) propagates to ALL weights
- Every weight adjusted based on final output error
- No local credit assignment
- Requires storing all activations (memory intensive)
- Not biologically plausible (brain doesn't backprop)`
        },
        {
          heading: "Signal-Based Learning (Proposed)",
          content: `Using neurotransmitter-inspired signals:

**Forward pass** (same):
1. Input → Hidden states → Output
2. Measure signals at each layer:
   - DA: Improvement/reward
   - GABA: Clarity/coherence
   - NE: Attention/salience
   - ACh: Novelty/learning readiness

**NO backward pass needed!**

**Local update rule**:
3. For each layer, if DA high and GABA high:
   - "Neurons that fired together during reward → strengthen"
   - Hebbian learning: ΔW ∝ pre × post × DA
   - Local rule, no global gradient needed

**The benefit**:
- LOCAL credit assignment (signals at each layer)
- No need to backpropagate through all layers
- Biologically plausible (like dopamine in brain)
- Less memory (don't need full activation storage)`
        },
        {
          heading: "What Signals Provide",
          content: `Each signal serves a specific function:

**Dopamine (DA)** - "This was good!"
- Measures: Improvement over baseline
- Function: Credit assignment
- Learning rule: Strengthen weights when DA high
- Biological: Reward prediction error

**GABA** - "This is clear and coherent"
- Measures: Signal quality, low noise
- Function: Consolidation readiness
- Learning rule: Only update when GABA high
- Biological: Inhibitory filtering

**Norepinephrine (NE)** - "Pay attention to this!"
- Measures: Salience, importance
- Function: Modulates learning rate
- Learning rule: α = α_base × NE
- Biological: Arousal, focus

**Acetylcholine (ACh)** - "This is new/important"
- Measures: Novelty, distant retrieval
- Function: Learning vs exploitation
- Learning rule: Explore when ACh high
- Biological: Attention to novelty`
        },
        {
          heading: "Hebbian Learning with Signals",
          content: `The local learning rule:

**Standard Hebbian**: "Neurons that fire together, wire together"
ΔW = pre_activation × post_activation

**Signal-modulated Hebbian**:
ΔW = pre × post × DA × GABA

**Translation**:
- pre × post: Which connections were active?
- DA: Was this good? (reward signal)
- GABA: Was this clear? (quality signal)

**Result**:
Only strengthen connections that:
1. Were active (pre × post)
2. Led to improvement (DA)
3. In clear/coherent state (GABA)

This is LOCAL - each layer can compute independently!

**Example**:
Layer 30 during good response:
- pre: [0.2, 0.8, 0.1, ...]
- post: [0.5, 0.3, 0.9, ...]
- DA: 0.85 (high reward)
- GABA: 0.92 (high clarity)

ΔW[1,0] = 0.8 × 0.5 × 0.85 × 0.92 = 0.31
→ Strengthen connection from neuron 1 to neuron 0`
        },
        {
          heading: "Advantages Over Backprop",
          content: `**Why signal-based might be better**:

**1. Biological plausibility**:
- Brain uses dopamine for credit assignment
- No evidence of backpropagation in biology
- Local learning rules match neural behavior

**2. Memory efficiency**:
- Don't need to store all activations
- Each layer computes updates independently
- Gradient tape not required

**3. Continuous learning**:
- Can update during generation (online)
- No separate training/inference phases
- Like brain learning while functioning

**4. Selective consolidation**:
- Only update when signals indicate readiness
- Not every forward pass requires update
- Filter noise naturally (GABA requirement)

**5. Interpretability**:
- Can see which signals drove learning
- DA spike = learning moment (observable)
- GABA high = consolidation point (measurable)

**Challenges**:
- How to measure signals accurately?
- Do they generalize beyond current task?
- Requires validation against backprop baseline`
        }
      ],
      diagram: `
LOSS-BASED LEARNING (Traditional):
──────────────────────────────────

Forward:
  Input → L0 → L1 → ... → L79 → Output
                                   │
                                   ▼
                          Loss = error(output, target)
                                   │
Backward:                          │
  ◄─────────────────────────────────┘
  │
  ├─► ∂Loss/∂W₇₉ (layer 79)
  ├─► ∂Loss/∂W₇₈ (layer 78)
  ├─► ... (propagate through ALL layers)
  └─► ∂Loss/∂W₀  (layer 0)

GLOBAL signal affects ALL weights
Memory: Store all activations
Update: All weights adjusted together


SIGNAL-BASED LEARNING (Proposed):
─────────────────────────────────

Forward:
  Input → L0 → L1 → ... → L79 → Output
          │    │           │
          ▼    ▼           ▼
        DA₀  DA₁         DA₇₉  ← Measure at each layer
        GABA₀ GABA₁      GABA₇₉

No backward pass!

Local update at each layer:
  ┌─────────────────────────┐
  │ Layer N                 │
  │                         │
  │ If DA[N] > threshold    │
  │ And GABA[N] > threshold │
  │ Then:                   │
  │   ΔW = pre × post × DA  │
  │   W = W + α × ΔW        │
  └─────────────────────────┘

LOCAL signal affects local weights
Memory: Only current layer state
Update: Each layer independent


HEBBIAN LEARNING WITH SIGNALS:
──────────────────────────────

Standard Hebbian:
  ΔW[i,j] = pre[i] × post[j]

  "Neurons that fire together, wire together"

  Problem: Strengthens ALL active connections
           No reward signal
           Can't tell good from bad

Signal-modulated Hebbian:
  ΔW[i,j] = pre[i] × post[j] × DA × GABA
            ↑       ↑         ↑    ↑
            │       │         │    └─ Quality (clear?)
            │       │         └────── Reward (good?)
            │       └────────────── Post-synaptic
            └────────────────────── Pre-synaptic

  Only strengthens connections that:
  1. Were active (pre × post ≠ 0)
  2. Led to reward (DA high)
  3. In coherent state (GABA high)


EXAMPLE - LAYER 30 UPDATE:
─────────────────────────

Activations:
  pre:  [0.2, 0.8, 0.1, 0.5]
  post: [0.5, 0.3, 0.9, 0.1]

Signals:
  DA:   0.85 (high - good response!)
  GABA: 0.92 (high - clear state!)

Weight updates (α = 0.01):
  ΔW[0,0] = 0.2 × 0.5 × 0.85 × 0.92 × 0.01 = 0.00078
  ΔW[1,0] = 0.8 × 0.5 × 0.85 × 0.92 × 0.01 = 0.00313  ← Largest!
  ΔW[2,0] = 0.1 × 0.5 × 0.85 × 0.92 × 0.01 = 0.00039
  ...

Strongest update where both pre and post were active.
All modulated by DA (reward) and GABA (quality).


COMPARISON:
───────────

Backprop:
  ✓ Well-understood
  ✓ Proven to work
  ✓ Mathematical guarantees
  ✗ Not biologically plausible
  ✗ Memory intensive
  ✗ Requires full backward pass

Signal-based:
  ✓ Biologically inspired
  ✓ Memory efficient
  ✓ Local computation
  ✓ Continuous learning
  ✗ Unproven at scale
  ✗ Signal measurement unclear
  ✗ May not match backprop performance`
    }
  ];

  // Filter lessons based on search
  $: filteredLessons = lessons.filter(lesson => {
    if (!searchQuery) return true;
    const query = searchQuery.toLowerCase();
    return (
      lesson.title.toLowerCase().includes(query) ||
      lesson.summary.toLowerCase().includes(query) ||
      lesson.sections.some(s =>
        s.heading?.toLowerCase().includes(query) ||
        s.content?.toLowerCase().includes(query)
      )
    );
  });

  function toggleLesson(id) {
    expandedLessons.update(set => {
      const newSet = new Set(set);
      if (newSet.has(id)) {
        newSet.delete(id);
      } else {
        newSet.add(id);
      }
      return newSet;
    });
  }

  function expandAll() {
    expandedLessons.set(new Set(lessons.map(l => l.id)));
  }

  function collapseAll() {
    expandedLessons.set(new Set());
  }
</script>

<div class="discourses">
  <header class="header">
    <div class="header-top">
      <div class="title-section">
        <h2>Learning Discourses</h2>
        <p class="subtitle">Understanding Transformer Mechanics</p>
      </div>
      <div class="controls">
        <button class="control-btn" on:click={expandAll}>Expand All</button>
        <button class="control-btn" on:click={collapseAll}>Collapse All</button>
      </div>
    </div>

    <div class="search-bar">
      <span class="search-icon">🔍</span>
      <input
        type="text"
        placeholder="Search lessons..."
        bind:value={searchQuery}
        class="search-input"
      />
    </div>
  </header>

  <div class="lessons-container">
    {#each filteredLessons as lesson (lesson.id)}
      <div class="lesson" class:expanded={$expandedLessons.has(lesson.id)}>
        <button
          class="lesson-header"
          on:click={() => toggleLesson(lesson.id)}
        >
          <div class="lesson-number">
            <span class="number">{lesson.id + 1}</span>
          </div>
          <div class="lesson-info">
            <h3 class="lesson-title">{lesson.title}</h3>
            <p class="lesson-summary">{lesson.summary}</p>
          </div>
          <span class="expand-icon">
            {$expandedLessons.has(lesson.id) ? '▼' : '▶'}
          </span>
        </button>

        {#if $expandedLessons.has(lesson.id)}
          <div class="lesson-content">
            {#if lesson.diagram}
              <div class="diagram-section">
                <h4>Visual Overview</h4>
                <pre class="diagram">{lesson.diagram}</pre>
              </div>
            {/if}

            {#each lesson.sections as section}
              <div class="content-section">
                <h4 class="section-heading">{section.heading}</h4>
                {#if section.content}
                  <div class="section-content">
                    {#each section.content.split('\n\n') as paragraph}
                      {#if paragraph.trim()}
                        <p>{@html paragraph.replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')}</p>
                      {/if}
                    {/each}
                  </div>
                {/if}
                {#if section.code}
                  <pre class="code-block">{section.code}</pre>
                {/if}
              </div>
            {/each}

            <!-- Navigation -->
            <div class="lesson-nav">
              {#if lesson.id > 0}
                <button
                  class="nav-btn prev"
                  on:click={() => {
                    currentLesson.set(lesson.id - 1);
                    toggleLesson(lesson.id);
                    toggleLesson(lesson.id - 1);
                  }}
                >
                  ← Previous: {lessons[lesson.id - 1].title}
                </button>
              {/if}
              {#if lesson.id < lessons.length - 1}
                <button
                  class="nav-btn next"
                  on:click={() => {
                    currentLesson.set(lesson.id + 1);
                    toggleLesson(lesson.id);
                    toggleLesson(lesson.id + 1);
                  }}
                >
                  Next: {lessons[lesson.id + 1].title} →
                </button>
              {/if}
            </div>
          </div>
        {/if}
      </div>
    {/each}
  </div>
</div>

<style>
  .discourses {
    height: 100%;
    display: flex;
    flex-direction: column;
    background: #08080c;
  }

  .header {
    padding: 20px;
    border-bottom: 1px solid #1a1a24;
    background: #0a0a0f;
  }

  .header-top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    margin-bottom: 16px;
  }

  .title-section h2 {
    margin: 0 0 8px 0;
    color: #fff;
    font-size: 24px;
  }

  .subtitle {
    margin: 0;
    color: #888;
    font-size: 14px;
  }

  .controls {
    display: flex;
    gap: 8px;
  }

  .control-btn {
    padding: 6px 12px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 4px;
    color: #888;
    cursor: pointer;
    font-size: 12px;
    transition: all 0.2s;
  }

  .control-btn:hover {
    background: #222;
    color: #ccc;
  }

  .search-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 8px 12px;
  }

  .search-icon {
    font-size: 16px;
    color: #666;
  }

  .search-input {
    flex: 1;
    background: none;
    border: none;
    color: #ccc;
    font-size: 14px;
    outline: none;
  }

  .search-input::placeholder {
    color: #666;
  }

  .lessons-container {
    flex: 1;
    overflow-y: auto;
    padding: 16px;
  }

  .lesson {
    margin-bottom: 12px;
    background: #0a0a0f;
    border: 1px solid #1a1a24;
    border-radius: 8px;
    overflow: hidden;
    transition: all 0.2s;
  }

  .lesson.expanded {
    border-color: #4a9;
  }

  .lesson-header {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 16px;
    background: none;
    border: none;
    cursor: pointer;
    text-align: left;
    transition: background 0.2s;
  }

  .lesson-header:hover {
    background: rgba(74, 153, 153, 0.05);
  }

  .lesson-number {
    flex-shrink: 0;
  }

  .lesson-number .number {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    background: #1a1a24;
    border-radius: 50%;
    color: #888;
    font-weight: bold;
    font-size: 16px;
  }

  .lesson.expanded .lesson-number .number {
    background: #4a9;
    color: #000;
  }

  .lesson-info {
    flex: 1;
  }

  .lesson-title {
    margin: 0 0 4px 0;
    color: #fff;
    font-size: 16px;
    font-weight: 600;
  }

  .lesson-summary {
    margin: 0;
    color: #888;
    font-size: 13px;
  }

  .expand-icon {
    color: #666;
    font-size: 12px;
  }

  .lesson-content {
    padding: 0 16px 16px 16px;
    border-top: 1px solid #1a1a24;
  }

  .diagram-section {
    margin: 16px 0 24px 0;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 6px;
    padding: 16px;
  }

  .diagram-section h4 {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.5px;
  }

  .diagram {
    margin: 0;
    font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
    font-size: 11px;
    line-height: 1.4;
    color: #4a9;
    white-space: pre;
    overflow-x: auto;
  }

  .content-section {
    margin-bottom: 24px;
  }

  .section-heading {
    margin: 0 0 12px 0;
    color: #4a9;
    font-size: 14px;
    font-weight: 600;
  }

  .section-content {
    color: #ccc;
    font-size: 14px;
    line-height: 1.7;
  }

  .section-content p {
    margin: 0 0 12px 0;
  }

  .section-content p:last-child {
    margin-bottom: 0;
  }

  .section-content :global(strong) {
    color: #fff;
    font-weight: 600;
  }

  .code-block {
    margin: 12px 0 0 0;
    padding: 12px;
    background: #0d0d12;
    border: 1px solid #1a1a24;
    border-radius: 4px;
    font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
    font-size: 12px;
    line-height: 1.5;
    color: #8b9;
    overflow-x: auto;
  }

  .lesson-nav {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    margin-top: 24px;
    padding-top: 16px;
    border-top: 1px solid #1a1a24;
  }

  .nav-btn {
    padding: 10px 16px;
    background: #1a1a24;
    border: 1px solid #333;
    border-radius: 6px;
    color: #888;
    cursor: pointer;
    font-size: 13px;
    transition: all 0.2s;
  }

  .nav-btn:hover {
    background: #222;
    color: #ccc;
    border-color: #4a9;
  }

  .nav-btn.next {
    margin-left: auto;
  }

  /* Scrollbar styling */
  .lessons-container::-webkit-scrollbar {
    width: 8px;
  }

  .lessons-container::-webkit-scrollbar-track {
    background: #0a0a0f;
  }

  .lessons-container::-webkit-scrollbar-thumb {
    background: #1a1a24;
    border-radius: 4px;
  }

  .lessons-container::-webkit-scrollbar-thumb:hover {
    background: #333;
  }
</style>
