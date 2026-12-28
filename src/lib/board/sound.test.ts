import { readdirSync, readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { readWav, soundOf } from './sound';

it('chooses the sound that matters most', () => {
  const sans = ['Nf3', 'exd5', 'O-O', 'O-O-O', 'Qxf7+', 'O-O+', 'Qxf7#', 'e8=Q'];
  expect(sans.map(soundOf)).toEqual([
    ...['move', 'capture', 'castle', 'castle', 'check', 'check', 'mate', 'move'],
  ]);
});

it('can read a file for every sound', () => {
  const files = readdirSync('src/assets/sounds').filter((name) => name.endsWith('.wav'));
  const names = ['capture', 'castle', 'check', 'draw', 'lose', 'low', 'mate', 'move', 'win'];
  expect(files.sort()).toEqual(names.map((name) => `${name}.wav`));
  for (const name of files) {
    const { buffer } = new Uint8Array(readFileSync(`src/assets/sounds/${name}`));
    const { rate, samples } = readWav(buffer);
    expect(rate).toBe(44_100);
    expect(samples.length / rate).toBeGreaterThan(0.1);
    // Loud enough to hear, and never cut off.
    const peak = samples.reduce((most, value) => Math.max(most, Math.abs(value)), 0);
    expect(peak).toBeGreaterThan(0.4);
    expect(peak).toBeLessThan(0.9);
    // Ends in silence, so it does not click.
    expect(Math.abs(samples.at(-1)!)).toBeLessThan(0.01);
  }
});
