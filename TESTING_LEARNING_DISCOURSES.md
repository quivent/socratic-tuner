# Testing the Learning Discourses Component

## Quick Start

```bash
cd ~/Eigen/socratic-tuner
npm run dev
```

Then navigate to the app in your browser and click the **Learning** tab (🎓) in the Reference section.

## Manual Test Checklist

### Basic Functionality

- [ ] **Component loads**: Learning Discourses appears when clicking Learning tab
- [ ] **Default state**: Lesson 1 is expanded by default
- [ ] **All lessons visible**: 10 lessons numbered 1-10
- [ ] **Summaries readable**: Each lesson shows title and summary when collapsed

### Interaction Tests

#### Expand/Collapse
- [ ] Click lesson header to expand
- [ ] Click again to collapse
- [ ] Multiple lessons can be expanded simultaneously
- [ ] Expand All button expands all lessons
- [ ] Collapse All button collapses all lessons
- [ ] Expanded lessons show teal (#4a9) number circle
- [ ] Collapsed lessons show gray number circle

#### Navigation
- [ ] Previous button works (when not on first lesson)
- [ ] Next button works (when not on last lesson)
- [ ] Clicking Previous/Next:
  - Collapses current lesson
  - Expands target lesson
  - Scrolls to target lesson (if needed)

#### Search
- [ ] Type in search box filters lessons
- [ ] Partial matches work (e.g., "cache" finds Lessons 7, 8, 9)
- [ ] Search is case-insensitive
- [ ] Clearing search shows all lessons again
- [ ] No results message appears if no matches (test with "zzzzz")

### Content Tests

#### Lesson 1: Words to Tokens to Vectors
- [ ] Diagram shows embedding matrix lookup
- [ ] Sections explain tokenization → IDs → vectors
- [ ] Code example is formatted correctly
- [ ] Explains why 8192 dimensions

#### Lesson 5: Query, Key, Value
- [ ] Library analogy is clear
- [ ] Diagram shows Q, K, V flow
- [ ] Example with "soft" token is concrete
- [ ] Attention formula explained

#### Lesson 7: KV Cache
- [ ] Problem/solution structure clear
- [ ] Memory calculations shown
- [ ] Efficiency gains explained (50x)
- [ ] Cache structure diagram visible

#### Lesson 10: Layer Zones
- [ ] Emphasizes observation vs design
- [ ] Shows delta percentages
- [ ] Includes "What NOT to conclude" section
- [ ] Neurotransmitter zones explained

### Visual Tests

#### Styling
- [ ] Dark theme consistent with app
- [ ] Diagrams in monospace font
- [ ] Diagrams colored teal (#4a9)
- [ ] Code blocks have green tint (#8b9)
- [ ] Headings in teal uppercase
- [ ] Body text in light gray (#ccc)
- [ ] Strong text renders as bold white

#### Diagrams
- [ ] ASCII art aligns correctly
- [ ] No horizontal overflow (or scrolls nicely)
- [ ] Arrows (→, ▼, ▲) render correctly
- [ ] Box drawings (┌─┐│└┘) render correctly
- [ ] Monospace prevents alignment issues

#### Responsive
- [ ] Works with sidebar collapsed
- [ ] Works with sidebar expanded
- [ ] Scrolls smoothly
- [ ] No layout shift when expanding lessons
- [ ] Search bar stretches full width

### Accessibility Tests

- [ ] Tab key navigates between lessons
- [ ] Enter/Space expands/collapses focused lesson
- [ ] Focus indicators visible
- [ ] Screen reader announces lesson titles
- [ ] Lesson numbers read correctly
- [ ] ARIA labels appropriate (if any added)

### Edge Cases

- [ ] All lessons collapsed (works)
- [ ] All lessons expanded (scrolls properly)
- [ ] Search with no results (shows message or empty state)
- [ ] Very long search query (doesn't break layout)
- [ ] Rapid clicking expand/collapse (no state issues)
- [ ] Navigate to first lesson (Previous button hidden)
- [ ] Navigate to last lesson (Next button hidden)

### Cross-Browser Tests

- [ ] Chrome/Edge (Chromium)
- [ ] Firefox
- [ ] Safari
- [ ] Mobile Safari (if accessible)
- [ ] Mobile Chrome (if accessible)

### Performance Tests

- [ ] Page loads quickly (< 1 second)
- [ ] Expand/collapse is instant
- [ ] Search filters in real-time (< 100ms delay)
- [ ] No lag when scrolling
- [ ] No memory leaks (check DevTools over time)

## Automated Testing Ideas

### Unit Tests (if added)

```javascript
// Test lesson data structure
test('all lessons have required fields', () => {
  lessons.forEach(lesson => {
    expect(lesson).toHaveProperty('id');
    expect(lesson).toHaveProperty('title');
    expect(lesson).toHaveProperty('summary');
    expect(lesson).toHaveProperty('sections');
  });
});

// Test search functionality
test('search filters lessons correctly', () => {
  const filtered = filterLessons(lessons, 'cache');
  expect(filtered.length).toBe(3); // Lessons 7, 8, 9
});

// Test navigation logic
test('previous button not shown on first lesson', () => {
  const lesson = lessons[0];
  expect(lesson.id).toBe(0);
  // Assert no previous button rendered
});
```

### Integration Tests (if added)

```javascript
// Test component rendering
test('LearningDiscourses renders', () => {
  const { container } = render(LearningDiscourses);
  expect(container.querySelector('.discourses')).toBeTruthy();
});

// Test expand/collapse
test('clicking lesson toggles expansion', async () => {
  const { getByText } = render(LearningDiscourses);
  const header = getByText('Words to Tokens to Vectors');

  await fireEvent.click(header);
  // Assert lesson is expanded

  await fireEvent.click(header);
  // Assert lesson is collapsed
});
```

## Visual Regression Testing

If implementing visual tests:

1. Capture screenshot of:
   - All lessons collapsed
   - Lesson 1 expanded
   - All lessons expanded
   - Search with results
   - Dark theme rendering

2. Compare against baseline on each change

## User Acceptance Testing

Ask a user unfamiliar with transformers to:

1. Read through Lesson 1
2. Explain what "8192 dimensions" means in their own words
3. Navigate to Lesson 5 using Next buttons
4. Search for "memory"
5. Read Lesson 8
6. Explain the difference between KV cache and weights

**Success criteria**:
- User can navigate without confusion
- User understands basic concepts
- User can find relevant information via search
- User finds diagrams helpful

## Common Issues to Check

### Layout Issues
- [ ] Diagrams overflow container → Add `overflow-x: auto`
- [ ] Search bar misaligned → Check flex properties
- [ ] Lesson numbers not circular → Check border-radius
- [ ] Text wrapping weird → Check `white-space` and `word-break`

### State Issues
- [ ] Multiple lessons expand when clicking one → Check store update logic
- [ ] Search doesn't clear → Check input binding
- [ ] Navigation doesn't update → Check currentLesson store
- [ ] Expand All doesn't work → Check Set operations

### Content Issues
- [ ] Markdown not rendering → Check `{@html}` usage
- [ ] Code blocks not styled → Check class names
- [ ] Diagrams misaligned → Use monospace font everywhere
- [ ] Strong text not bold → Check `<strong>` replacement

### Performance Issues
- [ ] Slow search → Debounce input or optimize filter
- [ ] Lag when expanding → Lazy render content
- [ ] Memory growth → Check for store leaks
- [ ] Large bundle → Code split if needed

## Debugging Tips

### Check Svelte DevTools
1. Install Svelte DevTools browser extension
2. Inspect component state
3. Check store values
4. Monitor reactivity updates

### Console Logging
```javascript
// Add to component
$: console.log('Expanded lessons:', $expandedLessons);
$: console.log('Search query:', searchQuery);
```

### React to State Changes
```javascript
// Watch for unexpected changes
$: {
  if ($expandedLessons.size > 10) {
    console.warn('Too many expanded lessons!');
  }
}
```

### Test Data Integrity
```javascript
// Verify lesson structure
onMount(() => {
  lessons.forEach((lesson, i) => {
    if (lesson.id !== i) {
      console.error(`Lesson ${i} has wrong ID: ${lesson.id}`);
    }
  });
});
```

## Known Limitations

1. **No persistence**: Expansion state resets on navigation
2. **No bookmarks**: Can't save position between sessions
3. **No progress tracking**: Can't mark lessons as "completed"
4. **No notes**: Can't add personal annotations
5. **Static content**: Can't update without code change

These could be future enhancements.

## Success Criteria

The component is working correctly if:

1. ✅ All 10 lessons load and display
2. ✅ Expand/collapse works smoothly
3. ✅ Search filters accurately
4. ✅ Navigation buttons work
5. ✅ Diagrams render properly
6. ✅ Content is readable and understandable
7. ✅ Dark theme is consistent
8. ✅ No console errors
9. ✅ Responsive on different screen sizes
10. ✅ Accessible via keyboard

## Reporting Issues

If you find issues, note:

1. **What you did**: Steps to reproduce
2. **What happened**: Actual behavior
3. **What you expected**: Expected behavior
4. **Browser/OS**: Environment details
5. **Screenshot**: If visual issue
6. **Console errors**: If any errors appear

Example issue report:
```
Issue: Search doesn't filter Lesson 7

Steps:
1. Open Learning Discourses
2. Type "cache" in search box
3. Observe results

Expected: Lessons 7, 8, 9 visible
Actual: All lessons still visible

Browser: Chrome 120 on macOS
Console: No errors
```

## Testing Checklist Summary

- [ ] Basic functionality works
- [ ] All interactions respond correctly
- [ ] Content displays properly
- [ ] Styling matches design
- [ ] Accessible via keyboard
- [ ] No console errors
- [ ] Works across browsers
- [ ] Responsive on different sizes
- [ ] Search filters accurately
- [ ] Navigation works end-to-end

When all items are checked, the component is ready for production use.
