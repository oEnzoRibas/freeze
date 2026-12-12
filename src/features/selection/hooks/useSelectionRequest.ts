
import { useCallback, useEffect, useState } from "react";

import { tauriCommands, tauriEvents } from "../../../services/tauri";

import type { CaptureTarget } from "../../../shared/types/capture-target";
import type { SelectionState } from "../types/selection-state";

export function useSelectionRequest() {
    const [state, setState] = useState<SelectionState>("idle");

    useEffect(() => {
        let unlisten: (() => void) | undefined;
        let active = true;

        async function subscribe() {
            try {
                console.log("[Selection] Registering event listener...");

                const unsubscribe = await tauriEvents.onSelectionRequest(() => {
                    console.log("[Selection] EVENT RECEIVED!");
                    setState("selecting");
                });

                if (!active) {
                    unsubscribe();
                    return;
                }

                unlisten = unsubscribe;

                console.log("[Selection] Listener registered!");

                await tauriCommands.selectionReady();

                console.log("[Selection] Backend marked as ready!");
            } catch (error) {
                console.error(
                    "[Selection] Initialization failed:",
                    error,
                );
            }
        }

        void subscribe();

        return () => {
            active = false;
            unlisten?.();
            console.log("[Selection] Listener cleanup");
        };
    }, []);

    const complete = useCallback(async (target: CaptureTarget) => {
        await tauriCommands.completeSelection(target);
        setState("completed");
    }, []);

    const cancel = useCallback(async () => {
        await tauriCommands.cancelSelection();
        setState("cancelled");
    }, []);

    const reset = useCallback(() => {
        setState("idle");
    }, []);

    return {
        state,
        isSelecting: state === "selecting",
        complete,
        cancel,
        reset,
    };
}
