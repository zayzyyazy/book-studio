mod activity;
mod book_setup;
mod books;
mod chapters;
mod db;
mod dump;
mod llm;
mod memory;
mod models;

use models::*;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub db: Mutex<Connection>,
}

fn open_db(path: &PathBuf) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    db::init(&conn)?;
    Ok(conn)
}

fn with_db<F, T>(state: &tauri::State<'_, AppState>, f: F) -> Result<T, String>
where
    F: FnOnce(&Connection) -> Result<T, String>,
{
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    f(&conn)
}

fn api_credentials(state: &tauri::State<'_, AppState>) -> Result<(String, String), String> {
    with_db(state, |conn| {
        Ok((
            db::get_setting(conn, "openai_api_key")?,
            db::get_setting(conn, "openai_model")?,
        ))
    })
}

#[tauri::command]
fn get_settings(state: tauri::State<'_, AppState>) -> Result<SettingsResponse, String> {
    with_db(&state, |conn| {
        let key = db::get_setting(conn, "openai_api_key")?;
        let model = db::get_setting(conn, "openai_model")?;
        Ok(SettingsResponse {
            has_api_key: !key.is_empty(),
            openai_api_key: key,
            openai_model: model,
        })
    })
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, AppState>,
    input: SaveSettingsInput,
) -> Result<SettingsResponse, String> {
    with_db(&state, |conn| {
        if let Some(key) = &input.openai_api_key {
            db::set_setting(conn, "openai_api_key", key.trim())?;
        }
        if let Some(model) = &input.openai_model {
            db::set_setting(conn, "openai_model", model.trim())?;
        }
        let key = db::get_setting(conn, "openai_api_key")?;
        let model = db::get_setting(conn, "openai_model")?;
        Ok(SettingsResponse {
            has_api_key: !key.is_empty(),
            openai_api_key: key,
            openai_model: model,
        })
    })
}

#[tauri::command]
async fn test_api_key(
    state: tauri::State<'_, AppState>,
    api_key: Option<String>,
) -> Result<String, String> {
    let (stored_key, model) = api_credentials(&state)?;
    let key = api_key.unwrap_or(stored_key);
    llm::test_api_key(&key, &model).await
}

#[tauri::command]
fn get_data_dir(app: tauri::AppHandle) -> Result<String, String> {
    app.path()
        .app_data_dir()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_books(state: tauri::State<'_, AppState>) -> Result<Vec<BookCardSummary>, String> {
    with_db(&state, books::list_book_cards)
}

#[tauri::command]
fn get_book(state: tauri::State<'_, AppState>, id: String) -> Result<Book, String> {
    with_db(&state, |conn| books::get_book(conn, &id))
}

#[tauri::command]
fn get_dashboard_stats(state: tauri::State<'_, AppState>) -> Result<DashboardStats, String> {
    with_db(&state, activity::get_dashboard_stats)
}

#[tauri::command]
fn get_today_view(state: tauri::State<'_, AppState>) -> Result<TodayView, String> {
    with_db(&state, activity::get_today_view)
}

#[tauri::command]
fn create_book(
    state: tauri::State<'_, AppState>,
    input: CreateBookInput,
) -> Result<Book, String> {
    with_db(&state, |conn| books::create_book(conn, &input))
}

#[tauri::command]
fn add_chapter(
    state: tauri::State<'_, AppState>,
    book_id: String,
    title: String,
    purpose: Option<String>,
) -> Result<Chapter, String> {
    with_db(&state, |conn| {
        let order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM chapters WHERE book_id = ?1",
                rusqlite::params![book_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let purpose = purpose.unwrap_or_default();
        let ch = chapters::create_chapter(conn, &book_id, &title, &purpose, order)?;
        books::touch_book(conn, &book_id)?;
        chapters::get_chapter(conn, &ch.id)
    })
}

#[tauri::command]
fn add_subchapter(
    state: tauri::State<'_, AppState>,
    chapter_id: String,
    title: String,
) -> Result<Subchapter, String> {
    with_db(&state, |conn| {
        let order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM subchapters WHERE chapter_id = ?1",
                rusqlite::params![chapter_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let sub = chapters::create_subchapter(conn, &chapter_id, &title, "", order)?;
        let book_id: String = conn
            .query_row(
                "SELECT book_id FROM chapters WHERE id = ?1",
                rusqlite::params![chapter_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        books::touch_book(conn, &book_id)?;
        Ok(sub)
    })
}

#[tauri::command]
async fn next_writing_question(
    state: tauri::State<'_, AppState>,
    subchapter_id: String,
) -> Result<Subchapter, String> {
    let (api_key, model) = api_credentials(&state)?;
    if api_key.is_empty() {
        return Err("OpenAI API key not configured. Add it in Settings.".into());
    }

    let (book_id, chapter_id) = with_db(&state, |conn| {
        conn.query_row(
            "SELECT c.book_id, s.chapter_id FROM subchapters s
             JOIN chapters c ON c.id = s.chapter_id WHERE s.id = ?1",
            rusqlite::params![subchapter_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .map_err(|e| e.to_string())
    })?;

    with_db(&state, |conn| books::require_writing_ready(conn, &book_id))?;

    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    let sub = with_db(&state, |conn| chapters::get_subchapter(conn, &subchapter_id))?;
    let chapter = with_db(&state, |conn| chapters::get_chapter(conn, &chapter_id))?;
    let context = with_db(&state, |conn| {
        books::build_section_writing_context(conn, &book_id, &chapter_id, &subchapter_id)
    })?;

    let q = llm::generate_section_question(
        &api_key,
        &model,
        &book,
        &chapter.title,
        &chapter.purpose,
        &sub.title,
        &sub.purpose,
        &context,
    )
    .await?;

    let q = if q.trim().is_empty() {
        format!(
            "What moment belongs in \"{}\" — the section you're writing now?",
            sub.title
        )
    } else {
        q
    };

    with_db(&state, |conn| {
        chapters::update_subchapter(conn, &subchapter_id, None, Some(&q), None)
    })
}

#[tauri::command]
fn list_chapters(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Chapter>, String> {
    with_db(&state, |conn| chapters::list_chapters(conn, &book_id))
}

#[tauri::command]
fn list_subchapters(
    state: tauri::State<'_, AppState>,
    chapter_id: String,
) -> Result<Vec<Subchapter>, String> {
    with_db(&state, |conn| chapters::list_subchapters(conn, &chapter_id))
}

#[tauri::command]
fn get_subchapter(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<Subchapter, String> {
    with_db(&state, |conn| chapters::get_subchapter(conn, &id))
}

#[tauri::command]
fn update_subchapter(
    state: tauri::State<'_, AppState>,
    id: String,
    body: Option<String>,
    current_question: Option<String>,
    title: Option<String>,
) -> Result<Subchapter, String> {
    with_db(&state, |conn| {
        chapters::update_subchapter(
            conn,
            &id,
            body.as_deref(),
            current_question.as_deref(),
            title.as_deref(),
        )
    })
}

#[tauri::command]
fn rename_chapter(
    state: tauri::State<'_, AppState>,
    id: String,
    title: String,
    purpose: Option<String>,
) -> Result<Chapter, String> {
    with_db(&state, |conn| chapters::rename_chapter(conn, &id, &title, purpose.as_deref()))
}

#[tauri::command]
fn delete_chapter(state: tauri::State<'_, AppState>, id: String) -> Result<bool, String> {
    with_db(&state, |conn| chapters::delete_chapter(conn, &id))
}

#[tauri::command]
fn rename_subchapter(
    state: tauri::State<'_, AppState>,
    id: String,
    title: String,
) -> Result<Subchapter, String> {
    with_db(&state, |conn| chapters::update_subchapter(conn, &id, None, None, Some(&title)))
}

#[tauri::command]
fn delete_subchapter(state: tauri::State<'_, AppState>, id: String) -> Result<bool, String> {
    with_db(&state, |conn| chapters::delete_subchapter(conn, &id))
}

#[tauri::command]
fn rename_book(
    state: tauri::State<'_, AppState>,
    id: String,
    title: String,
) -> Result<Book, String> {
    with_db(&state, |conn| books::rename_book(conn, &id, &title))
}

#[tauri::command]
async fn save_writing_turn(
    state: tauri::State<'_, AppState>,
    input: SaveTurnInput,
) -> Result<Subchapter, String> {
    let (api_key, model) = api_credentials(&state)?;

    let book_id = with_db(&state, |conn| {
        let book_id: String = conn
            .query_row(
                "SELECT c.book_id FROM chapters c JOIN subchapters s ON s.chapter_id = c.id WHERE s.id = ?1",
                rusqlite::params![input.subchapter_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        books::require_writing_ready(conn, &book_id)?;
        Ok::<String, String>(book_id)
    })?;

    let sub = with_db(&state, |conn| {
        let (sub, _) = chapters::save_writing_turn(conn, &input)?;
        Ok(sub)
    })?;

    if !api_key.is_empty() {
        let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
        let context = with_db(&state, |conn| books::build_book_context(conn, &book_id))?;
        if let Ok(memory) = llm::update_book_memory(&api_key, &model, &book, &context).await {
            let _ = with_db(&state, |conn| books::update_memory(conn, &book_id, &memory));
        }
    }

    Ok(sub)
}

#[tauri::command]
fn list_writing_turns(
    state: tauri::State<'_, AppState>,
    subchapter_id: String,
) -> Result<Vec<WritingTurn>, String> {
    with_db(&state, |conn| chapters::list_writing_turns(conn, &subchapter_id))
}

#[tauri::command]
fn list_questions(
    state: tauri::State<'_, AppState>,
    book_id: String,
    chapter_id: Option<String>,
    subchapter_id: Option<String>,
    status: Option<String>,
) -> Result<Vec<Question>, String> {
    with_db(&state, |conn| {
        chapters::list_questions(
            conn,
            &book_id,
            chapter_id.as_deref(),
            subchapter_id.as_deref(),
            status.as_deref(),
        )
    })
}

#[tauri::command]
async fn generate_questions(
    state: tauri::State<'_, AppState>,
    input: GenerateQuestionsInput,
) -> Result<Vec<Question>, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book = with_db(&state, |conn| books::get_book(conn, &input.book_id))?;
    let context = with_db(&state, |conn| books::build_book_context(conn, &input.book_id))?;
    let count = input.count.unwrap_or(5);
    let questions = llm::generate_questions(
        &api_key,
        &model,
        &book,
        &context,
        &input.level,
        count,
    )
    .await?;

    with_db(&state, |conn| {
        let mut out = Vec::new();
        for q in questions {
            out.push(chapters::create_question(
                conn,
                &input.book_id,
                input.chapter_id.as_deref(),
                input.subchapter_id.as_deref(),
                &input.level,
                &q,
                "ai_generated",
            )?);
        }
        Ok(out)
    })
}

#[tauri::command]
async fn rewrite_selection(
    state: tauri::State<'_, AppState>,
    input: RewriteInput,
) -> Result<RewriteResult, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book_id = with_db(&state, |conn| {
        conn.query_row(
            "SELECT c.book_id FROM chapters c JOIN subchapters s ON s.chapter_id = c.id WHERE s.id = ?1",
            rusqlite::params![input.subchapter_id],
            |r| r.get::<_, String>(0),
        )
        .map_err(|e| e.to_string())
    })?;
    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    llm::rewrite_selection(
        &api_key,
        &model,
        &book,
        &input.action,
        &input.selection_text,
        &input.body_context,
    )
    .await
}

#[tauri::command]
async fn ask_about_book(
    state: tauri::State<'_, AppState>,
    book_id: String,
    question: String,
) -> Result<AskBookResult, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    let context = with_db(&state, |conn| books::build_book_context(conn, &book_id))?;
    let answer = llm::ask_about_book(&api_key, &model, &book, &context, &question).await?;
    Ok(AskBookResult { answer })
}

#[tauri::command]
async fn update_book_memory(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Book, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    let context = with_db(&state, |conn| books::build_book_context(conn, &book_id))?;
    let memory = llm::update_book_memory(&api_key, &model, &book, &context).await?;
    with_db(&state, |conn| books::update_memory(conn, &book_id, &memory))
}

#[tauri::command]
async fn organize_book(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<OrganizeBookResult, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    let context = with_db(&state, |conn| books::build_book_context(conn, &book_id))?;
    let proposals = llm::organize_book(&api_key, &model, &book, &context).await?;
    let saved = with_db(&state, |conn| memory::save_organize_proposals(conn, &book_id, &proposals))?;
    Ok(OrganizeBookResult { proposals: saved })
}

#[tauri::command]
fn list_organize_proposals(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Vec<OrganizeProposal>, String> {
    with_db(&state, |conn| memory::list_organize_proposals(conn, &book_id))
}

#[tauri::command]
fn accept_organize_proposal(
    state: tauri::State<'_, AppState>,
    proposal_id: String,
) -> Result<(), String> {
    with_db(&state, |conn| memory::accept_proposal(conn, &proposal_id))
}

#[tauri::command]
fn reject_organize_proposal(
    state: tauri::State<'_, AppState>,
    proposal_id: String,
) -> Result<(), String> {
    with_db(&state, |conn| memory::reject_proposal(conn, &proposal_id))
}

#[tauri::command]
fn add_dump_item(
    state: tauri::State<'_, AppState>,
    book_id: String,
    content: String,
    fragment_type: String,
) -> Result<DumpItem, String> {
    with_db(&state, |conn| dump::add_dump_item(conn, &book_id, &content, &fragment_type))
}

#[tauri::command]
fn list_dump_items(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Vec<DumpItem>, String> {
    with_db(&state, |conn| dump::list_dump_items(conn, &book_id))
}

#[tauri::command]
fn link_dump_item(
    state: tauri::State<'_, AppState>,
    dump_id: String,
    subchapter_id: String,
) -> Result<DumpItem, String> {
    with_db(&state, |conn| dump::link_dump_to_subchapter(conn, &dump_id, &subchapter_id))
}

#[tauri::command]
fn delete_dump_item(state: tauri::State<'_, AppState>, id: String) -> Result<bool, String> {
    with_db(&state, |conn| dump::delete_dump_item(conn, &id))
}

#[tauri::command]
fn dump_for_subchapter(
    state: tauri::State<'_, AppState>,
    subchapter_id: String,
) -> Result<Vec<DumpItem>, String> {
    with_db(&state, |conn| dump::dump_for_subchapter(conn, &subchapter_id))
}

#[tauri::command]
async fn suggest_dump_connections(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Vec<DumpConnectionSuggestion>, String> {
    let (api_key, model) = api_credentials(&state)?;
    let book = with_db(&state, |conn| books::get_book(conn, &book_id))?;
    let context = with_db(&state, |conn| books::build_book_context(conn, &book_id))?;
    let dumps = with_db(&state, |conn| dump::list_dump_items(conn, &book_id))?;
    llm::suggest_dump_connections(&api_key, &model, &book, &context, &dumps).await
}

#[tauri::command]
fn delete_book(state: tauri::State<'_, AppState>, id: String) -> Result<bool, String> {
    with_db(&state, |conn| books::delete_book(conn, &id))
}

#[tauri::command]
fn get_book_setup(state: tauri::State<'_, AppState>, book_id: String) -> Result<BookSetupView, String> {
    with_db(&state, |conn| book_setup::get_book_setup(conn, &book_id))
}

#[tauri::command]
async fn send_planning_message(
    state: tauri::State<'_, AppState>,
    book_id: String,
    message: String,
) -> Result<Vec<PlanningMessage>, String> {
    let (api_key, model) = api_credentials(&state)?;
    let trimmed = message.trim().to_string();
    if trimmed.is_empty() {
        return Err("Message cannot be empty".into());
    }

    let (book, prior, context) = with_db(&state, |conn| {
        let book = books::get_book(conn, &book_id)?;
        if book.setup_status == "ready" {
            return Err("Book setup is complete. Reopen planning from the book map first.".into());
        }
        if book.setup_status == "map_review" {
            return Err("You're reviewing the book map. Go back to chat or continue with the map.".into());
        }
        let prior = book_setup::list_planning_messages(conn, &book_id)?;
        let context = books::build_book_context(conn, &book_id)?;
        Ok((book, prior, context))
    })?;

    let reply =
        llm::planning_tutor_reply(&api_key, &model, &book, &context, &prior, &trimmed).await?;

    with_db(&state, |conn| book_setup::send_planning_message(conn, &book_id, &trimmed, &reply))
}

#[tauri::command]
async fn finalize_planning_memory(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<FinalizePlanningResult, String> {
    let (api_key, model) = api_credentials(&state)?;
    let (book, messages, context) = with_db(&state, |conn| {
        let book = books::get_book(conn, &book_id)?;
        let messages = book_setup::list_planning_messages(conn, &book_id)?;
        if messages.iter().filter(|m| m.role == "user").count() == 0 {
            return Err("Have at least one exchange in the planning chat before saving.".into());
        }
        let context = books::build_book_context(conn, &book_id)?;
        Ok((book, messages, context))
    })?;

    let (summary, memory) =
        llm::finalize_planning_memory(&api_key, &model, &book, &context, &messages).await?;

    let book = with_db(&state, |conn| books::finalize_planning(conn, &book_id, &summary, &memory))?;
    Ok(FinalizePlanningResult { book })
}

#[tauri::command]
async fn generate_book_map(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<GenerateBookMapResult, String> {
    let (api_key, model) = api_credentials(&state)?;
    let (book, messages, existing, context) = with_db(&state, |conn| {
        let book = books::get_book(conn, &book_id)?;
        let messages = book_setup::list_planning_messages(conn, &book_id)?;
        let existing = chapters::list_chapters(conn, &book_id)?;
        let context = books::build_book_context(conn, &book_id)?;
        Ok((book, messages, existing, context))
    })?;

    let chapters = llm::generate_book_map(
        &api_key,
        &model,
        &book,
        &context,
        &messages,
        &existing,
    )
    .await?;

    Ok(GenerateBookMapResult { chapters })
}

#[tauri::command]
fn confirm_book_map(
    state: tauri::State<'_, AppState>,
    book_id: String,
    chapters: Vec<MapChapterDraft>,
) -> Result<ConfirmBookMapResult, String> {
    if book_id.trim().is_empty() {
        return Err("Book id is required".into());
    }
    with_db(&state, |conn| book_setup::confirm_book_map(conn, &book_id, &chapters))
}

#[tauri::command]
fn save_book_map(
    state: tauri::State<'_, AppState>,
    book_id: String,
    chapters: Vec<MapChapterDraft>,
) -> Result<Vec<Chapter>, String> {
    if book_id.trim().is_empty() {
        return Err("Book id is required".into());
    }
    with_db(&state, |conn| book_setup::save_book_map_drafts(conn, &book_id, &chapters))
}

#[tauri::command]
fn reopen_planning(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Book, String> {
    with_db(&state, |conn| book_setup::reopen_planning(conn, &book_id))
}

#[tauri::command]
fn return_to_map_review(
    state: tauri::State<'_, AppState>,
    book_id: String,
) -> Result<Book, String> {
    with_db(&state, |conn| book_setup::return_to_map_review(conn, &book_id))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app
                .path()
                .app_data_dir()
                .map_err(|e| e.to_string())?;
            let db_path = dir.join("book-studio.db");
            let conn = open_db(&db_path)?;
            app.manage(AppState {
                db: Mutex::new(conn),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            save_settings,
            test_api_key,
            get_data_dir,
            list_books,
            get_book,
            get_dashboard_stats,
            get_today_view,
            create_book,
            add_chapter,
            add_subchapter,
            next_writing_question,
            list_chapters,
            list_subchapters,
            get_subchapter,
            update_subchapter,
            save_writing_turn,
            list_writing_turns,
            list_questions,
            generate_questions,
            rewrite_selection,
            ask_about_book,
            update_book_memory,
            organize_book,
            list_organize_proposals,
            accept_organize_proposal,
            reject_organize_proposal,
            add_dump_item,
            list_dump_items,
            link_dump_item,
            delete_dump_item,
            dump_for_subchapter,
            suggest_dump_connections,
            delete_book,
            rename_book,
            rename_chapter,
            delete_chapter,
            rename_subchapter,
            delete_subchapter,
            get_book_setup,
            send_planning_message,
            finalize_planning_memory,
            generate_book_map,
            confirm_book_map,
            save_book_map,
            reopen_planning,
            return_to_map_review,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
