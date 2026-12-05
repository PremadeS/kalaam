use crate::token::{Location, Token, TokKind};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub loc: Location,
    pub msg: String,
    pub bad_text: String,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Lafzi Ghalti, satar {}, khana {}: {} (mila: '{}')",
            self.loc.line, self.loc.col, self.msg, self.bad_text)
    }
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    ln: usize,
    col: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Lexer {
            input: source.chars().collect(),
            pos: 0,
            ln: 1,
            col: 1,
        }
    }

    pub fn scan_all(&mut self) -> (Vec<Token>, Vec<LexError>) {
        let mut toks: Vec<Token> = Vec::new();
        let mut errs: Vec<LexError> = Vec::new();

        while !self.is_done() {
            let ch = self.current();

            if ch.is_whitespace() {
                self.eat();
                continue;
            }

            if ch == '/' && self.lookahead(1) == Some('/') {
                self.skip_line_comment();
                continue;
            }

            if ch == '/' && self.lookahead(1) == Some('*') {
                if let Err(e) = self.skip_block_comment() {
                    errs.push(e);
                }
                continue;
            }

            let save_ln = self.ln;
            let save_col = self.col;

            if ch == '\'' {
                match self.read_char_literal(save_ln, save_col) {
                    Ok(t) => toks.push(t),
                    Err(e) => errs.push(e),
                }
                continue;
            }

            if ch.is_ascii_digit() {
                match self.read_number(save_ln, save_col) {
                    Ok(t) => toks.push(t),
                    Err(e) => errs.push(e),
                }
                continue;
            }

            if ch.is_ascii_alphabetic() || ch == '_' {
                toks.push(self.read_word(save_ln, save_col));
                continue;
            }

            match ch {
                '+' => { self.eat(); toks.push(Token::make(TokKind::Plus, "+".into(), save_ln, save_col)); }
                '-' => { self.eat(); toks.push(Token::make(TokKind::Minus, "-".into(), save_ln, save_col)); }
                '*' => { self.eat(); toks.push(Token::make(TokKind::Mul, "*".into(), save_ln, save_col)); }
                '%' => { self.eat(); toks.push(Token::make(TokKind::Mod, "%".into(), save_ln, save_col)); }
                '/' => {
                    self.eat();
                    toks.push(Token::make(TokKind::Div, "/".into(), save_ln, save_col));
                }

                '=' => {
                    self.eat();
                    if self.check_next('=') {
                        self.eat();
                        toks.push(Token::make(TokKind::EqEq, "==".into(), save_ln, save_col));
                    } else {
                        toks.push(Token::make(TokKind::Assign, "=".into(), save_ln, save_col));
                    }
                }
                '!' => {
                    self.eat();
                    if self.check_next('=') {
                        self.eat();
                        toks.push(Token::make(TokKind::NotEq, "!=".into(), save_ln, save_col));
                    } else {
                        toks.push(Token::make(TokKind::Not, "!".into(), save_ln, save_col));
                    }
                }
                '<' => {
                    self.eat();
                    if self.check_next('=') {
                        self.eat();
                        toks.push(Token::make(TokKind::LessEq, "<=".into(), save_ln, save_col));
                    } else {
                        toks.push(Token::make(TokKind::Less, "<".into(), save_ln, save_col));
                    }
                }
                '>' => {
                    self.eat();
                    if self.check_next('=') {
                        self.eat();
                        toks.push(Token::make(TokKind::GreaterEq, ">=".into(), save_ln, save_col));
                    } else {
                        toks.push(Token::make(TokKind::Greater, ">".into(), save_ln, save_col));
                    }
                }

                '&' => {
                    self.eat();
                    if self.check_next('&') {
                        self.eat();
                        toks.push(Token::make(TokKind::LogAnd, "&&".into(), save_ln, save_col));
                    } else {
                        errs.push(LexError {
                            loc: Location { line: save_ln, col: save_col },
                            msg: "akela '&' is zabaan mein jaiz nahi, shayad '&&' muraad hai".into(),
                            bad_text: "&".into(),
                        });
                    }
                }

                '|' => {
                    self.eat();
                    if self.check_next('|') {
                        self.eat();
                        toks.push(Token::make(TokKind::LogOr, "||".into(), save_ln, save_col));
                    } else {
                        errs.push(LexError {
                            loc: Location { line: save_ln, col: save_col },
                            msg: "akela '|' is zabaan mein jaiz nahi, shayad '||' muraad hai".into(),
                            bad_text: "|".into(),
                        });
                    }
                }

                '(' => { self.eat(); toks.push(Token::make(TokKind::OpenParen, "(".into(), save_ln, save_col)); }
                ')' => { self.eat(); toks.push(Token::make(TokKind::CloseParen, ")".into(), save_ln, save_col)); }
                '{' => { self.eat(); toks.push(Token::make(TokKind::OpenBrace, "{".into(), save_ln, save_col)); }
                '}' => { self.eat(); toks.push(Token::make(TokKind::CloseBrace, "}".into(), save_ln, save_col)); }
                ';' => { self.eat(); toks.push(Token::make(TokKind::Semi, ";".into(), save_ln, save_col)); }
                ',' => { self.eat(); toks.push(Token::make(TokKind::Comma, ",".into(), save_ln, save_col)); }

                bad => {
                    self.eat();
                    errs.push(LexError {
                        loc: Location { line: save_ln, col: save_col },
                        msg: format!("ajnabi harf '{}' is zabaan ka hissa nahi", bad),
                        bad_text: bad.to_string(),
                    });
                }
            }
        }

        toks.push(Token::make(TokKind::EndOfFile, String::new(), self.ln, self.col));
        (toks, errs)
    }

    fn read_word(&mut self, start_ln: usize, start_col: usize) -> Token {
        let mut buf = String::new();
        while !self.is_done() {
            let c = self.current();
            if c.is_ascii_alphanumeric() || c == '_' {
                buf.push(c);
                self.eat();
            } else {
                break;
            }
        }

        let kind = match buf.as_str() {
            "adad"     => TokKind::Int,
            "kasr"     => TokKind::Float,
            "harf"     => TokKind::Char,
            "haqeeqat" => TokKind::Bool,
            "atal"     => TokKind::Const,
            "agar"     => TokKind::If,
            "warna"    => TokKind::Else,
            "dor"      => TokKind::For,
            "jab_tak"  => TokKind::While,
            "nazrana"  => TokKind::Return,
            "kalaam"   => TokKind::Kalaam,
            "haq"      => TokKind::LitBool(true),
            "batil"    => TokKind::LitBool(false),
            _        => TokKind::Ident(buf.clone()),
        };

        Token::make(kind, buf, start_ln, start_col)
    }

    fn read_number(&mut self, start_ln: usize, start_col: usize) -> Result<Token, LexError> {
        let mut buf = String::new();
        let mut saw_dot = false;

        while !self.is_done() {
            let c = self.current();
            if c.is_ascii_digit() {
                buf.push(c);
                self.eat();
            } else if c == '.' {
                if saw_dot {
                    buf.push(c);
                    self.eat();

                    while !self.is_done() && (self.current().is_ascii_digit() || self.current() == '.') {
                        buf.push(self.current());
                        self.eat();
                    }
                    return Err(LexError {
                        loc: Location { line: start_ln, col: start_col },
                        msg: "adad mein aik se zyada nuqte hain".into(),
                        bad_text: buf,
                    });
                }

                if let Some(next) = self.lookahead(1) {
                    if next.is_ascii_digit() {
                        saw_dot = true;
                        buf.push(c);
                        self.eat();
                    } else {
                        break;
                    }
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        if saw_dot {
            let val = buf.parse::<f64>().map_err(|_| LexError {
                loc: Location { line: start_ln, col: start_col },
                msg: "kasr ki qeemat samajh se bahar hai".into(),
                bad_text: buf.clone(),
            })?;
            Ok(Token::make(TokKind::LitFloat(val), buf, start_ln, start_col))
        } else {
            let val = buf.parse::<i64>().map_err(|_| LexError {
                loc: Location { line: start_ln, col: start_col },
                msg: "adad apni hadd se bara hai".into(),
                bad_text: buf.clone(),
            })?;
            Ok(Token::make(TokKind::LitInt(val), buf, start_ln, start_col))
        }
    }

    fn read_char_literal(&mut self, start_ln: usize, start_col: usize) -> Result<Token, LexError> {
        let mut raw = String::from("'");
        self.eat();

        let ch_value = match self.peek() {
            Some('\\') => {
                raw.push('\\');
                self.eat();

                match self.peek() {
                    Some('n') => { raw.push('n'); self.eat(); '\n' }
                    Some('t') => { raw.push('t'); self.eat(); '\t' }
                    Some('r') => { raw.push('r'); self.eat(); '\r' }
                    Some('0') => { raw.push('0'); self.eat(); '\0' }
                    Some('\'') => { raw.push('\''); self.eat(); '\'' }
                    Some('\\') => { raw.push('\\'); self.eat(); '\\' }
                    Some(other) => {
                        raw.push(other);
                        self.eat();
                        return Err(LexError {
                            loc: Location { line: start_ln, col: start_col },
                            msg: format!("na-durust escape '\\{}'", other),
                            bad_text: raw,
                        });
                    }
                    None => {
                        return Err(LexError {
                            loc: Location { line: start_ln, col: start_col },
                            msg: "harf escape ke darmiyan khatam ho gaya".into(),
                            bad_text: raw,
                        });
                    }
                }
            }
            Some('\'') => {
                raw.push('\'');
                self.eat();
                return Err(LexError {
                    loc: Location { line: start_ln, col: start_col },
                    msg: "khaali harf '' qabil-e-qubool nahi".into(),
                    bad_text: raw,
                });
            }
            Some('\n') | None => {
                return Err(LexError {
                    loc: Location { line: start_ln, col: start_col },
                    msg: "harf band nahi hua".into(),
                    bad_text: raw,
                });
            }
            Some(c) => {
                raw.push(c);
                self.eat();
                c
            }
        };

        if self.peek() == Some('\'') {
            raw.push('\'');
            self.eat();
            Ok(Token::make(TokKind::LitChar(ch_value), raw, start_ln, start_col))
        } else {
            while let Some(c) = self.peek() {
                if c == '\'' { raw.push('\''); self.eat(); break; }
                if c == ';' || c == '\n' { break; }
                raw.push(c);
                self.eat();
            }
            Err(LexError {
                loc: Location { line: start_ln, col: start_col },
                msg: "harf durust tareeqe se band nahi hua".into(),
                bad_text: raw,
            })
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(c) = self.peek() {
            if c == '\n' {
                self.eat();
                break;
            }
            self.eat();
        }
    }

    fn skip_block_comment(&mut self) -> Result<(), LexError> {
        let err_ln = self.ln;
        let err_col = self.col;
        self.eat();
        self.eat();

        loop {
            match self.peek() {
                Some('*') => {
                    if self.lookahead(1) == Some('/') {
                        self.eat();
                        self.eat();
                        return Ok(());
                    }
                    self.eat();
                }
                Some(_) => { self.eat(); }
                None => {
                    return Err(LexError {
                        loc: Location { line: err_ln, col: err_col },
                        msg: "tabsira /* kabhi band nahi hua".into(),
                        bad_text: "/*".into(),
                    });
                }
            }
        }
    }

    fn is_done(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn current(&self) -> char {
        self.input[self.pos]
    }

    fn peek(&self) -> Option<char> {
        if self.pos < self.input.len() {
            Some(self.input[self.pos])
        } else {
            None
        }
    }

    fn lookahead(&self, offset: usize) -> Option<char> {
        let idx = self.pos + offset;
        if idx < self.input.len() {
            Some(self.input[idx])
        } else {
            None
        }
    }

    fn check_next(&self, expected: char) -> bool {
        self.peek() == Some(expected)
    }

    fn eat(&mut self) {
        if self.pos < self.input.len() {
            if self.input[self.pos] == '\n' {
                self.ln += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
            self.pos += 1;
        }
    }
}
