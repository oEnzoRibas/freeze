import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export const tauriEvents = {
    onSelectionRequest(
        callback: () => void,
    ): Promise<UnlistenFn> {
        return listen("selection-request", callback);
    },
};
