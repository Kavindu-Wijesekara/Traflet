// One once-a-second beat for all refreshing, which stops reading and drawing
// while the window cannot be seen.

export interface Work {
  second(): void;
  five(): void;
  /** Called only when it changes. */
  shown(visible: boolean): void;
}

/** `focused` says the window is certainly on screen, so there is no need to ask. */
export function ticker(isShown: () => Promise<boolean>, work: Work) {
  let visible = true;
  let count = 0;
  return async (focused = false) => {
    const now = focused || (await isShown().catch(() => true));
    const back = now && !visible;
    if (now !== visible) work.shown((visible = now));
    if (!now) return;
    work.second();
    if (++count >= 5 || back) {
      count = 0;
      work.five();
    }
  };
}
