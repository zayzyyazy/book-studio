import { type ReactNode, useEffect, useState } from "react";
import { Navigate, useParams } from "react-router-dom";
import { api } from "../api";
import { isSetupComplete } from "../utils/bookRoutes";

interface Props {
  children: ReactNode;
}

export function BookSetupGuard({ children }: Props) {
  const { bookId } = useParams<{ bookId: string }>();
  const [status, setStatus] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!bookId) {
      setLoading(false);
      return;
    }
    api
      .getBook(bookId)
      .then((b) => setStatus(b.setup_status))
      .catch(() => setStatus(null))
      .finally(() => setLoading(false));
  }, [bookId]);

  if (loading) {
    return (
      <main className="page-content">
        <p className="muted">Loading…</p>
      </main>
    );
  }

  if (bookId && status && !isSetupComplete(status)) {
    return <Navigate to={`/book/${bookId}/setup`} replace />;
  }

  return <>{children}</>;
}
