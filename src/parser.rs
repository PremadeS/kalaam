use crate::ast::*;
use crate::token::{Location, Token, TokKind};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct SyntaxErr {
    pub loc: Location,
    pub detail: String,
    pub expected: String,
    pub got: String,
}

impl fmt::Display for SyntaxErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Nahvi Ghalti, satar {}, khana {}: {} (darkaar: {}, mila: '{}')",
            self.loc.line, self.loc.col, self.detail, self.expected, self.got)
    }
}

pub struct Parser {
    toks: Vec<Token>,
    at: usize,
    pub problems: Vec<SyntaxErr>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { toks: tokens, at: 0, problems: Vec::new() }
    }

    fn here(&self) -> &Token {
        if self.at < self.toks.len() { &self.toks[self.at] }
        else { self.toks.last().unwrap() }
    }

    fn peek_ahead(&self, n: usize) -> &Token {
        let idx = self.at + n;
        if idx < self.toks.len() { &self.toks[idx] }
        else { self.toks.last().unwrap() }
    }

    fn done(&self) -> bool {
        self.here().kind == TokKind::EndOfFile
    }

    fn bump(&mut self) -> Token {
        if !self.done() {
            let t = self.here().clone();
            self.at += 1;
            t
        } else {
            self.here().clone()
        }
    }

    fn is_kind(&self, k: &TokKind) -> bool {
        !self.done() && &self.here().kind == k
    }

    fn try_eat(&mut self, k: &TokKind) -> bool {
        if self.is_kind(k) { self.bump(); true } else { false }
    }

    fn expect(&mut self, kind: TokKind, what: &str) -> Result<Token, SyntaxErr> {
        if self.here().kind == kind {
            Ok(self.bump())
        } else {
            let t = self.here();
            let err = SyntaxErr {
                loc: t.loc,
                detail: if what == "';'" { "misra adhoora reh gaya, semicolon darkaar hai".to_string() } else { format!("{} darkaar hai", what) },
                expected: what.to_string(),
                got: t.text.clone(),
            };
            self.problems.push(err.clone());
            Err(err)
        }
    }

    fn recover(&mut self) {
        if !self.done() { self.bump(); }
        while !self.done() {
            if self.at > 0 && self.toks[self.at - 1].kind == TokKind::Semi {
                return;
            }
            match self.here().kind {
                TokKind::Int | TokKind::Float | TokKind::Char | TokKind::Bool
                | TokKind::Const | TokKind::Kalaam | TokKind::If | TokKind::While | TokKind::For
                | TokKind::Return | TokKind::CloseBrace => return,
                _ => { self.bump(); }
            }
        }
    }

    fn expect_ident(&mut self, desc: &str) -> Result<Token, SyntaxErr> {
        let t = self.here().clone();
        if let TokKind::Ident(_) = &t.kind {
            self.bump();
            Ok(t)
        } else {
            let err = SyntaxErr {
                loc: t.loc,
                detail: format!("{} ke liye naam darkaar hai", desc),
                expected: "naam".into(),
                got: t.text.clone(),
            };
            self.problems.push(err.clone());
            Err(err)
        }
    }

    fn is_type_kw(&self, k: &TokKind) -> bool {
        matches!(k, TokKind::Int | TokKind::Float | TokKind::Char | TokKind::Bool)
    }

    fn eat_type(&mut self) -> Result<(DType, PTNode), SyntaxErr> {
        let t = self.here().clone();
        let result = match t.kind {
            TokKind::Int => { self.bump(); Ok((DType::Int, PTNode::leaf("Type: adad"))) }
            TokKind::Float => { self.bump(); Ok((DType::Float, PTNode::leaf("Type: kasr"))) }
            TokKind::Char => { self.bump(); Ok((DType::Char, PTNode::leaf("Type: harf"))) }
            TokKind::Bool => { self.bump(); Ok((DType::Bool, PTNode::leaf("Type: haqeeqat"))) }
            _ => {
                let err = SyntaxErr {
                    loc: t.loc, detail: "yeh durust qisam nahi".into(),
                    expected: "adad/kasr/harf/haqeeqat".into(), got: t.text.clone(),
                };
                self.problems.push(err.clone());
                Err(err)
            }
        };
        result
    }

    pub fn parse_program(&mut self) -> (Program, PTNode) {
        let mut items = Vec::new();
        let mut root = PTNode::branch("Program");

        while !self.done() {
            match self.parse_top_level() {
                Ok((item, node)) => {
                    items.push(item);
                    root.add(node);
                }
                Err(_) => { self.recover(); }
            }
        }

        (Program { items }, root)
    }

    fn parse_top_level(&mut self) -> Result<(TopLevel, PTNode), SyntaxErr> {
        let tok = self.here();

        if tok.kind == TokKind::Const {
            let (vd, pt) = self.parse_var_decl(true)?;
            Ok((TopLevel::GlobalVar(vd), pt))
        } else if tok.kind == TokKind::Kalaam {
            let kw = self.bump();
            let (fd, mut pt) = self.parse_fn_def()?;
            pt.kids.insert(0, PTNode::leaf(format!("Kw: {}", kw.text)));
            Ok((TopLevel::Function(fd), pt))
        } else if self.is_type_kw(&tok.kind) {
            if let TokKind::Ident(_) = &self.peek_ahead(1).kind {
                if self.peek_ahead(2).kind == TokKind::OpenParen {
                    let err = SyntaxErr {
                        loc: tok.loc, detail: "kalaam ke aaghaz mein lafz 'kalaam' darkaar hai".into(),
                        expected: "'kalaam'".into(), got: tok.text.clone(),
                    };
                    self.problems.push(err);
                    let (fd, pt) = self.parse_fn_def()?;
                    return Ok((TopLevel::Function(fd), pt));
                }
            }
            let (vd, pt) = self.parse_var_decl(false)?;
            Ok((TopLevel::GlobalVar(vd), pt))
        } else {
            let err = SyntaxErr {
                loc: tok.loc, detail: "yahan elaan darkaar hai".into(),
                expected: "qisam, 'atal' ya 'kalaam'".into(), got: tok.text.clone(),
            };
            self.problems.push(err.clone());
            Err(err)
        }
    }

    fn parse_var_decl(&mut self, constness: bool) -> Result<(VarDef, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        let node_label = if constness { "ConstDecl" } else { "VarDecl" };
        let mut pt = PTNode::branch(node_label);

        if constness {
            let kw = self.expect(TokKind::Const, "'atal'")?;
            pt.add(PTNode::leaf(format!("Kw: {}", kw.text)));
        }

        let (dtype, type_node) = self.eat_type()?;
        pt.add(type_node);

        let id = self.expect_ident("mutaghayyar")?;
        pt.add(PTNode::leaf(format!("Id: {}", id.text)));

        let mut init = None;
        if self.try_eat(&TokKind::Assign) {
            pt.add(PTNode::leaf("Op: ="));
            let (expr, expr_pt) = self.parse_expr()?;
            init = Some(expr);
            pt.add(expr_pt);
        } else if constness {
            let err = SyntaxErr {
                loc: id.loc,
                detail: "atal ko ibtidai qeemat dena lazmi hai".into(),
                expected: "= qeemat".into(), got: ";".into(),
            };
            self.problems.push(err);
        }

        self.expect(TokKind::Semi, "';'")?;
        pt.add(PTNode::leaf(";"));

        Ok((VarDef { is_const: constness, dtype, name: id.text, init_expr: init, line: ln }, pt))
    }

    fn parse_fn_def(&mut self) -> Result<(FnDef, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        let (ret_type, type_pt) = self.eat_type()?;
        let name_tok = self.expect_ident("kalaam")?;

        let mut pt = PTNode::branch(format!("FnDecl: {} {}(..)", ret_type, name_tok.text));
        pt.add(type_pt);
        pt.add(PTNode::leaf(format!("Id: {}", name_tok.text)));

        self.expect(TokKind::OpenParen, "'('")?;
        pt.add(PTNode::leaf("("));

        let mut params = Vec::new();
        let mut params_pt = PTNode::branch("Params");
        if !self.is_kind(&TokKind::CloseParen) {
            loop {
                match self.parse_param() {
                    Ok((param, p_node)) => {
                        params_pt.add(p_node);
                        params.push(param);
                    }
                    Err(_) => {
                        while !self.done()
                            && !self.is_kind(&TokKind::Comma)
                            && !self.is_kind(&TokKind::CloseParen)
                            && !self.is_kind(&TokKind::OpenBrace) {
                            self.bump();
                        }
                    }
                }
                if self.try_eat(&TokKind::Comma) {
                    params_pt.add(PTNode::leaf(","));
                } else { break; }
            }
        }

        if self.expect(TokKind::CloseParen, "')'").is_err() {
            while !self.done() && !self.is_kind(&TokKind::OpenBrace) { self.bump(); }
        }
        pt.add(params_pt);
        pt.add(PTNode::leaf(")"));

        self.expect(TokKind::OpenBrace, "'{'")?;
        let mut body_pt = PTNode::branch("Body");
        let mut body = Vec::new();
        let mut final_ret: Option<ReturnNode> = None;
        let mut had_bad_return = false;

        while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
            if self.is_kind(&TokKind::Return) {
                let (ret, ret_pt) = match self.parse_return() {
                    Ok(r) => r,
                    Err(_) => {
                        self.recover();
                        had_bad_return = true;
                        continue;
                    }
                };
                if self.is_kind(&TokKind::CloseBrace) {
                    final_ret = Some(ret);
                    body_pt.add(ret_pt);
                    break;
                } else {
                    body.push(Stmt::Ret(ret));
                    body_pt.add(ret_pt);
                }
            } else {
                match self.parse_stmt() {
                    Ok((s, s_pt)) => { body.push(s); body_pt.add(s_pt); }
                    Err(_) => { self.recover(); }
                }
            }
        }

        let ret = match final_ret {
            Some(r) => r,
            None if had_bad_return => {
                ReturnNode { value: Self::placeholder(ret_type, ln), line: ln }
            }
            None => {
                let err = SyntaxErr {
                    loc: self.here().loc,
                    detail: format!("kalaam '{}' bina nazrane ke khatam nahi hota", name_tok.text),
                    expected: "nazrana <ibarat>;".into(), got: self.here().text.clone(),
                };
                self.problems.push(err);
                ReturnNode { value: Self::placeholder(ret_type, ln), line: ln }
            }
        };

        if self.expect(TokKind::CloseBrace, "'}'").is_ok() {
            pt.add(body_pt);
            pt.add(PTNode::leaf("}"));
        } else {
            pt.add(body_pt);
        }

        Ok((FnDef {
            ret_type, name: name_tok.text, params, body,
            final_return: ret, line: ln,
        }, pt))
    }

    fn parse_stmt(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let tok = self.here().clone();
        match &tok.kind {
            TokKind::Const => {
                let (vd, pt) = self.parse_var_decl(true)?;
                Ok((Stmt::VarDecl(vd), pt))
            }
            k if self.is_type_kw(k) => {
                let (vd, pt) = self.parse_var_decl(false)?;
                Ok((Stmt::VarDecl(vd), pt))
            }
            TokKind::If => self.parse_if(),
            TokKind::While => self.parse_while(),
            TokKind::For => self.parse_for(),
            TokKind::Return => {
                let (ret, pt) = self.parse_return()?;
                Ok((Stmt::Ret(ret), pt))
            }
            TokKind::OpenBrace => self.parse_block_stmt(),
            TokKind::Ident(_) => {
                if self.peek_ahead(1).kind == TokKind::Assign {
                    self.parse_assignment()
                } else if self.peek_ahead(1).kind == TokKind::OpenParen {
                    self.parse_call_stmt()
                } else {
                    let err = SyntaxErr {
                        loc: tok.loc, detail: "naam ke baad '=' ya '(' darkaar hai".into(),
                        expected: "'=' ya '('".into(), got: self.peek_ahead(1).text.clone(),
                    };
                    self.problems.push(err.clone());
                    Err(err)
                }
            }
            _ => {
                let err = SyntaxErr {
                    loc: tok.loc, detail: "yeh bayan ka durust aaghaz nahi".into(),
                    expected: "bayan".into(), got: tok.text.clone(),
                };
                self.problems.push(err.clone());
                Err(err)
            }
        }
    }

    fn parse_block_stmt(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        self.expect(TokKind::OpenBrace, "'{'")?;
        let mut pt = PTNode::branch("Block");
        pt.add(PTNode::leaf("{"));
        let mut stmts = Vec::new();
        while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
            match self.parse_stmt() {
                Ok((s, sp)) => { stmts.push(s); pt.add(sp); }
                Err(_) => { self.recover(); }
            }
        }
        self.expect(TokKind::CloseBrace, "'}'")?;
        pt.add(PTNode::leaf("}"));
        Ok((Stmt::Block(stmts), pt))
    }

    fn parse_assignment(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        let id = self.expect_ident("qeemat-dahi")?;
        let mut pt = PTNode::branch(format!("Assign: {}", id.text));
        pt.add(PTNode::leaf(format!("Id: {}", id.text)));
        self.expect(TokKind::Assign, "'='")?;
        pt.add(PTNode::leaf("Op: ="));
        let (expr, ept) = self.parse_expr()?;
        pt.add(ept);
        self.expect(TokKind::Semi, "';'")?;
        pt.add(PTNode::leaf(";"));
        Ok((Stmt::Assignment { target: id.text, value: expr, line: ln }, pt))
    }

    fn parse_call_stmt(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let (call, cpt) = self.parse_call_expr()?;
        let mut pt = PTNode::branch("CallStmt");
        pt.add(cpt);
        self.expect(TokKind::Semi, "';'")?;
        pt.add(PTNode::leaf(";"));
        Ok((Stmt::Call(call), pt))
    }

    fn parse_if(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        self.expect(TokKind::If, "'agar'")?;
        let mut pt = PTNode::branch("IfStmt");
        pt.add(PTNode::leaf("Kw: agar"));

        self.expect(TokKind::OpenParen, "'('")?;
        pt.add(PTNode::leaf("("));
        let (cond, cond_pt) = self.parse_expr()?;
        let mut c_node = PTNode::branch("Condition");
        c_node.add(cond_pt);
        pt.add(c_node);
        self.expect(TokKind::CloseParen, "')'")?;
        pt.add(PTNode::leaf(")"));

        self.expect(TokKind::OpenBrace, "'{'")?;
        let mut then_pt = PTNode::branch("ThenBlock");
        let mut then_body = Vec::new();
        while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
            match self.parse_stmt() {
                Ok((s, sp)) => { then_body.push(s); then_pt.add(sp); }
                Err(_) => { self.recover(); }
            }
        }
        self.expect(TokKind::CloseBrace, "'}'")?;
        pt.add(then_pt);

        let mut elif_parts = Vec::new();
        let mut else_body = None;

        while self.try_eat(&TokKind::Else) {
            if self.try_eat(&TokKind::If) {
                let mut eif_pt = PTNode::branch("ElseIf");
                eif_pt.add(PTNode::leaf("Kw: warna agar"));
                self.expect(TokKind::OpenParen, "'('")?;
                eif_pt.add(PTNode::leaf("("));
                let (eif_cond, eif_cond_pt) = self.parse_expr()?;
                let mut eif_c = PTNode::branch("Condition");
                eif_c.add(eif_cond_pt);
                eif_pt.add(eif_c);
                self.expect(TokKind::CloseParen, "')'")?;
                eif_pt.add(PTNode::leaf(")"));
                self.expect(TokKind::OpenBrace, "'{'")?;
                let mut eif_body_pt = PTNode::branch("ElseIfBody");
                let mut eif_stmts = Vec::new();
                while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
                    match self.parse_stmt() {
                        Ok((s, sp)) => { eif_stmts.push(s); eif_body_pt.add(sp); }
                        Err(_) => { self.recover(); }
                    }
                }
                self.expect(TokKind::CloseBrace, "'}'")?;
                eif_pt.add(eif_body_pt);
                pt.add(eif_pt);
                elif_parts.push((eif_cond, eif_stmts));
            } else {
                let mut else_pt = PTNode::branch("Else");
                else_pt.add(PTNode::leaf("Kw: warna"));
                self.expect(TokKind::OpenBrace, "'{'")?;
                let mut el_stmts = Vec::new();
                while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
                    match self.parse_stmt() {
                        Ok((s, sp)) => { el_stmts.push(s); else_pt.add(sp); }
                        Err(_) => { self.recover(); }
                    }
                }
                self.expect(TokKind::CloseBrace, "'}'")?;
                pt.add(else_pt);
                else_body = Some(el_stmts);
                break;
            }
        }

        Ok((Stmt::IfChain { cond, body: then_body, elif_parts, else_body, line: ln }, pt))
    }

    fn parse_while(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        self.expect(TokKind::While, "'jab_tak'")?;
        let mut pt = PTNode::branch("WhileStmt");
        pt.add(PTNode::leaf("Kw: jab_tak"));
        self.expect(TokKind::OpenParen, "'('")?;
        pt.add(PTNode::leaf("("));
        let (cond, cond_pt) = self.parse_expr()?;
        let mut c = PTNode::branch("Condition");
        c.add(cond_pt);
        pt.add(c);
        self.expect(TokKind::CloseParen, "')'")?;
        pt.add(PTNode::leaf(")"));

        self.expect(TokKind::OpenBrace, "'{'")?;
        let mut body_pt = PTNode::branch("LoopBody");
        let mut body = Vec::new();
        while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
            match self.parse_stmt() {
                Ok((s, sp)) => { body.push(s); body_pt.add(sp); }
                Err(_) => { self.recover(); }
            }
        }
        self.expect(TokKind::CloseBrace, "'}'")?;
        pt.add(body_pt);

        Ok((Stmt::WhileLoop { cond, body, line: ln }, pt))
    }

    fn parse_for(&mut self) -> Result<(Stmt, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        self.expect(TokKind::For, "'dor'")?;
        let mut pt = PTNode::branch("ForStmt");
        pt.add(PTNode::leaf("Kw: dor"));
        self.expect(TokKind::OpenParen, "'('")?;
        pt.add(PTNode::leaf("("));

        let mut init = None;
        let mut init_pt = PTNode::branch("ForInit");
        if !self.is_kind(&TokKind::Semi) {
            let t = self.here().clone();
            if self.is_type_kw(&t.kind) || t.kind == TokKind::Const {
                let c = t.kind == TokKind::Const;
                let (vd, vpt) = self.parse_var_decl(c)?;
                init = Some(ForInit::Decl(vd));
                init_pt.add(vpt);
                pt.add(init_pt);
            } else if let TokKind::Ident(_) = &t.kind {
                let i_ln = t.loc.line;
                let i_tok = self.expect_ident("dor ke mutaghayyar")?;
                self.expect(TokKind::Assign, "'='")?;
                let (e, ept) = self.parse_expr()?;
                self.expect(TokKind::Semi, "';'")?;
                let mut a = PTNode::branch(format!("Assign: {}", i_tok.text));
                a.add(ept);
                init_pt.add(a);
                pt.add(init_pt);
                init = Some(ForInit::Assign { name: i_tok.text, val: e, line: i_ln });
            } else {
                let err = SyntaxErr {
                    loc: t.loc, detail: "dor ka aaghaz na-durust hai".into(),
                    expected: "elaan ya qeemat-dahi".into(), got: t.text.clone(),
                };
                self.problems.push(err.clone());
                return Err(err);
            }
        } else {
            self.expect(TokKind::Semi, "';'")?;
            pt.add(PTNode::leaf(";"));
        }

        let mut cond = None;
        if !self.is_kind(&TokKind::Semi) {
            let (c, cpt) = self.parse_expr()?;
            let mut cn = PTNode::branch("ForCond");
            cn.add(cpt);
            pt.add(cn);
            cond = Some(c);
        }
        self.expect(TokKind::Semi, "';'")?;
        pt.add(PTNode::leaf(";"));

        let mut step = None;
        if !self.is_kind(&TokKind::CloseParen) {
            let mut up = PTNode::branch("ForStep");
            if self.peek_ahead(1).kind == TokKind::Assign {
                let u_ln = self.here().loc.line;
                let u_id = self.expect_ident("dor ke qadam")?;
                self.expect(TokKind::Assign, "'='")?;
                let (ue, uept) = self.parse_expr()?;
                let mut a = PTNode::branch(format!("Assign: {}", u_id.text));
                a.add(uept);
                up.add(a);
                step = Some(ForUpdate::Assign { name: u_id.text, val: ue, line: u_ln });
            } else {
                let (ue, uept) = self.parse_expr()?;
                up.add(uept);
                step = Some(ForUpdate::Expression(ue));
            }
            pt.add(up);
        }

        self.expect(TokKind::CloseParen, "')'")?;
        pt.add(PTNode::leaf(")"));
        self.expect(TokKind::OpenBrace, "'{'")?;
        let mut body_pt = PTNode::branch("LoopBody");
        let mut body = Vec::new();
        while !self.is_kind(&TokKind::CloseBrace) && !self.done() {
            match self.parse_stmt() {
                Ok((s, sp)) => { body.push(s); body_pt.add(sp); }
                Err(_) => { self.recover(); }
            }
        }
        self.expect(TokKind::CloseBrace, "'}'")?;
        pt.add(body_pt);

        Ok((Stmt::ForLoop { init, cond, step, body, line: ln }, pt))
    }

    fn parse_return(&mut self) -> Result<(ReturnNode, PTNode), SyntaxErr> {
        let ln = self.here().loc.line;
        self.expect(TokKind::Return, "'nazrana'")?;
        let mut pt = PTNode::branch("ReturnStmt");
        pt.add(PTNode::leaf("Kw: nazrana"));
        let (expr, ept) = self.parse_expr()?;
        pt.add(ept);

        if self.expect(TokKind::Semi, "';'").is_ok() {
            pt.add(PTNode::leaf(";"));
        }
        Ok((ReturnNode { value: expr, line: ln }, pt))
    }

    fn parse_param(&mut self) -> Result<(FnParam, PTNode), SyntaxErr> {
        let line = self.here().loc.line;
        let (dtype, type_pt) = self.eat_type()?;
        let name = self.expect_ident("parameter")?;
        let mut node = PTNode::branch(format!("Param: {} {}", dtype, name.text));
        node.add(type_pt);
        node.add(PTNode::leaf(format!("Id: {}", name.text)));
        Ok((FnParam { dtype, name: name.text, line }, node))
    }

    fn placeholder(t: DType, line: usize) -> Expr {
        let val = match t {
            DType::Int => LitVal::IntV(0),
            DType::Float => LitVal::FloatV(0.0),
            DType::Char => LitVal::CharV('0'),
            DType::Bool => LitVal::BoolV(false),
        };
        Expr::Lit { val, line }
    }

    pub fn parse_expr(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_and()?;
        while self.try_eat(&TokKind::LogOr) {
            let ln = self.toks[self.at - 1].loc.line;
            let (right, rpt) = self.parse_and()?;
            let mut n = PTNode::branch("BinExpr: ||");
            n.add(pt); n.add(PTNode::leaf("Op: ||")); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op: BinOp::Or, rhs: Box::new(right), line: ln };
        }
        Ok((left, pt))
    }

    fn parse_and(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_equality()?;
        while self.try_eat(&TokKind::LogAnd) {
            let ln = self.toks[self.at - 1].loc.line;
            let (right, rpt) = self.parse_equality()?;
            let mut n = PTNode::branch("BinExpr: &&");
            n.add(pt); n.add(PTNode::leaf("Op: &&")); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op: BinOp::And, rhs: Box::new(right), line: ln };
        }
        Ok((left, pt))
    }

    fn parse_equality(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_relational()?;
        while self.is_kind(&TokKind::EqEq) || self.is_kind(&TokKind::NotEq) {
            let op_tok = self.bump();
            let op = if op_tok.kind == TokKind::EqEq { BinOp::Eq } else { BinOp::Neq };
            let (right, rpt) = self.parse_relational()?;
            let mut n = PTNode::branch(format!("BinExpr: {}", op_tok.text));
            n.add(pt); n.add(PTNode::leaf(format!("Op: {}", op_tok.text))); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op, rhs: Box::new(right), line: op_tok.loc.line };
        }
        Ok((left, pt))
    }

    fn parse_relational(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_additive()?;
        while self.is_kind(&TokKind::Less) || self.is_kind(&TokKind::LessEq)
            || self.is_kind(&TokKind::Greater) || self.is_kind(&TokKind::GreaterEq) {
            let op_tok = self.bump();
            let op = match op_tok.kind {
                TokKind::Less => BinOp::Lt, TokKind::LessEq => BinOp::Lte,
                TokKind::Greater => BinOp::Gt, TokKind::GreaterEq => BinOp::Gte,
                _ => unreachable!(),
            };
            let (right, rpt) = self.parse_additive()?;
            let mut n = PTNode::branch(format!("BinExpr: {}", op_tok.text));
            n.add(pt); n.add(PTNode::leaf(format!("Op: {}", op_tok.text))); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op, rhs: Box::new(right), line: op_tok.loc.line };
        }
        Ok((left, pt))
    }

    fn parse_additive(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_multiplicative()?;
        while self.is_kind(&TokKind::Plus) || self.is_kind(&TokKind::Minus) {
            let op_tok = self.bump();
            let op = if op_tok.kind == TokKind::Plus { BinOp::Add } else { BinOp::Sub };
            let (right, rpt) = self.parse_multiplicative()?;
            let mut n = PTNode::branch(format!("BinExpr: {}", op_tok.text));
            n.add(pt); n.add(PTNode::leaf(format!("Op: {}", op_tok.text))); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op, rhs: Box::new(right), line: op_tok.loc.line };
        }
        Ok((left, pt))
    }

    fn parse_multiplicative(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let (mut left, mut pt) = self.parse_unary()?;
        while self.is_kind(&TokKind::Mul) || self.is_kind(&TokKind::Div) || self.is_kind(&TokKind::Mod) {
            let op_tok = self.bump();
            let op = match op_tok.kind {
                TokKind::Mul => BinOp::Mul, TokKind::Div => BinOp::Div,
                TokKind::Mod => BinOp::Mod, _ => unreachable!(),
            };
            let (right, rpt) = self.parse_unary()?;
            let mut n = PTNode::branch(format!("BinExpr: {}", op_tok.text));
            n.add(pt); n.add(PTNode::leaf(format!("Op: {}", op_tok.text))); n.add(rpt);
            pt = n;
            left = Expr::BinExpr { lhs: Box::new(left), op, rhs: Box::new(right), line: op_tok.loc.line };
        }
        Ok((left, pt))
    }

    fn parse_unary(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        if self.is_kind(&TokKind::Minus) || self.is_kind(&TokKind::Not) {
            let op_tok = self.bump();
            let op = if op_tok.kind == TokKind::Minus { UniOp::Negate } else { UniOp::LogNot };
            let (inner, ipt) = self.parse_unary()?;
            let mut pt = PTNode::branch(format!("UnaryExpr: {}", op_tok.text));
            pt.add(PTNode::leaf(format!("Op: {}", op_tok.text)));
            pt.add(ipt);
            Ok((Expr::UniExpr { op, operand: Box::new(inner), line: op_tok.loc.line }, pt))
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<(Expr, PTNode), SyntaxErr> {
        let tok = self.here().clone();
        match &tok.kind {
            TokKind::LitInt(v) => {
                let v = *v; self.bump();
                Ok((Expr::Lit { val: LitVal::IntV(v), line: tok.loc.line },
                    PTNode::leaf(format!("Lit: adad({})", v))))
            }
            TokKind::LitFloat(v) => {
                let v = *v; self.bump();
                Ok((Expr::Lit { val: LitVal::FloatV(v), line: tok.loc.line },
                    PTNode::leaf(format!("Lit: kasr({})", v))))
            }
            TokKind::LitChar(v) => {
                let v = *v; self.bump();
                Ok((Expr::Lit { val: LitVal::CharV(v), line: tok.loc.line },
                    PTNode::leaf(format!("Lit: harf('{}')", v))))
            }
            TokKind::LitBool(v) => {
                let v = *v; self.bump();
                Ok((Expr::Lit { val: LitVal::BoolV(v), line: tok.loc.line },
                    PTNode::leaf(format!("Lit: haqeeqat({})", if v { "haq" } else { "batil" }))))
            }
            TokKind::Ident(name) => {
                let _name = name.clone();

                if self.peek_ahead(1).kind == TokKind::OpenParen {
                    let (call, cpt) = self.parse_call_expr()?;
                    Ok((Expr::FnCall(call), cpt))
                } else {
                    self.bump();
                    Ok((Expr::Var { name: _name.clone(), line: tok.loc.line },
                        PTNode::leaf(format!("Id: {}", _name))))
                }
            }
            TokKind::OpenParen => {
                self.bump();
                let (inner, ipt) = self.parse_expr()?;
                self.expect(TokKind::CloseParen, "')'")?;
                let mut pt = PTNode::branch("GroupExpr");
                pt.add(PTNode::leaf("(")); pt.add(ipt); pt.add(PTNode::leaf(")"));
                Ok((inner, pt))
            }
            _ => {
                let err = SyntaxErr {
                    loc: tok.loc, detail: "yahan ibarat darkaar hai".into(),
                    expected: "qeemat, naam ya '('".into(), got: tok.text.clone(),
                };
                self.problems.push(err.clone());
                Err(err)
            }
        }
    }

    fn parse_call_expr(&mut self) -> Result<(CallExpr, PTNode), SyntaxErr> {
        let id = self.expect_ident("kalaam")?;
        let ln = id.loc.line;
        self.expect(TokKind::OpenParen, "'('")?;
        let mut pt = PTNode::branch(format!("Call: {}()", id.text));
        pt.add(PTNode::leaf(format!("Id: {}", id.text)));
        pt.add(PTNode::leaf("("));

        let mut args = Vec::new();
        let mut args_pt = PTNode::branch("Args");
        if !self.is_kind(&TokKind::CloseParen) {
            loop {
                let (a, apt) = self.parse_expr()?;
                args.push(a);
                args_pt.add(apt);
                if self.try_eat(&TokKind::Comma) {
                    args_pt.add(PTNode::leaf(","));
                } else { break; }
            }
        }
        self.expect(TokKind::CloseParen, "')'")?;
        pt.add(args_pt);
        pt.add(PTNode::leaf(")"));

        Ok((CallExpr { fn_name: id.text, args, line: ln }, pt))
    }
}
