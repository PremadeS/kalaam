# Kalaam: A SmartLang Compiler Front-End in Rust

**Course:** CS426 Compiler Construction  
**Team:**  
Emad Sohail (BSCS23117)  
Mohammad Abdullah (BSCS23202)  
Mehar Ali (BSCS23087)  
**Project:** Kalaam (Rust, with a terminal UI)

---

## 1. Title

**Kalaam: Design and Implementation of a Compiler Front-End for SmartLang in Rust**

## 2. Abstract

For this project we built the front-end of a compiler for SmartLang, a small typed language given in the course spec. The compiler is called Kalaam and is written in Rust. The compiler phases use only the standard library. It has four phases: a lexer, a recursive descent parser that builds a parse tree, a semantic checker with scoped symbol tables, and a generator for three-address code (TAC). A terminal UI shows the output of every phase next to the source code. We wrote all keywords in Roman Urdu, taken from qawwali words. For example a function starts with `kalaam` and returns with `nazrana`. Error messages are also in Roman Urdu. The compiler finds all errors in one run instead of stopping at the first one. We tested it with 17 automated tests and three sample programs. The valid program compiles with no errors, and the invalid program reports all 23 errors that we planted in it.

## 3. Background

A compiler front-end reads source code and checks that it is correct before any machine code is made. It usually has these parts:

- **Lexical analysis** breaks the text into tokens such as keywords, names, numbers and symbols.
- **Syntax analysis** checks that the tokens follow the grammar and builds a tree.
- **Semantic analysis** checks meaning, for example types, scopes and function calls.
- **Intermediate code generation** turns the tree into simple instructions like TAC, which a back-end can later turn into machine code.

Many courses use tools like Flex and Bison to generate the lexer and parser. We wrote every phase by hand instead, so we could control error recovery and understand each step. We chose Rust because its enums and `match` make it easy to model tokens and tree nodes, and the compiler warns if a case is missed.

## 4. Introduction

SmartLang supports only the six features required by the spec: variable declarations, arithmetic expressions, logical expressions, conditionals, loops and functions. It has four types: integer, float, char and boolean.

The goals of the project were:

1. Classify every token into Keyword, Identifier, Operator, Literal or Delimiter, and report bad tokens with line numbers.
2. Parse the program, print a parse tree, and keep going after a syntax error.
3. Keep a symbol table for every scope and report type errors, undeclared names, redeclarations, bad function calls and wrong return types.
4. Produce three-address code for correct programs.

### 4.1 Keywords

We replaced the English keywords with Roman Urdu words. Each word matches what the keyword does. English words like `int` or `return` are now ordinary names.

| Concept | Keyword | Meaning |
|---|---|---|
| int | `adad` | number |
| float | `kasr` | fraction |
| char | `harf` | letter |
| bool | `haqeeqat` | truth |
| const | `atal` | unchanging |
| true / false | `haq` / `batil` | true / false |
| if / else | `agar` / `warna` | if / otherwise |
| while | `jab_tak` | as long as |
| for | `dor` | a cycle |
| function | `kalaam` | a qawwali poem |
| return | `nazrana` | an offering |

Here is a short program in SmartLang:

```text
kalaam adad jhoom(adad x) {
    atal adad hadd = 3;
    jab_tak (x < hadd) {
        x = x + 1;
    }
    nazrana x;
}

kalaam adad main() {
    adad sur = jhoom(0);
    nazrana sur;
}
```

## 5. System Design

### 5.1 Architecture

The source file goes through the four phases in order. Each phase collects its errors in a list and passes its output to the next phase. At the end `main.rs` shows the tokens, parse tree, symbol tables, all errors and the TAC, either in a terminal UI or, with `--print`, as plain text.

![Figure 1. Kalaam compiler pipeline](report_assets/pipeline.png)

| Phase | Files | Output |
|---|---|---|
| Lexer | `token.rs`, `lexer.rs` | token list and lexical errors |
| Parser | `ast.rs`, `parser.rs` | parse tree, AST and syntax errors |
| Semantic checker | `symbol_table.rs`, `semantic.rs` | symbol tables and semantic errors |
| Code generator | `tac.rs` | three-address code |

### 5.2 Grammar

The grammar is written in EBNF. It has no left recursion, so it works with a recursive descent parser using one token of lookahead. Operator precedence comes from the order of the expression rules, from `||` (lowest) to unary operators (highest).

```ebnf
Program      ::= ( GlobalVar | FunctionDef )* EOF ;
GlobalVar    ::= [ "atal" ] Type ID [ "=" Expr ] ";" ;
FunctionDef  ::= "kalaam" Type ID "(" [ Param ( "," Param )* ] ")"
                 "{" Stmt* ReturnStmt "}" ;
Param        ::= Type ID ;
Type         ::= "adad" | "kasr" | "harf" | "haqeeqat" ;

Stmt         ::= VarDecl | AssignStmt | CallStmt | IfStmt
               | WhileStmt | ForStmt | "{" Stmt* "}" ;
VarDecl      ::= [ "atal" ] Type ID [ "=" Expr ] ";" ;
AssignStmt   ::= ID "=" Expr ";" ;
CallStmt     ::= ID "(" [ ArgList ] ")" ";" ;
IfStmt       ::= "agar" "(" Expr ")" "{" Stmt* "}"
                 ( "warna" "agar" "(" Expr ")" "{" Stmt* "}" )*
                 [ "warna" "{" Stmt* "}" ] ;
WhileStmt    ::= "jab_tak" "(" Expr ")" "{" Stmt* "}" ;
ForStmt      ::= "dor" "(" [ VarDecl | ID "=" Expr ] ";" [ Expr ] ";"
                 [ ID "=" Expr ] ")" "{" Stmt* "}" ;
ReturnStmt   ::= "nazrana" Expr ";" ;

Expr         ::= AndExpr ( "||" AndExpr )* ;
AndExpr      ::= EqExpr ( "&&" EqExpr )* ;
EqExpr       ::= RelExpr ( ( "==" | "!=" ) RelExpr )* ;
RelExpr      ::= AddExpr ( ( "<" | "<=" | ">" | ">=" ) AddExpr )* ;
AddExpr      ::= MulExpr ( ( "+" | "-" ) MulExpr )* ;
MulExpr      ::= Unary ( ( "*" | "/" | "%" ) Unary )* ;
Unary        ::= ( "-" | "!" ) Unary | Primary ;
Primary      ::= INT | FLOAT | CHAR | "haq" | "batil"
               | ID "(" [ ArgList ] ")" | ID | "(" Expr ")" ;
ArgList      ::= Expr ( "," Expr )* ;
```

## 6. Implementation Details

### 6.1 Lexer

The lexer reads the file one character at a time and keeps track of the line and column. It skips spaces and both kinds of comments (`//` and `/* */`). Each token gets one of the five categories. When it finds something wrong, such as `@`, a single `&`, or a number like `12.34.56`, it adds an error with the line and column and then continues with the next character, so one bad character does not stop the whole run.

### 6.2 Parser

The parser is a recursive descent parser with one function per grammar rule. While parsing it builds two trees: a parse tree that shows every token and rule (printed for the user), and an AST that the later phases use.

For error recovery we used panic mode. When the parser finds an unexpected token, it reports it and skips tokens until it reaches a `;`, a `}`, or a keyword that starts a new statement. Then it carries on. A function with a broken parameter list or a broken return statement is still kept, so its body is still checked.

### 6.3 Symbol table and semantic checks

The checker runs in two passes. The first pass puts all global variables and function signatures into scope 0 (named `Aalami`, meaning global). This lets a function call another function that is defined later. The second pass goes through each function body. Each function, loop and `agar` block opens a new scope that points to its parent scope. A name is looked up in the current scope first and then in the parent scopes.

The checker reports:

- a name that is used but never declared
- a name declared twice in the same scope
- a change to an `atal` constant
- a type mismatch, including `kasr` assigned to `adad`
- arithmetic on `haqeeqat` or `harf` values, and `%` on non-integers
- a condition in `agar`, `jab_tak` or `dor` that is not `haqeeqat`
- a call with the wrong number or types of arguments, or to an unknown function
- a `nazrana` whose type does not match the function's return type

### 6.4 Three-address code

The code generator walks the AST and prints one simple instruction per line. It uses temporaries `t1, t2, ...` for parts of expressions and labels `L1, L2, ...` for jumps. Loops and `agar` use `ifFalse ... goto` and `goto`. For function calls, the caller sends each argument with `param` and then uses `call`. The function itself starts with `kalaam shuru`, takes its arguments with `receive`, and ends with `nazrana` and `kalaam khatam`.

### 6.5 Error messages

All errors are written in Roman Urdu. Each one says the phase (`Lafzi` for lexical, `Nahvi` for syntax, `Maanvi` for semantic) and the place (`satar` is the line, `khana` is the column). For example:

```text
Nahvi Ghalti, satar 7, khana 30: misra adhoora reh gaya, semicolon darkaar hai
Maanvi Ghalti, satar 24: kasr ko adad mein samoya nahi ja sakta ('jing_yuan_int')
```

## 7. Testing

We tested the compiler in two ways: automated tests and sample programs.

### 7.1 Sample programs

| File | Purpose |
|---|---|
| `samples/valid.sl` | Uses all six features together. Should compile with 0 errors. |
| `samples/invalid.sl` | Has 4 lexical, 5 syntax and 14 semantic errors on purpose (23 total). |
| `samples/qawwali.sl` | A short program with a loop, a constant and a function call. |

The invalid file covers every error the spec asks for: bad characters with line numbers, syntax recovery, type mismatch, `kasr` to `adad`, wrong return type, wrong argument count and type, undeclared names and redeclaration in the same scope.

### 7.2 Automated tests

The file `tests/compiler_tests.rs` has 17 tests, run with `cargo test`.

| Area | What is tested |
|---|---|
| Lexer | valid tokens; bad characters, bad numbers and a single `&`; English words are plain names |
| Parser | parse tree and recovery; functions kept after broken parameters or a broken return; function without `kalaam` is reported |
| Semantic | redeclaration; `kasr` to `adad`; changing a constant; function call checks; return type mismatch; symbol table printing |
| TAC | labels and temporaries in loops and branches; parameters taken with `receive` |
| End to end | `valid.sl` and `qawwali.sl` compile with 0 errors |

## 8. Results

All outputs below are real output from running the compiler. To keep the report short we show parts of the output. The full output can be seen by running the commands in the README.

### 8.1 Valid program

Running `cargo run -- --print samples/valid.sl` gives 0 errors. The program has 316 tokens, 13 scopes and produces 94 TAC instructions.

```text
lines:            70
lexical errors:   0
syntax errors:    0
semantic errors:  0
>>> COMPILATION OK (0 errors) <<<
```

### 8.2 Tokens

The first tokens of `samples/qawwali.sl`:

```text
tokens found: 51
#      Pos        Category       Lexeme                   Kind
--------------------------------------------------------------------------------
1      1:1        Keyword        kalaam                   kalaam
2      1:8        Keyword        adad                     adad
3      1:13       Identifier     jhoom                    ID(jhoom)
4      1:18       Delimiter      (                        (
5      1:19       Keyword        adad                     adad
6      1:24       Identifier     x                        ID(x)
7      1:25       Delimiter      )                        )
8      1:27       Delimiter      {                        {
9      2:5        Keyword        atal                     atal
10     2:10       Keyword        adad                     adad
11     2:15       Identifier     hadd                     ID(hadd)
12     2:20       Operator       =                        =
13     2:22       Literal        3                        ADAD(3)
14     2:23       Delimiter      ;                        ;
```

### 8.3 Parse tree

Part of the parse tree for the function `jhoom` in `qawwali.sl`:

```text
Program
├── FnDecl: adad jhoom(..)
│   ├── Kw: kalaam
│   ├── Type: adad
│   ├── Id: jhoom
│   ├── (
│   ├── Params
│   │   └── Param: adad x
│   │       ├── Type: adad
│   │       └── Id: x
│   ├── )
│   ├── Body
│   │   ├── ConstDecl
│   │   │   ├── Kw: atal
│   │   │   ├── Type: adad
│   │   │   ├── Id: hadd
│   │   │   ├── Op: =
│   │   │   ├── Lit: adad(3)
│   │   │   └── ;
│   │   ├── WhileStmt
│   │   │   ├── Kw: jab_tak
│   │   │   ├── (
│   │   │   ├── Condition
│   │   │   │   └── BinExpr: <
│   │   │   │       ├── Id: x
│   │   │   │       ├── Op: <
│   │   │   │       └── Id: hadd
│   │   │   ├── )
│   │   │   └── LoopBody
│   │   │       └── Assign: x
│   │   │           ├── Id: x
│   │   │           ├── Op: =
│   │   │           ├── BinExpr: +
│   │   │           │   ├── Id: x
│   │   │           │   ├── Op: +
│   │   │           │   └── Lit: adad(1)
│   │   │           └── ;
│   │   └── ReturnStmt
│   │       ├── Kw: nazrana
│   │       ├── Id: x
│   │       └── ;
│   └── }
```

### 8.4 Symbol tables

The global scope and the scope of `jhoom`:

```text
+----------------------------------------------------------------------+
| Scope 0 | Aalami | Parent: None (root)                               |
+-------+--------+------+-------+------+-------------------------------+
| Name  | Kind   | Type | Const | Line | Info                          |
+-------+--------+------+-------+------+-------------------------------+
| jhoom | Kalaam | adad | nahi  | 1    | nazrana adad, dalaail: (adad) |
| main  | Kalaam | adad | nahi  | 9    | nazrana adad, dalaail: ()     |
+-------+--------+------+-------+------+-------------------------------+

+--------------------------------------------------------------+
| Scope 1 | kalaam jhoom | Parent: Scope 0                     |
+------+-----------+------+-------+------+---------------------+
| Name | Kind      | Type | Const | Line | Info                |
+------+-----------+------+-------+------+---------------------+
| hadd | Atal      | adad | haan  | 2    | na-qabil-e-tabdeel  |
| x    | Parameter | adad | nahi  | 1    | kalaam ka parameter |
+------+-----------+------+-------+------+---------------------+
```

### 8.5 Error report

Running `cargo run -- --print samples/invalid.sl` reports every planted error in one run:

```text
Lafzi Ghalti, satar 2, khana 1: ajnabi harf '@' is zabaan ka hissa nahi (mila: '@')
Lafzi Ghalti, satar 3, khana 1: ajnabi harf '$' is zabaan ka hissa nahi (mila: '$')
Lafzi Ghalti, satar 5, khana 21: adad mein aik se zyada nuqte hain (mila: '12.34.56')
Lafzi Ghalti, satar 7, khana 28: akela '&' is zabaan mein jaiz nahi, shayad '&&' muraad hai (mila: '&')
Nahvi Ghalti, satar 5, khana 29: yahan ibarat darkaar hai (darkaar: qeemat, naam ya '(', mila: ';')
Nahvi Ghalti, satar 7, khana 30: misra adhoora reh gaya, semicolon darkaar hai (darkaar: ';', mila: 'batil')
Nahvi Ghalti, satar 38, khana 5: misra adhoora reh gaya, semicolon darkaar hai (darkaar: ';', mila: 'adad')
Nahvi Ghalti, satar 40, khana 10: mutaghayyar ke liye naam darkaar hai (darkaar: naam, mila: '=')
Nahvi Ghalti, satar 67, khana 1: misra adhoora reh gaya, semicolon darkaar hai (darkaar: ';', mila: '}')
Maanvi Ghalti, satar 12: 'ruan_mei_var' pehle hi Aalami (scope 0) mein darj hai
Maanvi Ghalti, satar 16: 'pela_debuff' pehle hi kalaam anaxa_test (scope 1) mein darj hai
Maanvi Ghalti, satar 18: atal 'FIREFLY_MAX' ko badalna mumkin nahi (satar 9 par darj)
Maanvi Ghalti, satar 20: 'aventurine_luck' naam mehfil mein darj nahi
Maanvi Ghalti, satar 22: 'numby_value' naam mehfil mein darj nahi
Maanvi Ghalti, satar 24: kasr ko adad mein samoya nahi ja sakta ('jing_yuan_int')
Maanvi Ghalti, satar 26: 'haqeeqat' ko 'adad' mutaghayyar 'gepard_shield' mein rakha nahi ja sakta
Maanvi Ghalti, satar 29: '+' ko adadi qeematein chahiye, 'adad' aur 'haqeeqat' milin
Maanvi Ghalti, satar 31: '!' ko haqeeqat chahiye, 'adad' mili
Maanvi Ghalti, satar 33: agar ki shart haqeeqat honi chahiye, 'adad' mili
Maanvi Ghalti, satar 51: kalaam 'sunday_broken_return' ka nazrana 'adad' hona chahiye, 'kasr' mila
Maanvi Ghalti, satar 56: kalaam 'himeko_add' ko 2 daleel(en) chahiye, 1 milin
Maanvi Ghalti, satar 58: kalaam 'himeko_add' ki daleel 2 'adad' honi chahiye, 'haqeeqat' mili
Maanvi Ghalti, satar 60: kalaam 'black_swan_mystery' mehfil mein darj nahi

lexical errors:   4
syntax errors:    5
semantic errors:  14
>>> COMPILATION FAILED (23 errors) <<<
```

### 8.6 Intermediate code

TAC for `qawwali.sl`:

```text
  // --- Kalaam: jhoom (adad) ---
  [01] kalaam shuru jhoom
  [02] receive x
  [03] hadd = 3
L1:
  [04] t1 = x < hadd
  [05] ifFalse t1 goto L2
  [06] t2 = x + 1
  [07] x = t2
  [08] goto L1
L2:
  [09] nazrana x
  [10] kalaam khatam jhoom

  // --- Kalaam: main (adad) ---
  [11] kalaam shuru main
  [12] param 0
  [13] t3 = call jhoom, 1
  [14] sur = t3
  [15] nazrana sur
  [16] kalaam khatam main
```

### 8.7 Automated tests

```text
running 17 tests
test test_end_to_end_valid_sample ... ok
test test_english_keywords_are_plain_identifiers ... ok
test test_function_without_kalaam_is_reported ... ok
test test_lexer_error_reporting ... ok
test test_lexer_valid_tokens ... ok
test test_parser_keeps_function_with_broken_params ... ok
test test_parser_keeps_function_with_broken_return ... ok
test test_parser_parse_tree_and_recovery ... ok
test test_qawwali_sample_compiles ... ok
test test_semantic_const_reassignment ... ok
test test_semantic_float_to_int_assignment ... ok
test test_semantic_function_validation ... ok
test test_semantic_redeclaration_same_scope ... ok
test test_semantic_return_type_mismatch ... ok
test test_symbol_table_columns_line_up ... ok
test test_tac_function_receives_parameters ... ok
test test_tac_generation_for_expressions_and_control_flow ... ok

test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

## 9. Conclusion

Kalaam meets all the requirements of the project. It reads a SmartLang file, prints the tokens, parse tree, symbol tables, errors and three-address code, and it finds all errors in one run. Writing every phase by hand helped us understand how scanning, parsing, scopes and code generation fit together. The Roman Urdu keywords and error messages gave the language its own character. A next step would be a back-end that turns the TAC into real machine code.
