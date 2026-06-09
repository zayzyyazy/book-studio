use crate::db;
use crate::models::*;
use rusqlite::{params, Connection};
use uuid::Uuid;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

fn parse_memory(json: &str) -> BookMemoryProfile {
    serde_json::from_str(json).unwrap_or_default()
}

fn row_to_book(row: &rusqlite::Row) -> Result<Book, rusqlite::Error> {
    let memory_json: String = row.get(11)?;
    Ok(Book {
        id: row.get(0)?,
        title: row.get(1)?,
        genre_style: row.get(2)?,
        audience: row.get(3)?,
        emotional_purpose: row.get(4)?,
        intro: row.get(5)?,
        background_knowledge: row.get(6)?,
        voice_notes: row.get(7)?,
        preserve_rules: row.get(8)?,
        avoid_rules: row.get(9)?,
        summary: row.get(10)?,
        memory_profile: parse_memory(&memory_json),
        setup_status: row.get(12)?,
        sort_order: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

pub fn create_book(conn: &Connection, input: &CreateBookInput) -> Result<Book, String> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err("Title is required".into());
    }
    let id = new_id();
    let now = db::now_iso();
    let order: i64 = conn
        .query_row("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM books", [], |r| {
            r.get(0)
        })
        .unwrap_or(0);

    conn.execute(
        "INSERT INTO books (id, title, genre_style, audience, emotional_purpose, intro,
         background_knowledge, voice_notes, preserve_rules, avoid_rules, summary,
         memory_profile, setup_status, sort_order, created_at, updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,'','{}','needs_setup',?11,?12,?12)",
        params![
            id,
            title,
            input.genre_style.trim(),
            input.audience.trim(),
            input.emotional_purpose.trim(),
            input.intro.trim(),
            input.background_knowledge.trim(),
            input.voice_notes.trim(),
            input.preserve_rules.trim(),
            input.avoid_rules.trim(),
            order,
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    get_book(conn, &id)
}

pub fn get_book(conn: &Connection, id: &str) -> Result<Book, String> {
    conn.query_row(
        "SELECT id, title, genre_style, audience, emotional_purpose, intro,
         background_knowledge, voice_notes, preserve_rules, avoid_rules, summary,
         memory_profile, setup_status, sort_order, created_at, updated_at FROM books WHERE id = ?1",
        params![id],
        row_to_book,
    )
    .map_err(|e| e.to_string())
}

pub fn update_book_after_ai(
    conn: &Connection,
    id: &str,
    summary: &str,
    memory: &BookMemoryProfile,
) -> Result<Book, String> {
    let memory_json = serde_json::to_string(memory).map_err(|e| e.to_string())?;
    let now = db::now_iso();
    conn.execute(
        "UPDATE books SET summary = ?1, memory_profile = ?2, updated_at = ?3 WHERE id = ?4",
        params![summary, memory_json, now, id],
    )
    .map_err(|e| e.to_string())?;
    get_book(conn, id)
}

fn merge_memory_profile(
    existing: &BookMemoryProfile,
    updated: &BookMemoryProfile,
) -> BookMemoryProfile {
    BookMemoryProfile {
        book_thread: if updated.book_thread.trim().is_empty() {
            existing.book_thread.clone()
        } else {
            updated.book_thread.clone()
        },
        themes: updated.themes.clone(),
        unresolved_questions: updated.unresolved_questions.clone(),
        recurring_people: updated.recurring_people.clone(),
        emotional_arc: updated.emotional_arc.clone(),
        avoidances: updated.avoidances.clone(),
        strong_chapters: updated.strong_chapters.clone(),
        weak_chapters: updated.weak_chapters.clone(),
        circling_topics: updated.circling_topics.clone(),
    }
}

pub fn format_memory_profile(profile: &BookMemoryProfile) -> String {
    format!(
        "Book thread: {}\nThemes: {}\nRecurring people: {}\nEmotional arc: {}\nUnresolved questions: {}\nCircling topics: {}\nAvoidances: {}\nStrong chapters: {}\nWeak chapters: {}",
        profile.book_thread,
        profile.themes.join(", "),
        profile.recurring_people.join(", "),
        profile.emotional_arc,
        profile.unresolved_questions.join("; "),
        profile.circling_topics.join(", "),
        profile.avoidances.join(", "),
        profile.strong_chapters.join(", "),
        profile.weak_chapters.join(", "),
    )
}

pub fn update_memory(conn: &Connection, id: &str, memory: &BookMemoryProfile) -> Result<Book, String> {
    let existing = get_book(conn, id)?;
    let merged = merge_memory_profile(&existing.memory_profile, memory);
    let memory_json = serde_json::to_string(&merged).map_err(|e| e.to_string())?;
    let now = db::now_iso();
    conn.execute(
        "UPDATE books SET memory_profile = ?1, updated_at = ?2 WHERE id = ?3",
        params![memory_json, now, id],
    )
    .map_err(|e| e.to_string())?;
    get_book(conn, id)
}

pub fn touch_book(conn: &Connection, id: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE books SET updated_at = ?1 WHERE id = ?2",
        params![db::now_iso(), id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn book_streak(conn: &Connection, book_id: &str) -> Result<i64, String> {
    let mut stmt = conn
        .prepare(
            "SELECT date FROM writing_activity WHERE book_id = ?1 AND (words_written > 0 OR questions_answered > 0)
             ORDER BY date DESC LIMIT 60",
        )
        .map_err(|e| e.to_string())?;
    let dates: Vec<String> = stmt
        .query_map(params![book_id], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    if dates.is_empty() {
        return Ok(0);
    }

    let today = db::today_date();
    let mut streak = 0i64;
    let mut check = today.clone();

    for _ in 0..60 {
        if dates.iter().any(|d| d == &check) {
            streak += 1;
            if let Ok(dt) = chrono::NaiveDate::parse_from_str(&check, "%Y-%m-%d") {
                check = (dt - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
            } else {
                break;
            }
        } else if streak > 0 {
            break;
        } else if let Ok(dt) = chrono::NaiveDate::parse_from_str(&check, "%Y-%m-%d") {
            check = (dt - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        } else {
            break;
        }
    }
    Ok(streak)
}

pub fn book_progress(conn: &Connection, book_id: &str) -> Result<f64, String> {
    let total: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM subchapters s JOIN chapters c ON c.id = s.chapter_id WHERE c.book_id = ?1",
            params![book_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if total == 0 {
        return Ok(0.0);
    }
    let written: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM subchapters s JOIN chapters c ON c.id = s.chapter_id
             WHERE c.book_id = ?1 AND LENGTH(TRIM(s.body)) > 0",
            params![book_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok((written as f64 / total as f64) * 100.0)
}

pub fn list_book_cards(conn: &Connection) -> Result<Vec<BookCardSummary>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, title, summary, genre_style, updated_at, setup_status FROM books ORDER BY updated_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows: Vec<(String, String, String, String, String, String)> = stmt
        .query_map([], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    let mut out = Vec::new();
    for (id, title, summary, genre_style, updated_at, setup_status) in rows {
        let chapter_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM chapters WHERE book_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let subchapter_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM subchapters s JOIN chapters c ON c.id = s.chapter_id WHERE c.book_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let open_questions_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM questions WHERE book_id = ?1 AND status = 'open'",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let word_count_total: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(s.word_count), 0) FROM subchapters s
                 JOIN chapters c ON c.id = s.chapter_id WHERE c.book_id = ?1",
                params![id],
                |r| r.get(0),
            )
            .unwrap_or(0);

        out.push(BookCardSummary {
            id: id.clone(),
            title,
            summary,
            genre_style,
            progress_percent: book_progress(conn, &id)?,
            streak_days: book_streak(conn, &id)?,
            last_edited: updated_at,
            chapter_count,
            subchapter_count,
            open_questions_count,
            word_count: word_count_total,
            setup_status,
        });
    }
    Ok(out)
}

pub fn set_setup_status(conn: &Connection, id: &str, status: &str) -> Result<Book, String> {
    let now = db::now_iso();
    conn.execute(
        "UPDATE books SET setup_status = ?1, updated_at = ?2 WHERE id = ?3",
        params![status, now, id],
    )
    .map_err(|e| e.to_string())?;
    get_book(conn, id)
}

pub fn require_writing_ready(conn: &Connection, book_id: &str) -> Result<(), String> {
    let status: String = conn
        .query_row(
            "SELECT setup_status FROM books WHERE id = ?1",
            params![book_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if status != "ready" {
        return Err("Complete book setup before writing. Open the book map setup first.".into());
    }
    Ok(())
}

pub fn finalize_planning(
    conn: &Connection,
    id: &str,
    summary: &str,
    memory: &BookMemoryProfile,
) -> Result<Book, String> {
    let memory_json = serde_json::to_string(memory).map_err(|e| e.to_string())?;
    let now = db::now_iso();
    conn.execute(
        "UPDATE books SET summary = ?1, memory_profile = ?2, setup_status = 'map_review', updated_at = ?3 WHERE id = ?4",
        params![summary, memory_json, now, id],
    )
    .map_err(|e| e.to_string())?;
    get_book(conn, id)
}

pub fn rename_book(conn: &Connection, id: &str, title: &str) -> Result<Book, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Title is required".into());
    }
    let now = db::now_iso();
    conn.execute(
        "UPDATE books SET title = ?1, updated_at = ?2 WHERE id = ?3",
        params![title, now, id],
    )
    .map_err(|e| e.to_string())?;
    get_book(conn, id)
}

pub fn delete_book(conn: &Connection, id: &str) -> Result<bool, String> {
    let n = conn
        .execute("DELETE FROM books WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn build_book_context(conn: &Connection, book_id: &str) -> Result<String, String> {
    let book = get_book(conn, book_id)?;
    let chapters = crate::chapters::list_chapters(conn, book_id)?;
    let dumps = crate::dump::list_dump_items(conn, book_id)?;
    let open_q: Vec<String> = conn
        .prepare("SELECT text FROM questions WHERE book_id = ?1 AND status = 'open' LIMIT 20")
        .map_err(|e| e.to_string())?
        .query_map(params![book_id], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    let mut ctx = format!(
        "BOOK: {}\nGenre: {}\nAudience: {}\nEmotional purpose: {}\nSummary: {}\n\nIntro:\n{}\n\nBackground:\n{}\n\nVoice notes:\n{}\n\nPreserve: {}\n\nAvoid: {}\n\nBook thread: {}\nMemory themes: {}\nUnresolved: {}\nEmotional arc: {}\n",
        book.title,
        book.genre_style,
        book.audience,
        book.emotional_purpose,
        book.summary,
        book.intro,
        book.background_knowledge,
        book.voice_notes,
        book.preserve_rules,
        book.avoid_rules,
        book.memory_profile.book_thread,
        book.memory_profile.themes.join(", "),
        book.memory_profile.unresolved_questions.join("; "),
        book.memory_profile.emotional_arc,
    );

    ctx.push_str("\nCHAPTERS:\n");
    for ch in &chapters {
        ctx.push_str(&format!(
            "- {} ({}%): {}\n",
            ch.title, ch.progress_percent as i64, ch.purpose
        ));
        let subs = crate::chapters::list_subchapters(conn, &ch.id)?;
        for sub in subs {
            let excerpt: String = sub.body.chars().take(300).collect();
            ctx.push_str(&format!(
                "  * {}: {} words. Q: {}. Excerpt: {}\n",
                sub.title, sub.word_count, sub.current_question, excerpt
            ));
        }
    }

    ctx.push_str("\nDUMP (unused):\n");
    for d in dumps.iter().filter(|d| d.status == "unused").take(15) {
        ctx.push_str(&format!("- [{}] {}\n", d.fragment_type, d.content));
    }

    ctx.push_str("\nOPEN QUESTIONS:\n");
    for q in open_q {
        ctx.push_str(&format!("- {q}\n"));
    }

    Ok(ctx)
}

/// Lean context for the next writing question in one section.
pub fn build_section_writing_context(
    conn: &Connection,
    book_id: &str,
    chapter_id: &str,
    subchapter_id: &str,
) -> Result<String, String> {
    let book = get_book(conn, book_id)?;
    let chapter = crate::chapters::get_chapter(conn, chapter_id)?;
    let sub = crate::chapters::get_subchapter(conn, subchapter_id)?;
    let all_chapters = crate::chapters::list_chapters(conn, book_id)?;
    let chapter_subs = crate::chapters::list_subchapters(conn, chapter_id)?;
    let turns = crate::chapters::list_writing_turns(conn, subchapter_id)?;

    let mut ctx = format!(
        "BOOK: {}\nSummary: {}\nBook thread: {}\nEmotional purpose: {}\n",
        book.title,
        book.summary,
        book.memory_profile.book_thread,
        book.emotional_purpose,
    );

    if !book.memory_profile.recurring_people.is_empty() {
        ctx.push_str(&format!(
            "People in this book: {}\n",
            book.memory_profile.recurring_people.join(", ")
        ));
    }
    if !book.memory_profile.themes.is_empty() {
        ctx.push_str(&format!(
            "Themes: {}\n",
            book.memory_profile.themes.join(", ")
        ));
    }

    ctx.push_str(&format!(
        "\nCURRENT CHAPTER: {} — {}\nCURRENT SECTION: {} — {}\n",
        chapter.title, chapter.purpose, sub.title, sub.purpose
    ));

    if !sub.body.trim().is_empty() {
        ctx.push_str(&format!("\nSection body so far:\n{}\n", sub.body));
    }

    if !turns.is_empty() {
        ctx.push_str("\nRecent Q&A in this section (follow this thread — your question should connect to the last answer):\n");
        let start = turns.len().saturating_sub(3);
        for turn in &turns[start..] {
            ctx.push_str(&format!(
                "Q: {}\nA: {}\n\n",
                turn.question,
                turn.answer.chars().take(600).collect::<String>()
            ));
        }
    } else if !sub.current_question.trim().is_empty() {
        ctx.push_str(&format!(
            "\nLast question (no saved answer yet): {}\n",
            sub.current_question
        ));
    }

    let other_in_chapter: Vec<_> = chapter_subs
        .iter()
        .filter(|s| s.id != subchapter_id && !s.body.trim().is_empty())
        .collect();
    if !other_in_chapter.is_empty() {
        ctx.push_str("\nEarlier in this chapter:\n");
        for s in other_in_chapter {
            let excerpt: String = s.body.chars().take(180).collect();
            ctx.push_str(&format!("- {}: {}\n", s.title, excerpt));
        }
    }

    ctx.push_str("\nOther chapters (outline only):\n");
    for ch in &all_chapters {
        if ch.id == chapter_id {
            continue;
        }
        ctx.push_str(&format!("- {}\n", ch.title));
    }

    Ok(ctx)
}

pub fn recalc_book_stats(conn: &Connection, book_id: &str) -> Result<(), String> {
    touch_book(conn, book_id)?;
    let chapters = crate::chapters::list_chapters(conn, book_id)?;
    for ch in chapters {
        crate::chapters::recalc_chapter_stats(conn, &ch.id)?;
    }
    Ok(())
}
