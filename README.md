<div align="center">
  <img src="src/assets/logo.svg" alt="" width="96" />
  <h1>Bishop, Please</h1>
  <p>A free chess app for playing bots, analysing games and learning from your mistakes.<br />
  No account, no ads, works offline.</p>
</div>

![A game report beside the board and the analysis map](docs/screenshot.png)

## What it does

- **Play** a bot at your level, with a clock and takebacks if you like. One of them makes the mistakes people at your rating make.
- **Analyse** with Stockfish or any other UCI engine. The map shows every line you tried and where it branches off.
- **Learn** from your own games. A report finds the moves that decided a game, shows why they failed, and lets you try again.
- **Train** every day with a short session: your openings just before you forget them, puzzles by theme, and the mistakes from your own games.
- **Collect** your games. Link your Lichess and Chess.com usernames, add tournament databases, and search by player, opening, event or position.
- **Make it yours** with colour schemes, piece sets and shortcuts you can change. One scheme is made for colour blindness.

Games are saved as plain PGN files, so any chess program can open them.

## Status

In development, and there are no downloads yet. It is built and tested on Linux. Windows and macOS should work but are untested. See the [roadmap](ROADMAP.md) for what comes next.

## Run it from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org), [pnpm](https://pnpm.io) and the [system packages for Tauri](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

The first screen offers to install Stockfish. To build the app itself, run `pnpm tauri build`.

## What goes online

Only what you ask for:

| When you | It contacts |
|---|---|
| Install an engine | The engine's download page |
| Link an account, then each time the app opens (you can change this) | Lichess or Chess.com |
| Open a game link | Lichess or Chess.com |
| Add a database | Lichess |
| Get the puzzles | Lichess |
| Get the model of people | Hugging Face |
| Open the Openings tab with seven pieces or fewer | Lichess, for the perfect answer. You can turn this off |

## Contributing

Ideas and bug reports are welcome in the issues. [AGENTS.md](AGENTS.md) explains where code goes and the style to follow. Run `pnpm check` before opening a pull request.

## Licence

[GPL-3.0 or later](LICENSE). The piece sets come from Lichess and have [their own licences](src/assets/pieces/README.md).

The app downloads these when you ask for them, and they are not part of it: [Maia-3](https://huggingface.co/UofTCSSLab/Maia3-5M) (AGPL-3.0), the model of how people play, and the [Lichess puzzles](https://database.lichess.org/#puzzles), which are in the public domain (CC0).
