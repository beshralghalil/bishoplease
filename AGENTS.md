# Bishop, Please

Chess analysis app: Rust, Tauri 2, Svelte 5. Public plan: `ROADMAP.md`. Detailed plan with feature IDs: `notes/ROADMAP.md`, and why: `notes/FEATURES.md` (both local, never commit `notes/`).

## Commands

| Command | What it does |
|---|---|
| `pnpm tauri dev` | Runs the app. Install an engine from its first screen |
| `scripts/build.sh [linux] [windows] [android]` | Builds the packages in Docker, into `target/docker`. Needs nothing else installed |
| `scripts/android-stockfish.sh` | Puts Stockfish into the Android app |
| `pnpm tauri android build --target aarch64 --apk` | Builds the Android app. Needs a JDK (21 works) and the Android SDK and NDK |
| `pnpm check` | Formatting, types, lints and all tests. Run before calling work done |
| `BISHOPLEASE_BENCH=1 target/release/bishoplease` | Measures smoothness after `pnpm tauri build --no-bundle` |

## Where code goes

| Folder | Holds | Must not contain |
|---|---|---|
| `crates/engine` | Installing, running and talking to engines, bot strength | Chess rules, Tauri |
| `crates/chess` | Rules, the open game with its undo history, PGN | Engines, Tauri |
| `crates/library` | Saved games as PGN files, folders, imports, game links | Engines, Tauri |
| `crates/games` | Games in bulk (SQLite): accounts, databases, search, openings, profile, and what reviews found in your games | Engines, Tauri |
| `crates/book` | The opening book: openings, their variations and lines, and the Wikibooks pages about them | Engines, your games, Tauri |
| `crates/human` | The Maia-3 model: what people at a rating play | Engines, Tauri |
| `crates/picture` | Models that read chess from pictures, and the game that fits a scoresheet best | Finding the board or the cells, engines, Tauri |
| `crates/training` | Repertoires, puzzles, sprint scores, what to ask today and when to ask again | Engines, Tauri |
| `crates/net` | Every download | Anything else |
| `crates/link` | The encrypted line between a phone and a computer: code, search, messages | What is said on it |
| `src-tauri` | Thin commands that call the crates | Logic |
| `src/lib/api.ts` | Every call to Rust, typed | Anything else |
| `src/lib/study.svelte.ts` | The open game as the interface sees it | Markup, chess rules |
| `src/lib/desk.svelte.ts` | Everything that is open, and how to get from one page or mode to the next | Markup |
| `src/lib/review` | Judging moves: labels, accuracy, reports, replaying mistakes | Direct `invoke` calls |
| `src/lib/downloads` | One page for everything that can be downloaded, except engines | Direct `invoke` calls |
| `src/lib/engine` | The engine panel, and the page to add engines and change their settings | Direct `invoke` calls |
| `src/lib/train` | Asking an exercise, the daily session, reviewing your games in the background | Direct `invoke` calls |
| `src/lib/clock` | The chess clock for a real board | Chess rules |
| `src/lib/vision` | Coordinates and questions without a board | Direct `invoke` calls |
| `src/lib/editor` | Setting up a position | Chess rules |
| `src/lib/picture` | Finding the board in a picture, and cutting pictures up | Direct `invoke` calls |
| `src/lib/prepare` | What an opponent plays and where they lose | Direct `invoke` calls |
| `src/lib/updates` | Looking for a new version, as often as the settings say | Direct `invoke` calls |
| `src/lib/link` | Connecting a phone and a computer | Direct `invoke` calls |
| `src/lib/share` | Pictures, animations and links | Direct `invoke` calls |
| `src/lib/language` | Every translation, plurals, dates and numbers | Other logic |
| `src/lib/settings/definitions.ts` | Every setting. The settings screen is built from it | Markup |
| `src/schemes.css` | Every colour scheme, for light and dark | Layout |
| `src/lib/<feature>` | Components and their pure helpers | Direct `invoke` calls |

**Rust owns the open game.** The interface sends an `Edit` and shows the `GameView` it gets back.

**Labels and accuracy** are worked out in `src/lib/review/judge.ts` from the evaluations Rust stores. Nothing else decides what a blunder is.

**Evaluations are kept** per position in `evals.db` (`crates/games/src/cache.rs`), so no position is worked out twice. The settings limit its age and size. The second-best score is kept too, so many tried moves are judged without the engine (`knownDrop` in `judge.ts`).

**Explanations** say only what the engine's line proves. `crates/chess/src/explain.rs` finds what a line wins and how, `src/lib/review/reasons.ts` puts it into words. No sure fact means no sentence.

**A line under the mouse** is shown on the board by `Peek` (`src/lib/engine/peek.svelte.ts`), and its list stands still meanwhile, or the moves would change under the mouse. Nothing of it reaches the game.

**The second engine** is only shown. Its scores are never kept, because engines count depth in their own way.

**Cloud engines** (`crates/games/src/cloud.rs`, `src/lib/engine/clouds.ts`) are off until the user adds them, because they are told every position. Only scores with a depth are kept.

**An engine on another computer** is `ssh` with arguments. `crates/engine/src/remote.rs` checks the address and the program, because both end up in a shell.

**Phones** get the same pages. `src/lib/ui/device.ts` tells a phone (`isPhone`) and a narrow screen (`small`), the panels become the tabs of `PHONE` in `layout.ts`, and `src/lib/ui/back.ts` decides what the back button does. A phone runs only the engine that comes with the app. The main menu is hidden while a board is open, so every board needs its own way back (`desk.leave`). Menus and dialogs come up from the bottom: give a popover the class `sheet`.

**A page with a board to answer on** is a `.board-screen` (`app.css`). On a phone its `.ask` is right above the board, and its `.controls` and `.actions` are one bar at the bottom, near the thumb: icons with a word under them, and at most one filled button. The board must not move when the text or the buttons change.

**Syncing** happens in `src-tauri/src/phone.rs`. A computer listens only after Start, until Stop or the end of the app. The setting `linkStart` presses Start by itself. The phone connects, compares both sides and tells the computer what to change. Each crate has a `sync.rs` for its own data. Accounts, reviews and training only grow. Saved games are compared with the last time, so deleting works too, and a game that changed on both sides is kept twice. Raise `VERSION` in `crates/link/src/request.rs` when the messages change.

**A sign** (`crates/link/src/sign.rs`) shows a waiting game or computer in the network by multicast DNS, because firewalls that block everything else usually let that in. Everybody can read it, so the code of a computer never goes there.

**A nearby game** (`src/lib/play/nearby.svelte.ts`) uses the same line with a port and a short code of its own, new for each invitation. The host has the game and the clock. The guest only says what it wants and shows the state that comes back. The guest finds it by its sign. `src-tauri/src/nearby.rs` carries the messages and knows no chess. When the line breaks, the clock waits and the guest comes back by itself.

**The QR code** is drawn and read by `qr`, and the phone looks through the camera of the web view. The scanner plugin of Tauri needs Google Play Services, which F-Droid does not allow.

**A borrowed engine** gets the commands of the phone after a check in `crates/engine/src/lent.rs`. A phone may never set a file or a folder.

**Openings** are never written into the code. Names come from the Lichess list in `crates/chess/assets`, plans and main lines from the downloaded Wikibooks pages (CC BY-SA 4.0, so the source is always shown).

**Every text** is written in English in the code and goes through `t()`, or `Say.svelte` when a part of it is not plain text. Write whole sentences with `{names}`, never glued pieces. A number called `n` picks the plural. Lists such as `definitions.ts` stay English and are translated where they are shown. So do names inside PGN files, opening names and the Wikibooks pages. Errors from Rust are translated by `translateError`, with `{0}` for each value. A new text needs its line in every JSON file, a missing one is shown in English.

**A new language** is a JSON file and an entry in `LANGUAGES` (`language.svelte.ts`), and an option in `definitions.ts`.

**Right to left**: use `margin-inline-start` and `text-align: start`, never left and right. Boards, moves and engine lines have `dir="ltr"`, names from outside have `dir="auto"` or a `<bdi>`.

**Sounds** are plain WAV files in `src/assets/sounds`, read by `src/lib/board/sound.ts` itself, because the Linux web view has no decoder of its own. It also needs `gst-plugins-good` to be heard, so the packages ask for it.

**A repertoire** is a saved game with the PGN tag `Repertoire`. The moves of that side are the answers to learn.

**Slow work** (downloads, imports, syncing) reports to `src/lib/ui/tasks.svelte.ts`, and `TaskBar.svelte` shows it wherever it matters, with a button to cancel. The command uses `src-tauri/src/tasks.rs` with the same task name, and leaves nothing half done when stopped.

**Arrows and marked squares** use `--mark-*`, never `--arrow-*`. A scheme names the colours it would like, and `src/lib/board/contrast.ts` changes those that look too much like the squares or like each other. For the colour-blind scheme it does not count on red and green.

**A piece in text** is drawn by `San.svelte` or `PieceIcon.svelte`, not with chess characters. They use small bitmaps (`board/icons.ts`), because masks and SVGs in long lists scroll badly.

**Every exercise** (opening, puzzle or mistake) is an `Exercise` from `crates/training`, so one page asks them all. `Master` is a game to guess and is not graded. A new kind needs a `Kind` and a place in `session.rs`.

**Adding a command** needs an entry in `src/lib/settings/shortcuts.ts` and what it does in `src/lib/commands/commands.ts`. Settings and the search box pick it up.

**The map** is a graph: one lane per line, one row per half-move, and long quiet stretches folded. `src/lib/map/graph.ts` decides what goes where, `view.svelte.ts` what is open, `hints.ts` adds the better moves. A line has the colour of its move's label. `grow.ts` is the Explore button: the best moves for the side at the bottom, and the replies people play. All of it is one undo step.

**The settings button at the board** opens `src/lib/settings/QuickSettings.svelte`. It only lists keys from `definitions.ts`, so a setting is still described once.

**Hidden labels** (`label-…` settings) are left out in `review.svelte.ts`. Reports and explanations still name them.

**Panels and the board** are listed in `src/lib/layout/layout.ts` and arranged by `Dock.svelte`, for analysing and for playing. The board always has a column of its own, and between two sides it is in the middle of the screen, not of the page. A new panel needs an entry there and a snippet in `BoardPage.svelte`.

**A picture** stays in the interface, which finds the board with `@scoriiu/fenshot` and cuts it up. Rust only gets small squares, and `crates/picture` says which piece is on each. For a photo of a real board the person sets the corners, and ChessLens, an optional download, reads bigger pictures of the squares that also show the tops of the pieces (`overSquares`). What was read always goes to the editor, because it can be wrong. Pasting goes through Rust, because web views do not agree on it.

**A scoresheet** is cut into cells between the corners a person sets (`cell.ts`). A model, an optional download, says how well each text fits a cell, and `find_game` in `crates/picture/src/sheet.rs` follows the 100 best games through all cells, so the rules correct what was misread. A corrected move changes those after it, without a new look at the picture.

**A person** has any number of linked accounts (`crates/games`). Statistics, mistakes and training follow the person in use. Opponents are people who are not in use, and `Scope::Person` looks through their games.

**Account rules** (`crates/games/src/rules.rs`) say which games of an account count. The others are hidden, never deleted, so every query about your games must leave out `hidden`.

**Searching by pieces** (`crates/chess/src/pattern.rs`) plays through every game that matches the other filters, on all cores. A million games take a second or two, so there is no index for it. Pieces in the middle of an exchange do not count.

**Puzzle sprint** (`src/lib/train/sprint.svelte.ts`) is not graded. Only the score is kept. Coordinates and the questions without a board are sprints without puzzles.

**Endgame drills** are listed in `src/lib/learn/drills.ts` and played as a game against the engine. Check a new one with a tablebase. The game is not saved (`is_drill` in `workspace.rs`), only the result, as an exercise of `Kind::Endgame`.

**Missed wins** (`crates/games/src/wins.rs`) are found in the kept evaluations of your reviewed games: the last time you were winning on your move. You play on from there as in a drill, against somebody at your level. The position is the key of the result, because the numbers of games differ between devices.

**Files of the app** go where the system wants them: choices in `app_config_dir`, data in `app_data_dir`, what can be made again in `app_cache_dir`. Codes and keys go into `Secrets` (`src-tauri/src/config.rs`), never into the configuration, because people share it.

**Clearing the app data** (`src-tauri/src/reset.rs`) happens at the next start and deletes only the names in `OURS`. A new file or folder of the app needs its name there.

**The first start** (`src/lib/setup/Setup.svelte`) asks only for what is still missing.

**Adding an engine to the installer** needs one entry in `crates/engine/src/catalog.rs`, with a checksum for each system. An engine that does not speak UCI gets its own module in `crates/engine` that produces the same `Update`s.

**Releases** are made by GitHub from the commit messages (`docs/releasing.md`). The version is only in `src-tauri/Cargo.toml`, and release-please changes it. Never change it by hand.

## Style

- Commit messages start with a type, such as `feat: …` or `fix: …`. The text goes into the changelog, so write it for the people who use the app.
- Text, names and comments are short and plain, in the app and in the code.
- Comment only what the code cannot show: a reason, a limit, a trap. Never what the next line does.
- One job per module. Share code on its second real use, not before.
- No `unwrap` or `expect` outside tests. Errors reach the user as a sentence they can act on.
- Check everything that crosses into Rust. Never pass raw text from the interface to an engine.
- Keep logic in plain functions and test those. Test names say what should happen.
- Use theme variables from `app.css` and `schemes.css`, never fixed colours in shared styles. Everything works by keyboard.
- Measure before optimising. Target: 60 fps with 95% of frames under 20 ms while Stockfish runs. Ignore runs that report `hidden: true`.

## Skills

Use these before writing code in their area:

| Area | Skill |
|---|---|
| Rust, errors, tests, comments, performance | `rust-best-practices` |
| Tauri commands, permissions, phones | `tauri-v2` |
| Svelte | `svelte-core-bestpractices`, then the Svelte autofixer |
| Interface tests | `vitest` |
| Design and accessibility | `frontend-design`, `accessibility`, `web-design-guidelines` |

The first, second and fourth are copied into `.claude/skills`. Sources and versions: `.claude/skills/README.md`.
