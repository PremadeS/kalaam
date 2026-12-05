use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DType {
    Int,
    Float,
    Char,
    Bool,
}

impl fmt::Display for DType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DType::Int => write!(f, "adad"),
            DType::Float => write!(f, "kasr"),
            DType::Char => write!(f, "harf"),
            DType::Bool => write!(f, "haqeeqat"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LitVal {
    IntV(i64),
    FloatV(f64),
    CharV(char),
    BoolV(bool),
}

impl fmt::Display for LitVal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LitVal::IntV(n) => write!(f, "{}", n),
            LitVal::FloatV(v) => {
                if v.fract() == 0.0 { write!(f, "{:.1}", v) }
                else { write!(f, "{}", v) }
            }
            LitVal::CharV(c) => write!(f, "'{}'", c),
            LitVal::BoolV(b) => write!(f, "{}", if *b { "haq" } else { "batil" }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Neq, Lt, Lte, Gt, Gte,
    And, Or,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sym = match self {
            BinOp::Add => "+",  BinOp::Sub => "-",
            BinOp::Mul => "*",  BinOp::Div => "/",  BinOp::Mod => "%",
            BinOp::Eq => "==",  BinOp::Neq => "!=",
            BinOp::Lt => "<",   BinOp::Lte => "<=",
            BinOp::Gt => ">",   BinOp::Gte => ">=",
            BinOp::And => "&&", BinOp::Or => "||",
        };
        write!(f, "{}", sym)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniOp {
    Negate,
    LogNot,
}

impl fmt::Display for UniOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UniOp::Negate => write!(f, "-"),
            UniOp::LogNot => write!(f, "!"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnParam {
    pub dtype: DType,
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarDef {
    pub is_const: bool,
    pub dtype: DType,
    pub name: String,
    pub init_expr: Option<Expr>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallExpr {
    pub fn_name: String,
    pub args: Vec<Expr>,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Lit { val: LitVal, line: usize },
    Var { name: String, line: usize },
    BinExpr { lhs: Box<Expr>, op: BinOp, rhs: Box<Expr>, line: usize },
    UniExpr { op: UniOp, operand: Box<Expr>, line: usize },
    FnCall(CallExpr),
}

impl Expr {
    pub fn get_line(&self) -> usize {
        match self {
            Expr::Lit { line, .. } | Expr::Var { line, .. }
            | Expr::BinExpr { line, .. } | Expr::UniExpr { line, .. } => *line,
            Expr::FnCall(c) => c.line,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ForInit {
    Decl(VarDef),
    Assign { name: String, val: Expr, line: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ForUpdate {
    Assign { name: String, val: Expr, line: usize },
    Expression(Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnNode {
    pub value: Expr,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VarDecl(VarDef),
    Assignment { target: String, value: Expr, line: usize },
    IfChain {
        cond: Expr,
        body: Vec<Stmt>,
        elif_parts: Vec<(Expr, Vec<Stmt>)>,
        else_body: Option<Vec<Stmt>>,
        line: usize,
    },
    WhileLoop { cond: Expr, body: Vec<Stmt>, line: usize },
    ForLoop {
        init: Option<ForInit>,
        cond: Option<Expr>,
        step: Option<ForUpdate>,
        body: Vec<Stmt>,
        line: usize,
    },
    Ret(ReturnNode),
    Call(CallExpr),
    Block(Vec<Stmt>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDef {
    pub ret_type: DType,
    pub name: String,
    pub params: Vec<FnParam>,
    pub body: Vec<Stmt>,
    pub final_return: ReturnNode,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TopLevel {
    GlobalVar(VarDef),
    Function(FnDef),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<TopLevel>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PTNode {
    pub label: String,
    pub kids: Vec<PTNode>,
}

impl PTNode {
    pub fn leaf(text: impl Into<String>) -> Self {
        PTNode { label: text.into(), kids: Vec::new() }
    }

    pub fn branch(text: impl Into<String>) -> Self {
        PTNode { label: text.into(), kids: Vec::new() }
    }

    pub fn add(&mut self, child: PTNode) {
        self.kids.push(child);
    }

    pub fn with(mut self, child: PTNode) -> Self {
        self.kids.push(child);
        self
    }

    pub fn pretty_print(&self) -> String {
        let mut output = String::new();
        self.render(&mut output, "", true, true);
        output
    }

    fn render(&self, buf: &mut String, prefix: &str, is_last: bool, is_root: bool) {
        if is_root {
            buf.push_str(&self.label);
            buf.push('\n');
        } else {
            let connector = if is_last { "└── " } else { "├── " };
            buf.push_str(prefix);
            buf.push_str(connector);
            buf.push_str(&self.label);
            buf.push('\n');
        }

        let next_prefix = if is_root {
            String::new()
        } else if is_last {
            format!("{}    ", prefix)
        } else {
            format!("{}│   ", prefix)
        };

        for (i, kid) in self.kids.iter().enumerate() {
            let last = i == self.kids.len() - 1;
            kid.render(buf, &next_prefix, last, false);
        }
    }
}
