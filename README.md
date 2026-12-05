# kalaam-tui

A terminal UI for Kalaam, the SmartLang compiler in `../kalaam`. It runs the real
compiler (linked as a library, unmodified) and shows every phase beside the
source, with the source following whatever you select.

![overview](screenshots/overview-errors.png)

| Key | View |
|---|---|
| `1` Overview | the four phases as a pipeline with counts and status, token categories, diagnostics per phase, every function with its signature and TAC size |
| `2` Tokens | full token table (#, line:col, category, lexeme, kind); the selected token is highlighted in the source |
| `3` Parse tree | the parse tree as a foldable outline; selecting a node highlights the exact source it covers |
| `4` Symbols | every scope, nested under its parent, with name, kind, type, const, line and info; selecting a symbol highlights its declaration |
| `5` TAC | three-address code grouped by function; the temporaries and labels on the cursor row light up wherever they are used |
| `6` Diagnostics | lexical, syntax and semantic errors in source order, printed like rustc with carets under the problem |

The source pane colours code from the compiler's own tokens, marks error lines
in the gutter in the colour of their phase, and underlines the offending text.

The file is watched: save it in any editor and the TUI recompiles immediately.

## Run

Needs Rust 1.85 or newer (tested with 1.85.1 and 1.97). From this folder:

```sh
cargo run --release -- ../kalaam/samples/invalid.sl
```

With no argument it opens `../kalaam/samples/valid.sl`. The first build
downloads `ratatui` 0.29 and its dependencies (pinned in Cargo.lock to versions that build on Rust 1.85); the
compiler itself still has no dependencies.

### Light or dark terminal

There are two palettes. Press `t` to switch (the choice is remembered in
`~/.kalaam-tui-theme`), or start with `--light` / `--dark`, or set
`KALAAM_THEME=light`. With nothing set it follows `$COLORFGBG` when the
terminal provides it, otherwise dark.

![light](screenshots/light-overview.png)

Use a terminal with true colour: Windows Terminal, iTerm2, WezTerm, Kitty,
Alacritty, GNOME Terminal and the VS Code terminal all work. The old Windows
console (`cmd.exe` outside Windows Terminal) shows approximate colours.

## Keys

| Keys | Action |
|---|---|
| `1`–`6`, `Tab`, `[` `]` | switch view |
| `↑` `↓` / `j` `k`, `PgUp` `PgDn`, `g` `G` | move the cursor (the source follows) |
| `J` `K` or mouse wheel over the source | scroll the source by itself |
| click | select a row or a tab |
| `Enter` / `Space`, `←` `→` / `h` `l` | parse tree: fold, unfold, go to parent |
| `E` / `C` | parse tree: expand all / collapse to top level |
| `e` | open the file in `$EDITOR` (at the selected line), recompile on exit |
| `n` / `p` | next / previous `.sl` file in the same folder |
| `r` | recompile now |
| `s` | hide or show the source pane |
| `t` | light / dark theme |
| `?` | help · `q` or `Esc` quits |

Screenshots of every view are in `screenshots/`.
