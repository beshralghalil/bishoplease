import { Channel, invoke } from '@tauri-apps/api/core';

export type Color = 'white' | 'black';

export interface Position {
  fen: string;
  turn: Color;
  check: boolean;
  destinations: Record<string, string[]>;
}

export interface Played {
  san: string;
  uci: string;
  fen: string;
}

export interface MoveNode extends Played {
  id: number;
  parent: number | null;
}

/** From the side to move's point of view. */
export type Score = { kind: 'centipawns' | 'mate'; value: number };

export interface Line {
  rank: number;
  depth: number;
  score: Score;
  nps: number;
  moves: string[];
}

export type EngineUpdate = { kind: 'analysis'; fen: string; lines: Line[] } | { kind: 'exited' };

export const viewPosition = (fen: string) => invoke<Position>('view_position', { fen });

export const playMove = (fen: string, from: string, to: string) =>
  invoke<Played>('play_move', { fen, from, to });

export const sampleTree = (size: number) => invoke<MoveNode[]>('sample_tree', { size });

export const startEngine = (onUpdate: (update: EngineUpdate) => void) =>
  invoke<void>('start_engine', { onUpdate: new Channel(onUpdate) });

export const analyse = (fen: string) => invoke<void>('analyse', { fen });

export const benchEnabled = () => invoke<boolean>('bench_enabled');

export const finishBench = (report: unknown) => invoke<void>('finish_bench', { report });
