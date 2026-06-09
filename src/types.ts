export type BookSetupStatus = "needs_setup" | "planning" | "map_review" | "ready";

export interface BookMemoryProfile {
  themes: string[];
  unresolved_questions: string[];
  recurring_people: string[];
  emotional_arc: string;
  avoidances: string[];
  strong_chapters: string[];
  weak_chapters: string[];
  circling_topics: string[];
  book_thread?: string;
}

export interface Book {
  id: string;
  title: string;
  genre_style: string;
  audience: string;
  emotional_purpose: string;
  intro: string;
  background_knowledge: string;
  voice_notes: string;
  preserve_rules: string;
  avoid_rules: string;
  summary: string;
  memory_profile: BookMemoryProfile;
  setup_status: BookSetupStatus;
  sort_order: number;
  created_at: string;
  updated_at: string;
}

export interface BookCardSummary {
  id: string;
  title: string;
  summary: string;
  genre_style: string;
  progress_percent: number;
  streak_days: number;
  last_edited: string;
  chapter_count: number;
  subchapter_count: number;
  open_questions_count: number;
  word_count: number;
  setup_status: BookSetupStatus;
}

export interface PlanningMessage {
  id: string;
  book_id: string;
  role: "user" | "assistant";
  content: string;
  sort_order: number;
  created_at: string;
}

export interface BookSetupView {
  book: Book;
  messages: PlanningMessage[];
  chapters: Chapter[];
}

export interface MapChapterDraft {
  id?: string | null;
  title: string;
  purpose: string;
}

export interface ConfirmBookMapResult {
  book: Book;
  chapters: Chapter[];
  warnings: string[];
}

export const PLANNING_SUGGESTIONS = [
  "Who is this book really for?",
  "What must I not soften or sanitize?",
  "What's the emotional arc from start to end?",
  "What am I afraid to include?",
  "What moments must this book hold?",
] as const;

export interface CreateBookInput {
  title: string;
  genre_style: string;
  audience: string;
  emotional_purpose: string;
  intro: string;
  background_knowledge: string;
  voice_notes: string;
  preserve_rules: string;
  avoid_rules: string;
}

export interface Chapter {
  id: string;
  book_id: string;
  title: string;
  purpose: string;
  sort_order: number;
  open_questions_count: number;
  word_count: number;
  subchapter_count: number;
  progress_percent: number;
}

export interface Subchapter {
  id: string;
  chapter_id: string;
  title: string;
  purpose: string;
  sort_order: number;
  body: string;
  current_question: string;
  word_count: number;
  updated_at: string;
  open_questions_count: number;
}

export interface WritingTurn {
  id: string;
  subchapter_id: string;
  question: string;
  answer: string;
  sort_order: number;
  created_at: string;
}

export interface Question {
  id: string;
  book_id: string;
  chapter_id: string | null;
  subchapter_id: string | null;
  level: string;
  text: string;
  status: string;
  source: string;
  created_at: string;
}

export interface DumpItem {
  id: string;
  book_id: string;
  content: string;
  fragment_type: string;
  status: string;
  linked_subchapter_id: string | null;
  created_at: string;
}

export interface OrganizeProposal {
  id: string;
  book_id: string;
  proposal_type: string;
  description: string;
  details: Record<string, unknown>;
  status: string;
  created_at: string;
}

export interface DashboardStats {
  words_today: number;
  questions_answered_today: number;
  dump_items_added_today: number;
  last_active_book_id: string | null;
  last_active_book_title: string | null;
  writing_streak: number;
}

export interface TodayView {
  suggested_book_id: string | null;
  suggested_book_title: string | null;
  question_of_day: string | null;
  unfinished_subchapters: SubchapterSummary[];
  unused_dump_items: DumpItem[];
  recent_progress: BookCardSummary[];
}

export interface SubchapterSummary {
  id: string;
  chapter_id: string;
  book_id: string;
  title: string;
  chapter_title: string;
  book_title: string;
  word_count: number;
  current_question: string;
}

export interface SettingsResponse {
  openai_api_key: string;
  openai_model: string;
  has_api_key: boolean;
}

export interface RewriteResult {
  text: string;
  insert_mode: string;
  reason: string;
}

export interface RewriteInput {
  subchapter_id: string;
  action: string;
  selection_text: string;
  selection_start: number;
  selection_end: number;
  body_context: string;
}

export interface DumpConnectionSuggestion {
  dump_id: string;
  subchapter_id: string;
  chapter_title: string;
  subchapter_title: string;
  reason: string;
}

export const REWRITE_ACTIONS = [
  { id: "lightly", label: "Rewrite lightly" },
  { id: "clearer", label: "Make clearer" },
  { id: "emotional", label: "More emotional" },
  { id: "literary", label: "More literary" },
  { id: "preserve_rough", label: "Preserve rough voice" },
  { id: "expand", label: "Expand" },
  { id: "compress", label: "Compress" },
  { id: "continue", label: "Continue from here" },
  { id: "next_question", label: "Next question" },
  { id: "why_matters", label: "Why this matters" },
  { id: "to_scene", label: "Turn into scene" },
  { id: "to_reflection", label: "Turn into reflection" },
] as const;

export const DUMP_TYPES = [
  "memory",
  "line",
  "scene",
  "emotion",
  "question",
  "metaphor",
  "paragraph",
] as const;

export const ASK_PRESETS = [
  "What is this book really about?",
  "What am I avoiding?",
  "What chapter should I write next?",
  "What should I explore more?",
  "What scenes are missing?",
  "What is emotionally strongest so far?",
  "What does this book need before it feels complete?",
] as const;
