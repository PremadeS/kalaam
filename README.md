# Kalaam

**A compiler front-end for SmartLang, written in Rust.**

CS426 Compiler Construction · Emad Sohail (BSCS23117), Mohammad Abdullah (BSCS23202), Mehar Ali (BSCS23087)

SmartLang is a small, statically typed imperative language whose keywords are Roman Urdu, borrowed from the vocabulary of qawwali. A function is a `kalaam`, it returns a `nazrana`, constants are `atal`, and truth is `haq` or `batil`. Kalaam takes a SmartLang source file through lexical, syntax and semantic analysis and produces three-address code. It is written in plain Rust with no external crates.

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

Requires Rust 1.85 or newer.

```sh
cargo run -- samples/valid.sl      # compiles cleanly
cargo run -- samples/invalid.sl    # reports 23 errors across all phases
cargo run -- samples/qawwali.sl    # short example
cargo test                         # 17 tests
```

For each file the compiler prints the token table, parse tree, symbol tables, error report and three-address code.

## Project layout

```text
kalaam/
├── src/            compiler source (one module per phase, plus main.rs)
├── tui/            terminal UI (separate crate that uses the compiler as a library)
├── tests/          automated tests
├── samples/        valid.sl, invalid.sl, qawwali.sl
├── screenshots/    TUI screenshot
├── report_assets/  figures for the report
├── REPORT.md       technical report
├── REPORT.docx     technical report (Word)
└── REPORT.pdf      technical report (PDF)
```

## Terminal UI

`kalaam-tui` is an optional companion that shows every phase side by side with the source and recompiles on save. Run it from its folder:

```sh
cd tui
cargo run --release -- ../samples/valid.sl
```
