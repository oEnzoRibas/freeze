
export interface Rectangle {
    x: number;
    y: number;
    width: number;
    height: number;
}

export type CaptureTarget =
    | { Region: Rectangle }
    | { Window: number }
    | { Screen: number };
