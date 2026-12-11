export function EmptyDirectory({ message = "This folder is empty." }: { message?: string }) {
  return <p className="status">{message}</p>;
}
