declare global {
  interface Window {
    /** Only in the Android app, from `MainActivity.kt`. */
    PhoneScreen?: { keepOn(isOn: boolean): void; hearNetwork(isOn: boolean): void };
  }
}

/** Keeps the screen on until the function it returns is called. */
export function keepAwake(): () => void {
  if (window.PhoneScreen) {
    window.PhoneScreen.keepOn(true);
    return () => window.PhoneScreen?.keepOn(false);
  }
  // Not every web view has it. Then the settings of the computer decide.
  const lock = navigator.wakeLock?.request('screen').catch(() => undefined);
  return () => void lock?.then((lock) => lock?.release());
}
