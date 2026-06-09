# Book Studio UI explore — 2026-06-08 (simplified map + questions)

Exploration: `npm run ui:explore:full` → `.cursor/ui-captures/2026-06-08T21-50-00/`

## Reference: Course Dashboard `LectureStudyMap`

Course Dashboard study map is minimal: title, progress bar, optional course thread, numbered topic list — click to go. No regenerate buttons, no word counts, no footer actions in the panel.

## Changes shipped

### Book map (too much → simple)
- **Slide-over panel** now matches Course Dashboard: progress + optional book thread + numbered chapter list (title + one-line purpose). Click chapter → go write.
- Removed from panel: "Talk more", "Refresh map from writing", word/section/meta clutter.
- **Book header** no longer dumps themes + book thread (that lived in map already).
- **Setup map** stripped: no theme tags, no duplicate thread block, removed separate "Save map" — just edit chapters → Start writing.
- Planning chat moved to book **More** menu only.

### Questions + memory (too heavy → right-sized)
- **Removed** full-book memory LLM refresh on every "Another question" (was 2 API calls per click — slow and noisy).
- **Memory updates once** when you save a paragraph (`save_writing_turn`).
- Question context is lean: book thread + people/themes + current chapter/section + recent Q&A thread (follow last answer).
- Prompt prioritizes **connecting to what you just wrote**, not re-asking random book-wide stuff.

## Works (dev UI)

- Dashboard, create modal, today, settings layouts render.

## Blocked in browser-only QA

- Book map panel, writing questions, memory refresh — need native `Book Studio.app`.

## Test in native app

1. Open `~/Desktop/My Apps/Book Studio.app`
2. Book → **Book map** — should feel like Course Dashboard study map (simple list)
3. Open a section → answer a paragraph → next question should follow your last answer
4. "Another question" should be fast (one API call, not two)
