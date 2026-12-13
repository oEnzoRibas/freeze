
import { useEffect, useRef, useState } from "react";
import type { PointerEvent } from "react";

import { getCurrentWindow } from "@tauri-apps/api/window";

import { useSelectionRequest } from "../hooks/useSelectionRequest";

import "./SelectionOverlay.css";

interface Point {
    x: number;
    y: number;
}

export function SelectionOverlay() {
    const selection = useSelectionRequest();
    const selectionWindow = getCurrentWindow();

    const [start, setStart] = useState<Point | null>(null);
    const [current, setCurrent] = useState<Point | null>(null);
    const [debug, setDebug] = useState("Overlay montada");

    const cancelInProgress = useRef(false);

    function getPoint(event: PointerEvent<HTMLElement>): Point {
        const bounds = event.currentTarget.getBoundingClientRect();

        return {
            x: event.clientX - bounds.left,
            y: event.clientY - bounds.top,
        };
    }

    function handlePointerDown(event: PointerEvent<HTMLElement>) {
        if (event.button !== 0) return;

        event.preventDefault();
        event.currentTarget.setPointerCapture(event.pointerId);

        const point = getPoint(event);

        setStart(point);
        setCurrent(point);
        setDebug("Drawing | Pointer Down");
    }

    function handlePointerMove(event: PointerEvent<HTMLElement>) {
        if (!start) return;

        setCurrent(getPoint(event));
        setDebug("Drawing | Pointer Move");
    }

    async function handlePointerUp(event: PointerEvent<HTMLElement>) {
        if (!start) return;

        const end = getPoint(event);

        const localRectangle = {
            x: Math.min(start.x, end.x),
            y: Math.min(start.y, end.y),
            width: Math.abs(end.x - start.x),
            height: Math.abs(end.y - start.y),
        };

        setStart(null);
        setCurrent(null);

        if (
            localRectangle.width < 1 ||
            localRectangle.height < 1
        ) {
            setDebug("Selection ignored | Area too small");
            return;
        }

        try {
            setDebug("Calculating physical coordinates...");

            const [position, scaleFactor] = await Promise.all([
                selectionWindow.innerPosition(),
                selectionWindow.scaleFactor(),
            ]);

            const target = {
                x: position.x + localRectangle.x * scaleFactor,
                y: position.y + localRectangle.y * scaleFactor,
                width: localRectangle.width * scaleFactor,
                height: localRectangle.height * scaleFactor,
            };

            console.log("[Selection] Physical target:", target);

            setDebug("Sending selection to Rust...");

            await selection.complete({ Region: target });

            setDebug("Selection completed");
        } catch (error) {
            console.error(
                "[Selection] Failed to complete selection:",
                error,
            );

            setDebug(`Selection failed: ${String(error)}`);
        }
    }

    useEffect(() => {
        function handleKeyDown(event: KeyboardEvent) {
            if (
                event.key !== "Escape" ||
                event.repeat ||
                cancelInProgress.current
            ) {
                return;
            }

            event.preventDefault();
            event.stopPropagation();

            cancelInProgress.current = true;

            setStart(null);
            setCurrent(null);
            setDebug("Cancelling selection...");

            void selection.cancel()
                .then(() => {
                    setDebug("Selection cancelled");
                })
                .catch((error) => {
                    console.error(
                        "[Selection] Cancellation failed:",
                        error,
                    );

                    setDebug(`Cancellation failed: ${String(error)}`);
                })
                .finally(() => {
                    cancelInProgress.current = false;
                });
        }

        window.addEventListener("keydown", handleKeyDown, true);

        return () => {
            window.removeEventListener("keydown", handleKeyDown, true);
        };
    }, [selection.cancel]);

    const rectangle =
        start && current
            ? {
                left: Math.min(start.x, current.x),
                top: Math.min(start.y, current.y),
                width: Math.abs(current.x - start.x),
                height: Math.abs(current.y - start.y),
            }
            : null;

    return (
        <main
            className="selection-overlay"
            onPointerDown={handlePointerDown}
            onPointerMove={handlePointerMove}
            onPointerUp={handlePointerUp}
            onPointerCancel={() => {
                setStart(null);
                setCurrent(null);
                setDebug("Pointer Cancel");
            }}
        >
            <div
                style={{
                    position: "absolute",
                    top: 10,
                    left: 10,
                    zIndex: 9999,
                    color: "white",
                    background: "rgba(0, 0, 0, 0.85)",
                    padding: 10,
                    borderRadius: 6,
                    fontFamily: "monospace",
                    fontSize: 12,
                    pointerEvents: "none",
                }}
            >
                <div>State: {selection.state}</div>
                <div>Debug: {debug}</div>

                <div>
                    Start: {start ? `${start.x}, ${start.y}` : "null"}
                </div>

                <div>
                    Current: {current ? `${current.x}, ${current.y}` : "null"}
                </div>
            </div>

            {rectangle && (
                <div
                    style={{
                        position: "absolute",
                        left: rectangle.left,
                        top: rectangle.top,
                        width: rectangle.width,
                        height: rectangle.height,
                        boxSizing: "border-box",
                        border: "2px solid #ffffff",
                        backgroundColor: "rgba(80, 140, 255, 0.30)",
                        zIndex: 10,
                        pointerEvents: "none",
                    }}
                />
            )}
        </main>
    );
}
