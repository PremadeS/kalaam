use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokCategory {
    Keyword,
    Identifier,
    Operator,
    Literal,
    Delimiter,
    Eof,
}

impl fmt::Display for TokCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            TokCategory::Keyword => "Keyword",
            TokCategory::Identifier => "Identifier",
            TokCategory::Operator => "Operator",
            TokCategory::Literal => "Literal",
            TokCategory::Delimiter => "Delimiter",
            TokCategory::Eof => "EOF",
        };
        write!(f, "{}", label)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokKind {
    Int,
    Float,
    Char,
    Bool,
    Const,
    If,
    Else,
    For,
    While,
    Return,
    Kalaam,
    True,
    False,

    Ident(String),

    LitInt(i64),
    LitFloat(f64),
    LitChar(char),
    LitBool(bool),

    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    Assign,
    EqEq,
    NotEq,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    LogAnd,
    LogOr,
    Not,

    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    Semi,
    Comma,

    EndOfFile,
}

impl TokKind {
    pub fn classify(&self) -> TokCategory {
        match self {
            TokKind::Int | TokKind::Float | TokKind::Char | TokKind::Bool
            | TokKind::Const | TokKind::Kalaam | TokKind::If | TokKind::Else
            | TokKind::For | TokKind::While | TokKind::Return
            | TokKind::True | TokKind::False => TokCategory::Keyword,

            TokKind::Ident(_) => TokCategory::Identifier,

            TokKind::LitInt(_) | TokKind::LitFloat(_)
            | TokKind::LitChar(_) | TokKind::LitBool(_) => TokCategory::Literal,

            TokKind::Plus | TokKind::Minus | TokKind::Mul | TokKind::Div
            | TokKind::Mod | TokKind::Assign | TokKind::EqEq | TokKind::NotEq
            | TokKind::Less | TokKind::LessEq | TokKind::Greater | TokKind::GreaterEq
            | TokKind::LogAnd | TokKind::LogOr | TokKind::Not => TokCategory::Operator,

            TokKind::OpenParen | TokKind::CloseParen
            | TokKind::OpenBrace | TokKind::CloseBrace
            | TokKind::Semi | TokKind::Comma => TokCategory::Delimiter,

            TokKind::EndOfFile => TokCategory::Eof,
        }
    }
}

impl fmt::Display for TokKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokKind::Int => write!(f, "adad"),
            TokKind::Float => write!(f, "kasr"),
            TokKind::Char => write!(f, "harf"),
            TokKind::Bool => write!(f, "haqeeqat"),
            TokKind::Const => write!(f, "atal"),
            TokKind::If => write!(f, "agar"),
            TokKind::Else => write!(f, "warna"),
            TokKind::For => write!(f, "dor"),
            TokKind::While => write!(f, "jab_tak"),
            TokKind::Return => write!(f, "nazrana"),
            TokKind::Kalaam => write!(f, "kalaam"),
            TokKind::True => write!(f, "haq"),
            TokKind::False => write!(f, "batil"),
            TokKind::Ident(name) => write!(f, "ID({})", name),
            TokKind::LitInt(v) => write!(f, "ADAD({})", v),
            TokKind::LitFloat(v) => write!(f, "KASR({})", v),
            TokKind::LitChar(v) => write!(f, "HARF('{}')", v),
            TokKind::LitBool(v) => write!(f, "HAQEEQAT({})", if *v { "haq" } else { "batil" }),
            TokKind::Plus => write!(f, "+"),
            TokKind::Minus => write!(f, "-"),
            TokKind::Mul => write!(f, "*"),
            TokKind::Div => write!(f, "/"),
            TokKind::Mod => write!(f, "%"),
            TokKind::Assign => write!(f, "="),
            TokKind::EqEq => write!(f, "=="),
            TokKind::NotEq => write!(f, "!="),
            TokKind::Less => write!(f, "<"),
            TokKind::LessEq => write!(f, "<="),
            TokKind::Greater => write!(f, ">"),
            TokKind::GreaterEq => write!(f, ">="),
            TokKind::LogAnd => write!(f, "&&"),
            TokKind::LogOr => write!(f, "||"),
            TokKind::Not => write!(f, "!"),
            TokKind::OpenParen => write!(f, "("),
            TokKind::CloseParen => write!(f, ")"),
            TokKind::OpenBrace => write!(f, "{{"),
            TokKind::CloseBrace => write!(f, "}}"),
            TokKind::Semi => write!(f, ";"),
            TokKind::Comma => write!(f, ","),
            TokKind::EndOfFile => write!(f, "<EOF>"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Location {
    pub line: usize,
    pub col: usize,
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokKind,
    pub text: String,
    pub loc: Location,
}

impl Token {
    pub fn make(kind: TokKind, text: String, line: usize, col: usize) -> Self {
        Token { kind, text, loc: Location { line, col } }
    }

    pub fn get_category(&self) -> TokCategory {
        match &self.kind {
            TokKind::True | TokKind::False | TokKind::LitBool(_) => TokCategory::Literal,
            other => other.classify(),
        }
    }
}
