use rusqlite::{params, Connection};

pub fn init(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            genre_style TEXT NOT NULL DEFAULT '',
            audience TEXT NOT NULL DEFAULT '',
            emotional_purpose TEXT NOT NULL DEFAULT '',
            intro TEXT NOT NULL DEFAULT '',
            background_knowledge TEXT NOT NULL DEFAULT '',
            voice_notes TEXT NOT NULL DEFAULT '',
            preserve_rules TEXT NOT NULL DEFAULT '',
            avoid_rules TEXT NOT NULL DEFAULT '',
            summary TEXT NOT NULL DEFAULT '',
            memory_profile TEXT NOT NULL DEFAULT '{}',
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS chapters (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            title TEXT NOT NULL,
            purpose TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS subchapters (
            id TEXT PRIMARY KEY,
            chapter_id TEXT NOT NULL,
            title TEXT NOT NULL,
            purpose TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0,
            body TEXT NOT NULL DEFAULT '',
            current_question TEXT NOT NULL DEFAULT '',
            word_count INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (chapter_id) REFERENCES chapters(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS writing_turns (
            id TEXT PRIMARY KEY,
            subchapter_id TEXT NOT NULL,
            question TEXT NOT NULL DEFAULT '',
            answer TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            FOREIGN KEY (subchapter_id) REFERENCES subchapters(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS questions (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            chapter_id TEXT,
            subchapter_id TEXT,
            level TEXT NOT NULL DEFAULT 'book',
            text TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'open',
            source TEXT NOT NULL DEFAULT 'ai_generated',
            created_at TEXT NOT NULL,
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS dump_items (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            content TEXT NOT NULL,
            fragment_type TEXT NOT NULL DEFAULT 'paragraph',
            status TEXT NOT NULL DEFAULT 'unused',
            linked_subchapter_id TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS organize_proposals (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            proposal_type TEXT NOT NULL,
            description TEXT NOT NULL,
            details TEXT NOT NULL DEFAULT '{}',
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL,
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS writing_activity (
            date TEXT NOT NULL,
            book_id TEXT NOT NULL,
            words_written INTEGER NOT NULL DEFAULT 0,
            questions_answered INTEGER NOT NULL DEFAULT 0,
            dump_items_added INTEGER NOT NULL DEFAULT 0,
            minutes_active INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (date, book_id),
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_chapters_book ON chapters(book_id, sort_order);
        CREATE INDEX IF NOT EXISTS idx_subchapters_chapter ON subchapters(chapter_id, sort_order);
        CREATE INDEX IF NOT EXISTS idx_questions_book ON questions(book_id, status);
        CREATE INDEX IF NOT EXISTS idx_dump_book ON dump_items(book_id, status);
        ",
    )
    .map_err(|e| e.to_string())?;

    for (k, v) in [("openai_api_key", ""), ("openai_model", "gpt-4o-mini")] {
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO NOTHING",
            params![k, v],
        )
        .map_err(|e| e.to_string())?;
    }

    migrate(conn)?;

    Ok(())
}

fn migrate(conn: &Connection) -> Result<(), String> {
    let has_setup_status = conn
        .prepare("PRAGMA table_info(books)")
        .map_err(|e| e.to_string())?
        .query_map([], |r| r.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .any(|name| name == "setup_status");

    if !has_setup_status {
        conn.execute(
            "ALTER TABLE books ADD COLUMN setup_status TEXT NOT NULL DEFAULT 'needs_setup'",
            [],
        )
        .map_err(|e| e.to_string())?;
        conn.execute("UPDATE books SET setup_status = 'needs_setup'", [])
            .map_err(|e| e.to_string())?;
    }

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS book_planning_messages (
            id TEXT PRIMARY KEY,
            book_id TEXT NOT NULL,
            role TEXT NOT NULL,
            content TEXT NOT NULL,
            sort_order INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_planning_messages_book ON book_planning_messages(book_id, sort_order);
        ",
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> Result<String, String> {
    conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |r| r.get(0),
    )
    .map_err(|e| e.to_string())
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<(), String> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn word_count(text: &str) -> i64 {
    text.split_whitespace().filter(|w| !w.is_empty()).count() as i64
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn today_date() -> String {
    chrono::Utc::now().format("%Y-%m-%d").to_string()
}
