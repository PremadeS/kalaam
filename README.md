# Kalaam

**A compiler front-end for SmartLang, written in Rust.**

CS426 Compiler Construction · Emad Sohail (BSCS23117), Mohammad Abdullah (BSCS23202), Mehar Ali (BSCS23087)

SmartLang is a small, statically typed imperative language whose keywords are Roman Urdu, borrowed from the vocabulary of qawwali. A function is a `kalaam`, it returns a `nazrana`, constants are `atal`, and truth is `haq` or `batil`. Kalaam takes a SmartLang source file through lexical, syntax and semantic analysis and produces three-address code. The four compiler phases are written in plain Rust using only the standard library; the terminal UI that shows them is built with [ratatui](https://ratatui.rs).

![Kalaam TUI overview](screenshots/tui-overview.png)

## Example

```text
atal adad HADD = 10;

kalaam kasr aadha(adad n) {
    kasr nateeja = n / 2.0;
    nazrana nateeja;
}

kalaam adad main() {
    adad jama = 0;
    dor (adad i = 1; i <= HADD; i = i + 1) {
        jama = jama + i;
    }

    haqeeqat bara = haq;
    jab_tak (jama > 20 && bara) {
        jama = jama - 5;
    }

    agar (jama == 20) {
        jama = 1;
    } warna {
        jama = 0;
    }

    kasr hissa = aadha(jama);
    nazrana jama;
}
```

This program compiles with no errors.

## Language at a glance

| Feature | Syntax |
|---|---|
| Types | `adad` (int), `kasr` (float), `harf` (char), `haqeeqat` (bool) |
| Variables and constants | `adad x = 5;` · `atal kasr PI = 3.14;` |
| Arithmetic | `+ - * / %`, unary `-`, parentheses |
| Logic and comparison | `&& \|\| !` · `< <= > >= == !=` · `haq`, `batil` |
| Conditionals | `agar (...) { } warna agar (...) { } warna { }` |
| Loops | `jab_tak (cond) { }` · `dor (init; cond; update) { }` |
| Functions | `kalaam adad naam(adad a, kasr b) { ... nazrana expr; }` |

## Compiler phases

| Phase | Module | What it does |
|---|---|---|
| Lexical analysis | `lexer.rs`, `token.rs` | Classifies tokens and reports invalid characters with line and column |
| Syntax analysis | `parser.rs`, `ast.rs` | LL(1) recursive descent; builds the parse tree and AST; recovers from errors |
| Semantic analysis | `symbol_table.rs`, `semantic.rs` | Scoped symbol tables, type checking, function and constant rules |
| Code generation | `tac.rs` | Emits three-address code with temporaries and labels |

All errors are collected in one run and reported in formal Roman Urdu, for example `Maanvi Ghalti, satar 12, khana 5: ...`.

## Getting started

Requires Rust 1.85 or newer. The first build downloads `ratatui` and its dependencies (pinned in `Cargo.lock`).

```sh
cargo run --release -- samples/valid.sl              # opens the terminal UI
cargo run --release -- --print samples/valid.sl      # prints every phase as plain text
cargo run --release -- --print samples/invalid.sl    # reports 23 errors across all phases
cargo test                                           # 17 tests
```

With no file it opens `samples/valid.sl`. When the output is piped or redirected (for example `cargo run -- samples/valid.sl > out.txt`) the plain-text report is printed instead of the UI. The report contains the token table, parse tree, symbol tables, error report and three-address code.

## Terminal UI

The UI shows the source on one side and the compiler phases on the other, and recompiles whenever the file is saved.

| Key | View |
|---|---|
| `1` Overview | the four phases as a pipeline with counts and status, and the errors of each phase |
| `2` Tokens | the token table; the selected token is highlighted in the source |
| `3` Parse tree | a foldable parse tree; the selected node highlights the source it covers |
| `4` Symbols | every scope with its symbols; the selected symbol highlights its declaration |
| `5` TAC | three-address code grouped by function |
| `6` Diagnostics | lexical, syntax and semantic errors in source order, with carets under the problem |

| Keys | Action |
|---|---|
| `1`–`6`, `Tab` | switch view |
| `↑` `↓` / `j` `k`, `PgUp` `PgDn` | move the cursor (the source follows) |
| `Enter` / `Space`, `←` `→` | parse tree: fold, unfold, go to parent |
| `e` | open the file in `$EDITOR`, recompile on exit |
| `n` / `p` | next / previous `.sl` file in the same folder |
| `s` | hide or show the source pane |
| `t` | light / dark theme (also `--light` / `--dark`) |
| `?` | help · `q` or `Esc` quits |

Use a terminal with true colour (Windows Terminal, iTerm2, GNOME Terminal, the VS Code terminal and similar).

## Project layout

```text
kalaam/
├── src/
│   ├── lexer.rs, token.rs           lexical analysis
│   ├── parser.rs, ast.rs            syntax analysis
│   ├── symbol_table.rs, semantic.rs semantic analysis
│   ├── tac.rs                       three-address code
│   ├── lib.rs                       the compiler as a library
│   ├── main.rs                      entry point: terminal UI or --print
│   ├── tui.rs                       terminal UI
│   └── print.rs                     plain-text report
├── tests/          automated tests
├── samples/        valid.sl, invalid.sl, qawwali.sl
├── screenshots/    TUI screenshot
├── report_assets/  figures for the report
├── REPORT.md       technical report
├── REPORT.docx     technical report (Word)
└── REPORT.pdf      technical report (PDF)
```
