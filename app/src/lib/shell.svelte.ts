// The window itself. In a plain browser the controls do nothing.
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

const native = isTauri() ? getCurrentWindow() : null;

/** False while nobody can see the window; drawing stops then. */
export const view = $state({ shown: true });

export const shell = {
  minimize: () => native?.minimize(),
  toggleMaximize: () => native?.toggleMaximize(),
  close: () => native?.close(),
  isMaximized: async () => (await native?.isMaximized()) ?? false,
  /** On Wayland a minimized window still calls itself visible, so an unfocused
   *  one asks the Rust side whether GTK is still getting frames painted. */
  async shown(): Promise<boolean> {
    if (document.hidden) return false;
    if (!native || document.hasFocus()) return true;
    return invoke('window_shown');
  },
};
