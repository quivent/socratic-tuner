# Learning Discourses - Visual Guide

## Component Layout

```
┌────────────────────────────────────────────────────────────────┐
│ Learning Discourses                     [Expand All] [Collapse]│
│ Understanding Transformer Mechanics                            │
│                                                                │
│ 🔍 [Search lessons..............................]              │
├────────────────────────────────────────────────────────────────┤
│                                                                │
│ ┌──────────────────────────────────────────────────────────┐  │
│ │ ① Words to Tokens to Vectors                          ▶ │  │ ← Collapsed
│ │ How text becomes numbers the model can process           │  │
│ └──────────────────────────────────────────────────────────┘  │
│                                                                │
│ ┌──────────────────────────────────────────────────────────┐  │
│ │ ② What Flows Through the Model                        ▼ │  │ ← Expanded
│ │ Understanding parameters vs activations                  │  │
│ ├──────────────────────────────────────────────────────────┤  │
│ │                                                          │  │
│ │ Visual Overview                                          │  │
│ │ ┌────────────────────────────────────────────────────┐   │  │
│ │ │ WEIGHTS (Parameters)    ACTIVATIONS (Hidden States)│   │  │
│ │ │ ───────────────────     ─────────────────────────  │   │  │
│ │ │ Stored in files         Computed in RAM            │   │  │
│ │ │ 70B numbers total       Varies by input length     │   │  │
│ │ │ ...                                                │   │  │
│ │ └────────────────────────────────────────────────────┘   │  │
│ │                                                          │  │
│ │ Two Types of Data                                        │  │
│ │ There are TWO fundamentally different types of data...   │  │
│ │                                                          │  │
│ │ Hidden State = Activation                                │  │
│ │ When people say "hidden state", they mean activations... │  │
│ │                                                          │  │
│ │ [← Previous: Words to Tokens] [Next: The 80 Layers →]   │  │
│ └──────────────────────────────────────────────────────────┘  │
│                                                                │
│ ┌──────────────────────────────────────────────────────────┐  │
│ │ ③ The 80 Layers                                       ▶ │  │
│ │ Identical structure, different learned behavior          │  │
│ └──────────────────────────────────────────────────────────┘  │
│                                                                │
│ ... (lessons 4-10)                                             │
│                                                                │
└────────────────────────────────────────────────────────────────┘
```

## Color Scheme

- **Background**: Dark (#08080c)
- **Panels**: Slightly lighter dark (#0a0a0f)
- **Borders**: Subtle gray (#1a1a24)
- **Primary accent**: Teal (#4a9)
- **Text**: Light gray (#ccc)
- **Headings**: White (#fff)
- **Code/Diagrams**: Monospace, teal-tinted

## Interactive Elements

### Lesson Header (Collapsed)
```
┌────────────────────────────────────────────┐
│ ①  Words to Tokens to Vectors          ▶  │  ← Click to expand
│    How text becomes numbers...             │
└────────────────────────────────────────────┘
     │
     └─ Number circle: gray background
```

### Lesson Header (Expanded)
```
┌────────────────────────────────────────────┐
│ ①  Words to Tokens to Vectors          ▼  │  ← Click to collapse
│    How text becomes numbers...             │
└────────────────────────────────────────────┘
     │
     └─ Number circle: teal (#4a9) background
```

### Search Bar
```
┌────────────────────────────────────────────┐
│ 🔍 [Search lessons...                   ] │
└────────────────────────────────────────────┘
     │
     └─ Filters lessons as you type
```

### Navigation Buttons
```
┌─────────────────────────┐ ┌─────────────────────────┐
│ ← Previous: Lesson Name │ │ Next: Lesson Name →     │
└─────────────────────────┘ └─────────────────────────┘
```

## Content Sections

### Visual Diagram
```
Visual Overview
┌──────────────────────────────────────────┐
│ INPUT TEXT: "The cat sat"               │  ← Monospace, teal
│      │                                   │
│      ▼                                   │
│ TOKENIZER                                │
│      │                                   │
│      ▼                                   │
│ TOKEN IDs: [791, 8415, 7731]            │
│ ...                                      │
└──────────────────────────────────────────┘
```

### Text Section
```
Section Heading  ← Teal, uppercase, small

Body text in readable paragraphs...  ← Gray, line-height 1.7
**Bold emphasis** appears as white bold text.

Multiple paragraphs flow naturally.
```

### Code Block
```
Code Example
┌──────────────────────────────────────────┐
│ # Pseudocode                            │  ← Monospace, green tint
│ text = "Hello world!"                   │
│ tokens = tokenizer.encode(text)         │
│ # [15496, 1917, 0]                      │
└──────────────────────────────────────────┘
```

## Lesson Structure Example

Each lesson follows this pattern:

```
Lesson N: Title
Summary line

[Visual Diagram - ASCII art]

Section 1: Concept Introduction
  - Main explanation
  - Background info

Section 2: Detailed Breakdown
  - Step-by-step
  - Examples

Section 3: Why It Matters
  - Connections
  - Implications

[Code Example if applicable]

[Navigation: Previous | Next]
```

## Responsive Behavior

- Sidebar can collapse (from App.svelte)
- Lessons scroll independently
- Search filters in real-time
- Diagrams scroll horizontally if needed
- Works at any screen width

## Keyboard Accessibility

- Tab navigation between lessons
- Enter/Space to expand/collapse
- Focus indicators visible
- Screen reader friendly

## State Management

Uses Svelte stores:
- `currentLesson`: Tracks which lesson is "current"
- `expandedLessons`: Set of lesson IDs that are expanded
- `searchQuery`: Filter string

## Integration with App

Located in Reference section:
```
Reference
├─ 🎓 Learning        ← NEW!
├─ 📄 Documents
├─ 📚 Encyclopedia
└─ 🔮 Visuals
```

## Example Usage Flow

1. User clicks "Learning" tab
2. Component loads with Lesson 1 expanded by default
3. User reads through Lesson 1 sections
4. User clicks "Next: What Flows Through the Model"
5. Lesson 1 collapses, Lesson 2 expands
6. User scrolls through Lesson 2 content
7. User clicks "Expand All" to see all lessons at once
8. User searches for "cache"
9. Only lessons with "cache" content are shown
10. User clears search, all lessons reappear

## Content Highlights

### Lesson 1: Words to Tokens to Vectors
- **Key Diagram**: Embedding matrix lookup
- **Key Concept**: 8192 dimensions
- **Code Example**: Token to vector conversion

### Lesson 5: Query, Key, Value
- **Key Diagram**: Attention mechanism
- **Key Metaphor**: Library search
- **Concrete Example**: "soft" token attending to "cat"

### Lesson 7: KV Cache
- **Key Diagram**: With/without cache comparison
- **Key Math**: Memory requirements calculation
- **Performance**: 50x speedup explanation

### Lesson 9: Weights vs Cache
- **Key Diagram**: Two memory systems
- **Key Problem**: Cache-to-weights conversion
- **Critical Insight**: Temporary vs permanent learning

## Design Decisions

1. **Sequential numbering**: Enforces learning order
2. **One concept per section**: Digestible chunks
3. **Visual first**: Diagrams before text
4. **Plain language**: Accessible to beginners
5. **Critical notes**: Distinguishes fact from theory
6. **Cross-linking**: Navigation between related lessons
7. **Search**: Quick reference lookup
8. **Expand/collapse**: Manage information density

## Mobile Considerations

- Touch-friendly click targets (16px+ padding)
- Horizontal scroll for wide diagrams
- Readable font sizes (14px body)
- Collapsible by default (one lesson at a time)
- Search helps narrow down content

## Performance

- Lightweight: Pure Svelte, no heavy dependencies
- Fast rendering: Conditional rendering of expanded content
- Efficient search: Simple string matching
- Minimal re-renders: Svelte reactivity optimization
