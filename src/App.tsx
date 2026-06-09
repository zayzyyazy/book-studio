import { BrowserRouter, Navigate, Route, Routes } from "react-router-dom";
import { BookSetupGuard } from "./components/BookSetupGuard";
import { AppShell } from "./components/layout/AppShell";
import { BookSetupPage } from "./pages/BookSetupPage";
import { BookView } from "./pages/BookView";
import { ChapterView } from "./pages/ChapterView";
import { Dashboard } from "./pages/Dashboard";
import { DumpPage } from "./pages/DumpPage";
import { Settings } from "./pages/Settings";
import { SubchapterWrite } from "./pages/SubchapterWrite";
import { TodayPage } from "./pages/TodayPage";
import "./styles/studio.css";

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route element={<AppShell />}>
          <Route path="/" element={<Dashboard />} />
          <Route path="/today" element={<TodayPage />} />
          <Route path="/settings" element={<Settings />} />
          <Route path="/book/:bookId/setup" element={<BookSetupPage />} />
          <Route
            path="/book/:bookId"
            element={
              <BookSetupGuard>
                <BookView />
              </BookSetupGuard>
            }
          />
          <Route
            path="/book/:bookId/dump"
            element={
              <BookSetupGuard>
                <DumpPage />
              </BookSetupGuard>
            }
          />
          <Route
            path="/book/:bookId/chapter/:chapterId"
            element={
              <BookSetupGuard>
                <ChapterView />
              </BookSetupGuard>
            }
          />
          <Route
            path="/book/:bookId/chapter/:chapterId/sub/:subId"
            element={
              <BookSetupGuard>
                <SubchapterWrite />
              </BookSetupGuard>
            }
          />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </BrowserRouter>
  );
}
