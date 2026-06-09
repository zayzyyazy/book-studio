import { CardMenu } from "./CardMenu";
import type { Subchapter } from "../types";

interface Props {
  subchapter: Subchapter;
  onClick: () => void;
  onRename?: () => void;
  onDelete?: () => void;
}

export function SectionCard({ subchapter, onClick, onRename, onDelete }: Props) {
  const menuItems = [
    ...(onRename ? [{ label: "Rename", onClick: onRename }] : []),
    ...(onDelete ? [{ label: "Delete", danger: true, onClick: onDelete }] : []),
  ];

  return (
    <div className="card card-with-actions">
      {menuItems.length > 0 && <CardMenu items={menuItems} />}
      <button type="button" className="card-clickable-body" onClick={onClick}>
        <h3>{subchapter.title}</h3>
        {subchapter.current_question && (
          <p className="summary" style={{ fontStyle: "italic", marginTop: "0.35rem" }}>
            {subchapter.current_question}
          </p>
        )}
        <div className="meta">
          <span>{subchapter.word_count} words</span>
        </div>
      </button>
    </div>
  );
}
