use crate::db;
use crate::models::DumpItem;
use rusqlite::{params, Connection};
use uuid::Uuid;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn add_dump_item(
    conn: &Connection,
    book_id: &str,
    content: &str,
    fragment_type: &str,
) -> Result<DumpItem, String> {
    let text = content.trim();
    if text.is_empty() {
        return Err("Content is required".into());
    }
    let id = new_id();
    let now = db::now_iso();
    conn.execute(
        "INSERT INTO dump_items (id, book_id, content, fragment_type, status, created_at)
         VALUES (?1,?2,?3,?4,'unused',?5)",
        params![id, book_id, text, fragment_type, now],
    )
    .map_err(|e| e.to_string())?;

    crate::activity::log_activity(conn, book_id, 0, 0, 1)?;
    crate::books::touch_book(conn, book_id)?;

    Ok(DumpItem {
        id,
        book_id: book_id.to_string(),
        content: text.to_string(),
        fragment_type: fragment_type.to_string(),
        status: "unused".into(),
        linked_subchapter_id: None,
        created_at: now,
    })
}

pub fn list_dump_items(conn: &Connection, book_id: &str) -> Result<Vec<DumpItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, book_id, content, fragment_type, status, linked_subchapter_id, created_at
             FROM dump_items WHERE book_id = ?1 ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![book_id], |r| {
            Ok(DumpItem {
                id: r.get(0)?,
                book_id: r.get(1)?,
                content: r.get(2)?,
                fragment_type: r.get(3)?,
                status: r.get(4)?,
                linked_subchapter_id: r.get(5)?,
                created_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn link_dump_to_subchapter(
    conn: &Connection,
    dump_id: &str,
    subchapter_id: &str,
) -> Result<DumpItem, String> {
    conn.execute(
        "UPDATE dump_items SET status = 'linked', linked_subchapter_id = ?1 WHERE id = ?2",
        params![subchapter_id, dump_id],
    )
    .map_err(|e| e.to_string())?;
    get_dump_item(conn, dump_id)
}

pub fn get_dump_item(conn: &Connection, id: &str) -> Result<DumpItem, String> {
    conn.query_row(
        "SELECT id, book_id, content, fragment_type, status, linked_subchapter_id, created_at
         FROM dump_items WHERE id = ?1",
        params![id],
        |r| {
            Ok(DumpItem {
                id: r.get(0)?,
                book_id: r.get(1)?,
                content: r.get(2)?,
                fragment_type: r.get(3)?,
                status: r.get(4)?,
                linked_subchapter_id: r.get(5)?,
                created_at: r.get(6)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

pub fn delete_dump_item(conn: &Connection, id: &str) -> Result<bool, String> {
    let n = conn
        .execute("DELETE FROM dump_items WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(n > 0)
}

pub fn list_unused_dump(conn: &Connection, book_id: Option<&str>) -> Result<Vec<DumpItem>, String> {
    if let Some(bid) = book_id {
        let mut stmt = conn
            .prepare(
                "SELECT id, book_id, content, fragment_type, status, linked_subchapter_id, created_at
                 FROM dump_items WHERE book_id = ?1 AND status = 'unused' ORDER BY created_at DESC LIMIT 20",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![bid], map_dump).map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    } else {
        let mut stmt = conn
            .prepare(
                "SELECT id, book_id, content, fragment_type, status, linked_subchapter_id, created_at
                 FROM dump_items WHERE status = 'unused' ORDER BY created_at DESC LIMIT 20",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], map_dump).map_err(|e| e.to_string())?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}

fn map_dump(r: &rusqlite::Row) -> Result<DumpItem, rusqlite::Error> {
    Ok(DumpItem {
        id: r.get(0)?,
        book_id: r.get(1)?,
        content: r.get(2)?,
        fragment_type: r.get(3)?,
        status: r.get(4)?,
        linked_subchapter_id: r.get(5)?,
        created_at: r.get(6)?,
    })
}

pub fn dump_for_subchapter(conn: &Connection, subchapter_id: &str) -> Result<Vec<DumpItem>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, book_id, content, fragment_type, status, linked_subchapter_id, created_at
             FROM dump_items WHERE linked_subchapter_id = ?1 ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![subchapter_id], map_dump)
        .map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}
