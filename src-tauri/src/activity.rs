use crate::db;
use crate::models::{DashboardStats, TodayView};
use rusqlite::{params, Connection};

pub fn log_activity(
    conn: &Connection,
    book_id: &str,
    words: i64,
    questions: i64,
    dumps: i64,
) -> Result<(), String> {
    let date = db::today_date();
    conn.execute(
        "INSERT INTO writing_activity (date, book_id, words_written, questions_answered, dump_items_added, minutes_active)
         VALUES (?1, ?2, ?3, ?4, ?5, 1)
         ON CONFLICT(date, book_id) DO UPDATE SET
           words_written = words_written + excluded.words_written,
           questions_answered = questions_answered + excluded.questions_answered,
           dump_items_added = dump_items_added + excluded.dump_items_added,
           minutes_active = minutes_active + 1",
        params![date, book_id, words, questions, dumps],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn get_dashboard_stats(conn: &Connection) -> Result<DashboardStats, String> {
    let today = db::today_date();

    let words_today: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(words_written), 0) FROM writing_activity WHERE date = ?1",
            params![today],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let questions_today: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(questions_answered), 0) FROM writing_activity WHERE date = ?1",
            params![today],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let dumps_today: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(dump_items_added), 0) FROM writing_activity WHERE date = ?1",
            params![today],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let last_active: Option<(String, String)> = conn
        .query_row(
            "SELECT b.id, b.title FROM books b ORDER BY b.updated_at DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();

    let writing_streak = global_streak(conn)?;

    Ok(DashboardStats {
        words_today,
        questions_answered_today: questions_today,
        dump_items_added_today: dumps_today,
        last_active_book_id: last_active.as_ref().map(|(id, _)| id.clone()),
        last_active_book_title: last_active.map(|(_, t)| t),
        writing_streak,
    })
}

fn global_streak(conn: &Connection) -> Result<i64, String> {
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT date FROM writing_activity
             WHERE words_written > 0 OR questions_answered > 0
             ORDER BY date DESC LIMIT 60",
        )
        .map_err(|e| e.to_string())?;
    let dates: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();

    if dates.is_empty() {
        return Ok(0);
    }

    let today = db::today_date();
    let mut streak = 0i64;
    let mut check = today;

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

pub fn get_today_view(conn: &Connection) -> Result<TodayView, String> {
    let books = crate::books::list_book_cards(conn)?;
    let suggested = books.first().cloned();

    let question_of_day = suggested.as_ref().and_then(|b| {
        conn.query_row(
            "SELECT s.current_question FROM subchapters s
             JOIN chapters c ON c.id = s.chapter_id
             WHERE c.book_id = ?1 AND LENGTH(TRIM(s.current_question)) > 0
             ORDER BY s.updated_at DESC LIMIT 1",
            params![b.id],
            |r| r.get::<_, String>(0),
        )
        .ok()
    });

    let unfinished = crate::chapters::list_unfinished_subchapters(conn)?;
    let unused_dump = crate::dump::list_unused_dump(conn, suggested.as_ref().map(|b| b.id.as_str()))?;

    Ok(TodayView {
        suggested_book_id: suggested.as_ref().map(|b| b.id.clone()),
        suggested_book_title: suggested.map(|b| b.title),
        question_of_day,
        unfinished_subchapters: unfinished,
        unused_dump_items: unused_dump,
        recent_progress: books.into_iter().take(4).collect(),
    })
}
