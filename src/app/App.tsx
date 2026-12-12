
import "./App.css";

import { useSelectionRequest } from "../features/selection";
import { tauriCommands } from "../services/tauri";

function App() {
  const selection = useSelectionRequest();

  return (
    <main className="app">
      <header className="app-header">
        <h1>Freeze</h1>
        <span>Screenshot utility</span>
      </header>

      <section className="app-content">
        <h2>Capture</h2>
        <p>Selection state: {selection.state}</p>

        <button
          type="button"
          onClick={() => {
            void tauriCommands.capture().catch((error) => {
              console.error("Capture failed: ", error);
            });
          }
          }
        >
          Start Capture
        </button>
      </section>
    </main>
  );
}

export default App;
