import { translateError } from '../language/language.svelte';
/** Asks again whenever the question changes, and keeps only the newest answer. */
export class Lookup<Question, Answer> {
  answer = $state.raw<Answer>();
  problem = $state<string>();
  isBusy = $state(false);

  /** Create it while a component starts. No question means nothing to ask. */
  constructor(
    question: () => Question | undefined,
    ask: (question: Question) => Promise<Answer>,
    delay = 0,
  ) {
    $effect(() => {
      const asked = question();
      this.problem = undefined;
      this.isBusy = asked !== undefined;
      if (asked === undefined) {
        this.answer = undefined;
        return;
      }
      let isNewest = true;
      const timer = setTimeout(async () => {
        try {
          const answer = await ask(asked);
          if (isNewest) this.answer = answer;
        } catch (error) {
          if (isNewest) [this.answer, this.problem] = [undefined, translateError(String(error))];
        }
        if (isNewest) this.isBusy = false;
      }, delay);
      return () => {
        isNewest = false;
        clearTimeout(timer);
      };
    });
  }
}
