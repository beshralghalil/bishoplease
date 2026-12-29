<div align="center">
  <img src="src/assets/logo.svg" alt="" width="96" />
  <h1>Bishop, Please</h1>
  <p>A free chess app for playing bots, analysing games and learning from your mistakes.<br />
  No account, no ads, works offline.</p>
</div>

![A game review beside the board and the analysis map](docs/screenshot.png)

## Features

- Play bots at your level
- Play a friend on one device, or on two devices near each other without the internet
- Use your phone or computer as a chess clock for a real board
- Analyse with Stockfish or any UCI engine
- See your lines as a map
- Set up any position, or read it from a screenshot or a photo of a board
- Turn a photo of a scoresheet into a game
- Review your games and replay your mistakes
- Learn openings and build a repertoire
- Solve puzzles offline
- Practise endgames against the engine
- Train coordinates and seeing the board in your head
- Train a little every day
- Link Lichess and Chess.com accounts
- Search millions of games offline, also by the pieces on the board
- Prepare for an opponent from the games they played
- Sync your computer and Android phone over your own network
- Use your computer's engine from your phone
- Share games as a picture, an animation or a link
- Change the board, pieces, colours, panels and shortcuts
- Use the app in English or Arabic
- Keep your games as plain PGN files

## Download

Get the file for your system from the [latest release](https://github.com/beshralghalil/bishoplease/releases/latest):

| System | File |
|---|---|
| Any Linux | `.AppImage` or `.flatpak` |
| Debian, Ubuntu | `.deb` |
| Fedora | `.rpm` |
| Arch Linux | `PKGBUILD` and `.tar.gz`. Put both in one folder and run `makepkg -si` there |
| Windows | `x64-setup.exe`. It is not signed, so Windows warns you first |
| Android | [`bishoplease.apk`](https://github.com/beshralghalil/bishoplease/releases/latest/download/bishoplease.apk) |

Computers need a 64-bit Intel or AMD processor, phones a 64-bit ARM one. You can [check that a file is genuine](docs/releasing.md#check-a-download).

The app tells you when a new version is out. You can turn that off in the settings.

## Status

In development, and mostly tested on Linux. There is no download for macOS yet, but running it from source should work. See the [roadmap](ROADMAP.md) for what comes next.

## Run it from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org), [pnpm](https://pnpm.io) and the [system packages for Tauri](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

## Contributing

Ideas and bug reports are welcome in the issues. [AGENTS.md](AGENTS.md) explains where code goes and the style to follow. Run `pnpm check` before opening a pull request.

## Thanks

Bishop, Please was inspired by [En Croissant](https://github.com/franciscoBSalgueiro/en-croissant), a free chess GUI by Francisco Salgueiro.

Bishop, Please builds on the work of [Lichess](https://lichess.org), the free chess server run by a charity. The board, the piece sets, the puzzles, the names of openings and the tournament games all come from there, shared with everyone. If you like this app, consider supporting them:

- [Donate to Lichess](https://lichess.org/patron)

## Licence

[GPL-3.0 or later](LICENSE). The piece sets come from Lichess and have [their own licences](src/assets/pieces/README.md).

The app downloads these when you ask for them, and they are not part of it: [Maia-3](https://huggingface.co/UofTCSSLab/Maia3-5M) (AGPL-3.0), the model of how people play, and the [Lichess puzzles](https://database.lichess.org/#puzzles), which are in the public domain (CC0). The opening book is made from [Chess Opening Theory](https://en.wikibooks.org/wiki/Chess_Opening_Theory) on Wikibooks (CC BY-SA 4.0), and the names of openings come from [Lichess](https://github.com/lichess-org/chess-openings). The databases are the [Lichess broadcasts](https://database.lichess.org/#broadcasts) (CC BY-SA 4.0), the [Lichess Elite database](https://database.nikonoel.fr) (CC0) and [The Week in Chess](https://theweekinchess.com/twic) (free for personal use). Photos of boards are read by [ChessLens](https://github.com/zeljko1611/ChessLens) by zeljko1611 (MIT), and scoresheets by [chess-ocr-bilstm](https://huggingface.co/GerhardTrippen/chess-ocr-bilstm) by Gerhard Trippen (MIT).
