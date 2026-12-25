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

/** What an engine said about a position. */
export interface Eval {
  score: Score;
  depth: number;
  /** How it expects the game to go on, as UCI and as people write it. */
  moves: string[];
  san: string[];
}

/** A move and the position it leads to. */
export interface Played {
  san: string;
  uci: string;
  fen: string;
}

export interface MoveNode extends Annotation, Played {
  id: number;
  parent: number | null;
  /** The first continues the line. The others are alternatives to it. */
  children: number[];
  name: string;
  eval: Eval | null;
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
  /** Games in a folder are called `Folder/Game`. */
  name: string;
  folder: string;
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

/** An account or a database that games come from. */
export interface Source {
  id: number;
  kind: 'lichess' | 'chessCom' | 'database';
  name: string;
  games: number;
  /** Seconds since 1970. Missing until the first time. */
  synced: number | null;
}

export interface GameQuery {
  scope: Scope;
  source?: number;
  player: string;
  event: string;
  opening: string;
  minRating?: number;
  outcome?: 'white' | 'black' | 'draw' | 'won' | 'lost';
  /** Games that reached this position. */
  fen?: string;
  skip: number;
}

export type Scope = 'all' | 'accounts' | 'databases';

export interface FoundGame {
  id: number;
  source: number;
  white: string;
  black: string;
  whiteElo: number | null;
  blackElo: number | null;
  event: string;
  /** `2026-12-24 11:41:27` in UTC, or empty. */
  played: string;
  result: string;
  speed: string;
  opening: string;
  you: Color | null;
}

/** A move people played in a position, and how their games ended. */
export interface ExplorerMove {
  san: string;
  white: number;
  draws: number;
  black: number;
  rating: number | null;
}

export type EndgameVerdict = 'win' | 'draw' | 'loss' | 'unknown';

export interface EndgameMove {
  san: string;
  verdict: EndgameVerdict;
  /** Moves until mate. */
  mate: number | null;
}

/** Verdicts are for the side to move. */
export interface Endgame {
  verdict: EndgameVerdict;
  mate: number | null;
  moves: EndgameMove[];
}

export interface Tally {
  won: number;
  drawn: number;
  lost: number;
}

export interface Profile {
  total: Tally;
  white: Tally;
  black: Tally;
  speeds: ({ name: string } & Tally)[];
  openings: ({ name: string; you: Color } & Tally)[];
  ratings: { source: number; speed: string; rating: number }[];
}

export type Period = 'all' | 'year' | 'quarter';

export interface DatabaseOffer {
  /** `2026-11`. */
  month: string;
  games: number;
}

export const resumeGame = () => invoke<GameView>('resume_game');
export const newGame = () => invoke<GameView>('new_game');
export const openGame = (name: string) => invoke<GameView>('open_game', { name });
/** Opens your copy, if you changed the game before. */
export const openCollected = (id: number) => invoke<GameView>('open_collected', { id });
/** Saves the open game even if only its evaluations changed. */
export const keepGame = (at: number) => invoke<GameView>('keep_game', { at });
export const editGame = (at: number, edits: Edit[]) => invoke<GameView>('edit_game', { at, edits });
export const undoEdit = (at: number) => invoke<GameView>('undo_edit', { at });
export const redoEdit = (at: number) => invoke<GameView>('redo_edit', { at });
export const viewNode = (node: number) => invoke<NodeState>('view_node', { node });

export const listGames = () => invoke<SavedGame[]>('list_games');
export const renameGame = (name: string, title: string) =>
  invoke<string>('rename_game', { name, title });
export const deleteGame = (name: string) => invoke<void>('delete_game', { name });
/** Returns the new name. An empty folder means outside any folder. */
export const moveGame = (name: string, folder: string) =>
  invoke<string>('move_game', { name, folder });
export const listFolders = () => invoke<string[]>('list_folders');
export const addFolder = (title: string) => invoke<string>('add_folder', { title });
export const deleteFolder = (name: string) => invoke<void>('delete_folder', { name });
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

/** Judges a position of the open game. Nothing after checkmate. */
export const evaluate = (fen: string, milliseconds: number) =>
  invoke<Eval | null>('evaluate', { fen, milliseconds });
export const stopJudge = () => invoke<void>('stop_judge');
export const playLine = (fen: string, moves: string[]) =>
  invoke<Played[]>('play_line', { fen, moves });

/** Tries a move without adding it to the game. */
export const tryMove = (fen: string, text: string) => invoke<Played>('try_move', { fen, text });

export const listSources = () => invoke<Source[]>('list_sources');
export const linkAccount = (kind: Source['kind'], name: string) =>
  invoke<void>('link_account', { kind, name });
export const removeSource = (id: number) => invoke<void>('remove_source', { id });
/** Returns nothing if it was already running. */
export const syncAccounts = (first: number, onProgress: (games: number) => void) =>
  invoke<{ added: number; problems: string[] } | null>('sync_accounts', {
    first,
    onProgress: new Channel(onProgress),
  });
export const databaseOffers = () => invoke<DatabaseOffer[]>('database_offers');
export const installDatabase = (month: string, onProgress: (done: number) => void) =>
  invoke<number>('install_database', { month, onProgress: new Channel(onProgress) });
export const importDatabase = (onProgress: (games: number) => void) =>
  invoke<number>('import_database', { onProgress: new Channel(onProgress) });
export const searchGames = (query: GameQuery) =>
  invoke<{ total: number; games: FoundGame[] }>('search_games', { query });
export const explore = (fen: string, scope: Scope) =>
  invoke<ExplorerMove[]>('explore', { fen, scope });
/** Nothing when there are more than seven pieces. */
export const endgame = (fen: string) => invoke<Endgame | null>('endgame', { fen });
export const profile = (period: Period, speed: string) =>
  invoke<Profile>('profile', { period, speed });

export const loadSettings = () => invoke<unknown>('load_settings');
export const saveSettings = (settings: unknown) => invoke<void>('save_settings', { settings });

export const benchEnabled = () => invoke<boolean>('bench_enabled');
export const openSample = (size: number) => invoke<GameView>('open_sample', { size });
export const finishBench = (report: unknown) => invoke<void>('finish_bench', { report });
