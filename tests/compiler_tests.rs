use kalaam::lexer::Lexer;
use kalaam::parser::Parser;
use kalaam::semantic::Checker;
use kalaam::tac::CodeGen;
use kalaam::token::TokKind;

#[test]
fn test_lexer_valid_tokens() {
    let code = "atal adad SUNDAY_LIMIT = 100; kasr fugue = 3.14; haqeeqat kafka = haq; harf acheron = 'S';";
    let mut lexer = Lexer::new(code);
    let (tokens, errors) = lexer.scan_all();

    assert!(errors.is_empty(), "valid code should not have lex errors");
    assert_eq!(tokens[0].kind, TokKind::Const);
    assert_eq!(tokens[1].kind, TokKind::Int);
    assert_eq!(tokens[2].kind, TokKind::Ident("SUNDAY_LIMIT".into()));
}

#[test]
fn test_lexer_error_reporting() {
    let code = "adad spark = @; kasr bad_float = 1.2.3; haqeeqat bad_op = haq & batil;";
    let mut lexer = Lexer::new(code);
    let (_tokens, errors) = lexer.scan_all();

    assert_eq!(errors.len(), 3);
    assert!(errors[0].msg.contains("ajnabi harf '@'"));
    assert!(errors[1].msg.contains("aik se zyada nuqte"));
    assert!(errors[2].msg.contains("shayad '&&' muraad hai"));
}

#[test]
fn test_parser_parse_tree_and_recovery() {
    let code = "adad jingliu = 10; adad broken = ; adad blade = 30;";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, pt) = parser.parse_program();

    assert!(!parser.problems.is_empty(), "missing expression should trigger syntax error");

    assert_eq!(prog.items.len(), 2);
    let tree_str = pt.pretty_print();
    assert!(tree_str.contains("Program"));
    assert!(tree_str.contains("VarDecl"));
}

#[test]
fn test_semantic_redeclaration_same_scope() {
    let code = "adad ruan_mei = 10; kasr ruan_mei = 20.0;";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut checker = Checker::new();
    checker.run(&prog);

    assert_eq!(checker.errors.len(), 1);
    assert!(checker.errors[0].msg.contains("pehle hi"));
}

#[test]
fn test_semantic_float_to_int_assignment() {
    let code = "kalaam adad main() { adad firefly = 3.14; nazrana 0; }";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut checker = Checker::new();
    checker.run(&prog);

    assert!(!checker.errors.is_empty());
    assert!(checker.errors[0].msg.contains("kasr ko adad mein samoya nahi ja sakta"));
}

#[test]
fn test_semantic_const_reassignment() {
    let code = "atal adad FIREFLY_MAX = 50; kalaam adad main() { FIREFLY_MAX = 60; nazrana 0; }";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut checker = Checker::new();
    checker.run(&prog);

    assert!(!checker.errors.is_empty());
    assert!(checker.errors[0].msg.contains("ko badalna mumkin nahi"));
}

#[test]
fn test_semantic_function_validation() {
    let code = "
        kalaam adad himeko_add(adad a, adad b) { nazrana a + b; }
        kalaam adad main() {
            adad r1 = himeko_add(5);
            adad r2 = himeko_add(5, haq);
            nazrana 0;
        }
    ";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut checker = Checker::new();
    checker.run(&prog);

    assert_eq!(checker.errors.len(), 2);
    assert!(checker.errors[0].msg.contains("ko 2 daleel(en) chahiye, 1 milin"));
    assert!(checker.errors[1].msg.contains("'adad' honi chahiye"));
}

#[test]
fn test_semantic_return_type_mismatch() {
    let code = "kalaam adad sunday_check() { nazrana 3.14; }";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut checker = Checker::new();
    checker.run(&prog);

    assert_eq!(checker.errors.len(), 1);
    assert!(checker.errors[0].msg.contains("ka nazrana"));
}

#[test]
fn test_tac_generation_for_expressions_and_control_flow() {
    let code = "
        kalaam adad mydei_calc(adad x) {
            adad total = 0;
            agar (x > 10) {
                total = x * 2;
            } warna {
                total = x + 1;
            }
            jab_tak (x < 20) {
                x = x + 1;
            }
            nazrana total;
        }
    ";
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();

    let mut codegen = CodeGen::new();
    let tac = codegen.generate(&prog);

    let tac_str = CodeGen::format(&tac);
    assert!(tac_str.contains("kalaam shuru mydei_calc"));
    assert!(tac_str.contains("ifFalse"));
    assert!(tac_str.contains("goto"));
    assert!(tac_str.contains("nazrana total"));
    assert!(tac_str.contains("kalaam khatam mydei_calc"));
}

#[test]
fn test_end_to_end_valid_sample() {
    let sample_code = std::fs::read_to_string("samples/valid.sl").expect("valid.sl should exist");
    let mut lexer = Lexer::new(&sample_code);
    let (tokens, lex_errors) = lexer.scan_all();
    assert!(lex_errors.is_empty(), "valid.sl should have no lexical errors");

    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();
    assert!(parser.problems.is_empty(), "valid.sl should have no syntax errors");

    let mut checker = Checker::new();
    checker.run(&prog);
    assert!(checker.errors.is_empty(), "valid.sl should have no semantic errors");

    let mut codegen = CodeGen::new();
    let tac = codegen.generate(&prog);
    assert!(!tac.is_empty(), "valid.sl should produce TAC");
}

fn parse_src(code: &str) -> (kalaam::ast::Program, Parser) {
    let mut lexer = Lexer::new(code);
    let (tokens, _) = lexer.scan_all();
    let mut parser = Parser::new(tokens);
    let (prog, _) = parser.parse_program();
    (prog, parser)
}

fn fn_names(prog: &kalaam::ast::Program) -> Vec<String> {
    prog.items.iter().filter_map(|i| match i {
        kalaam::ast::TopLevel::Function(f) => Some(f.name.clone()),
        _ => None,
    }).collect()
}

#[test]
fn test_parser_keeps_function_with_broken_return() {
    let code = "
        kalaam adad no_semi(adad a) { nazrana a
        }
        kalaam adad bad_expr(adad a) {
            nazrana a + ;
        }
        kalaam adad after() { nazrana 1; }
    ";
    let (prog, parser) = parse_src(code);
    assert_eq!(fn_names(&prog), vec!["no_semi", "bad_expr", "after"]);
    assert_eq!(parser.problems.len(), 2, "one error per broken nazrana: {:?}", parser.problems);

    let mut checker = Checker::new();
    checker.run(&prog);
    assert!(checker.errors.is_empty(), "{:?}", checker.errors);
}

#[test]
fn test_parser_keeps_function_with_broken_params() {
    let code = "
        kalaam kasr scale(adad a, b, adad c) { nazrana 1.5; }
        kalaam adad missing_paren(adad a { nazrana a; }
        kalaam adad after() { nazrana 2; }
    ";
    let (prog, parser) = parse_src(code);
    assert_eq!(fn_names(&prog), vec!["scale", "missing_paren", "after"]);
    assert_eq!(parser.problems.len(), 2, "{:?}", parser.problems);
    if let kalaam::ast::TopLevel::Function(f) = &prog.items[0] {
        let names: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["a", "c"], "the good parameters are kept");
    }
}

#[test]
fn test_tac_function_receives_parameters() {
    let code = "
        kalaam adad add(adad x, adad y) { nazrana x + y; }
        kalaam adad main() { adad r = add(1, 2); nazrana r; }
    ";
    let (prog, _) = parse_src(code);
    let tac = CodeGen::format(&CodeGen::new().generate(&prog));
    assert!(tac.contains("receive x"));
    assert!(tac.contains("receive y"));

    assert!(!tac.contains("param x"));
    assert!(!tac.contains("param y"));

    assert!(tac.contains("param 1"));
    assert!(tac.contains("param 2"));
}

#[test]
fn test_symbol_table_columns_line_up() {
    let code = "
        atal kasr A_VERY_LONG_CONSTANT_NAME_FOR_WIDTH = 1.0;
        kalaam adad f(adad p) { adad local = 1; nazrana local; }
    ";
    let (prog, _) = parse_src(code);
    let mut checker = Checker::new();
    checker.run(&prog);
    let dump = checker.table.dump();

    for table in dump.split("\n\n").filter(|t| !t.trim().is_empty()) {
        let widths: Vec<usize> = table.lines().map(|l| l.chars().count()).collect();
        assert!(widths.windows(2).all(|w| w[0] == w[1]), "misaligned table:\n{}", table);
    }
    assert!(dump.contains("| Atal "));
}

#[test]
fn test_function_without_kalaam_is_reported() {
    let code = "adad bina_kalaam() { nazrana 1; } kalaam adad theek() { nazrana 2; }";
    let (prog, parser) = parse_src(code);
    assert_eq!(fn_names(&prog), vec!["bina_kalaam", "theek"]);
    assert_eq!(parser.problems.len(), 1);
    assert!(parser.problems[0].detail.contains("'kalaam' darkaar"));
}

#[test]
fn test_english_keywords_are_plain_identifiers() {
    let mut lexer = Lexer::new("int return true");
    let (tokens, errors) = lexer.scan_all();
    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokKind::Ident("int".into()));
    assert_eq!(tokens[1].kind, TokKind::Ident("return".into()));
    assert_eq!(tokens[2].kind, TokKind::Ident("true".into()));
}

#[test]
fn test_qawwali_sample_compiles() {
    let code = std::fs::read_to_string("samples/qawwali.sl").expect("qawwali.sl should exist");
    let (prog, parser) = parse_src(&code);
    assert!(parser.problems.is_empty(), "{:?}", parser.problems);
    let mut checker = Checker::new();
    checker.run(&prog);
    assert!(checker.errors.is_empty(), "{:?}", checker.errors);
    let tac = CodeGen::format(&CodeGen::new().generate(&prog));
    assert!(tac.contains("kalaam shuru jhoom"));
    assert!(tac.contains("nazrana x"));
}
