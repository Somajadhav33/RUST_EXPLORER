import type { Feedback } from "../hooks/useFileOperations";

export function Toolbar({
  canCopy,
  canPaste,
  disabled,
  feedback,
  onCopy,
  onPaste,
}: {
  canCopy: boolean;
  canPaste: boolean;
  disabled: boolean;
  feedback: Feedback | null;
  onCopy: () => void;
  onPaste: () => void;
}) {
  return (
    <div className="toolbar">
      <button type="button" disabled={disabled || !canCopy} onClick={onCopy}>
        Copy
      </button>
      <button type="button" disabled={disabled || !canPaste} onClick={onPaste}>
        Paste
      </button>
      {feedback && (
        <span className={`feedback ${feedback.kind}`} role="status">
          {feedback.text}
        </span>
      )}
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
      <button type="button" onClick={onKeepBoth}>
        Keep both
      </button>
      <button type="button" onClick={onCancel}>
        Cancel
      </button>
    </div>
  );
}
