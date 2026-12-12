
import { useEffect, useState } from "react";

import "./App.css";

import { tauriCommands } from "../services/tauri";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SelectionOverlay } from "../features/selection/components/SelectionOverlay";

type CaptureMode = "screen" | "region" | "window";

function MainWindow() {
  const [mode, setMode] = useState<CaptureMode>("screen");
  const [isCapturing, setIsCapturing] = useState(false);
  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [captureError, setCaptureError] = useState<string | null>(null);

  useEffect(() => {
    return () => {
      if (imageUrl) {
        URL.revokeObjectURL(imageUrl);
      }
    };
  }, [imageUrl]);

  async function handleCapture() {
    if (isCapturing || mode !== "screen") {
      return;
    }

    setIsCapturing(true);
    setCaptureError(null);

    try {
      console.log("[Capture] Capturing screen 0...");

      const bytes = await tauriCommands.capture({
        Screen: 0,
      });

      const blob = new Blob([bytes], {
        type: "image/png",
      });

      const url = URL.createObjectURL(blob);

      setImageUrl(url);

      console.log("[Capture] Image received successfully.");
    } catch (error) {
      console.error("[Capture] Failed:", error);
      setCaptureError(String(error));
    } finally {
      setIsCapturing(false);
    }
  }

  return (
    <main className="app">
      <header className="app-header">
        <h1>Freeze</h1>
        <span>Screenshot tool</span>
      </header>

      <section className="app-content">
        <h2>Capture</h2>

        <div className="capture-modes">
          <button
            type="button"
            className={`capture-mode ${mode === "screen" ? "active" : ""}`}
            onClick={() => setMode("screen")}
          >
            <strong>Screen</strong>
            <span>Capture entire screen</span>
          </button>

          <button
            type="button"
            className={`capture-mode ${mode === "region" ? "active" : ""}`}
            onClick={() => setMode("region")}
          >
            <strong>Region</strong>
            <span>Select an area</span>
          </button>

          <button
            type="button"
            className={`capture-mode ${mode === "window" ? "active" : ""}`}
            onClick={() => setMode("window")}
          >
            <strong>Window</strong>
            <span>Capture a window</span>
          </button>
        </div>

        {mode === "region" && (
          <p className="capture-hint">
            Region capture is not implemented yet.
          </p>
        )}

        {mode === "window" && (
          <p className="capture-hint">
            Window capture is not implemented yet.
          </p>
        )}

        <button
          type="button"
          onClick={handleCapture}
          disabled={isCapturing || mode !== "screen"}
        >
          {isCapturing ? "Capturing..." : "Start Capture"}
        </button>

        {captureError && (
          <p className="capture-error" role="alert">
            Capture failed: {captureError}
          </p>
        )}

        {imageUrl && (
          <section className="capture-preview">
            <h2>Capture Preview</h2>

            <img
              src={imageUrl}
              alt="Captured screen"
            />
          </section>
        )}
      </section>
    </main>
  );
}

function App() {
  const windowLabel = getCurrentWindow().label;

  console.log("Current window:", windowLabel);

  if (windowLabel === "selection") {
    return <SelectionOverlay />;
  }

  return <MainWindow />;
}

export default App;
