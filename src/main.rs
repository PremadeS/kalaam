//! Kalaam: compiler front-end for SmartLang.
//!
//! By default the program opens a terminal UI that shows every phase next to
//! the source. With `--print`, or when the output is not a terminal (piped or
//! redirected), it prints the same results as plain text instead.

mod print;
mod tui;

use std::io::IsTerminal;
use std::path::PathBuf;

pub const USAGE: &str = "usage: kalaam [--print] [--light | --dark] <file.sl>";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", USAGE);
        println!();
        println!("  <file.sl>   SmartLang source file (default: samples/valid.sl)");
        println!("  --print     print tokens, parse tree, symbol tables, errors and TAC as text");
        println!("  --light     light colour theme for the terminal UI");
        println!("  --dark      dark colour theme for the terminal UI");
        return;
    }

    let path = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => PathBuf::from(p),
        None => default_sample(),
    };

    let plain = args.iter().any(|a| a == "--print") || !std::io::stdout().is_terminal();
    if plain {
        print::report(&path);
    } else {
        tui::start(path, &args);
    }
}

fn default_sample() -> PathBuf {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples/valid.sl");
    if p.exists() { p } else { PathBuf::from("samples/valid.sl") }
}
