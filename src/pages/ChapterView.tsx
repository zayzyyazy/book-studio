import { useCallback, useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { api } from "../api";
import { CardMenu } from "../components/CardMenu";
import { ConfirmModal } from "../components/ConfirmModal";
import { EditChapterModal } from "../components/EditChapterModal";
import { RenameModal } from "../components/RenameModal";
import { SectionCard } from "../components/SectionCard";
import type { Book, Chapter, Subchapter } from "../types";

export function ChapterView() {
  const { bookId, chapterId } = useParams<{ bookId: string; chapterId: string }>();
  const navigate = useNavigate();
  const [book, setBook] = useState<Book | null>(null);
  const [chapter, setChapter] = useState<Chapter | null>(null);
  const [subchapters, setSubchapters] = useState<Subchapter[]>([]);
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const [newSectionTitle, setNewSectionTitle] = useState("");
  const [editChapterOpen, setEditChapterOpen] = useState(false);
  const [deleteChapterOpen, setDeleteChapterOpen] = useState(false);
  const [renameSection, setRenameSection] = useState<Subchapter | null>(null);
  const [deleteSection, setDeleteSection] = useState<Subchapter | null>(null);

  const refresh = useCallback(async () => {
    if (!bookId || !chapterId) return;
    try {
      const [b, subs] = await Promise.all([
        api.getBook(bookId),
        api.listSubchapters(chapterId),
      ]);
      setBook(b);
      const chs = await api.listChapters(bookId);
      setChapter(chs.find((c) => c.id === chapterId) ?? null);
      setSubchapters(subs);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    }
  }, [bookId, chapterId]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleAddSection = async () => {
    if (!chapterId) return;
    const title = newSectionTitle.trim() || "New section";
    setBusy("add");
    try {
      await api.addSubchapter(chapterId, title);
      setNewSectionTitle("");
      await refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  if (!book || !chapter) {
    return (
      <main className="page-content">
        <p className="muted">{error || "Loading…"}</p>
      </main>
    );
  }

  return (
    <>
      <header className="page-header">
        <div className="breadcrumb">
          <button type="button" onClick={() => navigate("/")}>
            Books
          </button>
          <span>/</span>
          <button type="button" onClick={() => navigate(`/book/${bookId}`)}>
            {book.title}
          </button>
          <span>/</span>
          <span>{chapter.title}</span>
        </div>
        <div className="page-title-row">
          <div>
            <h2>{chapter.title}</h2>
            {chapter.purpose ? (
              <p className="subtitle">{chapter.purpose}</p>
            ) : (
              <p className="subtitle muted-placeholder">No description yet — use Edit to add one</p>
            )}
          </div>
          <CardMenu
            items={[
              { label: "Edit chapter", onClick: () => setEditChapterOpen(true) },
              { label: "Delete chapter", danger: true, onClick: () => setDeleteChapterOpen(true) },
            ]}
          />
        </div>
      </header>
      <main className="page-content">
        {error && <p className="error-msg">{error}</p>}

        <div className="card" style={{ marginBottom: "1.25rem" }}>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label>Add a section</label>
            <div style={{ display: "flex", gap: "0.5rem" }}>
              <input
                className="input"
                value={newSectionTitle}
                onChange={(e) => setNewSectionTitle(e.target.value)}
                placeholder="Section title…"
              />
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy === "add"}
                onClick={handleAddSection}
              >
                Add
              </button>
            </div>
          </div>
        </div>

        {subchapters.length === 0 && (
          <div className="empty-state" style={{ marginBottom: "1.5rem" }}>
            <h3>No sections yet</h3>
            <p>Add your first section above to start writing in this chapter.</p>
          </div>
        )}

        <div className="card-grid">
          {subchapters.map((sub) => (
            <SectionCard
              key={sub.id}
              subchapter={sub}
              onClick={() => navigate(`/book/${bookId}/chapter/${chapterId}/sub/${sub.id}`)}
              onRename={() => setRenameSection(sub)}
              onDelete={() => setDeleteSection(sub)}
            />
          ))}
        </div>
      </main>

      {editChapterOpen && chapterId && (
        <EditChapterModal
          title="Edit chapter"
          initialTitle={chapter.title}
          initialDescription={chapter.purpose}
          busy={busy === "edit-chapter"}
          onCancel={() => setEditChapterOpen(false)}
          onSave={async (title, description) => {
            setBusy("edit-chapter");
            try {
              await api.renameChapter(chapterId, title, description);
              setEditChapterOpen(false);
              await refresh();
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {deleteChapterOpen && chapterId && bookId && (
        <ConfirmModal
          title="Delete chapter"
          message={`Delete "${chapter.title}" and all its sections and writing? This cannot be undone.`}
          busy={busy === "delete-chapter"}
          onCancel={() => setDeleteChapterOpen(false)}
          onConfirm={async () => {
            setBusy("delete-chapter");
            try {
              await api.deleteChapter(chapterId);
              navigate(`/book/${bookId}`);
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {renameSection && (
        <RenameModal
          title="Rename section"
          label="Section title"
          initialValue={renameSection.title}
          busy={busy === "rename-section"}
          onCancel={() => setRenameSection(null)}
          onSave={async (title) => {
            setBusy("rename-section");
            try {
              await api.renameSubchapter(renameSection.id, title);
              setRenameSection(null);
              await refresh();
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {deleteSection && (
        <ConfirmModal
          title="Delete section"
          message={`Delete "${deleteSection.title}" and all writing in it? This cannot be undone.`}
          busy={busy === "delete-section"}
          onCancel={() => setDeleteSection(null)}
          onConfirm={async () => {
            setBusy("delete-section");
            try {
              await api.deleteSubchapter(deleteSection.id);
              setDeleteSection(null);
              await refresh();
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}
    </>
  );
}
