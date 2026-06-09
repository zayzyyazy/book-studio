import type { BookCardSummary } from "../types";
import { formatRelativeDate } from "../utils/applyRewrite";

interface Props {
  book: BookCardSummary;
  onClick: () => void;
}

export function BookCard({ book, onClick }: Props) {
  return (
    <button type="button" className="card card-clickable" onClick={onClick}>
      <h3>{book.title}</h3>
      {book.genre_style && <span className="tag">{book.genre_style}</span>}
      {book.summary && <p className="summary">{book.summary}</p>}
      <div className="progress-bar">
        <div
          className="progress-bar-fill"
          style={{ width: `${Math.min(100, book.progress_percent)}%` }}
        />
      </div>
      <div className="meta">
        {book.setup_status !== "ready" && (
          <span className="theme-tag">Setup needed</span>
        )}
        <span>{Math.round(book.progress_percent)}% written</span>
        {book.streak_days > 0 && <span>{book.streak_days}d streak</span>}
        <span>{book.chapter_count} chapters</span>
        <span>{book.word_count} words</span>
        <span>Edited {formatRelativeDate(book.last_edited)}</span>
      </div>
    </button>
  );
}
