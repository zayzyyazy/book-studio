import { Outlet, useLocation, useNavigate } from "react-router-dom";

const NAV = [
  { path: "/", label: "Books" },
  { path: "/today", label: "Today" },
  { path: "/settings", label: "Settings" },
];

export function AppShell() {
  const location = useLocation();
  const navigate = useNavigate();

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="sidebar-brand">
          <h1>Book Studio</h1>
          <p>Your private writing room</p>
        </div>
        <nav className="sidebar-nav">
          {NAV.map((item) => (
            <button
              key={item.path}
              type="button"
              className={`nav-item ${location.pathname === item.path ? "active" : ""}`}
              onClick={() => navigate(item.path)}
            >
              {item.label}
            </button>
          ))}
        </nav>
      </aside>
      <div className="main-area">
        <Outlet />
      </div>
    </div>
  );
}
