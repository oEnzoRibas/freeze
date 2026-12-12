
import { useCallback, useEffect, useState } from "react";

import "./App.css";

import { getCurrentWindow } from "@tauri-apps/api/window";

import { tauriCommands } from "../services/tauri";
import { SelectionOverlay } from "../features/selection/components/SelectionOverlay";

import type { CaptureTarget } from "../shared/types/capture-target";
import type { ScreenInfo } from "../shared/types/screen-info";
import type { WindowInfo } from "../shared/types/window-info";

type CaptureMode = "screen" | "region" | "window";

function MainWindow() {
  const [mode, setMode] = useState<CaptureMode>("screen");

  const [screens, setScreens] = useState<ScreenInfo[]>([]);
  const [windows, setWindows] = useState<WindowInfo[]>([]);

  const [selectedScreenId, setSelectedScreenId] =
    useState<number | null>(null);

  const [selectedWindowId, setSelectedWindowId] =
    useState<number | null>(null);

  const [isLoadingScreens, setIsLoadingScreens] = useState(true);
  const [isLoadingWindows, setIsLoadingWindows] = useState(true);
  const [isCapturing, setIsCapturing] = useState(false);

  const [imageUrl, setImageUrl] = useState<string | null>(null);
  const [captureError, setCaptureError] = useState<string | null>(null);

  const [screenError, setScreenError] = useState<string | null>(null);
  const [windowError, setWindowError] = useState<string | null>(null);

  const loadScreens = useCallback(async () => {
    setIsLoadingScreens(true);
    setScreenError(null);

    try {
      const availableScreens =
        await tauriCommands.getAvailableScreens();

      setScreens(availableScreens);

      setSelectedScreenId((current) => {
        if (
          current !== null &&
          availableScreens.some((screen) => screen.id === current)
        ) {
          return current;
        }

        return availableScreens[0]?.id ?? null;
      });
    } catch (error) {
      console.error("[Capture] Failed to load screens:", error);
      setScreenError(String(error));
    } finally {
      setIsLoadingScreens(false);
    }
  }, []);

  const loadWindows = useCallback(async () => {
    setIsLoadingWindows(true);
    setWindowError(null);

    try {
      const availableWindows =
        await tauriCommands.getAvailableWindows();

      setWindows(availableWindows);

      setSelectedWindowId((current) => {
        if (
          current !== null &&
          availableWindows.some((window) => window.id === current)
        ) {
          return current;
        }

        return availableWindows[0]?.id ?? null;
      });
    } catch (error) {
      console.error("[Capture] Failed to load windows:", error);
      setWindowError(String(error));
    } finally {
      setIsLoadingWindows(false);
    }
  }, []);

  useEffect(() => {
    void loadScreens();
    void loadWindows();
  }, [loadScreens, loadWindows]);

  useEffect(() => {
    if (!imageUrl) return;

    return () => {
      URL.revokeObjectURL(imageUrl);
    };
  }, [imageUrl]);

  async function handleCapture() {
    if (isCapturing) return;

    let target: CaptureTarget;

    if (mode === "screen") {
      if (selectedScreenId === null) return;

      target = {
        Screen: selectedScreenId,
      };
    } else if (mode === "window") {
      if (selectedWindowId === null) return;

      target = {
        Window: selectedWindowId,
      };
    } else {
      setCaptureError(
        "Region capture is not implemented yet.",
      );
      return;
    }

    setIsCapturing(true);
    setCaptureError(null);

    try {
      console.log("[Capture] Target:", target);

      const bytes = await tauriCommands.capture(target);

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

  const captureDisabled =
    isCapturing ||
    (mode === "screen" && selectedScreenId === null) ||
    (mode === "window" && selectedWindowId === null) ||
    mode === "region";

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
          <div className="target-selector">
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
                isLoadingScreens || screens.length === 0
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
                    Screen {screen.id + 1} —{" "}
                    {screen.width} × {screen.height}
                  </option>
                ))}
            </select>

            {screenError && (
              <p className="capture-error" role="alert">
                {screenError}
              </p>
            )}
          </div>
        )}

        {mode === "window" && (
          <div className="target-selector">
            <label htmlFor="window-select">
              Select window
            </label>

            <div className="selector-controls">
              <select
                id="window-select"
                value={selectedWindowId ?? ""}
                onChange={(event) => {
                  setSelectedWindowId(
                    event.target.value === ""
                      ? null
                      : Number(event.target.value),
                  );
                }}
                disabled={
                  isLoadingWindows ||
                  windows.length === 0
                }
              >
                {isLoadingWindows && (
                  <option value="">
                    Loading windows...
                  </option>
                )}

                {!isLoadingWindows &&
                  windows.length === 0 && (
                    <option value="">
                      No available windows
                    </option>
                  )}

                {windows.map((window) => (
                  <option
                    key={window.id}
                    value={window.id}
                  >
                    {window.title} —{" "}
                    {window.width} × {window.height}
                  </option>
                ))}
              </select>

              <button
                type="button"
                className="refresh-button"
                onClick={() => void loadWindows()}
                disabled={isLoadingWindows}
              >
                {isLoadingWindows ? "..." : "Refresh"}
              </button>
            </div>

            {windowError && (
              <p className="capture-error" role="alert">
                {windowError}
              </p>
            )}
          </div>
        )}

        {mode === "region" && (
          <p className="capture-hint">
            Region capture is not implemented yet.
          </p>
        )}

        <button
          type="button"
          onClick={() => void handleCapture()}
          disabled={captureDisabled}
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
              alt="Captured image"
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
