<div align="center">
  <img src="src/assets/logo.svg" alt="" width="96" />
  <h1>Bishop, Please</h1>
  <p>A free chess app for playing bots, analysing games and learning from your mistakes.<br />
  No account, no ads, works offline.</p>
</div>

![A game review beside the board and the analysis map](docs/screenshot.png)

## Features

- Play bots at your level
- Analyse with Stockfish or any UCI engine
- See your lines as a map
- Review your games and replay your mistakes
- Learn openings and build a repertoire
- Solve puzzles offline
- Train a little every day
- Link Lichess and Chess.com accounts
- Search millions of games offline
- Change the board, pieces, colours, panels and shortcuts
- Keep your games as plain PGN files

## Status

In development, and there are no downloads yet. It is built and tested on Linux. Windows and macOS should work but are untested. See the [roadmap](ROADMAP.md) for what comes next.

## Run it from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org), [pnpm](https://pnpm.io) and the [system packages for Tauri](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

The first screen offers to install Stockfish. To build the app itself, run `pnpm tauri build`. The packages are in `target/release/bundle`.

On Arch Linux, the `pacman` folder there holds a `PKGBUILD`, which makes and installs the package:

```sh
cd target/release/bundle/pacman && makepkg -si
```

## Contributing

Ideas and bug reports are welcome in the issues. [AGENTS.md](AGENTS.md) explains where code goes and the style to follow. Run `pnpm check` before opening a pull request.

## Thanks

Bishop, Please was inspired by [En Croissant](https://github.com/franciscoBSalgueiro/en-croissant), a free chess GUI by Francisco Salgueiro.

Bishop, Please builds on the work of [Lichess](https://lichess.org), the free chess server run by a charity. The board, the piece sets, the puzzles, the names of openings and the tournament games all come from there, shared with everyone.

Both are free, have no ads and live on donations. If you like this app, consider supporting them:

- [Donate to Lichess](https://lichess.org/patron)
- [Support En Croissant](https://encroissant.org/support)

## Licence

[GPL-3.0 or later](LICENSE). The piece sets come from Lichess and have [their own licences](src/assets/pieces/README.md).

The app downloads these when you ask for them, and they are not part of it: [Maia-3](https://huggingface.co/UofTCSSLab/Maia3-5M) (AGPL-3.0), the model of how people play, and the [Lichess puzzles](https://database.lichess.org/#puzzles), which are in the public domain (CC0). The opening book is made from [Chess Opening Theory](https://en.wikibooks.org/wiki/Chess_Opening_Theory) on Wikibooks (CC BY-SA 4.0), and the names of openings come from [Lichess](https://github.com/lichess-org/chess-openings). The databases are the [Lichess broadcasts](https://database.lichess.org/#broadcasts) (CC BY-SA 4.0), the [Lichess Elite database](https://database.nikonoel.fr) (CC0) and [The Week in Chess](https://theweekinchess.com/twic) (free for personal use).
