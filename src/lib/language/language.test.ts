import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { isolate, LANGUAGES, speak, t, translateError, type Texts } from './language.svelte';

const page = { lang: '', dir: '' };

beforeEach(() => {
  vi.stubGlobal('document', { documentElement: page });
  vi.stubGlobal('navigator', { language: 'en-GB' });
});
afterEach(() => {
  speak('en');
  vi.unstubAllGlobals();
});

it('follows the system, and shows English when it does not know the language', () => {
  vi.stubGlobal('navigator', { language: 'ar-SY' });
  speak('auto');
  expect(page).toEqual({ lang: 'ar', dir: 'rtl' });

  vi.stubGlobal('navigator', { language: 'xx' });
  speak('auto');
  expect(page).toEqual({ lang: 'en', dir: 'ltr' });
});

it('shows English for a text without a translation', () => {
  speak('ar');
  expect(t('Not a text of the app')).toBe('Not a text of the app');
});

it('picks the plural of the language', () => {
  speak('en');
  expect(t('Added {n} moves.', { n: 1 })).toBe('Added 1 move.');
  expect(t('Added {n} moves.', { n: 1200 })).toBe('Added 1,200 moves.');
  speak('ar');
  const said = [1, 2, 5, 11, 100].map((n) => t('Added {n} moves.', { n }));
  expect(new Set(said).size).toBe(5);
  expect(said[2]).toContain('5');
});

it('keeps values in one piece only where the text goes the other way', () => {
  speak('en');
  expect(isolate('Nf3+')).toBe('Nf3+');
  speak('ar');
  expect(isolate('Nf3+')).toBe('\u2068Nf3+\u2069');
});

it('translates errors with values in them, and leaves others alone', () => {
  const [text] = Object.keys(LANGUAGES['ar']!).filter((key) => key.includes('{0}'));
  const message = text!.replace(/\{\d\}/g, 'a.b (c)');
  speak('ar');
  expect(translateError(message)).not.toBe(message);
  expect(translateError(message)).toContain('\u2068a.b (c)\u2069');
  expect(translateError('Something new')).toBe('Something new');
});

const files = import.meta.glob<string>(
  [
    '/src/**/*.{ts,svelte}',
    '!/src/**/*.test.ts',
    '/crates/*/src/**/*.rs',
    '/src-tauri/src/**/*.rs',
  ],
  { query: '?raw', import: 'default', eager: true },
);
const plain = (text: string) => text.replace(/\\\n\s*|\\(?=['"`])/g, '').replace(/\s+/g, ' ');
const code = plain(
  Object.entries(files)
    .map(([path, text]) => (path.endsWith('.rs') ? rust(text) : text))
    .join('\n'),
);

/** Rust names its values, the texts count them. */
function rust(text: string): string {
  return text.replace(/"(?:[^"\\]|\\.)*"/gs, (all) => {
    let at = 0;
    return all.replace(/\{[^{}]*\}/g, () => `{${at++}}`);
  });
}

const names = (text: string) => [...new Set(text.match(/\{\w+\}/g))].sort();
const forms = (text: Texts[string]) => (typeof text === 'string' ? { other: text } : text);

it.each(Object.entries(LANGUAGES))('has only texts of the app: %s', (_, texts) => {
  expect(Object.keys(texts).filter((text) => !code.includes(plain(text)))).toEqual([]);
});

it.each(Object.entries(LANGUAGES))('keeps the values of every text: %s', (_, texts) => {
  const wrong = Object.entries(texts).filter(([text, found]) =>
    Object.entries(forms(found)).some(([form, said]) => {
      // "One move" and "two moves" may do without the digit.
      const optional = form !== 'other' && form !== 'few' && form !== 'many' ? '{n}' : '';
      const left = (all: string[]) => all.filter((name) => name !== optional).join();
      return left(names(said)) !== left(names(text));
    }),
  );
  expect(wrong.map(([text]) => text)).toEqual([]);
});

it.each(Object.entries(LANGUAGES))('has every plural: %s', (language, texts) => {
  const wanted = new Intl.PluralRules(language)
    .resolvedOptions()
    .pluralCategories.filter((form) => form !== 'zero')
    .sort();
  const wrong = Object.entries(texts).filter(
    ([, found]) =>
      typeof found !== 'string' &&
      Object.keys(found)
        .filter((form) => form !== 'zero')
        .sort()
        .join() !== wanted.join(),
  );
  expect(wrong.map(([text]) => text)).toEqual([]);
});
