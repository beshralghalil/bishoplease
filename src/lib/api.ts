import { exit, getVersion, onBackButtonPress } from '@tauri-apps/api/app';
import { Channel, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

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
  /** The score of the second-best move, if the engine looked. */
  second: Score | null;
}

export type Loot =
  | { kind: 'pawns'; count: number }
  | { kind: 'piece'; role: string }
  | { kind: 'exchange' | 'promotion' | 'material' };

export interface Target {
  role: string;
  square: string;
}

export type Trick =
  | { kind: 'fork'; targets: Target[] }
  | { kind: 'loose'; target: Target }
  | { kind: 'pin'; target: Target; behind: string };

/** What a line wins, for the side that moves first (`yours`) or the other. */
export interface Gain {
  yours: boolean;
  loot: Loot;
  /** The first move of the side that wins. */
  san: string;
  trick: Trick | null;
}

/** A move and the position it leads to. */
export interface Played {
  san: string;
  uci: string;
  fen: string;
  /** Gives up a piece without having to. */
  sacrifice: boolean;
  /** The name of the opening. Empty on the way to one, and `null` outside of them. */
  opening: string | null;
}

export interface MoveNode extends Annotation, Played {
  id: number;
  parent: number | null;
  /** The first continues the line. The others are alternatives to it. */
  children: number[];
  name: string;
  /** Milliseconds left after the move. */
  clock: number | null;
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
    /** Why the game is over at the end of its main line, if the rules say so. */
    ending: Ending | null;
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
  /** Analyses next to the active one. */
  second: string | null;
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

export type CloudId = 'lichess' | 'chessdb';

export type AnalysisUpdate =
  ({ kind: 'lines' } & Thinking) | { kind: 'finished'; fen: string } | { kind: 'exited' };

/** A person has a rating and plays like the model of people says. */
export type Strength = { kind: 'full' } | { kind: 'elo' | 'beginner' | 'person'; value: number };

/** An account or a database that games come from. */
export interface Opening {
  name: string;
  isBlack: boolean;
  /** How it starts, as people write moves. */
  moves: string[];
  fen: string;
  variations: string[];
  /** How many named lines there are. */
  lines: number;
}

export interface Line {
  name: string;
  moves: string[];
}

export interface Variation {
  name: string;
  lines: Line[];
}

export interface Run {
  text: string;
  bold?: boolean;
  /** The moves to the position it names. */
  to?: string[];
}

export type Block =
  | { kind: 'heading'; text: string }
  | { kind: 'text' | 'item'; runs: Run[] }
  | { kind: 'board'; fen: string; runs: Run[] };

/** What the opening book says about a position. */
export interface Reading {
  fen: string;
  line: Played[];
  page: { name: string; blocks: Block[] } | null;
  url: string | null;
  /** Known moves. The name is empty on the way to a named line. */
  next: { san: string; name: string }[];
}

export interface Source {
  id: number;
  kind: 'lichess' | 'chessCom' | 'database';
  name: string;
  games: number;
  /** Games its rules leave out. */
  hidden: number;
  rules: Rules;
  /** Seconds since 1970. Missing until the first time. */
  synced: number | null;
  /** Whose account it is. */
  person: number | null;
  /** After the last game at each speed. */
  ratings: { speed: string; rating: number }[];
}

export type SprintMode = 'three' | 'five' | 'survival' | 'streak' | 'coordinates' | 'vision';

/** What to take from an account. `null` and empty follow the general settings. */
export interface Rules {
  keep:
    | { kind: 'all' }
    | { kind: 'newest'; value: number }
    /** From this day on, such as `2026-01-31`. */
    | { kind: 'since'; value: string }
    | null;
  /** Empty for all of them. */
  speeds: Speed[];
  ratedOnly: boolean;
  every: 'never' | 'start' | '10' | '60' | null;
  /** Its games are not reviewed by themselves. */
  skipReviews: boolean;
}
export type Speed = 'bullet' | 'blitz' | 'rapid' | 'classical' | 'correspondence';

/** Statistics and training are about the active one. */
export interface Person {
  id: number;
  name: string;
  active: boolean;
}

/** How far an account is. */
export interface Reading {
  source: number;
  games: number;
  /** From 0 to 1, if the site says how much there is. */
  done: number | null;
}

export interface GameQuery {
  scope: Scope;
  source?: number;
  /** Words to find anywhere: players, opening, event or day. */
  text?: string;
  player?: string;
  event?: string;
  opening?: string;
  minRating?: number;
  outcome?: 'white' | 'black' | 'draw' | 'won' | 'lost';
  /** Games that reached this position. */
  fen?: string;
  /** Pieces to look for. `placement` is the first part of a FEN. */
  shown?: { placement: string; by: 'squares' | 'material' };
  skip?: number;
}

export type Scope = 'all' | 'accounts' | 'databases' | { person: number };

/** Moves from the start that somebody often plays, and how it went for them. */
export interface Habit extends Tally {
  moves: string[];
  uci: string[];
  fen: string;
  opening: string | null;
}

export interface FoundGame {
  id: number;
  source: number;
  white: string;
  black: string;
  whiteElo: number | null;
  blackElo: number | null;
  /** Such as `GM`. */
  whiteTitle: string | null;
  blackTitle: string | null;
  event: string;
  /** `2026-12-24 11:41:27` in UTC, or empty. */
  played: string;
  result: string;
  speed: string;
  opening: string;
  you: Color | null;
  /** Yours, if the game was reviewed. */
  accuracy: number | null;
  /** After how many moves it shows the pieces you looked for. */
  at: number | null;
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
}

export type Period = 'all' | 'year' | 'quarter';

export interface DatabaseOffer {
  id: string;
  collection: 'broadcasts' | 'twic' | 'elite';
  /** What the database will be called. */
  title: string;
  /** `2026-11`, or `2026-11-23` for a week. */
  date: string;
  games: number | null;
}

/** A legal move and the share of people who would play it, from 0 to 1. */
export interface Guess {
  uci: string;
  san: string;
  share: number;
}

export type ExerciseKind = 'opening' | 'puzzle' | 'mistake' | 'master' | 'endgame';

export interface Step extends Played {
  /** Names the card to grade. Empty if there is none. */
  key: string;
  /** Other moves that are right too, as UCI. */
  others: string[];
}

/** A bad move from one of your games. */
export interface Mistake {
  /** Before the move. */
  fen: string;
  san: string;
  /** What the engine wanted, as UCI. */
  best: string;
  score: Score;
  depth: number;
  game: number;
  title: string;
}

/** Something to solve on the board. */
export interface Exercise {
  kind: ExerciseKind;
  /** Empty for openings, where each step has its own. */
  key: string;
  side: Color;
  fen: string;
  steps: Step[];
  /** The first step to find. The ones before it are shown. */
  from: number;
  /** The game up to the end of the steps, if that is known. */
  path: string[];
  title: string;
  rating: number | null;
  themes: string[];
  mistake: Mistake | null;
}

/** What a day should hold. */
export interface Plan {
  /** When the day began, in seconds since 1970. */
  day: number;
  openings: boolean;
  mistakes: boolean;
  puzzles: number;
  reviews: number;
  fresh: number;
  rating: number;
  wholeLines: boolean;
}

export interface Session {
  exercises: Exercise[];
  /** Answered today. */
  done: number;
}

export interface TrainingTotals {
  puzzles: number;
  failed: number;
  mistakes: number;
}

export interface Repertoire {
  name: string;
  side: Color;
  moves: number;
}

/** A move you have no answer to. */
export interface Gap {
  /** Before the move. */
  fen: string;
  /** The moves that lead there. */
  line: string[];
  san: string;
  share: number;
}

/** Where games left your repertoire. */
export interface Departure {
  repertoire: string;
  side: Color;
  fen: string;
  /** The moves that lead there. */
  line: string[];
  san: string;
  yours: boolean;
  expected: string[];
  games: number;
  /** A win counts 1 and a draw half. */
  points: number;
  /** The newest of the games. */
  game: number;
}

/** One of your games that waits for its review. */
export interface PendingReview {
  id: number;
  source: number;
  you: Color;
  title: string;
  /** Starts with the start position. */
  line: Played[];
  left: number;
}

export type Phase = 'opening' | 'middlegame' | 'endgame';
export type Reason = 'allowedMate' | 'missedMate' | 'lostPiece' | 'missedCapture' | 'other';

export interface Slip {
  fen: string;
  san: string;
  best: string;
  phase: Phase;
  reason: Reason;
}

export interface GameReview extends Record<Phase, number> {
  accuracy: number | undefined;
  slips: Slip[];
}

/** Answers on one day. */
export interface Day {
  right: number;
  wrong: number;
}

export interface Rate {
  name: string;
  you: Color | null;
  slips: number;
  /** Moves for phases, games for openings, all mistakes for reasons. */
  of: number;
}

/** Your mistakes and your clock, in games of one speed. Without the opening. */
export interface Pace {
  speed: Speed;
  /** By the time a move took. */
  spent: Rate[];
  /** By the time you had before the move. */
  left: Rate[];
}

export interface Patterns {
  games: number;
  waiting: number;
  accuracy: number | null;
  phases: Rate[];
  reasons: Rate[];
  openings: Rate[];
  paces: Pace[];
  repeated: { fen: string; san: string; best: string; times: number; game: number }[];
}

/** A game you did not win, and the last time it was your move and you should have. */
export interface MissedWin {
  game: number;
  title: string;
  drawn: boolean;
  /** How many moves of both sides were played. */
  at: number;
  fen: string;
  score: Score;
}

export const resumeGame = () => invoke<GameView>('resume_game');
/** From any position, with moves already played as UCI. */
export const newGame = (fen?: string, line?: string[]) =>
  invoke<GameView>('new_game', { fen, line, isDrill: false });
/** Not saved until `keepGame`. */
export const newDrill = (fen: string) => invoke<GameView>('new_game', { fen, isDrill: true });
export const openGame = (name: string) => invoke<GameView>('open_game', { name });
/** Opens your copy, if you changed the game before. */
export const openCollected = (id: number) => invoke<GameView>('open_collected', { id });
/** Up to a hundred games in one map. */
export const mergeCollected = (ids: number[]) => invoke<GameView>('merge_collected', { ids });
/** Saves the open game even if only its evaluations changed. */
export const keepGame = (at: number) => invoke<GameView>('keep_game', { at });
export const editGame = (at: number, edits: Edit[]) => invoke<GameView>('edit_game', { at, edits });
export const undoEdit = (at: number) => invoke<GameView>('undo_edit', { at });
export const redoEdit = (at: number) => invoke<GameView>('redo_edit', { at });
/** Any position, also when it is not in the open game. */
export const lookAt = (fen: string) => invoke<NodeState>('look_at', { fen });
/** Empty, or from the moves you play most. */
export const newRepertoire = (side: Color, fromGames: boolean) =>
  invoke<GameView>('new_repertoire', { side, fromGames });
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
export const copyText = (text: string) => invoke<void>('copy_text', { text });
/** Returns whether it was saved. */
export const savePicture = (name: string, bytes: Uint8Array) =>
  invoke<boolean>('save_picture', { name, bytes });
/** The copied picture. */
export async function pastePicture(): Promise<ImageBitmap> {
  const bytes = await invoke<ArrayBuffer>('paste_picture');
  const width = new DataView(bytes).getUint32(0, true);
  return createImageBitmap(new ImageData(new Uint8ClampedArray(bytes, 4), width));
}
/** 64 grey squares of 32 by 32 pixels, from a1 to h8. Gives 13 chances for each. */
export const readSquares = (squares: Uint8Array) => invoke<number[]>('read_squares', { squares });
/** Where the pieces stand, and the squares to check, counted from a8. */
export interface ReadBoard {
  placement: string;
  unsure: number[];
}
export const hasPhotos = () => invoke<boolean>('has_photos');
export const installPhotos = (onProgress: (done: number) => void) =>
  invoke<void>('install_photos', { onProgress: new Channel(onProgress) });
/** From each square with what stands on it, 32 by 64 pixels in colour, and how light it is. */
export const readPhoto = (pieces: Uint8Array, light: Uint8Array) =>
  invoke<ReadBoard>('read_photo', { pieces, light });
/** What a cell of a scoresheet most likely says. */
export interface SheetMove {
  uci: string;
  sure: boolean;
  /** Every legal move, the likeliest first. */
  choices: { san: string; uci: string }[];
}
export const hasSheets = () => invoke<boolean>('has_sheets');
export const installSheets = (onProgress: (done: number) => void) =>
  invoke<void>('install_sheets', { onProgress: new Channel(onProgress) });
/** From grey pictures of the cells, 256 by 64 pixels each. */
export const readSheet = (cells: Uint8Array) => invoke<SheetMove[]>('read_sheet', { cells });
/** The same sheet again, with the moves you know, by their place in the game. */
export const correctSheet = (fixed: Record<number, string>) =>
  invoke<SheetMove[]>('correct_sheet', { fixed });
export const exportPgn = () => invoke<boolean>('export_pgn');
export const gamesFolder = () => invoke<string>('games_folder');
export const chooseGamesFolder = () => invoke<string>('choose_games_folder');

export const listEngines = () => invoke<EngineList>('list_engines');
export const startEngine = (second: boolean, onUpdate: (update: AnalysisUpdate) => void) =>
  invoke<void>('start_engine', { second, onUpdate: new Channel(onUpdate) });
/** Returns the position that updates will name. */
export const analyse = (fen: string, threat: boolean, second: boolean) =>
  invoke<string>('analyse', { fen, threat, second });
export const stopAnalysis = (second: boolean) => invoke<void>('stop_analysis', { second });
/** What an engine on the internet knows about a position. Sends it there. */
export const cloudAnalysis = (source: CloudId, fen: string) =>
  invoke<Thinking | null>('cloud_analysis', { source, fen });
export const installEngine = (id: string, onProgress: (done: number) => void) =>
  invoke<void>('install_engine', { id, onProgress: new Channel(onProgress) });
export const addEngine = () => invoke<boolean>('add_engine');
export const addRemoteEngine = (address: string, program: string) =>
  invoke<void>('add_remote_engine', { address, program });
export const useComputerEngine = () => invoke<void>('use_computer_engine');
export const removeEngine = (id: string) => invoke<void>('remove_engine', { id });
export const useEngine = (id: string) => invoke<void>('use_engine', { id });
export const useSecondEngine = (id: string | null) => invoke<void>('use_second_engine', { id });
export const configureEngine = (id: string, options: Record<string, string>, limit: Limit) =>
  invoke<void>('configure_engine', { id, options, limit });

export const startBot = (engine: string, strength: Strength) =>
  invoke<void>('start_bot', { engine, strength });
export const startPerson = (rating: number) => invoke<void>('start_person', { rating });
export const botMove = (fen: string, milliseconds: number) =>
  invoke<string | null>('bot_move', { fen, milliseconds });
export const stopBot = () => invoke<void>('stop_bot');

/** Judges a position of the open game. Nothing after checkmate. Fresh ones ask the engine again. */
export const evaluate = (fen: string, milliseconds: number, fresh = false) =>
  invoke<Eval | null>('evaluate', { fen, milliseconds, fresh });
/** Judges any position. In the background it uses little of the computer. */
export const judgePosition = (fen: string, milliseconds: number, background: boolean) =>
  invoke<Eval | null>('judge_position', { fen, milliseconds, background });
export const stopJudge = (background = false) => invoke<void>('stop_judge', { background });
/** Drops engine answers that are older or do not fit. No days keeps nothing. */
export const limitCache = (days: number, megabytes: number) =>
  invoke<void>('limit_cache', { days, megabytes });
/** In bytes. */
export const cacheSize = () => invoke<number>('cache_size');
export const clearCache = () => invoke<void>('clear_cache');
/** What a line wins. `null` if nothing, or if it stops in the middle of a trade. */
export const explainLine = (fen: string, moves: string[]) =>
  invoke<Gain | null>('explain_line', { fen, moves });
export const playLine = (fen: string, moves: string[]) =>
  invoke<Played[]>('play_line', { fen, moves });

/** Tries a move without adding it to the game. */
export const tryMove = (fen: string, text: string) => invoke<Played>('try_move', { fen, text });

export const listSources = () => invoke<Source[]>('list_sources');
export const listPeople = () => invoke<Person[]>('list_people');
/** Returns the id. */
export const addPerson = (name: string) => invoke<number>('add_person', { name });
export const renamePerson = (id: number, name: string) =>
  invoke<void>('rename_person', { id, name });
export const usePerson = (id: number) => invoke<void>('use_person', { id });
/** Also forgets their accounts and games. */
export const removePerson = (id: number) => invoke<void>('remove_person', { id });
export const linkAccount = (person: number, kind: Source['kind'], name: string) =>
  invoke<void>('link_account', { person, kind, name });
export const setRules = (id: number, rules: Rules) => invoke<void>('set_rules', { id, rules });
export const removeSource = (id: number) => invoke<void>('remove_source', { id });
/** Returns nothing if it was already running. */
/** `first`: how many games to get the first time, if the rules do not say. */
export const syncAccounts = (
  accounts: number[],
  first: number,
  onProgress: (reading: Reading) => void,
) =>
  invoke<{ added: number; problems: string[] } | null>('sync_accounts', {
    accounts,
    first,
    onProgress: new Channel(onProgress),
  });
/** The names are the ones `tasks` uses. */
export const stopTask = (task: string) => invoke<void>('stop_task', { task });
export const databaseOffers = () => invoke<DatabaseOffer[]>('database_offers');
export const installDatabase = (id: string, onProgress: (done: number) => void) =>
  invoke<number>('install_database', { id, onProgress: new Channel(onProgress) });
export const importDatabase = (onProgress: (done: number) => void) =>
  invoke<number>('import_database', { onProgress: new Channel(onProgress) });
/** Games the databases have more than once. */
export const countDuplicates = () => invoke<number>('count_duplicates');
export const removeDuplicates = () => invoke<number>('remove_duplicates');
export const searchGames = (query: GameQuery) =>
  invoke<{ total: number; games: FoundGame[] }>('search_games', { query });
export const explore = (fen: string, scope: Scope) =>
  invoke<ExplorerMove[]>('explore', { fen, scope });
/** What this person plays with one colour, and where they score worst. */
export const prepare = (person: number, side: Color) =>
  invoke<{ games: number; usual: Habit[]; weak: Habit[] }>('prepare', { person, side });
/** Where the open game leaves the games of others, and how many got that far. */
export const firstNewMove = (scope: Scope) =>
  invoke<{ node: number; games: number } | null>('first_new_move', { scope });
/** Nothing when there are more than seven pieces. */
export const endgame = (fen: string) => invoke<Endgame | null>('endgame', { fen });
export const profile = (period: Period, speed: string) =>
  invoke<Profile>('profile', { period, speed });

export const hasPeople = () => invoke<boolean>('has_people');
export const installPeople = (onProgress: (done: number) => void) =>
  invoke<void>('install_people', { onProgress: new Channel(onProgress) });
/** The likeliest first. */
export const guessMoves = (fen: string, rating: number) =>
  invoke<Guess[]>('guess_moves', { fen, rating });

/** How games end from here between two players of this rating: White wins, draw, Black wins. */
export const peopleChances = (fen: string, rating: number) =>
  invoke<[number, number, number]>('people_chances', { fen, rating });

export const trainingTotals = () => invoke<TrainingTotals>('training_totals');
/** The oldest day first. `day` is when today began, in seconds since 1970. */
export const trainingProgress = (day: number, days: number) =>
  invoke<Day[]>('training_progress', { day, days });
export const trainingSession = (plan: Plan) => invoke<Session>('training_session', { plan });
/** Failed puzzles or mistakes, before they are due. */
export const practise = (kind: ExerciseKind, count: number) =>
  invoke<Exercise[]>('practise', { kind, count });
export const themePuzzles = (themes: string[], rating: number, count: number) =>
  invoke<Exercise[]>('theme_puzzles', { themes, rating, count });
/** A random game to guess the winner’s moves of. Empty if no database has one. */
export const masterGame = () => invoke<Exercise[]>('master_game');
/** The best score in each kind of puzzle sprint. */
export const sprintBests = () => invoke<{ mode: SprintMode; score: number }[]>('sprint_bests');
export const keepSprint = (mode: SprintMode, score: number) =>
  invoke<void>('keep_sprint', { mode, score });
export const listOpenings = () => invoke<Opening[]>('list_openings');
/** Whether the plans and main lines are downloaded. */
export const hasBook = () => invoke<boolean>('has_book');
/** Returns the number of pages. */
export const installBook = (onProgress: (done: number) => void) =>
  invoke<number>('install_book', { onProgress: new Channel(onProgress) });
export const openingVariations = (opening: string) =>
  invoke<Variation[]>('opening_variations', { opening });
/** What the book says after these moves. */
export const readOpening = (moves: string[]) => invoke<Reading>('read_opening', { moves });
export const practiseLines = (title: string, side: Color, lines: string[][]) =>
  invoke<Exercise[]>('practise_lines', { title, side, lines });
/** Returns the name of the repertoire. */
export const addToRepertoire = (title: string, side: Color, lines: string[][]) =>
  invoke<string>('add_to_repertoire', { title, side, lines });
/** Returns the number of puzzles. */
export const installPuzzles = (onProgress: (done: number) => void) =>
  invoke<number>('install_puzzles', { onProgress: new Channel(onProgress) });
export const recordAnswer = (answer: {
  kind: ExerciseKind;
  key: string;
  correct: boolean;
  /** From 0 to 1. */
  retention: number;
}) => invoke<void>('record_answer', { answer });

/** The endgame drills that went well at least once. */
export const solvedEndgames = () => invoke<string[]>('solved_endgames');

export const listRepertoires = () => invoke<Repertoire[]>('list_repertoires');
export const repertoireLines = (name: string) => invoke<Exercise[]>('repertoire_lines', { name });
export const repertoireGaps = (name: string, rating: number) =>
  invoke<Gap[]>('repertoire_gaps', { name, rating });
export const checkOpenings = () => invoke<Departure[]>('check_openings');

/** `among` leaves out the older games, `isAutomatic` accounts that are not reviewed by themselves. */
export const nextReview = (among: number | undefined, isAutomatic: boolean) =>
  invoke<PendingReview | null>('next_review', { among, isAutomatic });
export const keepReview = (
  { id, source }: PendingReview,
  review: GameReview,
  mistakes: Mistake[],
) => invoke<void>('keep_review', { game: id, source, review, mistakes });
export const mistakePatterns = () => invoke<Patterns>('mistake_patterns');
/** Without those you have won since. */
export const missedWins = () => invoke<MissedWin[]>('missed_wins');

export const dataFolders = () => invoke<string[]>('data_folders');
/** Closes the app, and on a computer starts it again. */
export const clearData = (withGames: boolean) => invoke<void>('clear_data', { withGames });
/** Only the first call says yes. */
export const isFirstStart = () => invoke<boolean>('is_first_start');

export const version = getVersion;
/** Missing when this is the newest. */
export const newerVersion = () => invoke<string | null>('newer_version');
/** In the browser. */
export const openDownloads = () => invoke<void>('open_downloads');

export const loadSettings = () => invoke<unknown>('load_settings');
export const saveSettings = (settings: unknown) => invoke<void>('save_settings', { settings });

export const benchEnabled = () => invoke<boolean>('bench_enabled');
export const openSample = (size: number) => invoke<GameView>('open_sample', { size });
export const finishBench = (report: unknown) => invoke<void>('finish_bench', { report });

/** The back button of a phone. The app decides what it does. */
export const onBack = (handler: () => void) => onBackButtonPress(handler);
export const leave = () => exit(0);

/** The line between a phone and a computer. */
export interface Linked {
  /** To type on the phone. Nothing before the first start. */
  code: string | null;
  /** Of this computer, with the port. The likely one is first. */
  addresses: string[];
  port: number;
  /** Whether phones can connect now. */
  isListening: boolean;
  /** Whether this phone has a computer. */
  computer: boolean;
  /** Seconds since 1970. */
  synced: number | null;
}

/** What syncing changed on this device. */
export interface Round {
  /** Accounts that are new here. Their games have to be read. */
  accounts: number;
  isReloaded: boolean;
}

export const linked = () => invoke<Linked>('linked');
export const startPhones = () => invoke<void>('start_phones');
export const stopPhones = () => invoke<void>('stop_phones');
export const setPhonePort = (port: number) => invoke<void>('set_phone_port', { port });
export const forgetPhones = () => invoke<void>('forget_phones');
export const connectComputer = (code: string, address: string) =>
  invoke<Round>('connect_computer', { code, address });
export const forgetComputer = () => invoke<void>('forget_computer');
export const syncComputer = () => invoke<Round>('sync_computer');
/** A phone was here. */
export const onSynced = (handler: (round: Round) => void) =>
  listen<Round>('synced', ({ payload }) => handler(payload));

/** A game with a player who has another device. */
export interface Invitation {
  code: string;
  /** Of this device, with the port. The likely one is first. */
  addresses: string[];
}

/** The guest only says what it wants. The host answers with everything there is to know. */
export type NearbyMessage =
  | { kind: 'hello'; name: string }
  /** `at`: how many moves came before. */
  | { kind: 'move'; at: number; uci: string }
  /** `draw` offers one, or accepts it. */
  | { kind: 'resign' | 'draw' | 'decline' }
  | {
      kind: 'state';
      /** Another number is another game. */
      game: number;
      /** Of the host. */
      name: string;
      /** The side of the guest. */
      you: Color;
      fen: string | null;
      moves: string[];
      /** Milliseconds. */
      time: Record<Color, number> | null;
      /** Who offers a draw. */
      offer: Color | null;
      end: { winner: Color | 'draw'; reason: 'by resignation' | 'on time' | null } | null;
    };

/** A game in the network that waits for a player. */
export interface WaitingGame {
  code: string;
  /** Empty if the player has not said it. */
  name: string;
  address: string;
}

export const inviteNearby = (name: string) => invoke<Invitation>('invite_nearby', { name });
/** Gets all of them again whenever that changes, until `stopLookingNearby`. */
export const lookNearby = (onChange: (games: WaitingGame[]) => void) =>
  invoke<void>('look_nearby', { onChange: new Channel(onChange) });
export const stopLookingNearby = () => invoke<void>('stop_looking_nearby');
export const joinNearby = (code: string, address: string) =>
  invoke<void>('join_nearby', { code, address });
export const sendNearby = (message: NearbyMessage) => invoke<void>('send_nearby', { message });
export const leaveNearby = () => invoke<void>('leave_nearby');
export const onNearby = (hear: (message: NearbyMessage) => void, lose: () => void) =>
  Promise.all([
    listen<NearbyMessage>('nearby', ({ payload }) => hear(payload)),
    listen('nearby-lost', lose),
  ]);
