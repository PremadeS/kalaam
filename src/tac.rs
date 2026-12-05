use crate::ast::*;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Instr {
    Label(String),
    Copy { dst: String, src: String },
    BinOp { dst: String, left: String, op: BinOp, right: String },
    UnOp { dst: String, op: UniOp, src: String },
    JumpIf { cond: String, target: String },
    JumpUnless { cond: String, target: String },
    Jump(String),
    PushArg(String),
    RecvParam(String),
    Invoke { dst: Option<String>, name: String, nargs: usize },
    Ret(Option<String>),
    FnStart(String),
    FnEnd(String),
    Note(String),
}

impl fmt::Display for Instr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instr::Label(l) => write!(f, "{}:", l),
            Instr::Copy { dst, src } => write!(f, "{} = {}", dst, src),
            Instr::BinOp { dst, left, op, right } => write!(f, "{} = {} {} {}", dst, left, op, right),
            Instr::UnOp { dst, op, src } => write!(f, "{} = {}{}", dst, op, src),
            Instr::JumpIf { cond, target } => write!(f, "if {} goto {}", cond, target),
            Instr::JumpUnless { cond, target } => write!(f, "ifFalse {} goto {}", cond, target),
            Instr::Jump(l) => write!(f, "goto {}", l),
            Instr::PushArg(a) => write!(f, "param {}", a),
            Instr::RecvParam(p) => write!(f, "receive {}", p),
            Instr::Invoke { dst, name, nargs } => {
                if let Some(d) = dst {
                    write!(f, "{} = call {}, {}", d, name, nargs)
                } else {
                    write!(f, "call {}, {}", name, nargs)
                }
            }
            Instr::Ret(v) => {
                if let Some(val) = v { write!(f, "nazrana {}", val) }
                else { write!(f, "nazrana") }
            }
            Instr::FnStart(n) => write!(f, "kalaam shuru {}", n),
            Instr::FnEnd(n) => write!(f, "kalaam khatam {}", n),
            Instr::Note(s) => write!(f, "// {}", s),
        }
    }
}

pub struct CodeGen {
    code: Vec<Instr>,
    tmp_count: usize,
    lbl_count: usize,
}

impl CodeGen {
    pub fn new() -> Self {
        CodeGen { code: Vec::new(), tmp_count: 0, lbl_count: 0 }
    }

    fn fresh_tmp(&mut self) -> String {
        self.tmp_count += 1;
        format!("t{}", self.tmp_count)
    }

    fn fresh_label(&mut self) -> String {
        self.lbl_count += 1;
        format!("L{}", self.lbl_count)
    }

    fn emit(&mut self, i: Instr) {
        self.code.push(i);
    }

    pub fn generate(&mut self, prog: &Program) -> Vec<Instr> {
        self.code.clear();
        self.tmp_count = 0;
        self.lbl_count = 0;

        let has_globals = prog.items.iter().any(|i| matches!(i, TopLevel::GlobalVar(_)));
        if has_globals {
            self.emit(Instr::Note("--- Aalami Mutaghayyar ---".into()));
        }
        for item in &prog.items {
            if let TopLevel::GlobalVar(v) = item {
                self.gen_var(v);
            }
        }

        for item in &prog.items {
            if let TopLevel::Function(f) = item {
                self.gen_fn(f);
            }
        }

        self.code.clone()
    }

    fn gen_fn(&mut self, f: &FnDef) {
        self.emit(Instr::Note(format!("--- Kalaam: {} ({}) ---", f.name, f.ret_type)));
        self.emit(Instr::FnStart(f.name.clone()));

        for p in &f.params {
            self.emit(Instr::RecvParam(p.name.clone()));
        }
        for s in &f.body {
            self.gen_stmt(s);
        }
        let rv = self.gen_expr(&f.final_return.value);
        self.emit(Instr::Ret(Some(rv)));
        self.emit(Instr::FnEnd(f.name.clone()));
    }

    fn gen_var(&mut self, v: &VarDef) {
        if let Some(init) = &v.init_expr {
            let val = self.gen_expr(init);
            self.emit(Instr::Copy { dst: v.name.clone(), src: val });
        }
    }

    fn gen_stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::VarDecl(v) => self.gen_var(v),

            Stmt::Assignment { target, value, .. } => {
                let val = self.gen_expr(value);
                self.emit(Instr::Copy { dst: target.clone(), src: val });
            }

            Stmt::IfChain { cond, body, elif_parts, else_body, .. } => {
                let done_lbl = self.fresh_label();
                let cond_val = self.gen_expr(cond);
                let mut fall_lbl = self.fresh_label();

                self.emit(Instr::JumpUnless { cond: cond_val, target: fall_lbl.clone() });
                for s in body { self.gen_stmt(s); }
                self.emit(Instr::Jump(done_lbl.clone()));

                for (eif_c, eif_b) in elif_parts {
                    self.emit(Instr::Label(fall_lbl));
                    fall_lbl = self.fresh_label();
                    let cv = self.gen_expr(eif_c);
                    self.emit(Instr::JumpUnless { cond: cv, target: fall_lbl.clone() });
                    for s in eif_b { self.gen_stmt(s); }
                    self.emit(Instr::Jump(done_lbl.clone()));
                }

                self.emit(Instr::Label(fall_lbl));
                if let Some(eb) = else_body {
                    for s in eb { self.gen_stmt(s); }
                }
                self.emit(Instr::Label(done_lbl));
            }

            Stmt::WhileLoop { cond, body, .. } => {
                let top = self.fresh_label();
                let exit = self.fresh_label();
                self.emit(Instr::Label(top.clone()));
                let cv = self.gen_expr(cond);
                self.emit(Instr::JumpUnless { cond: cv, target: exit.clone() });
                for s in body { self.gen_stmt(s); }
                self.emit(Instr::Jump(top));
                self.emit(Instr::Label(exit));
            }

            Stmt::ForLoop { init, cond, step, body, .. } => {
                if let Some(fi) = init {
                    match fi {
                        ForInit::Decl(v) => self.gen_var(v),
                        ForInit::Assign { name, val, .. } => {
                            let v = self.gen_expr(val);
                            self.emit(Instr::Copy { dst: name.clone(), src: v });
                        }
                    }
                }
                let top = self.fresh_label();
                let exit = self.fresh_label();
                self.emit(Instr::Label(top.clone()));
                if let Some(c) = cond {
                    let cv = self.gen_expr(c);
                    self.emit(Instr::JumpUnless { cond: cv, target: exit.clone() });
                }
                for s in body { self.gen_stmt(s); }
                if let Some(u) = step {
                    match u {
                        ForUpdate::Assign { name, val, .. } => {
                            let v = self.gen_expr(val);
                            self.emit(Instr::Copy { dst: name.clone(), src: v });
                        }
                        ForUpdate::Expression(e) => { self.gen_expr(e); }
                    }
                }
                self.emit(Instr::Jump(top));
                self.emit(Instr::Label(exit));
            }

            Stmt::Ret(ret) => {
                let v = self.gen_expr(&ret.value);
                self.emit(Instr::Ret(Some(v)));
            }

            Stmt::Call(call) => {
                let mut arg_vals = Vec::new();
                for a in &call.args { arg_vals.push(self.gen_expr(a)); }
                for av in &arg_vals { self.emit(Instr::PushArg(av.clone())); }
                self.emit(Instr::Invoke {
                    dst: None, name: call.fn_name.clone(), nargs: arg_vals.len(),
                });
            }

            Stmt::Block(stmts) => {
                for s in stmts { self.gen_stmt(s); }
            }
        }
    }

    fn gen_expr(&mut self, e: &Expr) -> String {
        match e {
            Expr::Lit { val, .. } => val.to_string(),
            Expr::Var { name, .. } => name.clone(),
            Expr::UniExpr { op, operand, .. } => {
                let src = self.gen_expr(operand);
                let dst = self.fresh_tmp();
                self.emit(Instr::UnOp { dst: dst.clone(), op: *op, src });
                dst
            }
            Expr::BinExpr { lhs, op, rhs, .. } => {
                let l = self.gen_expr(lhs);
                let r = self.gen_expr(rhs);
                let dst = self.fresh_tmp();
                self.emit(Instr::BinOp { dst: dst.clone(), left: l, op: *op, right: r });
                dst
            }
            Expr::FnCall(call) => {
                let mut arg_vals = Vec::new();
                for a in &call.args { arg_vals.push(self.gen_expr(a)); }
                for av in &arg_vals { self.emit(Instr::PushArg(av.clone())); }
                let dst = self.fresh_tmp();
                self.emit(Instr::Invoke {
                    dst: Some(dst.clone()), name: call.fn_name.clone(),
                    nargs: arg_vals.len(),
                });
                dst
            }
        }
    }

    pub fn format(instrs: &[Instr]) -> String {
        let mut out = String::new();
        let mut num = 1;
        for i in instrs {
            match i {
                Instr::Note(s) => { out.push_str(&format!("\n  // {}\n", s)); }
                Instr::Label(l) => { out.push_str(&format!("{}:\n", l)); }
                _ => {
                    out.push_str(&format!("  [{:02}] {}\n", num, i));
                    num += 1;
                }
            }
        }
        out
    }
}
