use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookMemoryProfile {
    pub themes: Vec<String>,
    pub unresolved_questions: Vec<String>,
    pub recurring_people: Vec<String>,
    pub emotional_arc: String,
    pub avoidances: Vec<String>,
    pub strong_chapters: Vec<String>,
    pub weak_chapters: Vec<String>,
    pub circling_topics: Vec<String>,
    #[serde(default)]
    pub book_thread: String,
}

impl Default for BookMemoryProfile {
    fn default() -> Self {
        Self {
            themes: vec![],
            unresolved_questions: vec![],
            recurring_people: vec![],
            emotional_arc: String::new(),
            avoidances: vec![],
            strong_chapters: vec![],
            weak_chapters: vec![],
            circling_topics: vec![],
            book_thread: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub genre_style: String,
    pub audience: String,
    pub emotional_purpose: String,
    pub intro: String,
    pub background_knowledge: String,
    pub voice_notes: String,
    pub preserve_rules: String,
    pub avoid_rules: String,
    pub summary: String,
    pub memory_profile: BookMemoryProfile,
    pub setup_status: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookCardSummary {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub genre_style: String,
    pub progress_percent: f64,
    pub streak_days: i64,
    pub last_edited: String,
    pub chapter_count: i64,
    pub subchapter_count: i64,
    pub open_questions_count: i64,
    pub word_count: i64,
    pub setup_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBookInput {
    pub title: String,
    pub genre_style: String,
    pub audience: String,
    pub emotional_purpose: String,
    pub intro: String,
    pub background_knowledge: String,
    pub voice_notes: String,
    pub preserve_rules: String,
    pub avoid_rules: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub book_id: String,
    pub title: String,
    pub purpose: String,
    pub sort_order: i64,
    pub open_questions_count: i64,
    pub word_count: i64,
    pub subchapter_count: i64,
    pub progress_percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subchapter {
    pub id: String,
    pub chapter_id: String,
    pub title: String,
    pub purpose: String,
    pub sort_order: i64,
    pub body: String,
    pub current_question: String,
    pub word_count: i64,
    pub updated_at: String,
    pub open_questions_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WritingTurn {
    pub id: String,
    pub subchapter_id: String,
    pub question: String,
    pub answer: String,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Question {
    pub id: String,
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub subchapter_id: Option<String>,
    pub level: String,
    pub text: String,
    pub status: String,
    pub source: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DumpItem {
    pub id: String,
    pub book_id: String,
    pub content: String,
    pub fragment_type: String,
    pub status: String,
    pub linked_subchapter_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeProposal {
    pub id: String,
    pub book_id: String,
    pub proposal_type: String,
    pub description: String,
    pub details: serde_json::Value,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub words_today: i64,
    pub questions_answered_today: i64,
    pub dump_items_added_today: i64,
    pub last_active_book_id: Option<String>,
    pub last_active_book_title: Option<String>,
    pub writing_streak: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodayView {
    pub suggested_book_id: Option<String>,
    pub suggested_book_title: Option<String>,
    pub question_of_day: Option<String>,
    pub unfinished_subchapters: Vec<SubchapterSummary>,
    pub unused_dump_items: Vec<DumpItem>,
    pub recent_progress: Vec<BookCardSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubchapterSummary {
    pub id: String,
    pub chapter_id: String,
    pub book_id: String,
    pub title: String,
    pub chapter_title: String,
    pub book_title: String,
    pub word_count: i64,
    pub current_question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsResponse {
    pub openai_api_key: String,
    pub openai_model: String,
    pub has_api_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSettingsInput {
    pub openai_api_key: Option<String>,
    pub openai_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteResult {
    pub text: String,
    pub insert_mode: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewriteInput {
    pub subchapter_id: String,
    pub action: String,
    pub selection_text: String,
    pub selection_start: usize,
    pub selection_end: usize,
    pub body_context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateQuestionsInput {
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub subchapter_id: Option<String>,
    pub level: String,
    pub count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveTurnInput {
    pub subchapter_id: String,
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBookAiResult {
    pub book: Book,
    pub chapters: Vec<Chapter>,
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskBookResult {
    pub answer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DumpConnectionSuggestion {
    pub dump_id: String,
    pub subchapter_id: String,
    pub chapter_title: String,
    pub subchapter_title: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeBookResult {
    pub proposals: Vec<OrganizeProposal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanningMessage {
    pub id: String,
    pub book_id: String,
    pub role: String,
    pub content: String,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookSetupView {
    pub book: Book,
    pub messages: Vec<PlanningMessage>,
    pub chapters: Vec<Chapter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapChapterDraft {
    pub id: Option<String>,
    pub title: String,
    pub purpose: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateBookMapResult {
    pub chapters: Vec<MapChapterDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmBookMapInput {
    pub book_id: String,
    pub chapters: Vec<MapChapterDraft>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmBookMapResult {
    pub book: Book,
    pub chapters: Vec<Chapter>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalizePlanningResult {
    pub book: Book,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiChapterOutline {
    pub title: String,
    pub purpose: String,
    pub subchapters: Vec<AiSubchapterOutline>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSubchapterOutline {
    pub title: String,
    pub purpose: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBookAiPayload {
    pub summary: String,
    pub memory_profile: BookMemoryProfile,
    pub chapters: Vec<AiChapterOutline>,
    pub initial_questions: Vec<String>,
}
