use crate::db::{self, word_count};
use crate::models::*;
use rusqlite::{params, Connection};
use uuid::Uuid;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn create_chapter(
    conn: &Connection,
    book_id: &str,
    title: &str,
    purpose: &str,
    sort_order: i64,
) -> Result<Chapter, String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO chapters (id, book_id, title, purpose, sort_order) VALUES (?1,?2,?3,?4,?5)",
        params![id, book_id, title.trim(), purpose.trim(), sort_order],
    )
    .map_err(|e| e.to_string())?;
    get_chapter(conn, &id)
}

pub fn create_subchapter(
    conn: &Connection,
    chapter_id: &str,
    title: &str,
    purpose: &str,
    sort_order: i64,
) -> Result<Subchapter, String> {
    let id = new_id();
    let now = db::now_iso();
    conn.execute(
        "INSERT INTO subchapters (id, chapter_id, title, purpose, sort_order, body, current_question, word_count, updated_at)
         VALUES (?1,?2,?3,?4,?5,'','',0,?6)",
        params![id, chapter_id, title.trim(), purpose.trim(), sort_order, now],
    )
    .map_err(|e| e.to_string())?;
    get_subchapter(conn, &id)
}

pub fn get_chapter(conn: &Connection, id: &str) -> Result<Chapter, String> {
    let row = conn
        .query_row(
            "SELECT id, book_id, title, purpose, sort_order FROM chapters WHERE id = ?1",
            params![id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            },
        )
        .map_err(|e| e.to_string())?;

    let (id, book_id, title, purpose, sort_order) = row;
    let stats = chapter_stats(conn, &id)?;
    Ok(Chapter {
        id,
        book_id,
        title,
        purpose,
        sort_order,
        open_questions_count: stats.0,
        word_count: stats.1,
        subchapter_count: stats.2,
        progress_percent: stats.3,
    })
}

fn chapter_stats(conn: &Connection, chapter_id: &str) -> Result<(i64, i64, i64, f64), String> {
    let book_id: String = conn
        .query_row(
            "SELECT book_id FROM chapters WHERE id = ?1",
            params![chapter_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    let open_questions_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM questions WHERE chapter_id = ?1 AND status = 'open'",
            params![chapter_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let word_count_total: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(word_count), 0) FROM subchapters WHERE chapter_id = ?1",
            params![chapter_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let subchapter_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM subchapters WHERE chapter_id = ?1",
            params![chapter_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let written: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM subchapters WHERE chapter_id = ?1 AND LENGTH(TRIM(body)) > 0",
            params![chapter_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let progress = if subchapter_count == 0 {
        0.0
    } else {
        (written as f64 / subchapter_count as f64) * 100.0
    };

    let _ = book_id;
    Ok((open_questions_count, word_count_total, subchapter_count, progress))
}

pub fn recalc_chapter_stats(conn: &Connection, chapter_id: &str) -> Result<(), String> {
    let _ = get_chapter(conn, chapter_id)?;
    Ok(())
}

pub fn chapter_has_writing(conn: &Connection, chapter_id: &str) -> Result<bool, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM subchapters WHERE chapter_id = ?1 AND (word_count > 0 OR LENGTH(TRIM(body)) > 0)",
            params![chapter_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

pub fn list_chapters(conn: &Connection, book_id: &str) -> Result<Vec<Chapter>, String> {
    let mut stmt = conn
        .prepare("SELECT id FROM chapters WHERE book_id = ?1 ORDER BY sort_order")
        .map_err(|e| e.to_string())?;
    let ids: Vec<String> = stmt
        .query_map(params![book_id], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    ids.iter().map(|id| get_chapter(conn, id)).collect()
}

pub fn get_subchapter(conn: &Connection, id: &str) -> Result<Subchapter, String> {
    let row = conn
        .query_row(
            "SELECT id, chapter_id, title, purpose, sort_order, body, current_question, word_count, updated_at
             FROM subchapters WHERE id = ?1",
            params![id],
            |r| {
                Ok(Subchapter {
                    id: r.get(0)?,
                    chapter_id: r.get(1)?,
                    title: r.get(2)?,
                    purpose: r.get(3)?,
                    sort_order: r.get(4)?,
                    body: r.get(5)?,
                    current_question: r.get(6)?,
                    word_count: r.get(7)?,
                    updated_at: r.get(8)?,
                    open_questions_count: 0,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    let open_questions_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM questions WHERE subchapter_id = ?1 AND status = 'open'",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    Ok(Subchapter {
        open_questions_count,
        ..row
    })
}

pub fn list_subchapters(conn: &Connection, chapter_id: &str) -> Result<Vec<Subchapter>, String> {
    let mut stmt = conn
        .prepare("SELECT id FROM subchapters WHERE chapter_id = ?1 ORDER BY sort_order")
        .map_err(|e| e.to_string())?;
    let ids: Vec<String> = stmt
        .query_map(params![chapter_id], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    ids.iter().map(|id| get_subchapter(conn, id)).collect()
}

pub fn rename_chapter(
    conn: &Connection,
    id: &str,
    title: &str,
    purpose: Option<&str>,
) -> Result<Chapter, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("Title is required".into());
    }
    let existing = get_chapter(conn, id)?;
    let purpose = purpose.unwrap_or(&existing.purpose);
    conn.execute(
        "UPDATE chapters SET title = ?1, purpose = ?2 WHERE id = ?3",
        params![title, purpose.trim(), id],
    )
    .map_err(|e| e.to_string())?;
    crate::books::touch_book(conn, &existing.book_id)?;
    get_chapter(conn, id)
}

pub fn delete_chapter(conn: &Connection, id: &str) -> Result<bool, String> {
    let book_id: String = conn
        .query_row(
            "SELECT book_id FROM chapters WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE dump_items SET status = 'unused', linked_subchapter_id = NULL
         WHERE linked_subchapter_id IN (SELECT id FROM subchapters WHERE chapter_id = ?1)",
        params![id],
    )
    .map_err(|e| e.to_string())?;

    let n = conn
        .execute("DELETE FROM chapters WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    if n > 0 {
        crate::books::touch_book(conn, &book_id)?;
    }
    Ok(n > 0)
}

pub fn delete_subchapter(conn: &Connection, id: &str) -> Result<bool, String> {
    let book_id: String = conn
        .query_row(
            "SELECT c.book_id FROM chapters c JOIN subchapters s ON s.chapter_id = c.id WHERE s.id = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute(
        "UPDATE dump_items SET status = 'unused', linked_subchapter_id = NULL WHERE linked_subchapter_id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;

    let n = conn
        .execute("DELETE FROM subchapters WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;

    if n > 0 {
        crate::books::touch_book(conn, &book_id)?;
    }
    Ok(n > 0)
}

pub fn update_subchapter(
    conn: &Connection,
    id: &str,
    body: Option<&str>,
    current_question: Option<&str>,
    title: Option<&str>,
) -> Result<Subchapter, String> {
    let existing = get_subchapter(conn, id)?;
    let new_body = body.unwrap_or(&existing.body);
    let new_q = current_question.unwrap_or(&existing.current_question);
    let new_title = title.unwrap_or(&existing.title);
    let wc = word_count(new_body);
    let now = db::now_iso();

    conn.execute(
        "UPDATE subchapters SET title = ?1, body = ?2, current_question = ?3, word_count = ?4, updated_at = ?5 WHERE id = ?6",
        params![new_title, new_body, new_q, wc, now, id],
    )
    .map_err(|e| e.to_string())?;

    let chapter_id = existing.chapter_id.clone();
    let book_id: String = conn
        .query_row(
            "SELECT book_id FROM chapters WHERE id = ?1",
            params![chapter_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    crate::books::touch_book(conn, &book_id)?;
    get_subchapter(conn, id)
}

pub fn save_writing_turn(
    conn: &Connection,
    input: &SaveTurnInput,
) -> Result<(Subchapter, WritingTurn), String> {
    let sub = get_subchapter(conn, &input.subchapter_id)?;
    let answer = input.answer.trim();
    if answer.is_empty() {
        return Err("Answer cannot be empty".into());
    }

    let order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM writing_turns WHERE subchapter_id = ?1",
            params![input.subchapter_id],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let turn_id = new_id();
    let now = db::now_iso();
    conn.execute(
        "INSERT INTO writing_turns (id, subchapter_id, question, answer, sort_order, created_at)
         VALUES (?1,?2,?3,?4,?5,?6)",
        params![
            turn_id,
            input.subchapter_id,
            input.question.trim(),
            answer,
            order,
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    let new_body = if sub.body.trim().is_empty() {
        answer.to_string()
    } else {
        format!("{}\n\n{}", sub.body.trim_end(), answer)
    };

    let updated = update_subchapter(
        conn,
        &input.subchapter_id,
        Some(&new_body),
        Some(input.question.trim()),
        None,
    )?;

    let book_id: String = conn
        .query_row(
            "SELECT c.book_id FROM chapters c JOIN subchapters s ON s.chapter_id = c.id WHERE s.id = ?1",
            params![input.subchapter_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    let words_added = word_count(answer);
    crate::activity::log_activity(conn, &book_id, words_added, 1, 0)?;

    let turn = WritingTurn {
        id: turn_id,
        subchapter_id: input.subchapter_id.clone(),
        question: input.question.trim().to_string(),
        answer: answer.to_string(),
        sort_order: order,
        created_at: now,
    };

    Ok((updated, turn))
}

pub fn list_writing_turns(conn: &Connection, subchapter_id: &str) -> Result<Vec<WritingTurn>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, subchapter_id, question, answer, sort_order, created_at
             FROM writing_turns WHERE subchapter_id = ?1 ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![subchapter_id], |r| {
            Ok(WritingTurn {
                id: r.get(0)?,
                subchapter_id: r.get(1)?,
                question: r.get(2)?,
                answer: r.get(3)?,
                sort_order: r.get(4)?,
                created_at: r.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn create_question(
    conn: &Connection,
    book_id: &str,
    chapter_id: Option<&str>,
    subchapter_id: Option<&str>,
    level: &str,
    text: &str,
    source: &str,
) -> Result<Question, String> {
    let id = new_id();
    let now = db::now_iso();
    conn.execute(
        "INSERT INTO questions (id, book_id, chapter_id, subchapter_id, level, text, status, source, created_at)
         VALUES (?1,?2,?3,?4,?5,?6,'open',?7,?8)",
        params![id, book_id, chapter_id, subchapter_id, level, text.trim(), source, now],
    )
    .map_err(|e| e.to_string())?;

    Ok(Question {
        id,
        book_id: book_id.to_string(),
        chapter_id: chapter_id.map(String::from),
        subchapter_id: subchapter_id.map(String::from),
        level: level.to_string(),
        text: text.trim().to_string(),
        status: "open".into(),
        source: source.to_string(),
        created_at: now,
    })
}

pub fn list_questions(
    conn: &Connection,
    book_id: &str,
    chapter_id: Option<&str>,
    subchapter_id: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<Question>, String> {
    let mut sql = String::from(
        "SELECT id, book_id, chapter_id, subchapter_id, level, text, status, source, created_at
         FROM questions WHERE book_id = ?1",
    );
    if chapter_id.is_some() {
        sql.push_str(" AND chapter_id = ?2");
    }
    if subchapter_id.is_some() {
        sql.push_str(" AND subchapter_id = ?3");
    }
    if status.is_some() {
        sql.push_str(" AND status = ?4");
    }
    sql.push_str(" ORDER BY created_at DESC");

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = match (chapter_id, subchapter_id, status) {
        (Some(c), Some(s), Some(st)) => stmt.query_map(params![book_id, c, s, st], map_question),
        (Some(c), None, Some(st)) => stmt.query_map(params![book_id, c, st], map_question),
        (None, Some(s), Some(st)) => stmt.query_map(params![book_id, s, st], map_question),
        (Some(c), Some(s), None) => stmt.query_map(params![book_id, c, s], map_question),
        (Some(c), None, None) => stmt.query_map(params![book_id, c], map_question),
        (None, Some(s), None) => stmt.query_map(params![book_id, s], map_question),
        (None, None, Some(st)) => stmt.query_map(params![book_id, st], map_question),
        _ => stmt.query_map(params![book_id], map_question),
    }
    .map_err(|e| e.to_string())?;

    Ok(rows.filter_map(|r| r.ok()).collect())
}

fn map_question(r: &rusqlite::Row) -> Result<Question, rusqlite::Error> {
    Ok(Question {
        id: r.get(0)?,
        book_id: r.get(1)?,
        chapter_id: r.get(2)?,
        subchapter_id: r.get(3)?,
        level: r.get(4)?,
        text: r.get(5)?,
        status: r.get(6)?,
        source: r.get(7)?,
        created_at: r.get(8)?,
    })
}

pub fn mark_question_answered(conn: &Connection, question_id: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE questions SET status = 'answered' WHERE id = ?1",
        params![question_id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn apply_organize_proposal(conn: &Connection, proposal: &OrganizeProposal) -> Result<(), String> {
    match proposal.proposal_type.as_str() {
        "reorder_chapters" => {
            if let Some(ids) = proposal.details.get("ordered_ids").and_then(|v| v.as_array()) {
                for (i, id) in ids.iter().enumerate() {
                    if let Some(s) = id.as_str() {
                        conn.execute(
                            "UPDATE chapters SET sort_order = ?1 WHERE id = ?2",
                            params![i as i64, s],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        "reorder_subchapters" => {
            if let Some(ids) = proposal.details.get("ordered_ids").and_then(|v| v.as_array()) {
                for (i, id) in ids.iter().enumerate() {
                    if let Some(s) = id.as_str() {
                        conn.execute(
                            "UPDATE subchapters SET sort_order = ?1 WHERE id = ?2",
                            params![i as i64, s],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        "rename_chapter" => {
            let id = proposal.details["chapter_id"].as_str().unwrap_or("");
            let title = proposal.details["new_title"].as_str().unwrap_or("");
            if !id.is_empty() && !title.is_empty() {
                conn.execute(
                    "UPDATE chapters SET title = ?1 WHERE id = ?2",
                    params![title, id],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        "rename_subchapter" => {
            let id = proposal.details["subchapter_id"].as_str().unwrap_or("");
            let title = proposal.details["new_title"].as_str().unwrap_or("");
            if !id.is_empty() && !title.is_empty() {
                update_subchapter(conn, id, None, None, Some(title))?;
            }
        }
        "create_chapter" => {
            let book_id = proposal.details["book_id"].as_str().unwrap_or("");
            let title = proposal.details["title"].as_str().unwrap_or("New chapter");
            let purpose = proposal.details["purpose"].as_str().unwrap_or("");
            if !book_id.is_empty() {
                let order: i64 = conn
                    .query_row(
                        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM chapters WHERE book_id = ?1",
                        params![book_id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                create_chapter(conn, book_id, title, purpose, order)?;
            }
        }
        "move_dump" => {
            let dump_id = proposal.details["dump_id"].as_str().unwrap_or("");
            let sub_id = proposal.details["subchapter_id"].as_str().unwrap_or("");
            if !dump_id.is_empty() && !sub_id.is_empty() {
                crate::dump::link_dump_to_subchapter(conn, dump_id, sub_id)?;
            }
        }
        _ => {}
    }
    conn.execute(
        "UPDATE organize_proposals SET status = 'accepted' WHERE id = ?1",
        params![proposal.id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn list_unfinished_subchapters(conn: &Connection) -> Result<Vec<SubchapterSummary>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT s.id, s.chapter_id, c.book_id, s.title, c.title, b.title, s.word_count, s.current_question
             FROM subchapters s
             JOIN chapters c ON c.id = s.chapter_id
             JOIN books b ON b.id = c.book_id
             WHERE LENGTH(TRIM(s.body)) < 50 OR s.current_question != ''
             ORDER BY s.updated_at DESC LIMIT 10",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(SubchapterSummary {
                id: r.get(0)?,
                chapter_id: r.get(1)?,
                book_id: r.get(2)?,
                title: r.get(3)?,
                chapter_title: r.get(4)?,
                book_title: r.get(5)?,
                word_count: r.get(6)?,
                current_question: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}
