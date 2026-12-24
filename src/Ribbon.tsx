import { ReactNode, useState } from "react";
import Icon from "./Icon";
import { fromLocalInput, laterChoices, toLocalInput } from "./later";

export type RibbonTab = "home" | "folder" | "view";

/** Office-style ribbon: tab names on top, grouped labelled buttons below (the window controls sit in the tab strip above). */
export function Ribbon({ tabs, children, active, onTab }: {
  tabs: { id: RibbonTab; label: string }[];
  active: RibbonTab;
  onTab: (t: RibbonTab) => void;
  children: ReactNode;
}) {
  return (
    <header className="ribbon">
      <div className="ribbon-tabs" data-tauri-drag-region>
        {tabs.map((t) => (
          <button key={t.id} className={`rtab ${active === t.id ? "on" : ""}`} onClick={() => onTab(t.id)}>{t.label}</button>
        ))}
        <div className="ribbon-spacer" data-tauri-drag-region />
      </div>
      <div className="ribbon-body">{children}</div>
    </header>
  );
}

export function Group({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="rgroup">
      <div className="rgroup-items">{children}</div>
      <div className="rgroup-label">{label}</div>
    </div>
  );
}

/** Large button: icon above label. */
export function Big({ icon, label, onClick, disabled, title, accent }: { icon: string; label: string; onClick: () => void; disabled?: boolean; title?: string; accent?: boolean }) {
  return (
    <button className={`rbig ${accent ? "accent" : ""}`} onClick={onClick} disabled={disabled} title={title ?? label}>
      <span className="rbig-ico"><Icon name={icon} size={22} /></span>
      <span>{label}</span>
    </button>
  );
}

/** Small button: icon beside label, stacked in a column. */
export function Small({ icon, label, onClick, disabled, title, on }: { icon: string; label: string; onClick: () => void; disabled?: boolean; title?: string; on?: boolean }) {
  return (
    <button className={`rsmall ${on ? "on" : ""}`} onClick={onClick} disabled={disabled} title={title ?? label}>
      <Icon name={icon} size={15} /><span>{label}</span>
    </button>
  );
}

export function Stack({ children }: { children: ReactNode }) {
  return <div className="rstack">{children}</div>;
}

/** Big button with a drop-down menu of choices. */
export function BigMenu({ icon, label, disabled, items }: { icon: string; label: string; disabled?: boolean; items: { label: string; onClick: () => void; indent?: number; icon?: React.ReactNode }[] }) {
  const [open, setOpen] = useState(false);
  return (
    <span className="rmenu-wrap" onMouseLeave={() => setOpen(false)}>
      <button className="rbig" disabled={disabled} onClick={() => setOpen(!open)} title={label}>
        <span className="rbig-ico"><Icon name={icon} size={22} /></span>
        <span>{label} ▾</span>
      </button>
      {open && !disabled && (
        <div className="menu rmenu">
          {items.length === 0 && <div className="muted">No folders</div>}
          {items.map((it, i) => (
            <div key={i} className={it.icon ? "with-tile" : undefined} style={{ paddingLeft: 10 + (it.indent ?? 0) * 14 }} onClick={() => { setOpen(false); it.onClick(); }}>{it.icon}{it.label}</div>
          ))}
        </div>
      )}
    </span>
  );
}

/** Small sheet asking for a date and time in the future (Unix seconds). */
export function TimePrompt({ title, confirm, onCancel, onSubmit }: { title: string; confirm: string; onCancel: () => void; onSubmit: (at: number) => void }) {
  const [v, setV] = useState(() => toLocalInput(laterChoices()[0].at));
  const at = fromLocalInput(v);
  const past = at !== null && at <= Date.now() / 1000;
  const go = () => { if (at !== null && !past) onSubmit(at); };
  return (
    <div className="sheet-backdrop" onClick={onCancel}>
      <div className="sheet promptsheet" onClick={(e) => e.stopPropagation()}>
        <div className="form">
          <b style={{ fontSize: 15 }}>{title}</b>
          <input type="datetime-local" autoFocus value={v} onChange={(e) => setV(e.target.value)} aria-label="Date and time"
            onKeyDown={(e) => { if (e.key === "Enter") go(); if (e.key === "Escape") onCancel(); }} />
          {past && <div className="error">Choose a time in the future.</div>}
          <div className="prompt-actions">
            <button onClick={onCancel}>Cancel</button>
            <button className="primary" disabled={at === null || past} onClick={go}>{confirm}</button>
          </div>
        </div>
      </div>
    </div>
  );
}

/** Small sheet asking for a single text value (folder names etc.), optionally with an account to put it in. */
export function NamePrompt({ title, initial, confirm, onCancel, onSubmit, accounts, defaultAccount, placeholder = "Folder name" }: {
  title: string; initial?: string; confirm: string; onCancel: () => void; onSubmit: (v: string, account?: string) => void; placeholder?: string;
  accounts?: { email: string; display_name: string }[]; defaultAccount?: string;
}) {
  const [v, setV] = useState(initial ?? "");
  const [acct, setAcct] = useState(defaultAccount ?? accounts?.[0]?.email ?? "");
  const go = () => v.trim() && onSubmit(v.trim(), accounts ? acct : undefined);
  return (
    <div className="sheet-backdrop" onClick={onCancel}>
      <div className="sheet promptsheet" onClick={(e) => e.stopPropagation()}>
        <div className="form">
          <b style={{ fontSize: 15 }}>{title}</b>
          {accounts && (
            <label>Create in account
              <select value={acct} onChange={(e) => setAcct(e.target.value)}>
                {accounts.map((a) => <option key={a.email} value={a.email}>{a.display_name} ({a.email})</option>)}
              </select>
            </label>
          )}
          <input autoFocus value={v} onChange={(e) => setV(e.target.value)} placeholder={placeholder}
            onKeyDown={(e) => { if (e.key === "Enter") go(); if (e.key === "Escape") onCancel(); }} />
          <div className="prompt-actions">
            <button onClick={onCancel}>Cancel</button>
            <button className="primary" disabled={!v.trim()} onClick={go}>{confirm}</button>
          </div>
        </div>
      </div>
    </div>
  );
}
