import { useEffect, useRef, useState } from "react";
import type { CardMenuItem } from "./CardMenu";

interface Props {
  label?: string;
  items: CardMenuItem[];
}

export function PageMenu({ label = "More", items }: Props) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("mousedown", close);
    return () => document.removeEventListener("mousedown", close);
  }, [open]);

  return (
    <div className="page-menu" ref={rootRef}>
      <button type="button" className="btn" onClick={() => setOpen((v) => !v)}>
        {label}
      </button>
      {open && (
        <div className="page-menu-panel" role="menu">
          {items.map((item) => (
            <button
              key={item.label}
              type="button"
              role="menuitem"
              className={item.danger ? "danger" : undefined}
              onClick={() => {
                setOpen(false);
                item.onClick();
              }}
            >
              {item.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
