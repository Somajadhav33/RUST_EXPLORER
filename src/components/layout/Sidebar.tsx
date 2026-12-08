const PLACES = ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos"];

export function Sidebar({
  home,
  onNavigate,
}: {
  home: string;
  onNavigate: (path: string) => void;
}) {
  if (!home) return <nav className="sidebar" aria-label="Places" />;
  return (
    <nav className="sidebar" aria-label="Places">
      <h2>Places</h2>
      <ul>
        <li>
          <button type="button" onClick={() => onNavigate(home)}>
            Home
          </button>
        </li>
        {PLACES.map((place) => (
          <li key={place}>
            <button type="button" onClick={() => onNavigate(`${home}/${place}`)}>
              {place}
            </button>
          </li>
        ))}
      </ul>
    </nav>
  );
}
