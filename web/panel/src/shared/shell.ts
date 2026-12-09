import { dismissTop } from '@tweak/ui';

/** The Android app around this page (`android/`): it injects `impulseShell` into the PC's origin alone. */
interface Shell {
    postMessage(message: string): void;
}

const shell = (window as { impulseShell?: Shell }).impulseShell ?? null;

/** In the Android app, which scans QR codes, keeps the screen on and paints the system bars. */
export const inShell = shell !== null;

export function scan(): void {
    shell?.postMessage('scan');
}

export function keepAwake(on: boolean): void {
    shell?.postMessage(`awake ${on ? 'on' : 'off'}`);
}

/** The theme's bar face, `#rrggbb`, for the system bars around the page. */
export function paintBars(color: string): void {
    shell?.postMessage(`bars ${color}`);
}

// The app's Back closes the top layer first; `false` lets the app go back itself.
if (shell) (window as { impulseBack?: () => boolean }).impulseBack = dismissTop;
