import { settings } from '../settings/settings.svelte';

export const SOUNDS = [
  ...(['move', 'capture', 'castle', 'check', 'mate'] as const),
  ...(['win', 'lose', 'draw', 'low'] as const),
];
export type Sound = (typeof SOUNDS)[number];

// Not inlined, because the app may only fetch its own files.
const FILES = import.meta.glob<string>('../../assets/sounds/*.wav', {
  query: '?url&no-inline',
  import: 'default',
  eager: true,
});

let audio: AudioContext | undefined;
const loaded = new Map<Sound, Promise<AudioBuffer>>();

export function soundOf(san: string): Sound {
  if (san.includes('#')) return 'mate';
  if (san.includes('+')) return 'check';
  if (san.includes('x')) return 'capture';
  return san.startsWith('O-O') ? 'castle' : 'move';
}

/**
 * Mono, 16 bits, after a header of 44 bytes. Read here, because on Linux the web view needs extra
 * packages to decode any sound file.
 */
export function readWav(file: ArrayBuffer): { rate: number; samples: Float32Array<ArrayBuffer> } {
  const rate = new DataView(file).getUint32(24, true);
  return { rate, samples: Float32Array.from(new Int16Array(file, 44), (value) => value / 32768) };
}

async function load(audio: AudioContext, sound: Sound): Promise<AudioBuffer> {
  const file = await fetch(FILES[`../../assets/sounds/${sound}.wav`]!);
  const { rate, samples } = readWav(await file.arrayBuffer());
  const buffer = audio.createBuffer(1, samples.length, rate);
  buffer.copyToChannel(samples, 0);
  return buffer;
}

function start(): AudioContext {
  audio ??= new AudioContext();
  // Phones stop it while the app is in the background.
  if (audio.state !== 'running') void audio.resume();
  return audio;
}

function get(audio: AudioContext, sound: Sound): Promise<AudioBuffer> {
  const known = loaded.get(sound) ?? load(audio, sound);
  loaded.set(sound, known);
  return known;
}

/** Without this, the first sound comes late. */
export function prepareSounds() {
  if (!settings.values.sounds) return;
  const audio = start();
  for (const sound of SOUNDS) get(audio, sound).catch(() => loaded.delete(sound));
}

/** `delay` is in seconds. */
export async function play(sound: Sound, delay = 0) {
  if (!settings.values.sounds) return;
  const audio = start();
  const at = audio.currentTime + delay;
  try {
    const source = audio.createBufferSource();
    source.buffer = await get(audio, sound);
    source.connect(audio.destination);
    source.start(at);
  } catch (problem) {
    // A move without a sound is still a move.
    loaded.delete(sound);
    console.warn(`The sound “${sound}” could not be played.`, problem);
  }
}

export const playSound = (san: string) => void play(soundOf(san));
