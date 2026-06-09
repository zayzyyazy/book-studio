import type { Book, BookCardSummary, BookSetupStatus } from "../types";

export function isSetupComplete(status: BookSetupStatus | string): boolean {
  return status === "ready";
}

export function bookPath(id: string, setupStatus: BookSetupStatus | string): string {
  return isSetupComplete(setupStatus) ? `/book/${id}` : `/book/${id}/setup`;
}

export function bookPathFromCard(book: BookCardSummary): string {
  return bookPath(book.id, book.setup_status);
}

export function bookPathFromBook(book: Book): string {
  return bookPath(book.id, book.setup_status);
}
