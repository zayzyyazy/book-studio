import { useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";
import { api } from "../api";
import { BookCard } from "../components/BookCard";
import { DumpCard } from "../components/DumpCard";
import type { TodayView } from "../types";

export function TodayPage() {
  const navigate = useNavigate();
  const [view, setView] = useState<TodayView | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    api
      .getTodayView()
      .then(setView)
      .catch((e) => setError(e instanceof Error ? e.message : "Failed to load"));
  }, []);

  return (
    <>
      <header className="page-header">
        <h2>Today</h2>
        <p className="subtitle">Keep your writing momentum</p>
      </header>
      <main className="page-content">
        {error && <p className="error-msg">{error}</p>}
        {!view && !error && <p className="muted">Loading…</p>}

        {view && (
          <>
            {view.suggested_book_title && (
              <div className="card" style={{ marginBottom: "1.5rem" }}>
                <h3 style={{ fontFamily: "var(--font-serif)" }}>Write in today</h3>
                <p style={{ marginTop: "0.5rem" }}>{view.suggested_book_title}</p>
                {view.question_of_day && (
                  <div className="question-banner" style={{ marginTop: "1rem" }}>
                    <p>{view.question_of_day}</p>
                  </div>
                )}
                {view.suggested_book_id && (
                  <button
                    type="button"
                    className="btn btn-primary"
                    style={{ marginTop: "1rem" }}
                    onClick={() => navigate(`/book/${view.suggested_book_id}`)}
                  >
                    Open book
                  </button>
                )}
              </div>
            )}

            {view.unfinished_subchapters.length > 0 && (
              <section style={{ marginBottom: "2rem" }}>
                <h3 style={{ fontFamily: "var(--font-serif)", marginBottom: "0.75rem" }}>
                  Unfinished sections
                </h3>
                <div className="card-grid">
                  {view.unfinished_subchapters.map((s) => (
                    <button
                      key={s.id}
                      type="button"
                      className="card card-clickable"
                      onClick={() =>
                        navigate(`/book/${s.book_id}/chapter/${s.chapter_id}/sub/${s.id}`)
                      }
                    >
                      <span className="tag">{s.book_title}</span>
                      <h3>{s.title}</h3>
                      <p className="summary">{s.chapter_title}</p>
                      {s.current_question && (
                        <p className="summary" style={{ fontStyle: "italic" }}>
                          {s.current_question}
                        </p>
                      )}
                      <div className="meta">
                        <span>{s.word_count} words</span>
                      </div>
                    </button>
                  ))}
                </div>
              </section>
            )}

            {view.unused_dump_items.length > 0 && (
              <section style={{ marginBottom: "2rem" }}>
                <h3 style={{ fontFamily: "var(--font-serif)", marginBottom: "0.75rem" }}>
                  Unused dump ideas
                </h3>
                <div className="card-grid">
                  {view.unused_dump_items.slice(0, 6).map((d) => (
                    <DumpCard key={d.id} item={d} />
                  ))}
                </div>
              </section>
            )}

            {view.recent_progress.length > 0 && (
              <section>
                <h3 style={{ fontFamily: "var(--font-serif)", marginBottom: "0.75rem" }}>
                  Your books
                </h3>
                <div className="card-grid">
                  {view.recent_progress.map((b) => (
                    <BookCard
                      key={b.id}
                      book={b}
                      onClick={() => navigate(`/book/${b.id}`)}
                    />
                  ))}
                </div>
              </section>
            )}

            {!view.suggested_book_title &&
              view.unfinished_subchapters.length === 0 &&
              view.recent_progress.length === 0 && (
                <div className="empty-state">
                  <h3>Start a book</h3>
                  <p>Create your first book from the dashboard to see today's writing prompts.</p>
                  <button
                    type="button"
                    className="btn btn-primary"
                    style={{ marginTop: "1rem" }}
                    onClick={() => navigate("/")}
                  >
                    Go to books
                  </button>
                </div>
              )}
          </>
        )}
      </main>
    </>
  );
}
