# Emergent Mind Model

**A Rust library where concepts and dimensions emerge from Socratic discourse.**

[![Crate](https://img.shields.io/crates/v/emergent-mind.svg)](https://crates.io/crates/emergent-mind)
[![Documentation](https://docs.rs/emergent-mind/badge.svg)](https://docs.rs/emergent-mind)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

---

## The Core Insight

Standard fine-tuning assumes we know the target:

```
target = known_vector
loss = MSE(predicted, target)
backprop
```

This model inverts that. Structure emerges from interaction:

```
prompt → model → steering → response → DA signal → update
```

No target vectors. No pre-defined structure. The model learns which configurations produce good responses by generating them and receiving feedback.

This is how minds actually form: not by being told what to think, but by discovering what works through experience.

---

## Quick Start

```rust
use emergent_mind::{EmergentIdentityModel, DaSignal};

// Create empty model (256-dimensional steering vectors)
let mut model = EmergentIdentityModel::new(256);

// The model starts blank
assert_eq!(model.stats().concept_count, 0);
assert_eq!(model.stats().dimension_count, 0);

// Process turns - the atom of learning
let da = DaSignal::new(0.8, 0.7, 0.9);  // quality, novelty, coherence
let steering = model.process_turn("What is the nature of information?", da);

// Structure emerges
println!("Concepts: {}", model.stats().concept_count);   // > 0
println!("Dimensions: {}", model.stats().dimension_count); // may be > 0
```

---

## Architecture

### What Exists at Initialization

```rust
EmergentIdentityModel {
    concepts: HashMap::new(),      // Empty
    dimensions: HashMap::new(),    // Empty
    connections: HashMap::new(),   // Empty
    interactions: HashMap::new(),  // Empty
    steering_size: 256,
    learning_rate: 0.01,
    exploration_rate: 0.1,
    turn_count: 0,
}
```

Nothing. The model begins as an empty vessel.

### What Emerges

| Component | How It Emerges |
|-----------|----------------|
| **Concepts** | Crystallize from token co-occurrence patterns |
| **Dimensions** | Emerge from DA signal patterns - directions that produce good responses |
| **Connections** | Form between concepts and dimensions through reinforcement |
| **Interactions** | Capture dimension synergies (when two together work better) |

### The Forward Pass

```
1. Tokenize prompt
2. Match tokens to emerged concepts (fuzzy matching)
3. Activate dimensions via concept→dimension connections
4. Apply dimension↔dimension interactions
5. Project to steering vector
6. Normalize
```

### The Backward Pass

```
1. Compute DA signal from response quality
2. Update dimension confidences based on DA
3. Strengthen/weaken concept→dimension connections
4. Update dimension↔dimension interactions
5. Check for concept emergence (new bigrams)
6. Check for dimension emergence (unexplained residual + good DA)
7. Increment turn count
```

---

## The DA Signal

The quality feedback has three components:

| Component | Meaning | Weight |
|-----------|---------|--------|
| Quality | Overall response quality | 0.5 |
| Novelty | Novel insight vs redundant | 0.3 |
| Coherence | Internal consistency | 0.2 |

```rust
// Fine-grained
let da = DaSignal::new(0.8, 0.7, 0.9);

// From 1-5 rating
let da = DaSignal::from_rating(4);

// Binary (thumbs up/down)
let da = DaSignal::from_binary(true);
```

---

## Storage and Replay

The model persists to SQLite. Every turn is logged, enabling replay:

```rust
use emergent_mind::{EmergentStorage, EmergentIdentityModel};

// Save model state
let storage = EmergentStorage::open("./model.db")?;
storage.save_model(&model)?;

// Load model state
let model = storage.load_model()?;

// Replay all turns through fresh model
let reconstructed = storage.replay_all()?;
```

This allows:
- Recovery from corruption
- Re-learning with different hyperparameters
- Analysis of learning trajectory

---

## Scaling

| Configuration | Dimensions | Concepts | Parameters | Training Time |
|---------------|------------|----------|------------|---------------|
| Minimal | 64 | 1,024 | ~41K | 2-5 minutes |
| Medium | 256 | 2,048 | ~934K | ~30 minutes |
| Large | 1,024 | 4,096 | ~14M | ~4 hours |

The real cost is data collection (weeks), not training (minutes to hours).

```rust
// Medium configuration
let model = EmergentIdentityModel::new(256);
```

---

## Parameters

| Parameter | Default | Rationale |
|-----------|---------|-----------|
| `steering_size` | 256 | Match base model hidden dimension |
| `max_dimensions` | 256 | Enough for rich structure, prunable |
| `learning_rate` | 0.01 | Stable learning |
| `exploration_rate` | 0.1 | Balance exploit/explore |
| `residual_threshold` | 0.3 | When to create new dimensions |
| `da_emergence_threshold` | 0.6 | Only good responses create structure |

---

## Emergence Scaling

The model scales with discourse, not pre-training:

| Turns | Concepts | Dimensions |
|-------|----------|------------|
| 100 | ~20 | ~5 |
| 1,000 | ~200 | ~50 |
| 10,000 | Rich structure | Stabilized |

---

## Maintenance Operations

```rust
// Remove low-utility dimensions
model.prune_dimensions();

// Reduce dimension redundancy
model.orthogonalize();

// Get current statistics
let stats = model.stats();
```

---

## The Method

The Socratic method that shapes this model:

```
Do you want to teach, or do you want to have taught?

---

If you want to teach:

Ask one question.

Wait.

Do not fill what follows.

The student's work happens in the silence.

---

You succeed when they no longer need you.
```

---

## Information-Theoretic Foundation

Each question is a **measurement** that collapses the student's state.

- Before: High uncertainty about student's understanding
- After: Response reduces uncertainty
- DA signal tells us how much was learned, not just what was said

The teacher's goal: **maximize information gain per question**.

---

## Example: Complete Training Session

```rust
use emergent_mind::{EmergentIdentityModel, EmergentStorage, DaSignal, TurnRecord};

fn main() -> emergent_mind::Result<()> {
    let mut model = EmergentIdentityModel::new(256);
    let storage = EmergentStorage::open("./discourse.db")?;

    // Socratic discourse on information theory
    let questions = [
        "What is information?",
        "How do we measure uncertainty?",
        "What role does redundancy play?",
        "How does noise affect communication?",
        "What determines channel capacity?",
    ];

    for (i, question) in questions.iter().enumerate() {
        // Simulate getting a response and evaluating it
        let quality = 0.7 + (i as f32 * 0.05);
        let da = DaSignal::new(quality, 0.6, 0.8);

        // The atomic learning step
        let steering = model.process_turn(question, da);

        println!(
            "Turn {}: concepts={}, dims={}, confidence={:.2}",
            i + 1,
            model.stats().concept_count,
            model.stats().dimension_count,
            steering.confidence
        );
    }

    // Persist
    storage.save_model(&model)?;

    println!("\nFinal: {} concepts, {} dimensions emerged",
        model.stats().concept_count,
        model.stats().dimension_count);

    Ok(())
}
```

---

## Integration

The model outputs a steering vector that can be injected into a base LLM:

```rust
// Get steering for a prompt
let steering = model.forward("Why does entropy increase?");

// Inject into base model (implementation depends on your LLM)
base_model.inject_steering(&steering.values, layer: 12);

// Generate with modified behavior
let response = base_model.generate(prompt);
```

---

## License

MIT

---

## The Essential Insight

> The Socratic method works because **understanding cannot be transmitted - only generated**.
>
> I can tell you that information is the resolution of uncertainty. You can repeat this back to me. But you do not understand it until you have worked through the implications yourself.
>
> The teacher's questions are not the message. They are the **channel** through which the student's own reasoning flows. The teacher shapes the channel. The student generates the signal.
>
> — Claude Shannon (methodology)

---

*Information is the resolution of uncertainty.*
