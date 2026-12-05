use kalaam::lexer::Lexer;
use kalaam::parser::Parser;
use kalaam::semantic::Checker;
use kalaam::tac::CodeGen;
use std::env;
use std::fs;
use std::process;

fn header(title: &str) {
    println!("\n{}", "=".repeat(80));
    println!("  {}", title);
    println!("{}\n", "=".repeat(80));
}

fn section(title: &str) {
    println!("\n{}", "-".repeat(80));
    println!("  {}", title);
    println!("{}\n", "-".repeat(80));
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let filepath = if args.len() > 1 {
        args[1].clone()
    } else {
        let fallback = "samples/valid.sl".to_string();
        println!("[info] no source file specified, using default: '{}'", fallback);
        println!("[hint] usage: cargo run -- <path-to-your-file.sl>\n");
        fallback
    };

    println!("========================================================================");
    println!("          KALAAM : SMARTLANG COMPILER FRONT-END  (CS426)");
    println!("========================================================================");
    println!("source: {}\n", filepath);

    let source = match fs::read_to_string(&filepath) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[error] cannot read '{}': {}", filepath, e);
            process::exit(1);
        }
    };

    let line_count = source.lines().count();

    header("PHASE 1: LEXICAL ANALYSIS");

    let mut lexer = Lexer::new(&source);
    let (tokens, lex_errors) = lexer.scan_all();

    println!("tokens found: {}", tokens.len());
    println!("{:<6} {:<10} {:<14} {:<24} {:<20}",
        "#", "Pos", "Category", "Lexeme", "Kind");
    println!("{}", "-".repeat(80));

    for (i, tok) in tokens.iter().enumerate() {
        let lexeme_display = if tok.text.is_empty() { "<EOF>" } else { &tok.text };
        println!("{:<6} {:<10} {:<14} {:<24} {:<20}",
            i + 1,
            tok.loc.to_string(),
            tok.get_category().to_string(),
            lexeme_display,
            format!("{}", tok.kind));
    }

    section("Lexical Errors");
    if lex_errors.is_empty() {
        println!("[ok] no lexical errors found");
    } else {
        println!("[!!] {} lexical error(s):", lex_errors.len());
        for e in &lex_errors {
            println!("  * {}", e);
        }
    }

    header("PHASE 2: SYNTAX ANALYSIS");

    let mut parser = Parser::new(tokens);
    let (program, parse_tree) = parser.parse_program();

    println!("Parse Tree:\n{}", parse_tree.pretty_print());

    section("Syntax Errors");
    if parser.problems.is_empty() {
        println!("[ok] no syntax errors");
    } else {
        println!("[!!] {} syntax error(s) (recovery attempted):", parser.problems.len());
        for e in &parser.problems {
            println!("  * {}", e);
        }
    }

    header("PHASE 3: SEMANTIC ANALYSIS");

    let mut checker = Checker::new();
    checker.run(&program);

    println!("Symbol Tables:\n");
    print!("{}", checker.table.dump());

    section("Semantic Errors");
    if checker.errors.is_empty() {
        println!("[ok] no semantic errors");
    } else {
        println!("[!!] {} semantic error(s):", checker.errors.len());
        for e in &checker.errors {
            println!("  * {}", e);
        }
    }

    header("PHASE 4: INTERMEDIATE CODE (TAC)");

    let has_errors = !lex_errors.is_empty() || !parser.problems.is_empty()
        || !checker.errors.is_empty();

    if has_errors {
        println!("[warn] there were errors in earlier phases");
        println!("[warn] generating best-effort TAC for the parts that parsed\n");
    }

    let mut codegen = CodeGen::new();
    let tac = codegen.generate(&program);

    if tac.is_empty() {
        println!("(no code generated)");
    } else {
        println!("{}", CodeGen::format(&tac));
    }

    header("SUMMARY");
    println!("file:             {}", filepath);
    println!("lines:            {}", line_count);
    println!("lexical errors:   {}", lex_errors.len());
    println!("syntax errors:    {}", parser.problems.len());
    println!("semantic errors:  {}", checker.errors.len());

    let total_errs = lex_errors.len() + parser.problems.len() + checker.errors.len();
    if total_errs == 0 {
        println!("\n>>> COMPILATION OK (0 errors) <<<");
    } else {
        println!("\n>>> COMPILATION FAILED ({} errors) <<<", total_errs);
    }
    println!("========================================================================\n");
}
