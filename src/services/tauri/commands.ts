
import { invoke } from "@tauri-apps/api/core";

import type { CaptureTarget } from "../../shared/types/capture-target";
import type { ScreenInfo } from "../../shared/types/screen-info";
import type { WindowInfo } from "../../shared/types/window-info";

export const tauriCommands = {
    getAppVersion(): Promise<string> {
        return invoke("get_app_version");
    },

    greet(name: string): Promise<string> {
        return invoke("greet", { name });
    },

    completeSelection(target: CaptureTarget): Promise<void> {
        return invoke("complete_selection", { target });
    },

    cancelSelection(): Promise<void> {
        return invoke("cancel_selection");
    },

    selectionReady(): Promise<void> {
        return invoke("selection_ready");
    },

    capture(target: CaptureTarget | null): Promise<ArrayBuffer> {
        return invoke<ArrayBuffer>("capture", { target });
    },

    getAvailableScreens(): Promise<ScreenInfo[]> {
        return invoke<ScreenInfo[]>("get_available_screens");
    },

    getAvailableWindows(): Promise<WindowInfo[]> {
        return invoke<WindowInfo[]>("get_available_windows");
    },
};
