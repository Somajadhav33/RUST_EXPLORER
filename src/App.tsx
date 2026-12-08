import "./App.css";

function App() {
  return (
    <div className="shell">
      <header className="shell-header">
        <span className="brand">Rust Explorer</span>
        <span className="current-path">No folder loaded</span>
      </header>
      <div className="shell-body">
        <nav className="sidebar" aria-label="Places">
          <h2>Places</h2>
        </nav>
        <main className="content">
          <p className="placeholder">Directory listing coming in step 3.</p>
        </main>
      </div>
    </div>
  );
}

export default App;
