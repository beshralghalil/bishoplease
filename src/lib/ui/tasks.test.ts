import { expect, it, vi } from 'vitest';
import { tasks } from './tasks.svelte';

const stopTask = vi.hoisted(() => vi.fn(async () => {}));
vi.mock('../api', () => ({ stopTask }));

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

it('ends quietly when stopped, whatever is reported until then', async () => {
  let fail = (_: string) => {};
  const stopped = tasks.run('c', 'Long', async (report) => {
    await new Promise((_, reject) => {
      fail = (error) => {
        report(0.6);
        expect(tasks.of('c')?.isStopping).toBe(true);
        reject(error);
      };
    });
  });
  tasks.stop('c');
  tasks.stop('c');
  expect(stopTask.mock.calls).toEqual([['c']]);
  fail('Stopped.');
  expect(await stopped).toBeUndefined();
  expect(tasks.of('c')).toBeUndefined();
});
