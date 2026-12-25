import { Channel, invoke } from '@tauri-apps/api/core';

export type Color = 'white' | 'black';

/** From White's side. */
export interface Score {
  kind: 'centipawns' | 'mate';
  value: number;
}

/** An arrow, or a circle when `to` is missing. */
export interface Shape {
  color: string;
  from: string;
  to: string | null;
}

export interface Annotation {
  comment: string;
  /** PGN codes: 1 is `!`, 2 is `?`. */
  symbols: number[];
  shapes: Shape[];
}

export interface MoveNode extends Annotation {
  id: number;
  parent: number | null;
  /** The first continues the line. The others are alternatives to it. */
  children: number[];
  san: string;
  uci: string;
  fen: string;
  name: string;
  eval: { score: Score; depth: number } | null;
  /** Another move that reaches the same position. */
  twin: number | null;
}

export interface GameView {
  name: string | null;
  show: number;
  game: {
    headers: Record<string, string>;
    nodes: MoveNode[];
    canUndo: boolean;
    canRedo: boolean;
  };
  saveError: string | null;
}

export type Edit =
  | { kind: 'play'; node: number; moves: string[] }
  | { kind: 'type'; node: number; text: string }
  | { kind: 'delete'; node: number }
  | { kind: 'promote'; node: number }
  | { kind: 'rename'; node: number; name: string }
  | { kind: 'annotate'; node: number; annotation: Annotation }
  | { kind: 'header'; name: string; value: string };

export type Ending =
  'whiteMates' | 'blackMates' | 'stalemate' | 'insufficientMaterial' | 'fiftyMoves' | 'repetition';

export interface NodeState {
  fen: string;
  turn: Color;
  check: boolean;
  destinations: Record<string, string[]>;
  ending: Ending | null;
}

export interface SavedGame {
  name: string;
  white: string;
  black: string;
  result: string;
  date: string;
  /** Seconds since 1970. */
  modified: number;
}

export type EngineOption = { name: string } & (
  | { kind: 'check'; default: boolean }
  | { kind: 'spin'; default: number; min: number; max: number }
  | { kind: 'combo'; default: string; choices: string[] }
  | { kind: 'text'; default: string }
);

export type Limit = { kind: 'never' } | { kind: 'depth' | 'milliseconds'; value: number };

export interface InstalledEngine {
  id: string;
  name: string;
  program: string;
  available: EngineOption[];
  options: Record<string, string>;
  automatic: Record<string, string>;
  limit: Limit;
}

export interface EngineOffer {
  id: string;
  name: string;
  about: string;
  license: string;
  website: string;
}

export interface EngineList {
  engines: InstalledEngine[];
  active: string | null;
  offers: EngineOffer[];
}

export interface EngineLine {
  score: Score;
  /** Out of 1000: White wins, draw, Black wins. */
  chances: [number, number, number] | null;
  moves: string[];
  san: string[];
}

export interface Thinking {
  fen: string;
  depth: number;
  nps: number;
  lines: EngineLine[];
}

export type AnalysisUpdate =
  ({ kind: 'lines' } & Thinking) | { kind: 'finished'; fen: string } | { kind: 'exited' };

export type Strength = { kind: 'full' } | { kind: 'elo' | 'beginner'; value: number };

export const resumeGame = () => invoke<GameView>('resume_game');
export const newGame = () => invoke<GameView>('new_game');
export const openGame = (name: string) => invoke<GameView>('open_game', { name });
export const editGame = (at: number, edits: Edit[]) => invoke<GameView>('edit_game', { at, edits });
export const undoEdit = (at: number) => invoke<GameView>('undo_edit', { at });
export const redoEdit = (at: number) => invoke<GameView>('redo_edit', { at });
export const viewNode = (node: number) => invoke<NodeState>('view_node', { node });

export const listGames = () => invoke<SavedGame[]>('list_games');
export const renameGame = (name: string, title: string) =>
  invoke<string>('rename_game', { name, title });
export const deleteGame = (name: string) => invoke<void>('delete_game', { name });
export const importText = (text: string) => invoke<string[]>('import_text', { text });
export const importFile = () => invoke<string[]>('import_file');
export const copyPgn = () => invoke<void>('copy_pgn');
export const copyFen = (node: number) => invoke<void>('copy_fen', { node });
export const exportPgn = () => invoke<boolean>('export_pgn');
export const gamesFolder = () => invoke<string>('games_folder');
export const chooseGamesFolder = () => invoke<string>('choose_games_folder');

export const listEngines = () => invoke<EngineList>('list_engines');
export const startEngine = (onUpdate: (update: AnalysisUpdate) => void) =>
  invoke<void>('start_engine', { onUpdate: new Channel(onUpdate) });
/** Returns the position that updates will name. */
export const analyse = (fen: string, threat: boolean) => invoke<string>('analyse', { fen, threat });
export const stopAnalysis = () => invoke<void>('stop_analysis');
export const installEngine = (id: string, onProgress: (done: number) => void) =>
  invoke<void>('install_engine', { id, onProgress: new Channel(onProgress) });
export const addEngine = () => invoke<boolean>('add_engine');
export const removeEngine = (id: string) => invoke<void>('remove_engine', { id });
export const useEngine = (id: string) => invoke<void>('use_engine', { id });
export const configureEngine = (id: string, options: Record<string, string>, limit: Limit) =>
  invoke<void>('configure_engine', { id, options, limit });

export const startBot = (engine: string, strength: Strength) =>
  invoke<void>('start_bot', { engine, strength });
export const botMove = (fen: string, milliseconds: number) =>
  invoke<string | null>('bot_move', { fen, milliseconds });
export const stopBot = () => invoke<void>('stop_bot');

export const loadSettings = () => invoke<unknown>('load_settings');
export const saveSettings = (settings: unknown) => invoke<void>('save_settings', { settings });

export const benchEnabled = () => invoke<boolean>('bench_enabled');
export const openSample = (size: number) => invoke<GameView>('open_sample', { size });
export const finishBench = (report: unknown) => invoke<void>('finish_bench', { report });
