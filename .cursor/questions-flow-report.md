# Book Studio — Questions architecture report

**Date:** 2026-06-08  
**Method:** `@local-app-explore` skill + live SQLite (`book-studio.db`) + code trace  
**Your books inspected:** *Gihan* (4 chapters, 12 subchapters), *A Choice* (6 chapters, 12 subchapters)

---

## Short answer to your concern

**Questions are not chapters** — they live in a separate `questions` table. But the app **treats questions like invisible homework** while **chapters feel like the real structure**, and nothing connects the two to the writing screen. That’s why it feels wrong.

What you wanted: **open a section → get one question → write → get the next question while writing.**

What you got: **AI builds chapter/subchapter outline on create → 8 book-level questions saved in the database → nowhere visible → writing screen starts blank.**

---

## How questions are structured today (3 layers)

### 1. `questions` table (orphaned pool)

| Field | Purpose |
|-------|---------|
| `level` | `book` \| `chapter` \| `subchapter` \| `inline` |
| `text` | The actual question |
| `status` | `open` \| `answered` \| `dismissed` |
| `book_id` / `chapter_id` / `subchapter_id` | Scope |

**Your data right now:**
- 16 rows, all `level=book`, all `status=open`
- 8 per book (from `initial_questions` at create time)
- Examples from *Gihan*: *"How do I convey Gi's internal struggles without resorting to melodrama?"*
- Examples from *A Choice*: *"What specific details can I use to illustrate their emotional states…"*

**Problem:** `api.list_questions` exists but **no page renders this list**. You only see a count: *"8 open questions"* on the book card.

### 2. `subchapter.current_question` (active writing prompt)

Single string on each subchapter — what should show in the gold **QuestionBanner** while you write.

**Your data:** **Every subchapter has `current_question = ""` (empty).**

So when you open any writing section, you see no guiding question until you click **"Another question"** (which calls AI).

### 3. `writing_turns` (Q&A history)

Each saved answer stores `{ question, answer }` and appends to `subchapter.body`.

**Your data:** **0 writing turns** — you haven’t hit the writing loop yet (makes sense given empty prompts).

---

## What chapters actually are (separate from questions)

On create, AI always generates:

| Book | Chapters | Subchapters |
|------|----------|-------------|
| Gihan | 4 (*The Weight of Silence*, *The Accumulation of Wrongs*, …) | 12 |
| A Choice | 6 (*The Encounter*, *The Beach*, …) | 12 |

Each subchapter has a **title + purpose** (e.g. *"First Words"* — purpose implied by chapter), not a live question.

These are **structural placeholders**, not writing questions. They read like a pre-written outline you didn’t ask for — which matches your reaction to auto-generated chapters.

---

## UI vs intent (flow diagram)

```mermaid
flowchart TB
  subgraph create [On book create]
    A[9-field form] --> B[AI outline]
    B --> C[chapters + subchapters saved]
    B --> D[8 book-level questions saved]
  end

  subgraph nav [What you see navigating]
    C --> E[Chapter cards]
    D --> F["Badge: 8 open questions"]
    F -.->|no UI link| G[questions table]
  end

  subgraph write [Writing screen - intended core]
    H[Open subchapter] --> I{current_question empty?}
    I -->|yes today| J[Blank banner - Write freely]
    J --> K[User must click Another question]
    K --> L[AI generates 1 question]
    L --> M[QuestionBanner shows it]
    M --> N[Answer + Save turn]
  end

  D -.->|never flows| I
```

**Intended core loop (from your spec):** question → answer → light rewrite → next question → repeat.

**Actual gap:** Steps 1–3 of that loop don’t start automatically; book-level questions never feed the writer.

---

## Buttons that add to the wrong layer

| Button | Where | What it does | Matches your intent? |
|--------|-------|--------------|----------------------|
| **Generate questions** | Book view | Adds 5 more `book`-level rows to pool | No — not while writing |
| **Generate chapter questions** | Chapter view | Adds `chapter`-level rows | No — still not in writing UI |
| **Another question** | Subchapter write | Generates 1 `subchapter` question → sets `current_question` | **Yes** — but manual, not on entry |
| **Ask about this book** | Book view slide-over | Meta Q&A about the book | Different feature (reflection, not writing) |

There is **no** “start writing with a question” on subchapter open.

---

## What works

- **QuestionBanner + answer textarea + Save turn** — UI shell for Q&A writing is there
- **Another question** — correctly targets subchapter level and updates the banner
- **Rewrite toolbar + diff modal** — present on writing page (untested without API in browser)
- **Question quality in DB** — initial questions are specific to your books (not generic “what is your thesis?”)

## Needs refinement (your feedback + findings)

1. **Book-level question pool should not feel like a “chapter”** — badge on cards implies a whole area of the app; there is no questions page
2. **Don’t pre-generate 8 questions on create** — they sit open forever, unused
3. **Don’t auto-build chapter outline without consent** — 4–6 chapters × 2 subs each before you write a word
4. **Writing should start with a question** — auto-generate first subchapter question on enter (or pull from dump/context)
5. **After Save turn → auto next question** — not another button click
6. **Remove or demote book/chapter “Generate questions”** — writing-time generation only

## Broken / blocked in browser dev

- Playwright captures show layout only; `invoke()` fails without Tauri window
- Full writing + AI question test requires **Book Studio.app** or `npm run tauri:dev` with API key

---

## Recommended redesign (questions only)

### P0 — Writing-first questions

1. **On subchapter open:** if `current_question` empty → auto-call `generate_questions` (subchapter, count=1) and show in banner
2. **On Save turn:** mark question answered → auto-generate next question (same subchapter context + body so far)
3. **Stop seeding `initial_questions` on create** (or tuck into memory profile only, not `questions` table)

### P1 — Demote the question pool

4. Remove **“8 open questions”** from book cards (or rename to “ideas in memory” if kept internal)
5. Remove **Generate questions** from book/chapter views — one entry point: writing screen
6. Optional: **Questions inbox** later if you want to stash prompts without writing — not mixed with chapters

### P2 — Structure separate from prompts

7. **Create book:** blank OR manual chapters OR “suggest outline” preview — not mandatory AI structure
8. Subchapters = **containers for writing**, titles you edit; **questions are ephemeral** per session unless saved in `writing_turns`

---

## Sample from your live DB (proof questions ≠ chapters)

**Chapter (structure):** `Gihan → The Weight of Silence → First Words`  
**Question (pool, unused):** `How do I convey Gi's internal struggles without resorting to melodrama?`  
**current_question on that subchapter:** *(empty)*

---

*Re-run exploration: `npm run ui:explore:full` from Book_Studio. Native functional test: open `~/Desktop/My Apps/Book Studio.app`.*
