import { useCallback, useEffect, useState } from "react";
import { useNavigate, useParams } from "react-router-dom";
import { api } from "../api";
import { AskPanel } from "../components/AskPanel";
import { BookMapPanel } from "../components/BookMapPanel";
import { ChapterCard } from "../components/ChapterCard";
import { ConfirmModal } from "../components/ConfirmModal";
import { EditChapterModal } from "../components/EditChapterModal";
import { OrganizeProposalList } from "../components/OrganizeProposalList";
import { PageMenu } from "../components/PageMenu";
import { RenameModal } from "../components/RenameModal";
import type { Book, Chapter, OrganizeProposal } from "../types";

export function BookView() {
  const { bookId } = useParams<{ bookId: string }>();
  const navigate = useNavigate();
  const [book, setBook] = useState<Book | null>(null);
  const [chapters, setChapters] = useState<Chapter[]>([]);
  const [proposals, setProposals] = useState<OrganizeProposal[]>([]);
  const [showAsk, setShowAsk] = useState(false);
  const [showOrganize, setShowOrganize] = useState(false);
  const [busy, setBusy] = useState("");
  const [error, setError] = useState("");
  const [newChapterTitle, setNewChapterTitle] = useState("");
  const [newChapterDesc, setNewChapterDesc] = useState("");
  const [renameBookOpen, setRenameBookOpen] = useState(false);
  const [deleteBookOpen, setDeleteBookOpen] = useState(false);
  const [editChapter, setEditChapter] = useState<Chapter | null>(null);
  const [deleteChapter, setDeleteChapter] = useState<Chapter | null>(null);
  const [showMap, setShowMap] = useState(false);

  const refresh = useCallback(async () => {
    if (!bookId) return;
    try {
      const [b, ch, p] = await Promise.all([
        api.getBook(bookId),
        api.listChapters(bookId),
        api.listOrganizeProposals(bookId),
      ]);
      setBook(b);
      setChapters(ch);
      setProposals(p);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load");
    }
  }, [bookId]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const handleOrganize = async () => {
    if (!bookId) return;
    setBusy("organize");
    try {
      const res = await api.organizeBook(bookId);
      setProposals(res.proposals);
      setShowOrganize(true);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  const handleUpdateMemory = async () => {
    if (!bookId) return;
    setBusy("memory");
    try {
      const updated = await api.updateBookMemory(bookId);
      setBook(updated);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  const handleAddChapter = async () => {
    if (!bookId) return;
    const title = newChapterTitle.trim() || "New chapter";
    const purpose = newChapterDesc.trim();
    setBusy("add-chapter");
    try {
      await api.addChapter(bookId, title, purpose || undefined);
      setNewChapterTitle("");
      setNewChapterDesc("");
      await refresh();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed");
    } finally {
      setBusy("");
    }
  };

  if (!book) {
    return (
      <main className="page-content">
        <p className="muted">{error || "Loading…"}</p>
      </main>
    );
  }

  const progress =
    chapters.length > 0
      ? chapters.reduce((s, c) => s + c.progress_percent, 0) / chapters.length
      : 0;

  return (
    <>
      <header className="page-header">
        <div className="breadcrumb">
          <button type="button" onClick={() => navigate("/")}>
            Books
          </button>
          <span>/</span>
          <span>{book.title}</span>
        </div>
        <h2>{book.title}</h2>
        {book.summary && <p className="subtitle">{book.summary}</p>}
        <div className="btn-row header-actions" style={{ marginTop: "0.75rem" }}>
          <button type="button" className="btn btn-primary" onClick={() => setShowMap(true)}>
            Book map
          </button>
          <button type="button" className="btn" onClick={() => setShowAsk(true)}>
            Ask about this book
          </button>
          <button type="button" className="btn" onClick={() => navigate(`/book/${bookId}/dump`)}>
            Dump
          </button>
          <PageMenu
            items={[
              {
                label: "Planning chat",
                onClick: async () => {
                  if (!bookId) return;
                  setBusy("reopen");
                  try {
                    await api.reopenPlanning(bookId);
                    navigate(`/book/${bookId}/setup`);
                  } catch (e) {
                    setError(e instanceof Error ? e.message : "Failed");
                  } finally {
                    setBusy("");
                  }
                },
              },
              {
                label: busy === "organize" ? "Analyzing…" : "Organize from writing",
                onClick: handleOrganize,
              },
              { label: "Refresh memory", onClick: handleUpdateMemory },
              { label: "Rename book", onClick: () => setRenameBookOpen(true) },
              { label: "Delete book", danger: true, onClick: () => setDeleteBookOpen(true) },
            ]}
          />
        </div>
        <div className="progress-bar" style={{ marginTop: "0.75rem", maxWidth: 320 }}>
          <div className="progress-bar-fill" style={{ width: `${progress}%` }} />
        </div>
      </header>
      <main className="page-content">
        {error && <p className="error-msg">{error}</p>}

        <div className="card add-chapter-card">
          <div className="form-group">
            <label>Add a chapter</label>
            <input
              className="input"
              value={newChapterTitle}
              onChange={(e) => setNewChapterTitle(e.target.value)}
              placeholder="Chapter title…"
            />
          </div>
          <div className="form-group" style={{ marginBottom: "0.75rem" }}>
            <label>Short description</label>
            <input
              className="input"
              value={newChapterDesc}
              onChange={(e) => setNewChapterDesc(e.target.value)}
              placeholder="What this chapter covers — optional"
            />
          </div>
          <div className="add-chapter-footer">
            <p className="muted add-chapter-hint">
              Structure grows as you write. Edit any chapter later for title or description.
            </p>
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy === "add-chapter"}
              onClick={handleAddChapter}
            >
              Add chapter
            </button>
          </div>
        </div>

        <div className="chapter-list">
          {chapters.map((ch) => (
            <ChapterCard
              key={ch.id}
              chapter={ch}
              onClick={() => navigate(`/book/${bookId}/chapter/${ch.id}`)}
              onEdit={() => setEditChapter(ch)}
              onDelete={() => setDeleteChapter(ch)}
            />
          ))}
        </div>
      </main>

      <BookMapPanel
        book={book}
        chapters={chapters}
        open={showMap}
        onClose={() => setShowMap(false)}
        onOpenChapter={(chapterId) => navigate(`/book/${bookId}/chapter/${chapterId}`)}
      />

      {showAsk && bookId && (
        <AskPanel
          title="Ask about this book"
          onClose={() => setShowAsk(false)}
          onAsk={async (q) => {
            const res = await api.askAboutBook(bookId, q);
            return res.answer;
          }}
        />
      )}

      {renameBookOpen && bookId && (
        <RenameModal
          title="Rename book"
          label="Book title"
          initialValue={book.title}
          busy={busy === "rename-book"}
          onCancel={() => setRenameBookOpen(false)}
          onSave={async (title) => {
            setBusy("rename-book");
            try {
              const updated = await api.renameBook(bookId, title);
              setBook(updated);
              setRenameBookOpen(false);
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {deleteBookOpen && bookId && (
        <ConfirmModal
          title="Delete book"
          message={`Delete "${book.title}" and all its chapters, sections, and writing? This cannot be undone.`}
          busy={busy === "delete-book"}
          onCancel={() => setDeleteBookOpen(false)}
          onConfirm={async () => {
            setBusy("delete-book");
            try {
              await api.deleteBook(bookId);
              navigate("/");
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {editChapter && (
        <EditChapterModal
          title="Edit chapter"
          initialTitle={editChapter.title}
          initialDescription={editChapter.purpose}
          busy={busy === "edit-chapter"}
          onCancel={() => setEditChapter(null)}
          onSave={async (title, description) => {
            setBusy("edit-chapter");
            try {
              await api.renameChapter(editChapter.id, title, description);
              setEditChapter(null);
              await refresh();
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {deleteChapter && (
        <ConfirmModal
          title="Delete chapter"
          message={`Delete "${deleteChapter.title}" and all its sections and writing? This cannot be undone.`}
          busy={busy === "delete-chapter"}
          onCancel={() => setDeleteChapter(null)}
          onConfirm={async () => {
            setBusy("delete-chapter");
            try {
              await api.deleteChapter(deleteChapter.id);
              setDeleteChapter(null);
              await refresh();
            } catch (e) {
              setError(e instanceof Error ? e.message : "Failed");
            } finally {
              setBusy("");
            }
          }}
        />
      )}

      {showOrganize && (
        <div className="modal-overlay" onClick={() => setShowOrganize(false)}>
          <div className="modal" style={{ maxWidth: 640 }} onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">
              <h3>Organize proposals</h3>
              <button type="button" className="btn" onClick={() => setShowOrganize(false)}>
                Close
              </button>
            </div>
            <div className="modal-body">
              <OrganizeProposalList
                proposals={proposals}
                busy={busy}
                onAccept={async (id) => {
                  setBusy(id);
                  try {
                    await api.acceptOrganizeProposal(id);
                    await refresh();
                    const p = await api.listOrganizeProposals(bookId!);
                    setProposals(p);
                  } finally {
                    setBusy("");
                  }
                }}
                onReject={async (id) => {
                  setBusy(id);
                  try {
                    await api.rejectOrganizeProposal(id);
                    const p = await api.listOrganizeProposals(bookId!);
                    setProposals(p);
                  } finally {
                    setBusy("");
                  }
                }}
              />
            </div>
          </div>
        </div>
      )}
    </>
  );
}
