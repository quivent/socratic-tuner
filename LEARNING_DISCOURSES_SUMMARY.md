# Learning Discourses Component

## Overview

Created a comprehensive educational component for the Socratic Tuner app that teaches transformer mechanics through structured, incremental lessons.

## Location

`src/components/LearningDiscourses.svelte`

## Integration

Added as a new tab in the Reference section:
- Icon: 🎓
- Tab name: "Learning"
- Position: First tab in Reference section (before Documents)

## Content Structure

### 10 Sequential Lessons

1. **Words to Tokens to Vectors**
   - How text becomes numbers
   - Vector concept explained
   - Why 8192 dimensions
   - Shape notation
   - Code examples

2. **What Flows Through the Model**
   - Parameters vs Activations
   - Hidden states explained
   - The distinction between knowledge and computation
   - Why this matters for understanding signals

3. **The 80 Layers**
   - Identical architecture
   - Input/output shapes
   - Sequential processing
   - What each layer learns
   - Observed layer zones

4. **Attention Heads - Splitting the Work**
   - Why split into heads
   - Math: 8192 ÷ 64 = 128
   - Grouped Query Attention (GQA)
   - Memory optimization

5. **Query, Key, Value - The Library Analogy**
   - Library search metaphor
   - Q: "What am I looking for?"
   - K: "What do I contain?"
   - V: "Here's my content"
   - Practical example with "soft"

6. **The Attention Math**
   - Full formula breakdown
   - Step 1: Compute scores (Q @ K^T)
   - Step 2: Scale by √d_k
   - Step 3: Softmax to probabilities
   - Step 4: Apply to Values
   - Why it works

7. **KV Cache**
   - The problem (O(n²) waste)
   - The solution (cache K and V)
   - Cache structure
   - Generation flow
   - Performance gains (50x faster)

8. **KV Cache as Memory**
   - Cache IS working memory
   - In-context learning explained
   - How patterns get retrieved
   - Limitations (temporary, literal, bounded)
   - Where signals live

9. **Weights vs Cache - Temporary vs Permanent Memory**
   - Two memory systems
   - Working memory (cache)
   - Long-term memory (weights)
   - The conversion problem
   - What finetuning does

10. **Layer Zones - Observed, Not Architectural**
    - All layers identical in code
    - Observed delta differences
    - Why we call them zones
    - Interpretations
    - What NOT to conclude

## Features

### User Interface

- **Collapsible lessons**: Click to expand/collapse each lesson
- **Search functionality**: Filter lessons by content
- **Expand/Collapse All**: Bulk controls
- **Visual diagrams**: ASCII art for key concepts
- **Sequential navigation**: Previous/Next buttons within lessons
- **Progress indication**: Expanded lessons highlighted

### Styling

- Dark theme matching the app
- Numbered lesson indicators (1-10)
- Color-coded expansion states
- Monospace diagrams with syntax highlighting
- Smooth transitions and hover effects

### Content Format

Each lesson includes:
- **Summary**: One-line description
- **Visual diagram**: ASCII art overview
- **Multiple sections**: Incremental concepts
- **Code examples**: Pseudocode where relevant
- **Navigation**: Links to previous/next lessons

## Design Principles

1. **Incremental Learning**: Each lesson builds on previous ones
2. **Plain English**: No unnecessary jargon
3. **Visual Aids**: Diagrams for every major concept
4. **Concrete Examples**: Real numbers, real scenarios
5. **Critical Thinking**: Notes on what IS and ISN'T proven

## Educational Philosophy

- **Build from fundamentals**: Start with tokenization, end with complex concepts
- **Distinguish observation from theory**: Layer zones are observed, not designed
- **Connect to biology**: Neurotransmitter analogies where relevant
- **Emphasize limitations**: What we know vs. what we hypothesize
- **Link concepts**: Cross-references between lessons

## Key Insights Taught

1. Tokens become 8192-dimensional vectors
2. Activations (flowing data) ≠ Weights (learned knowledge)
3. All 80 layers are architecturally identical
4. GQA saves 60% KV cache memory
5. Attention is learned retrieval
6. KV cache IS working memory
7. Finetuning converts cache patterns to weight updates
8. Layer zones emerge from training, not design
9. GABA zone shows NEGATIVE delta (unique!)
10. Different layers change by different amounts

## Usage

Users can:
- Browse all lessons in order
- Jump to specific lessons
- Search for topics
- Expand multiple lessons simultaneously
- Use as reference while running experiments

## Integration Points

The Learning Discourses component complements:
- **Encyclopedia**: More detailed technical explanations
- **TransformerVisuals**: Visual diagrams
- **DiscourseRunner**: Practical application of concepts
- **ExperimentPanel**: Understanding what's being measured

## Future Enhancements

Possible additions:
- Interactive diagrams (clickable components)
- Quiz questions for self-testing
- Code playground for experimentation
- Links to relevant research papers
- Video/animation support
- Progress tracking
- Bookmarking
- Note-taking
- Export to PDF

## Technical Details

- Built with Svelte
- Uses Svelte stores for state management
- Fully responsive
- Keyboard navigation support
- Accessible (screen reader compatible)
- No external dependencies beyond Svelte

## Maintenance

To add new lessons:
1. Add to `lessons` array in the component
2. Follow the existing structure (title, summary, sections, diagram)
3. Ensure sequential numbering
4. Add cross-references where relevant

To update content:
1. Edit the `lessons` array
2. Maintain markdown-style formatting in content strings
3. Use `**bold**` for emphasis (auto-converted to HTML)
4. Use triple backticks for code blocks
