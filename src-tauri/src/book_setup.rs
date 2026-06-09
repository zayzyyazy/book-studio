use crate::books;
use crate::chapters;
use crate::db;
use crate::models::*;
use rusqlite::{params, Connection};
use std::collections::HashSet;
use uuid::Uuid;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn list_planning_messages(conn: &Connection, book_id: &str) -> Result<Vec<PlanningMessage>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, book_id, role, content, sort_order, created_at
             FROM book_planning_messages WHERE book_id = ?1 ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![book_id], |r| {
            Ok(PlanningMessage {
                id: r.get(0)?,
                book_id: r.get(1)?,
                role: r.get(2)?,
                content: r.get(3)?,
                sort_order: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(|e| e.to_string())?);
    }
    Ok(out)
}

fn append_message(
    conn: &Connection,
    book_id: &str,
    role: &str,
    content: &str,
) -> Result<PlanningMessage, String> {
    let id = new_id();
    let now = db::now_iso();
    let order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM book_planning_messages WHERE book_id = ?1",
            params![book_id],
            |r| r.get(0),
        )
        .unwrap_or(0);
    conn.execute(
        "INSERT INTO book_planning_messages (id, book_id, role, content, sort_order, created_at)
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![id, book_id, role, content.trim(), order, now],
    )
    .map_err(|e| e.to_string())?;
    Ok(PlanningMessage {
        id,
        book_id: book_id.to_string(),
        role: role.to_string(),
        content: content.trim().to_string(),
        sort_order: order,
        created_at: now,
    })
}

pub fn get_book_setup(conn: &Connection, book_id: &str) -> Result<BookSetupView, String> {
    let book = books::get_book(conn, book_id)?;
    let messages = list_planning_messages(conn, book_id)?;
    let chapters = chapters::list_chapters(conn, book_id)?;
    Ok(BookSetupView {
        book,
        messages,
        chapters,
    })
}

pub fn send_planning_message(
    conn: &Connection,
    book_id: &str,
    user_content: &str,
    assistant_content: &str,
) -> Result<Vec<PlanningMessage>, String> {
    let book = books::get_book(conn, book_id)?;
    if book.setup_status == "ready" {
        return Err("Book setup is complete. Use Talk more from the book map to reopen planning.".into());
    }
    if book.setup_status == "needs_setup" {
        books::set_setup_status(conn, book_id, "planning")?;
    }
    append_message(conn, book_id, "user", user_content)?;
    append_message(conn, book_id, "assistant", assistant_content)?;
    list_planning_messages(conn, book_id)
}

pub fn reopen_planning(conn: &Connection, book_id: &str) -> Result<Book, String> {
    books::set_setup_status(conn, book_id, "planning")
}

pub fn return_to_map_review(conn: &Connection, book_id: &str) -> Result<Book, String> {
    books::set_setup_status(conn, book_id, "map_review")
}

pub fn chapters_to_drafts(chapters: &[Chapter]) -> Vec<MapChapterDraft> {
    chapters
        .iter()
        .map(|c| MapChapterDraft {
            id: Some(c.id.clone()),
            title: c.title.clone(),
            purpose: c.purpose.clone(),
        })
        .collect()
}

pub fn save_book_map_drafts(
    conn: &Connection,
    book_id: &str,
    drafts: &[MapChapterDraft],
) -> Result<Vec<Chapter>, String> {
    apply_map_drafts(conn, book_id, drafts, false)?;
    let book = books::get_book(conn, book_id)?;
    if book.setup_status != "ready" {
        books::set_setup_status(conn, book_id, "map_review")?;
    }
    chapters::list_chapters(conn, book_id)
}

pub fn confirm_book_map(
    conn: &Connection,
    book_id: &str,
    drafts: &[MapChapterDraft],
) -> Result<ConfirmBookMapResult, String> {
    if drafts.is_empty() {
        return Err("Add at least one chapter to your book map.".into());
    }

    let warnings = apply_map_drafts(conn, book_id, drafts, true)?;
    books::set_setup_status(conn, book_id, "ready")?;
    books::touch_book(conn, book_id)?;
    let book = books::get_book(conn, book_id)?;
    let chapters = chapters::list_chapters(conn, book_id)?;
    Ok(ConfirmBookMapResult {
        book,
        chapters,
        warnings,
    })
}

fn apply_map_drafts(
    conn: &Connection,
    book_id: &str,
    drafts: &[MapChapterDraft],
    finalize_orphans: bool,
) -> Result<Vec<String>, String> {
    if drafts.is_empty() {
        return Err("Add at least one chapter to your book map.".into());
    }

    let existing = chapters::list_chapters(conn, book_id)?;
    let mut warnings = Vec::new();
    let mut applied_ids: HashSet<String> = HashSet::new();

    for (i, draft) in drafts.iter().enumerate() {
        let title = draft.title.trim();
        if title.is_empty() {
            return Err("Every chapter needs a title.".into());
        }
        let purpose = draft.purpose.trim();

        if let Some(id) = draft.id.as_ref().filter(|id| !id.is_empty()) {
            if existing.iter().any(|c| &c.id == id) {
                chapters::rename_chapter(conn, id, title, Some(purpose))?;
                conn.execute(
                    "UPDATE chapters SET sort_order = ?1 WHERE id = ?2",
                    params![i as i64, id],
                )
                .map_err(|e| e.to_string())?;
                applied_ids.insert(id.clone());
                continue;
            }
        }

        let ch = chapters::create_chapter(conn, book_id, title, purpose, i as i64)?;
        applied_ids.insert(ch.id);
    }

    if finalize_orphans {
        let mut orphan_order = drafts.len() as i64;
        for ch in &existing {
            if applied_ids.contains(&ch.id) {
                continue;
            }
            if chapters::chapter_has_writing(conn, &ch.id)? {
                conn.execute(
                    "UPDATE chapters SET sort_order = ?1 WHERE id = ?2",
                    params![orphan_order, ch.id],
                )
                .map_err(|e| e.to_string())?;
                orphan_order += 1;
                warnings.push(format!(
                    "Kept \"{}\" — it has writing and was not in your map.",
                    ch.title
                ));
            } else {
                chapters::delete_chapter(conn, &ch.id)?;
            }
        }
    }

    books::touch_book(conn, book_id)?;
    Ok(warnings)
}
