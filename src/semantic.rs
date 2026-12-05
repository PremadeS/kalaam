use crate::ast::*;
use crate::symbol_table::{SymEntry, SymKind, SymTable};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct SemError {
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for SemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Maanvi Ghalti, satar {}: {}", self.line, self.msg)
    }
}

pub struct Checker {
    pub table: SymTable,
    pub errors: Vec<SemError>,

    cur_fn_ret: Option<DType>,
    cur_fn_name: Option<String>,
}

impl Checker {
    pub fn new() -> Self {
        Checker {
            table: SymTable::new(),
            errors: Vec::new(),
            cur_fn_ret: None,
            cur_fn_name: None,
        }
    }

    pub fn run(&mut self, prog: &Program) {
        for item in &prog.items {
            match item {
                TopLevel::GlobalVar(v) => self.register_var(v),
                TopLevel::Function(f) => self.register_fn_sig(f),
            }
        }

        for item in &prog.items {
            if let TopLevel::Function(f) = item {
                self.check_fn_body(f);
            }
        }
    }

    fn register_fn_sig(&mut self, f: &FnDef) {
        let param_types: Vec<DType> = f.params.iter().map(|p| p.dtype).collect();
        let sym = SymEntry::function(
            f.name.clone(), f.ret_type, param_types,
            self.table.active, f.line,
        );
        if let Err(msg) = self.table.define(sym) {
            self.errors.push(SemError { line: f.line, msg });
        }
    }

    fn register_var(&mut self, v: &VarDef) {
        let sym = SymEntry::variable(
            v.name.clone(), v.dtype, v.is_const,
            self.table.active, v.line,
        );
        if let Err(msg) = self.table.define(sym) {
            self.errors.push(SemError { line: v.line, msg });
        }

        if let Some(init) = &v.init_expr {
            if let Some(rhs_t) = self.eval_expr_type(init) {
                self.verify_assign_compat(v.dtype, rhs_t, v.line, &v.name);
            }
        }
    }

    fn check_fn_body(&mut self, f: &FnDef) {
        self.cur_fn_ret = Some(f.ret_type);
        self.cur_fn_name = Some(f.name.clone());
        self.table.push_scope(format!("kalaam {}", f.name));

        for p in &f.params {
            let sym = SymEntry::parameter(
                p.name.clone(), p.dtype,
                self.table.active, p.line,
            );
            if let Err(msg) = self.table.define(sym) {
                self.errors.push(SemError {
                    line: p.line,
                    msg: format!("dohra parameter: {}", msg),
                });
            }
        }

        for s in &f.body {
            self.check_stmt(s);
        }

        if let Some(ret_t) = self.eval_expr_type(&f.final_return.value) {
            if ret_t != f.ret_type {
                self.errors.push(SemError {
                    line: f.final_return.line,
                    msg: format!("kalaam '{}' ka nazrana '{}' hona chahiye, '{}' mila",
                        f.name, f.ret_type, ret_t),
                });
            }
        }

        self.table.pop_scope();
        self.cur_fn_ret = None;
        self.cur_fn_name = None;
    }

    fn check_stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::VarDecl(v) => self.register_var(v),

            Stmt::Assignment { target, value, line } => {
                let sym_copy = self.table.find(target).cloned();
                match sym_copy {
                    Some(sym) => {
                        if sym.immutable {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("atal '{}' ko badalna mumkin nahi (satar {} par darj)",
                                    target, sym.line),
                            });
                        }
                        if sym.kind == SymKind::Func {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("'{}' kalaam hai, mutaghayyar nahi", target),
                            });
                        }
                        if let Some(rhs_t) = self.eval_expr_type(value) {
                            self.verify_assign_compat(sym.dtype, rhs_t, *line, target);
                        }
                    }
                    None => {
                        self.errors.push(SemError {
                            line: *line,
                            msg: format!("'{}' naam mehfil mein darj nahi", target),
                        });
                        self.eval_expr_type(value);
                    }
                }
            }

            Stmt::IfChain { cond, body, elif_parts, else_body, line } => {
                if let Some(ct) = self.eval_expr_type(cond) {
                    if ct != DType::Bool {
                        self.errors.push(SemError {
                            line: *line,
                            msg: format!("agar ki shart haqeeqat honi chahiye, '{}' mili", ct),
                        });
                    }
                }
                self.table.push_scope(format!("agar (satar {})", line));
                for s in body { self.check_stmt(s); }
                self.table.pop_scope();

                for (eif_c, eif_b) in elif_parts {
                    if let Some(ct) = self.eval_expr_type(eif_c) {
                        if ct != DType::Bool {
                            self.errors.push(SemError {
                                line: eif_c.get_line(),
                                msg: format!("warna agar ki shart haqeeqat honi chahiye, '{}' mili", ct),
                            });
                        }
                    }
                    self.table.push_scope(format!("warna agar (satar {})", eif_c.get_line()));
                    for s in eif_b { self.check_stmt(s); }
                    self.table.pop_scope();
                }

                if let Some(eb) = else_body {
                    self.table.push_scope(format!("warna (satar {})", line));
                    for s in eb { self.check_stmt(s); }
                    self.table.pop_scope();
                }
            }

            Stmt::WhileLoop { cond, body, line } => {
                if let Some(ct) = self.eval_expr_type(cond) {
                    if ct != DType::Bool {
                        self.errors.push(SemError {
                            line: *line,
                            msg: format!("jab_tak ki shart haqeeqat honi chahiye, '{}' mili", ct),
                        });
                    }
                }
                self.table.push_scope(format!("jab_tak (satar {})", line));
                for s in body { self.check_stmt(s); }
                self.table.pop_scope();
            }

            Stmt::ForLoop { init, cond, step, body, line } => {
                self.table.push_scope(format!("dor (satar {})", line));

                if let Some(fi) = init {
                    match fi {
                        ForInit::Decl(v) => self.register_var(v),
                        ForInit::Assign { name, val, line } => {
                            let sym_copy = self.table.find(name).cloned();
                            match sym_copy {
                                Some(sym) => {
                                    if sym.immutable {
                                        self.errors.push(SemError {
                                            line: *line,
                                            msg: format!("dor ke aaghaz mein atal '{}' ko badalna mumkin nahi", name),
                                        });
                                    }
                                    if let Some(rt) = self.eval_expr_type(val) {
                                        self.verify_assign_compat(sym.dtype, rt, *line, name);
                                    }
                                }
                                None => {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("dor ke aaghaz mein '{}' naam mehfil mein darj nahi", name),
                                    });
                                    self.eval_expr_type(val);
                                }
                            }
                        }
                    }
                }

                if let Some(c) = cond {
                    if let Some(ct) = self.eval_expr_type(c) {
                        if ct != DType::Bool {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("dor ki shart haqeeqat honi chahiye, '{}' mili", ct),
                            });
                        }
                    }
                }

                if let Some(u) = step {
                    match u {
                        ForUpdate::Assign { name, val, line } => {
                            let sym_copy = self.table.find(name).cloned();
                            match sym_copy {
                                Some(sym) => {
                                    if sym.immutable {
                                        self.errors.push(SemError {
                                            line: *line,
                                            msg: format!("dor ke qadam mein atal '{}' ko badalna mumkin nahi", name),
                                        });
                                    }
                                    if let Some(rt) = self.eval_expr_type(val) {
                                        self.verify_assign_compat(sym.dtype, rt, *line, name);
                                    }
                                }
                                None => {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("dor ke qadam mein '{}' naam mehfil mein darj nahi", name),
                                    });
                                    self.eval_expr_type(val);
                                }
                            }
                        }
                        ForUpdate::Expression(e) => { self.eval_expr_type(e); }
                    }
                }

                for s in body { self.check_stmt(s); }
                self.table.pop_scope();
            }

            Stmt::Ret(ret) => {
                let ret_t = self.eval_expr_type(&ret.value);
                if let (Some(expected), Some(actual)) = (self.cur_fn_ret, ret_t) {
                    if expected != actual {
                        let fname = self.cur_fn_name.as_deref().unwrap_or("?");
                        self.errors.push(SemError {
                            line: ret.line,
                            msg: format!("kalaam '{}' ka nazrana '{}' hona chahiye, '{}' mila",
                                fname, expected, actual),
                        });
                    }
                }
            }

            Stmt::Call(call) => { self.check_call(call); }

            Stmt::Block(stmts) => {
                self.table.push_scope("block".to_string());
                for s in stmts { self.check_stmt(s); }
                self.table.pop_scope();
            }
        }
    }

    fn verify_assign_compat(&mut self, lhs: DType, rhs: DType, line: usize, name: &str) {
        if lhs == rhs { return; }

        if lhs == DType::Int && rhs == DType::Float {
            self.errors.push(SemError {
                line,
                msg: format!("kasr ko adad mein samoya nahi ja sakta ('{}')", name),
            });
            return;
        }

        if lhs == DType::Float && rhs == DType::Int {
            return;
        }

        self.errors.push(SemError {
            line,
            msg: format!("'{}' ko '{}' mutaghayyar '{}' mein rakha nahi ja sakta", rhs, lhs, name),
        });
    }

    pub fn eval_expr_type(&mut self, expr: &Expr) -> Option<DType> {
        match expr {
            Expr::Lit { val, .. } => match val {
                LitVal::IntV(_) => Some(DType::Int),
                LitVal::FloatV(_) => Some(DType::Float),
                LitVal::CharV(_) => Some(DType::Char),
                LitVal::BoolV(_) => Some(DType::Bool),
            },

            Expr::Var { name, line } => {
                match self.table.find(name) {
                    Some(sym) => {
                        if sym.kind == SymKind::Func {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("'{}' kalaam hai, ise () ke saath pukaariye", name),
                            });
                            None
                        } else {
                            Some(sym.dtype)
                        }
                    }
                    None => {
                        self.errors.push(SemError {
                            line: *line,
                            msg: format!("'{}' naam mehfil mein darj nahi", name),
                        });
                        None
                    }
                }
            }

            Expr::UniExpr { op, operand, line } => {
                let inner_t = self.eval_expr_type(operand)?;
                match op {
                    UniOp::Negate => {
                        if inner_t == DType::Int || inner_t == DType::Float {
                            Some(inner_t)
                        } else {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("manfi '-' ko adadi qeemat chahiye, '{}' mili", inner_t),
                            });
                            None
                        }
                    }
                    UniOp::LogNot => {
                        if inner_t == DType::Bool {
                            Some(DType::Bool)
                        } else {
                            self.errors.push(SemError {
                                line: *line,
                                msg: format!("'!' ko haqeeqat chahiye, '{}' mili", inner_t),
                            });
                            None
                        }
                    }
                }
            }

            Expr::BinExpr { lhs, op, rhs, line } => {
                let lt = self.eval_expr_type(lhs);
                let rt = self.eval_expr_type(rhs);
                match (lt, rt) {
                    (Some(left_t), Some(right_t)) => {
                        match op {
                            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div => {
                                if self.is_numeric(left_t) && self.is_numeric(right_t) {
                                    if left_t == DType::Float || right_t == DType::Float {
                                        Some(DType::Float)
                                    } else {
                                        Some(DType::Int)
                                    }
                                } else {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("'{}' ko adadi qeematein chahiye, '{}' aur '{}' milin",
                                            op, left_t, right_t),
                                    });
                                    None
                                }
                            }
                            BinOp::Mod => {
                                if left_t == DType::Int && right_t == DType::Int {
                                    Some(DType::Int)
                                } else {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("'%' ko adad qeematein chahiye, '{}' aur '{}' milin",
                                            left_t, right_t),
                                    });
                                    None
                                }
                            }
                            BinOp::Lt | BinOp::Lte | BinOp::Gt | BinOp::Gte => {
                                if self.is_numeric(left_t) && self.is_numeric(right_t) {
                                    Some(DType::Bool)
                                } else {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("muqabla '{}' ko adadi qeematein chahiye, '{}' aur '{}' milin",
                                            op, left_t, right_t),
                                    });
                                    None
                                }
                            }
                            BinOp::Eq | BinOp::Neq => {
                                let ok = if self.is_numeric(left_t) && self.is_numeric(right_t) {
                                    true
                                } else {
                                    left_t == right_t
                                };
                                if ok { Some(DType::Bool) }
                                else {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("'{}' aur '{}' ka muqabla '{}' se mumkin nahi",
                                            left_t, right_t, op),
                                    });
                                    None
                                }
                            }
                            BinOp::And | BinOp::Or => {
                                if left_t == DType::Bool && right_t == DType::Bool {
                                    Some(DType::Bool)
                                } else {
                                    self.errors.push(SemError {
                                        line: *line,
                                        msg: format!("'{}' ko haqeeqat qeematein chahiye, '{}' aur '{}' milin",
                                            op, left_t, right_t),
                                    });
                                    None
                                }
                            }
                        }
                    }
                    _ => None,
                }
            }

            Expr::FnCall(call) => self.check_call(call),
        }
    }

    fn check_call(&mut self, call: &CallExpr) -> Option<DType> {
        let sym_copy = self.table.find(&call.fn_name).cloned();
        match sym_copy {
            Some(sym) => {
                if sym.kind != SymKind::Func {
                    self.errors.push(SemError {
                        line: call.line,
                        msg: format!("'{}' kalaam nahi", call.fn_name),
                    });
                    return None;
                }

                if call.args.len() != sym.arg_types.len() {
                    self.errors.push(SemError {
                        line: call.line,
                        msg: format!("kalaam '{}' ko {} daleel(en) chahiye, {} milin",
                            call.fn_name, sym.arg_types.len(), call.args.len()),
                    });
                }

                let n = call.args.len().min(sym.arg_types.len());
                for i in 0..n {
                    if let Some(arg_t) = self.eval_expr_type(&call.args[i]) {
                        let expected = sym.arg_types[i];
                        if arg_t != expected {
                            if expected == DType::Float && arg_t == DType::Int {
                                continue;
                            }
                            self.errors.push(SemError {
                                line: call.args[i].get_line(),
                                msg: format!("kalaam '{}' ki daleel {} '{}' honi chahiye, '{}' mili",
                                    call.fn_name, i + 1, expected, arg_t),
                            });
                        }
                    }
                }
                Some(sym.dtype)
            }
            None => {
                self.errors.push(SemError {
                    line: call.line,
                    msg: format!("kalaam '{}' mehfil mein darj nahi", call.fn_name),
                });

                for a in &call.args { self.eval_expr_type(a); }
                None
            }
        }
    }

    fn is_numeric(&self, t: DType) -> bool {
        t == DType::Int || t == DType::Float
    }
}
