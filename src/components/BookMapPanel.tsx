import type { Book, Chapter } from "../types";

interface Props {
  book: Book;
  chapters: Chapter[];
  open: boolean;
  onClose: () => void;
  onOpenChapter: (chapterId: string) => void;
}

export function BookMapPanel({ book, chapters, open, onClose, onOpenChapter }: Props) {
  if (!open) return null;

  const progress =
    chapters.length > 0
      ? chapters.reduce((s, c) => s + c.progress_percent, 0) / chapters.length
      : 0;
  const remaining = chapters.filter((c) => c.progress_percent < 100).length;

  return (
    <>
      <button
        type="button"
        className="book-map-overlay"
        aria-label="Close book map"
        onClick={onClose}
      />
      <aside className="book-map-panel">
        <div className="book-map-panel-header">
          <div>
            <p className="book-map-label">Book map</p>
            <h3>{book.title}</h3>
          </div>
          <button type="button" className="btn" onClick={onClose} aria-label="Close">
            ×
          </button>
        </div>

        <div className="book-map-panel-progress">
          <div className="progress-bar">
            <div className="progress-bar-fill" style={{ width: `${progress}%` }} />
          </div>
          <p className="muted book-map-progress-note">
            {remaining > 0
              ? `${remaining} chapter${remaining === 1 ? "" : "s"} in progress`
              : "All chapters started"}
          </p>
        </div>

        <div className="book-map-panel-body">
          {book.memory_profile.book_thread && (
            <div className="book-thread-block book-thread-block-compact">
              <p className="book-thread-label">Book thread</p>
              <p>{book.memory_profile.book_thread}</p>
            </div>
          )}

          <ol className="book-map-list book-map-list-simple">
            {chapters.map((ch, index) => (
              <li key={ch.id} className="book-map-item book-map-item-clickable">
                <span className="book-map-index">{index + 1}</span>
                <button
                  type="button"
                  className="book-map-item-body"
                  onClick={() => {
                    onOpenChapter(ch.id);
                    onClose();
                  }}
                >
                  <h4>{ch.title}</h4>
                  {ch.purpose ? <p className="summary">{ch.purpose}</p> : null}
                </button>
              </li>
            ))}
          </ol>
        </div>
      </aside>
    </>
  );
}
