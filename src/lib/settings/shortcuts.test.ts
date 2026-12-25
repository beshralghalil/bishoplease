import { expect, it } from 'vitest';
import { isEditingKey, readKey, SHORTCUTS, showKey } from './shortcuts';

const press = (key: string, ...held: string[]) => {
  const has = (name: string) => held.includes(name);
  const modifiers = { ctrlKey: has('ctrl'), metaKey: has('meta'), altKey: has('alt') };
  return readKey({ key, ...modifiers, shiftKey: has('shift') });
};

it('reads a key press as text', () => {
  expect(press('z', 'ctrl')).toBe('Ctrl+Z');
  expect(press('Z', 'ctrl', 'shift')).toBe('Ctrl+Shift+Z');
  expect(press('k', 'meta')).toBe('Ctrl+K');
  expect(press('ArrowLeft')).toBe('ArrowLeft');
  expect(press('?', 'shift')).toBe('?');
  expect(press(' ')).toBe('Space');
  expect(press('Control', 'ctrl')).toBeUndefined();
});

it('shows keys the way people say them', () => {
  expect(showKey('ArrowLeft')).toBe('Left arrow');
  expect(showKey('Ctrl+Shift+Z')).toBe('Ctrl+Shift+Z');
});

it('leaves text editing alone', () => {
  for (const keys of ['A', 'ArrowLeft', 'Ctrl+Z', 'Ctrl+V', 'Ctrl+ArrowLeft', 'Ctrl+Shift+Z']) {
    expect(isEditingKey(keys)).toBe(true);
  }
  for (const keys of ['Ctrl+K', 'Ctrl+1', 'Ctrl+,']) expect(isEditingKey(keys)).toBe(false);
});

it('gives no key to two commands', () => {
  const keys = SHORTCUTS.map(({ value }) => value).filter(Boolean);
  expect(new Set(keys).size).toBe(keys.length);
});
