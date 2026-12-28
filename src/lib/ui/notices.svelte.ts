import { translateError } from '../language/language.svelte';
export interface Notice {
  text: string;
  isError: boolean;
  action?: { label: string; run: () => void };
}

const SHOWN_FOR = 6000;

/** One message at a time, at the bottom of the window. */
class Notices {
  current = $state.raw<Notice>();
  #timer: ReturnType<typeof setTimeout> | undefined;

  tell(text: string, action?: Notice['action']) {
    this.#show({ text, isError: false, action });
    this.#timer = setTimeout(() => this.dismiss(), SHOWN_FOR);
  }

  /** Errors stay until dismissed. */
  fail(error: unknown) {
    const text = translateError(error instanceof Error ? error.message : String(error));
    this.#show({ text, isError: true });
  }

  /** Runs something and reports what went wrong. */
  async attempt<T>(action: () => Promise<T>): Promise<T | undefined> {
    try {
      return await action();
    } catch (error) {
      this.fail(error);
    }
  }

  dismiss() {
    clearTimeout(this.#timer);
    this.current = undefined;
  }

  #show(notice: Notice) {
    clearTimeout(this.#timer);
    this.current = notice;
  }
}

export const notices = new Notices();
