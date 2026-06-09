import { invoke } from "@tauri-apps/api/core";
import type {
  Book,
  BookCardSummary,
  BookSetupView,
  Chapter,
  ConfirmBookMapResult,
  CreateBookInput,
  DashboardStats,
  DumpConnectionSuggestion,
  DumpItem,
  MapChapterDraft,
  OrganizeProposal,
  PlanningMessage,
  Question,
  RewriteInput,
  RewriteResult,
  SettingsResponse,
  Subchapter,
  TodayView,
  WritingTurn,
} from "./types";

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export interface CreateBookAiResult {
  book: Book;
  chapters: Chapter[];
  questions: Question[];
}

export interface GenerateQuestionsInput {
  book_id: string;
  chapter_id?: string;
  subchapter_id?: string;
  level: string;
  count?: number;
}

export interface SaveTurnInput {
  subchapter_id: string;
  question: string;
  answer: string;
}

export const api = {
  getSettings: () => invoke<SettingsResponse>("get_settings"),
  saveSettings: (input: { openai_api_key?: string; openai_model?: string }) =>
    invoke<SettingsResponse>("save_settings", { input }),
  testApiKey: (apiKey?: string) => invoke<string>("test_api_key", { apiKey }),
  getDataDir: () => invoke<string>("get_data_dir"),

  listBooks: () => invoke<BookCardSummary[]>("list_books"),
  getBook: (id: string) => invoke<Book>("get_book", { id }),
  deleteBook: (id: string) => invoke<boolean>("delete_book", { id }),
  renameBook: (id: string, title: string) => invoke<Book>("rename_book", { id, title }),
  renameChapter: (id: string, title: string, purpose?: string) =>
    invoke<Chapter>("rename_chapter", { id, title, purpose }),
  deleteChapter: (id: string) => invoke<boolean>("delete_chapter", { id }),
  renameSubchapter: (id: string, title: string) =>
    invoke<Subchapter>("rename_subchapter", { id, title }),
  deleteSubchapter: (id: string) => invoke<boolean>("delete_subchapter", { id }),
  createBook: (input: CreateBookInput) => invoke<Book>("create_book", { input }),
  addChapter: (bookId: string, title: string, purpose?: string) =>
    invoke<Chapter>("add_chapter", { bookId, title, purpose }),
  addSubchapter: (chapterId: string, title: string) =>
    invoke<Subchapter>("add_subchapter", { chapterId, title }),
  nextWritingQuestion: (subchapterId: string) =>
    invoke<Subchapter>("next_writing_question", { subchapterId }),

  getDashboardStats: () => invoke<DashboardStats>("get_dashboard_stats"),
  getTodayView: () => invoke<TodayView>("get_today_view"),

  listChapters: (bookId: string) => invoke<Chapter[]>("list_chapters", { bookId }),
  listSubchapters: (chapterId: string) =>
    invoke<Subchapter[]>("list_subchapters", { chapterId }),
  getSubchapter: (id: string) => invoke<Subchapter>("get_subchapter", { id }),
  updateSubchapter: (id: string, body?: string, currentQuestion?: string, title?: string) =>
    invoke<Subchapter>("update_subchapter", {
      id,
      body,
      currentQuestion,
      title,
    }),
  saveWritingTurn: (input: SaveTurnInput) =>
    invoke<Subchapter>("save_writing_turn", { input }),
  listWritingTurns: (subchapterId: string) =>
    invoke<WritingTurn[]>("list_writing_turns", { subchapterId }),

  listQuestions: (
    bookId: string,
    chapterId?: string,
    subchapterId?: string,
    status?: string
  ) =>
    invoke<Question[]>("list_questions", {
      bookId,
      chapterId,
      subchapterId,
      status,
    }),
  generateQuestions: (input: GenerateQuestionsInput) =>
    invoke<Question[]>("generate_questions", { input }),

  rewriteSelection: (input: RewriteInput) =>
    invoke<RewriteResult>("rewrite_selection", { input }),

  askAboutBook: (bookId: string, question: string) =>
    invoke<{ answer: string }>("ask_about_book", { bookId, question }),
  updateBookMemory: (bookId: string) => invoke<Book>("update_book_memory", { bookId }),

  organizeBook: (bookId: string) =>
    invoke<{ proposals: OrganizeProposal[] }>("organize_book", { bookId }),
  listOrganizeProposals: (bookId: string) =>
    invoke<OrganizeProposal[]>("list_organize_proposals", { bookId }),
  acceptOrganizeProposal: (proposalId: string) =>
    invoke<void>("accept_organize_proposal", { proposalId }),
  rejectOrganizeProposal: (proposalId: string) =>
    invoke<void>("reject_organize_proposal", { proposalId }),

  addDumpItem: (bookId: string, content: string, fragmentType: string) =>
    invoke<DumpItem>("add_dump_item", { bookId, content, fragmentType }),
  listDumpItems: (bookId: string) => invoke<DumpItem[]>("list_dump_items", { bookId }),
  linkDumpItem: (dumpId: string, subchapterId: string) =>
    invoke<DumpItem>("link_dump_item", { dumpId, subchapterId }),
  deleteDumpItem: (id: string) => invoke<boolean>("delete_dump_item", { id }),
  dumpForSubchapter: (subchapterId: string) =>
    invoke<DumpItem[]>("dump_for_subchapter", { subchapterId }),
  suggestDumpConnections: (bookId: string) =>
    invoke<DumpConnectionSuggestion[]>("suggest_dump_connections", { bookId }),

  getBookSetup: (bookId: string) => invoke<BookSetupView>("get_book_setup", { bookId }),
  sendPlanningMessage: (bookId: string, message: string) =>
    invoke<PlanningMessage[]>("send_planning_message", { bookId, message }),
  finalizePlanningMemory: (bookId: string) =>
    invoke<{ book: Book }>("finalize_planning_memory", { bookId }),
  generateBookMap: (bookId: string) =>
    invoke<{ chapters: MapChapterDraft[] }>("generate_book_map", { bookId }),
  saveBookMap: (bookId: string, chapters: MapChapterDraft[]) =>
    invoke<Chapter[]>("save_book_map", { bookId, chapters }),
  confirmBookMap: (bookId: string, chapters: MapChapterDraft[]) =>
    invoke<ConfirmBookMapResult>("confirm_book_map", { bookId, chapters }),
  reopenPlanning: (bookId: string) => invoke<Book>("reopen_planning", { bookId }),
  returnToMapReview: (bookId: string) => invoke<Book>("return_to_map_review", { bookId }),
};
