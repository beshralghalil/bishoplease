import { loadSettings, saveSettings } from '../api';
import { notices } from '../ui/notices.svelte';
import { DEFAULTS, readValues, type Key, type Values } from './definitions';

const SAVE_DELAY = 300;

class Settings {
  /** Only what differs from the defaults, so better defaults reach everyone. */
  #changed = $state.raw<Partial<Values>>({});
  readonly values: Values = $derived({ ...DEFAULTS, ...this.#changed });
  #timer: ReturnType<typeof setTimeout> | undefined;

  async load() {
    this.#changed = readValues(await notices.attempt(loadSettings));
  }

  isChanged(key: Key) {
    return key in this.#changed;
  }

  set<K extends Key>(key: K, value: Values[K]) {
    if (value === DEFAULTS[key]) return this.reset([key]);
    this.#update({ ...this.#changed, [key]: value });
  }

  reset(keys: readonly Key[]) {
    const left = Object.entries(this.#changed).filter(([key]) => !keys.includes(key as Key));
    this.#update(Object.fromEntries(left));
  }

  /** Changes settings until the app closes, without saving them. */
  preview(values: Partial<Values>) {
    this.#changed = { ...this.#changed, ...values };
  }

  #update(changed: Partial<Values>) {
    this.#changed = changed;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => notices.attempt(() => saveSettings(this.#changed)), SAVE_DELAY);
  }
}

export const settings = new Settings();
