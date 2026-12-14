export function EmptyDirectory({ message = "This folder is empty." }: { message?: string }) {
  return (
    <p className="empty-state" role="status">
      {message}
    </p>
  );
}
