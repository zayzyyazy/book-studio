import { CardMenu } from "./CardMenu";
import type { Chapter } from "../types";

interface Props {
  chapter: Chapter;
  onClick: () => void;
  onEdit?: () => void;
  onDelete?: () => void;
}

export function ChapterCard({ chapter, onClick, onEdit, onDelete }: Props) {
  const menuItems = [
    ...(onEdit ? [{ label: "Edit", onClick: onEdit }] : []),
    ...(onDelete ? [{ label: "Delete", danger: true, onClick: onDelete }] : []),
  ];

  return (
    <div className="card card-with-actions chapter-card">
      {menuItems.length > 0 && <CardMenu items={menuItems} />}
      <button type="button" className="card-clickable-body" onClick={onClick}>
        <h3>{chapter.title}</h3>
        {chapter.purpose ? (
          <p className="summary chapter-desc">{chapter.purpose}</p>
        ) : (
          <p className="summary chapter-desc muted-placeholder">No description yet</p>
        )}
        <div className="progress-bar">
          <div
            className="progress-bar-fill"
            style={{ width: `${Math.min(100, chapter.progress_percent)}%` }}
          />
        </div>
        <div className="meta">
          <span>{Math.round(chapter.progress_percent)}%</span>
          <span>{chapter.subchapter_count} sections</span>
          <span>{chapter.word_count} words</span>
        </div>
      </button>
    </div>
  );
}
