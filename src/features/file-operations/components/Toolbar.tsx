import type { Clipboard, Feedback } from "../hooks/useFileOperations";

export function Toolbar({
  canCopy,
  canPaste,
  canRename,
  disabled,
  busy,
  renaming,
  feedback,
  clipboard,
  searchQuery,
  onSearch,
  onCopy,
  onCut,
  onPaste,
  onRename,
  onDelete,
}: {
  canCopy: boolean;
  canPaste: boolean;
  canRename: boolean;
  disabled: boolean;
  busy: boolean;
  renaming: boolean;
  feedback: Feedback | null;
  clipboard: Clipboard | null;
  searchQuery: string;
  onSearch: (query: string) => void;
  onCopy: () => void;
  onCut: () => void;
  onPaste: () => void;
  onRename: () => void;
  onDelete: () => void;
}) {
  return (
    <div className="toolbar">
      <button type="button" className="btn" disabled={disabled || !canCopy} onClick={onCopy}>
        Copy
      </button>
      <button type="button" className="btn" disabled={disabled || !canCopy} onClick={onCut}>
        Cut
      </button>
      <button type="button" className="btn" disabled={disabled || !canPaste} onClick={onPaste}>
        Paste
      </button>
      <span className="toolbar-sep" aria-hidden="true" />
      <button
        type="button"
        className="btn"
        disabled={disabled || renaming || !canRename}
        onClick={onRename}
      >
        Rename
      </button>
      <button
        type="button"
        className="btn btn-danger"
        disabled={disabled || !canCopy}
        onClick={onDelete}
      >
        Delete
      </button>
      {clipboard && (
        <span className={`clipboard-indicator ${clipboard.mode}`} role="status">
          {clipboard.mode === "cut" ? "Cut" : "Copied"}: {clipboard.paths.length} item(s)
        </span>
      )}
      {busy && !feedback && (
        <span className="feedback" role="status">
          Working…
        </span>
      )}
      {feedback && (
        <span className={`feedback ${feedback.kind}`} role="status">
          {feedback.text}
        </span>
      )}
      <div className="search-box">
        <input
          type="text"
          placeholder="Search…"
          aria-label="Search files"
          className={searchQuery ? "has-query" : undefined}
          value={searchQuery}
          onChange={(e) => onSearch(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape") onSearch("");
          }}
        />
        {searchQuery && (
          <button type="button" aria-label="Clear search" onClick={() => onSearch("")}>
            ×
          </button>
        )}
      </div>
    </div>
  );
}

export function ConflictBar({
  names,
  onKeepBoth,
  onCancel,
}: {
  names: string[];
  onKeepBoth: () => void;
  onCancel: () => void;
}) {
  const shown = names.slice(0, 5).join(", ");
  const more = names.length > 5 ? ` and ${names.length - 5} more` : "";
  return (
    <div className="confirm-bar" role="alert">
      <span>
        Already exists: {shown}
        {more}. Nothing was overwritten.
      </span>
      <button type="button" className="btn btn-primary" onClick={onKeepBoth}>
        Keep both
      </button>
      <button type="button" className="btn" onClick={onCancel}>
        Cancel
      </button>
    </div>
  );
}

export function DeleteBar({
  count,
  onConfirm,
  onCancel,
}: {
  count: number;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  return (
    <div className="confirm-bar danger" role="alert">
      <span>
        Delete {count} item(s)? This may be permanent — there is no trash
        backup.
      </span>
      <button type="button" className="btn btn-danger" onClick={onConfirm}>
        Delete
      </button>
      <button type="button" className="btn" onClick={onCancel}>
        Cancel
      </button>
    </div>
  );
}
