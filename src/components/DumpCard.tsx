import type { DumpItem } from "../types";
import { formatRelativeDate } from "../utils/applyRewrite";

interface Props {
  item: DumpItem;
  onLink?: () => void;
  onDelete?: () => void;
}

export function DumpCard({ item, onLink, onDelete }: Props) {
  return (
    <div className={`card dump-card ${item.status === "unused" ? "unused" : ""}`}>
      <div className="dump-type">{item.fragment_type}</div>
      <p style={{ lineHeight: 1.55, whiteSpace: "pre-wrap" }}>{item.content}</p>
      <div className="meta">
        <span>{item.status}</span>
        <span>{formatRelativeDate(item.created_at)}</span>
      </div>
      {(onLink || onDelete) && (
        <div className="btn-row">
          {onLink && item.status === "unused" && (
            <button type="button" className="btn" onClick={onLink}>
              Link
            </button>
          )}
          {onDelete && (
            <button type="button" className="btn" onClick={onDelete}>
              Delete
            </button>
          )}
        </div>
      )}
    </div>
  );
}
