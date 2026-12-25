import { expect, it } from 'vitest';
import { tasks } from './tasks.svelte';

it('shows a task until it ends, and runs it once at a time', async () => {
  let finish = () => {};
  const first = tasks.run('a', 'First', async (report) => {
    report(0.5, '10 games');
    await new Promise<void>((resolve) => (finish = resolve));
    return 1;
  });
  expect(tasks.of('a')).toMatchObject({ title: 'First', done: 0.5, detail: '10 games' });
  expect(await tasks.run('a', 'Again', async () => 2)).toBeUndefined();
  finish();
  expect(await first).toBe(1);
  expect(tasks.of('a')).toBeUndefined();
});

it('forgets a task that failed', async () => {
  const failing = tasks.run('b', 'Bad', () => Promise.reject(new Error('no')));
  await expect(failing).rejects.toThrow('no');
  expect(tasks.of('b')).toBeUndefined();
});
