import { settings } from '../settings/settings.svelte';

let audio: AudioContext | undefined;

/** A short wooden knock, made on the spot. Captures are lower, checks higher. */
export function playSound(san: string) {
  if (!settings.values.sounds) return;
  audio ??= new AudioContext();
  const start = audio.currentTime;
  const tone = audio.createOscillator();
  const volume = audio.createGain();
  const pitch = /[+#]/.test(san) ? 520 : san.includes('x') ? 190 : 300;
  tone.type = 'triangle';
  tone.frequency.setValueAtTime(pitch, start);
  tone.frequency.exponentialRampToValueAtTime(pitch / 2, start + 0.06);
  volume.gain.setValueAtTime(0.25, start);
  volume.gain.exponentialRampToValueAtTime(0.001, start + 0.09);
  tone.connect(volume).connect(audio.destination);
  tone.start(start);
  tone.stop(start + 0.1);
}
