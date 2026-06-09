import { useCallback, useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { api } from "../api";
import { BookCard } from "../components/BookCard";
import type { BookCardSummary, CreateBookInput, DashboardStats } from "../types";
import { bookPathFromCard } from "../utils/bookRoutes";

const EMPTY_FORM: CreateBookInput = {
  title: "",
  genre_style: "",
  audience: "",
  emotional_purpose: "",
  intro: "",
  background_knowledge: "",
  voice_notes: "",
  preserve_rules: "",
  avoid_rules: "",
};

export function Dashboard() {
  const navigate = useNavigate();
  const [books, setBooks] = useState<BookCardSummary[]>([]);
  const [stats, setStats] = useState<DashboardStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [showCreate, setShowCreate] = useState(false);
  const [form, setForm] = useState<CreateBookInput>(EMPTY_FORM);
  const [creating, setCreating] = useState(false);
  const [error, setError] = useState("");

  const refresh = useCallback(async () => {
    try {
      const [b, s] = await Promise.all([api.listBooks(), api.getDashboardStats()]);
      setBooks(b);
      setStats(s);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleCreate = async () => {
    if (!form.title.trim()) return;
    setCreating(true);
    setError("");
    try {
      const book = await api.createBook(form);
      setShowCreate(false);
      setForm(EMPTY_FORM);
      navigate(`/book/${book.id}/setup`);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to create book");
    } finally {
      setCreating(false);
    }
  };

  return (
    <>
      <header className="page-header">
        <h2>Your books</h2>
        <p className="subtitle">Personal writing studio — one card per book</p>
      </header>
      <main className="page-content">
        {stats && (
          <div className="stats-bar">
            <div className="stat-item">
              <span className="stat-value">{stats.words_today}</span>
              <span className="stat-label">Words today</span>
            </div>
            <div className="stat-item">
              <span className="stat-value">{stats.questions_answered_today}</span>
              <span className="stat-label">Questions answered</span>
            </div>
            <div className="stat-item">
              <span className="stat-value">{stats.dump_items_added_today}</span>
              <span className="stat-label">Dump ideas</span>
            </div>
            <div className="stat-item">
              <span className="stat-value">{stats.writing_streak}</span>
              <span className="stat-label">Day streak</span>
            </div>
            {stats.last_active_book_title && (
              <div className="stat-item">
                <span className="stat-value" style={{ fontSize: "0.95rem" }}>
                  {stats.last_active_book_title}
                </span>
                <span className="stat-label">Last active</span>
              </div>
            )}
          </div>
        )}

        {error && <p className="error-msg">{error}</p>}

        {loading ? (
          <p className="muted">Loading…</p>
        ) : (
          <div className="card-grid">
            {books.map((book) => (
              <BookCard
                key={book.id}
                book={book}
                onClick={() => navigate(bookPathFromCard(book))}
              />
            ))}
            <button
              type="button"
              className="card card-clickable new-book-card"
              onClick={() => setShowCreate(true)}
            >
              <h3>+ New book</h3>
              <p className="summary">Start a new personal book</p>
            </button>
          </div>
        )}

        {books.length === 0 && !loading && (
          <div className="empty-state">
            <h3>No books yet</h3>
            <p>Create your first book — a letter for your mom, a memory, a reflection.</p>
          </div>
        )}
      </main>

      {showCreate && (
        <div className="modal-overlay" onClick={() => !creating && setShowCreate(false)}>
          <div className="modal" style={{ maxWidth: 720 }} onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h3>Create a new book</h3>
              <button
                type="button"
                className="btn"
                disabled={creating}
                onClick={() => setShowCreate(false)}
              >
                Close
              </button>
            </div>
            <div className="modal-body">
              {(
                [
                  ["title", "Title", "input"],
                  ["genre_style", "Genre / style", "input"],
                  ["audience", "Who is it for", "input"],
                  ["emotional_purpose", "Emotional purpose", "textarea"],
                  ["intro", "Big intro / explanation", "textarea"],
                  ["background_knowledge", "Background the AI should remember", "textarea"],
                  ["voice_notes", "Voice / style notes", "textarea"],
                  ["preserve_rules", "Things the AI must preserve", "textarea"],
                  ["avoid_rules", "Things the AI should avoid", "textarea"],
                ] as const
              ).map(([key, label, kind]) => (
                <div key={key} className="form-group">
                  <label>{label}</label>
                  {kind === "input" ? (
                    <input
                      className="input"
                      value={form[key]}
                      onChange={(e) => setForm({ ...form, [key]: e.target.value })}
                    />
                  ) : (
                    <textarea
                      className="textarea"
                      rows={3}
                      value={form[key]}
                      onChange={(e) => setForm({ ...form, [key]: e.target.value })}
                    />
                  )}
                </div>
              ))}
            </div>
            <p className="muted" style={{ padding: "0 1.5rem", fontSize: "0.78rem" }}>
              Next you'll talk with AI about the book, then review your chapter map before writing.
            </p>
            <div className="modal-footer">
              <button type="button" className="btn" disabled={creating} onClick={() => setShowCreate(false)}>
                Cancel
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={creating || !form.title.trim()}
                onClick={handleCreate}
              >
                {creating ? "Creating…" : "Create book"}
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
