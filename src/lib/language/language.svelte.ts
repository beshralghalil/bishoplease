/** Every text of the app. The English one is written in the code and is also its key. */

import ar from './ar.json';
import en from './en.json';

type Forms = Partial<Record<Intl.LDMLPluralRule, string>>;
export type Texts = Record<string, string | Forms>;
type Values = Record<string, string | number>;

/** A language needs its file here, and an option in `definitions.ts`. */
export const LANGUAGES: Record<string, Texts> = { en, ar };
const RIGHT_TO_LEFT = ['ar'];

// Svelte warns about these characters when they are written as text.
const FIRST_STRONG = String.fromCharCode(0x2068);
const POP = String.fromCharCode(0x2069);

let code = $state('en');

/** `auto` is the language of the system, if the app has it. */
export function speak(language: string) {
  const [system = 'en'] = navigator.language.split('-');
  const wanted = language === 'auto' ? system : language;
  code = wanted in LANGUAGES ? wanted : 'en';
  document.documentElement.lang = code;
  document.documentElement.dir = isRightToLeft() ? 'rtl' : 'ltr';
}

export const isRightToLeft = () => RIGHT_TO_LEFT.includes(code);

/** For dates and lists. Digits are always those on the board. */
export const locale = () =>
  new Intl.Locale(navigator.language.startsWith(code) ? navigator.language : code, {
    numberingSystem: 'latn',
  }).toString();

export const showNumber = (value: number) => value.toLocaleString(locale());

/** Keeps moves such as Nf3+ and paths in one piece between words that go the other way. */
export const isolate = (text: string) => (isRightToLeft() ? FIRST_STRONG + text + POP : text);

/** `one, two and three`. */
export const showList = (parts: string[]) =>
  new Intl.ListFormat(locale()).format(parts.map(isolate));

/** The text with its `{names}` still in it. A number called `n` picks the plural. */
export function template(text: string, n?: number): string {
  const found = LANGUAGES[code]?.[text] ?? text;
  if (typeof found === 'string') return found;
  return found[new Intl.PluralRules(code).select(n ?? 0)] ?? found.other ?? text;
}

export function t(text: string, values: Values = {}): string {
  const { n } = values;
  return template(text, typeof n === 'number' ? n : undefined).replace(
    /\{(\w+)\}/g,
    (all, name) => {
      const value = values[name];
      if (value === undefined) return all;
      return isolate(typeof value === 'number' ? showNumber(value) : value);
    },
  );
}

/** Rust says what went wrong in English, with the values already in it. */
export function translateError(message: string): string {
  const texts = LANGUAGES[code] ?? {};
  if (message in texts) return t(message);
  for (const text in texts) {
    if (!/\{\d\}/.test(text)) continue;
    const parts = text.split(/\{\d\}/).map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
    const found = new RegExp(`^${parts.join('(.+)')}$`, 's').exec(message);
    const names = [...text.matchAll(/\{(\d)\}/g)].map(([, name]) => name);
    if (found) return t(text, Object.fromEntries(names.map((name, i) => [name, found[i + 1]!])));
  }
  return message;
}
