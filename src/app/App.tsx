
import { useEffect, useState } from "react";

import "./App.css";

import { tauriCommands } from "../services/tauri";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { SelectionOverlay } from "../features/selection/components/SelectionOverlay";
import type { ScreenInfo } from "../shared/types/screen-info";

type CaptureMode = "screen" | "region" | "window";

function MainWindow() {
  const [mode, setMode] = useState<CaptureMode>("screen");

  const [screens, setScreens] = useState<ScreenInfo[]>([]);
  const [selectedScreenId, setSelectedScreenId] = useState<number | null>(null);

  const [isLoadingScreens, setIsLoadingScreens] = useState(true);
  const [isCapturing, setIsCapturing] = useState(false);

  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [screenError, setScreenError] = useState<string | null>(null);
  const [captureError, setCaptureError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;

    async function loadScreens() {
      try {
        const availableScreens =
          await tauriCommands.getAvailableScreens();

        if (!active) return;

        setScreens(availableScreens);

        if (availableScreens.length > 0) {
          setSelectedScreenId(availableScreens[0].id);
        } else {
          setScreenError("No monitors were detected.");
        }
      } catch (error) {
        if (!active) return;

        console.error("[Capture] Failed to load screens:", error);
        setScreenError(String(error));
      } finally {
        if (active) {
          setIsLoadingScreens(false);
        }
      }
    }

    void loadScreens();

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    if (!imageUrl) return;

    return () => {
      URL.revokeObjectURL(imageUrl);
    };
  }, [imageUrl]);

  async function handleCapture() {
    if (
      isCapturing ||
      mode !== "screen" ||
      selectedScreenId === null
    ) {
      return;
    }

    setIsCapturing(true);
    setCaptureError(null);

    try {
      console.log(
        `[Capture] Capturing screen ${selectedScreenId}...`,
      );

      const bytes = await tauriCommands.capture({
        Screen: selectedScreenId,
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

  const selectedScreen = screens.find(
    (screen) => screen.id === selectedScreenId,
  );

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
            className={`capture-mode ${mode === "screen" ? "active" : ""
              }`}
            onClick={() => setMode("screen")}
          >
            <strong>Screen</strong>
            <span>Capture entire screen</span>
          </button>

          <button
            type="button"
            className={`capture-mode ${mode === "region" ? "active" : ""
              }`}
            onClick={() => setMode("region")}
          >
            <strong>Region</strong>
            <span>Select an area</span>
          </button>

          <button
            type="button"
            className={`capture-mode ${mode === "window" ? "active" : ""
              }`}
            onClick={() => setMode("window")}
          >
            <strong>Window</strong>
            <span>Capture a window</span>
          </button>
        </div>

        {mode === "screen" && (
          <div className="screen-selector">
            <label htmlFor="screen-select">
              Select monitor
            </label>

            <select
              id="screen-select"
              value={selectedScreenId ?? ""}
              onChange={(event) => {
                setSelectedScreenId(
                  event.target.value === ""
                    ? null
                    : Number(event.target.value),
                );
              }}
              disabled={
                isLoadingScreens ||
                screens.length === 0
              }
            >
              {isLoadingScreens && (
                <option value="">
                  Loading monitors...
                </option>
              )}

              {!isLoadingScreens &&
                screens.map((screen) => (
                  <option
                    key={screen.id}
                    value={screen.id}
                  >
                    Screen {screen.id + 1}
                    {" — "}
                    {screen.width} × {screen.height}
                    {" — "}
                    ({screen.x}, {screen.y})
                  </option>
                ))}
            </select>

            {selectedScreen && (
              <span className="screen-details">
                Resolution: {selectedScreen.width} ×{" "}
                {selectedScreen.height} px
              </span>
            )}

            {screenError && (
              <p className="capture-error" role="alert">
                {screenError}
              </p>
            )}
          </div>
        )}

        {mode === "region" && (
          <p className="capture-hint">
            Region capture is not implemented in the Windows adapter yet.
          </p>
        )}

        {mode === "window" && (
          <p className="capture-hint">
            Window capture is not implemented in the Windows adapter yet.
          </p>
        )}

        <button
          type="button"
          onClick={handleCapture}
          disabled={
            isCapturing ||
            mode !== "screen" ||
            selectedScreenId === null
          }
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
