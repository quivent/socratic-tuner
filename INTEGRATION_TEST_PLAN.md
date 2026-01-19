# Frontend Integration Test Plan

## Test Environment Setup

1. Ensure backend implements all required API endpoints (see `BACKEND_API_REQUIREMENTS.md`)
2. Start the Tauri dev server: `npm run tauri dev`
3. Open browser console to monitor API calls and errors

## Test Suite

### Test 1: Training Metrics Display

**Objective**: Verify real training metrics are displayed correctly

**Steps**:
1. Navigate to Control Panel tab
2. Ensure an active discourse exists with multiple turns
3. Click "Run Consolidation" button
4. Wait for training to complete

**Expected Results**:
- Spinner shows during training
- Result panel displays:
  - ✓ checkmark icon
  - Turns Used: [number]
  - Before Perplexity: [number]
  - After Perplexity: [number]
  - Improvement: [percentage]% (green if positive)
  - Parent adapter name (if applicable)

**Pass Criteria**:
- [ ] All metrics display with correct values
- [ ] Improvement percentage is calculated correctly
- [ ] Green color appears if improvement > 0
- [ ] No console errors

---

### Test 2: Steering Vector Extraction

**Objective**: Verify steering vector extraction from discourse

**Steps**:
1. Navigate to Control Panel tab
2. Locate "Steering Vector" panel
3. Adjust Quality Threshold slider (default 0.60)
4. Click "Extract from Session" button
5. Wait for extraction to complete

**Expected Results**:
- Button shows spinner and "Extracting..." text
- Vector info appears showing filename
- Status changes to "● ACTIVE" (green)
- Scale slider becomes enabled

**Pass Criteria**:
- [ ] Extraction completes without errors
- [ ] Vector filename is displayed
- [ ] Status indicator turns green
- [ ] Scale slider is functional

---

### Test 3: Steering Vector Scale Adjustment

**Objective**: Verify steering vector scale can be adjusted

**Steps**:
1. After Test 2, ensure steering vector is active
2. Move Scale slider (range: 0.1 - 3.0)
3. Observe scale value update
4. Generate a new turn to test effect

**Expected Results**:
- Scale value updates in real-time (e.g., "1.5x")
- API call to `apply_steering_vector` is made
- No errors in console

**Pass Criteria**:
- [ ] Scale adjusts smoothly
- [ ] API call succeeds
- [ ] No visual glitches

---

### Test 4: Steering Vector Toggle

**Objective**: Verify steering vector can be enabled/disabled

**Steps**:
1. With active steering vector, click "Disable" button
2. Verify status changes to "○ INACTIVE"
3. Click "Enable" button
4. Verify status changes to "● ACTIVE"

**Expected Results**:
- Status indicator updates correctly
- Button text toggles between "Enable" and "Disable"
- API calls succeed

**Pass Criteria**:
- [ ] Toggle works in both directions
- [ ] Status indicator updates
- [ ] No API errors

---

### Test 5: Memory Statistics Display

**Objective**: Verify memory stats are displayed

**Steps**:
1. Navigate to Control Panel tab
2. Locate "Episodic Memory" panel
3. Observe statistics section

**Expected Results**:
- Total memories count displayed (e.g., "42 Memories")
- Average quality percentage displayed (e.g., "68%")

**Pass Criteria**:
- [ ] Stats display correctly
- [ ] Percentages are formatted properly
- [ ] Refresh button works

---

### Test 6: Memory Auto-Search (DiscourseRunner)

**Objective**: Verify memory auto-search as user types

**Steps**:
1. Navigate to Discourse tab
2. Ensure "Memories" sidebar is visible (toggle if needed)
3. Type at least 10 characters in the input field
4. Wait 500ms for debounce
5. Observe memory panel

**Expected Results**:
- Loading spinner appears briefly
- Up to 5 memories are displayed
- Memories sorted by similarity (highest first)
- Each memory shows:
  - Similarity badge (colored by score)
  - Quality score
  - Prompt preview
  - Response preview
  - Signal badges (DA, GABA, NE)

**Pass Criteria**:
- [ ] Search triggers after typing
- [ ] Results appear within 1 second
- [ ] Memories are relevant to input
- [ ] All metadata displays correctly

---

### Test 7: Memory Similarity Ranking

**Objective**: Verify memories are ranked by similarity

**Steps**:
1. In DiscourseRunner, type a specific query
2. Observe returned memories
3. Check similarity percentages

**Expected Results**:
- First memory has highest similarity (e.g., 87%)
- Subsequent memories have decreasing similarity
- Opacity fades for lower-ranked results

**Pass Criteria**:
- [ ] Memories are sorted correctly
- [ ] Similarity scores decrease
- [ ] Visual fading effect works

---

### Test 8: Memory Quality Color Coding

**Objective**: Verify quality scores have correct colors

**Steps**:
1. Observe memory similarity badges
2. Check color coding

**Expected Colors**:
- Green (#32CD32): similarity >= 70%
- Yellow (#FFD700): similarity >= 50%
- Orange (#FFA500): similarity >= 30%
- Gray (#888): similarity < 30%

**Pass Criteria**:
- [ ] Colors match similarity thresholds
- [ ] Quality percentages are accurate

---

### Test 9: Memory Panel Toggle

**Objective**: Verify memory sidebar can be toggled

**Steps**:
1. In DiscourseRunner, click "👁️ Memories" button
2. Verify sidebar hides
3. Click button again
4. Verify sidebar shows

**Expected Results**:
- Sidebar smoothly slides in/out
- Button icon changes
- Main chat area expands when sidebar hidden

**Pass Criteria**:
- [ ] Toggle works in both directions
- [ ] Layout adjusts correctly
- [ ] No layout glitches

---

### Test 10: Memory Empty States

**Objective**: Verify empty states display correctly

**Steps**:
1. Clear input in DiscourseRunner (< 10 chars)
2. Observe memory panel

**Expected Results**:
- Hint text: "Enter at least 10 characters to search memories..."

**Then**:
1. Type 10+ characters with no matches
2. Observe memory panel

**Expected Results**:
- Empty state: "🔍 No relevant memories found"

**Pass Criteria**:
- [ ] Hint displays for short input
- [ ] Empty state displays for no results
- [ ] Messages are clear and helpful

---

### Test 11: Training Reports Integration

**Objective**: Verify training results appear in reports

**Steps**:
1. Run consolidation (Test 1)
2. Navigate to Training Reports tab
3. Check for new entry at top of list

**Expected Results**:
- New run appears at top
- Shows correct model (3B/70B/etc)
- Status is "completed" (green dot)
- Metrics are visible

**Pass Criteria**:
- [ ] New run appears immediately
- [ ] All metrics are correct
- [ ] Auto-selected for viewing

---

### Test 12: Error Handling - Steering

**Objective**: Verify error handling for steering operations

**Steps**:
1. Try to extract steering vector with no active discourse
2. Try to apply non-existent vector path
3. Try to remove when no vector is active

**Expected Results**:
- Clear error messages displayed
- Red error banner appears
- Operations fail gracefully

**Pass Criteria**:
- [ ] Errors are caught and displayed
- [ ] UI remains functional
- [ ] Error messages are helpful

---

### Test 13: Error Handling - Memory

**Objective**: Verify error handling for memory operations

**Steps**:
1. Disconnect backend (if possible)
2. Try to search memories
3. Observe error state

**Expected Results**:
- Error message displayed
- No crash or freeze
- Ability to retry

**Pass Criteria**:
- [ ] Errors are handled gracefully
- [ ] User can recover
- [ ] No console spam

---

### Test 14: Responsive Layout

**Objective**: Verify responsive design works

**Steps**:
1. Resize window to 1400px width
2. Verify panel grid becomes 2 columns
3. Resize to 900px width
4. Verify panel grid becomes 1 column

**Expected Results**:
- Panels reflow smoothly
- No overlapping elements
- All content remains accessible

**Pass Criteria**:
- [ ] Layout adapts correctly
- [ ] No visual glitches
- [ ] Scrolling works properly

---

### Test 15: Performance - Memory Search

**Objective**: Verify memory search is performant

**Steps**:
1. Type rapidly in DiscourseRunner input
2. Observe API call frequency
3. Check for debouncing

**Expected Results**:
- API calls are debounced (max 1 per 500ms)
- No lag or freezing
- Smooth typing experience

**Pass Criteria**:
- [ ] Debouncing works correctly
- [ ] UI remains responsive
- [ ] No memory leaks (check dev tools)

---

## Regression Tests

### R1: Existing Consolidation Still Works
- [ ] Old consolidation flow (without perplexity) doesn't break
- [ ] Adapter loading still works
- [ ] Turn signal display unchanged

### R2: Discourse Runner Still Works
- [ ] Chat interface functions normally
- [ ] Signal display still works
- [ ] Layer distribution still shows

### R3: Control Panel Layout
- [ ] All existing panels still visible
- [ ] No layout overlap
- [ ] Scrolling works correctly

---

## Browser Console Checks

During all tests, monitor for:
- [ ] No JavaScript errors
- [ ] No unhandled promise rejections
- [ ] No network errors (except expected failures)
- [ ] No React/Svelte warnings

---

## API Call Verification

Use browser dev tools Network tab to verify:

### During Consolidation:
```
POST trigger_consolidation
Response: {
  adapter_id, adapter_path, turns_used,
  before_perplexity, after_perplexity, improvement
}
```

### During Steering Extraction:
```
POST extract_steering_vector
Response: { vector_path, turns_used, avg_quality }
```

### During Steering Apply:
```
POST apply_steering_vector
Body: { vectorPath, scale }
```

### During Memory Search:
```
POST retrieve_memories
Body: { prompt, topK }
Response: [{ prompt, response, similarity, quality_score, signals }]
```

---

## Performance Benchmarks

- Consolidation: < 10 seconds (depends on training)
- Steering extraction: < 5 seconds
- Memory search: < 1 second
- UI responsiveness: 60 FPS
- Memory panel render: < 100ms

---

## Accessibility Checks

- [ ] All buttons have hover states
- [ ] Color contrast meets WCAG AA
- [ ] Keyboard navigation works
- [ ] Error messages are screen-reader friendly

---

## Sign-Off

**Tester**: _________________
**Date**: _________________
**Build**: _________________

**Overall Result**: ☐ PASS  ☐ FAIL  ☐ PARTIAL

**Notes**:
_________________________________________________________________
_________________________________________________________________
_________________________________________________________________
