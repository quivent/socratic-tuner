#!/usr/bin/env bash
# Strip restating doc comments from Rust source files.
# A doc comment "restates" if it's just the function/field name in prose.
# Also strips: section banners (// ====), empty doc comments, "obvious" getters/setters.
#
# Usage: ./scripts/distill_comments.sh [file ...] (default: all .rs in src-tauri/src/)

set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

files=("$@")
if [ ${#files[@]} -eq 0 ]; then
  mapfile -t files < <(find src-tauri/src -name '*.rs' \
    ! -name 'signals_legacy.rs' \
    ! -path '*/target/*')
fi

total_before=0
total_after=0

for f in "${files[@]}"; do
  before=$(wc -l < "$f")
  total_before=$((total_before + before))

  # 1. Strip section banners: // ======= or // -------
  sed -i '' '/^\/\/ [=\-]\{10,\}$/d' "$f"

  # 2. Strip doc comments that restate the item name.
  #    Pattern: /// <words> followed by pub fn <name> or pub <name>:
  #    where the comment is just "Get/Set/Create/Clear/Export/Check + name words"
  #    We use a conservative list of "restating" prefixes.
  python3 -c "
import re, sys

lines = open('$f').readlines()
out = []
i = 0
while i < len(lines):
    line = lines[i]
    stripped = line.strip()

    # Match single-line doc comment
    if stripped.startswith('///'):
        comment_text = stripped[3:].strip().lower()
        # Look ahead for the item declaration
        j = i + 1
        while j < len(lines) and lines[j].strip().startswith('///'):
            j += 1
        # j now points to first non-doc-comment line
        if j < len(lines):
            decl = lines[j].strip()
            # Extract item name from pub fn name, pub name, fn name
            m = re.match(r'(?:pub\s+)?(?:async\s+)?fn\s+(\w+)', decl)
            if not m:
                m = re.match(r'pub\s+(?:struct|enum|type)\s+(\w+)', decl)
            if not m:
                m = re.match(r'pub\s+(\w+)\s*:', decl)

            if m:
                item_name = m.group(1)
                # Convert snake_case to words
                name_words = set(item_name.lower().replace('_', ' ').split())

                # Check if this is a single-line doc comment (no multi-line block)
                if j == i + 1:
                    # Remove filler words from comment
                    filler = {'the', 'a', 'an', 'of', 'for', 'from', 'to', 'in',
                              'with', 'and', 'or', 'is', 'are', 'was', 'get',
                              'set', 'new', 'create', 'returns', 'return',
                              'current', 'this', 'that', 'all', 'whether',
                              'if', 'we', 'have', 'enough', 'about', 'its'}
                    comment_words = set(re.findall(r'[a-z]+', comment_text)) - filler
                    # If remaining comment words are subset of item name words, it's restating
                    if comment_words and comment_words.issubset(name_words):
                        i += 1  # skip the doc comment
                        continue
                    # Also catch: 'get X', 'set X', 'clear X', etc where X ≈ item name
                    trivial_prefixes = ['get ', 'set ', 'clear ', 'export ', 'check ',
                                       'start ', 'update ', 'delete ', 'remove ',
                                       'create ', 'compute ']
                    for prefix in trivial_prefixes:
                        if comment_text.startswith(prefix):
                            rest_words = set(re.findall(r'[a-z]+', comment_text[len(prefix):])) - filler
                            if rest_words.issubset(name_words):
                                i += 1
                                continue

    out.append(line)
    i += 1

open('$f', 'w').writelines(out)
"

  # 3. Strip trailing blank lines before closing braces
  # (artifact of removed comments)
  sed -i '' -E '/^[[:space:]]*$/{ N; /^[[:space:]]*\n[[:space:]]*\}/s/^[[:space:]]*\n//; }' "$f"

  after=$(wc -l < "$f")
  total_after=$((total_after + after))
  delta=$((before - after))
  if [ "$delta" -gt 0 ]; then
    echo "  $f: $before → $after (-$delta)"
  fi
done

echo ""
echo "Total: $total_before → $total_after (-$((total_before - total_after)) lines)"
