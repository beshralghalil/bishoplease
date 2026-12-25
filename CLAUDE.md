# Bishop, Please

Chess analysis app: Rust, Tauri 2, Svelte 5. Public plan: `ROADMAP.md`. Detailed plan with feature IDs: `notes/ROADMAP.md`, and why: `notes/FEATURES.md` (both local, never commit `notes/`).

## Commands

| Command | What it does |
|---|---|
| `scripts/stockfish.sh` | Installs Stockfish for development |
| `pnpm tauri dev` | Runs the app |
| `pnpm check` | Formatting, types, lints and all tests. Run before calling work done |
| `BISHOPLEASE_BENCH=1 target/release/bishoplease` | Measures smoothness after `pnpm tauri build --no-bundle` |

## Where code goes

| Folder | Holds | Must not contain |
|---|---|---|
| `crates/engine` | Running and talking to engines | Chess rules, Tauri |
| `crates/chess` | Rules, positions, move trees | Engines, Tauri |
| `src-tauri` | Thin commands that call the crates | Logic |
| `src/lib/api.ts` | Every call to Rust, typed | Anything else |
| `src/lib/study.svelte.ts` | State of the open analysis | Markup |
| `src/lib/<feature>` | Components and their pure helpers | Direct `invoke` calls |

**Adding a UCI engine** needs only an `EngineConfig` (program and options). An engine that does not speak UCI gets its own module in `crates/engine` that produces the same `Update`s.

## Style

- Text, names and comments are short and plain, in the app and in the code.
- Comment only what the code cannot show: a reason, a limit, a trap. Never what the next line does.
- One job per module. Share code on its second real use, not before.
- No `unwrap` or `expect` outside tests. Errors reach the user as a sentence they can act on.
- Check everything that crosses into Rust. Never pass raw text from the interface to an engine.
- Keep logic in plain functions and test those. Test names say what should happen.
- Use theme variables from `app.css`, never fixed colours in shared styles. Everything works by keyboard.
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
