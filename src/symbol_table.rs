use crate::ast::DType;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymKind {
    Var,
    Const,
    Func,
    Param,
}

impl fmt::Display for SymKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SymKind::Var => write!(f, "Mutaghayyar"),
            SymKind::Const => write!(f, "Atal"),
            SymKind::Func => write!(f, "Kalaam"),
            SymKind::Param => write!(f, "Parameter"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SymEntry {
    pub name: String,
    pub kind: SymKind,
    pub dtype: DType,
    pub scope: usize,
    pub line: usize,
    pub immutable: bool,

    pub arg_types: Vec<DType>,
    pub ret_type: Option<DType>,
}

impl SymEntry {
    pub fn variable(name: String, dtype: DType, is_const: bool, scope: usize, line: usize) -> Self {
        SymEntry {
            name, dtype, scope, line,
            kind: if is_const { SymKind::Const } else { SymKind::Var },
            immutable: is_const,
            arg_types: vec![],
            ret_type: None,
        }
    }

    pub fn parameter(name: String, dtype: DType, scope: usize, line: usize) -> Self {
        SymEntry {
            name, dtype, scope, line,
            kind: SymKind::Param,
            immutable: false,
            arg_types: vec![],
            ret_type: None,
        }
    }

    pub fn function(name: String, ret: DType, params: Vec<DType>, scope: usize, line: usize) -> Self {
        SymEntry {
            name, dtype: ret, scope, line,
            kind: SymKind::Func,
            immutable: false,
            arg_types: params,
            ret_type: Some(ret),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ScopeLevel {
    pub id: usize,
    pub parent: Option<usize>,
    pub label: String,
    pub entries: BTreeMap<String, SymEntry>,
}

impl ScopeLevel {
    pub fn new(id: usize, parent: Option<usize>, label: String) -> Self {
        ScopeLevel { id, parent, label, entries: BTreeMap::new() }
    }
}

#[derive(Debug, Clone)]
pub struct SymTable {
    pub scopes: Vec<ScopeLevel>,
    pub active: usize,
}

impl SymTable {
    pub fn new() -> Self {
        let global = ScopeLevel::new(0, None, "Aalami".to_string());
        SymTable { scopes: vec![global], active: 0 }
    }

    pub fn push_scope(&mut self, label: String) -> usize {
        let id = self.scopes.len();
        let new_scope = ScopeLevel::new(id, Some(self.active), label);
        self.scopes.push(new_scope);
        self.active = id;
        id
    }

    pub fn pop_scope(&mut self) {
        if let Some(parent) = self.scopes[self.active].parent {
            self.active = parent;
        }
    }

    pub fn define(&mut self, sym: SymEntry) -> Result<(), String> {
        let scope = &mut self.scopes[self.active];
        if scope.entries.contains_key(&sym.name) {
            Err(format!("'{}' pehle hi {} (scope {}) mein darj hai",
                sym.name, scope.label, scope.id))
        } else {
            scope.entries.insert(sym.name.clone(), sym);
            Ok(())
        }
    }

    pub fn find(&self, name: &str) -> Option<&SymEntry> {
        let mut sid = Some(self.active);
        while let Some(id) = sid {
            if let Some(entry) = self.scopes[id].entries.get(name) {
                return Some(entry);
            }
            sid = self.scopes[id].parent;
        }
        None
    }

    pub fn find_local(&self, name: &str) -> Option<&SymEntry> {
        self.scopes[self.active].entries.get(name)
    }

    pub fn dump(&self) -> String {
        let headers = ["Name", "Kind", "Type", "Const", "Line", "Info"];
        let mut out = String::new();
        for scope in &self.scopes {
            let parent_str = match scope.parent {
                Some(p) => format!("Scope {}", p),
                None => "None (root)".into(),
            };

            let rows: Vec<[String; 6]> = scope.entries.values().map(|sym| {
                let info = match sym.kind {
                    SymKind::Func => {
                        let p = sym.arg_types.iter()
                            .map(|t| t.to_string())
                            .collect::<Vec<_>>().join(", ");
                        format!("nazrana {}, dalaail: ({})", sym.dtype, p)
                    }
                    SymKind::Const => "na-qabil-e-tabdeel".into(),
                    SymKind::Param => "kalaam ka parameter".into(),
                    SymKind::Var => "qabil-e-tabdeel".into(),
                };
                [
                    sym.name.clone(),
                    sym.kind.to_string(),
                    sym.dtype.to_string(),
                    if sym.immutable { "haan".into() } else { "nahi".into() },
                    sym.line.to_string(),
                    info,
                ]
            }).collect();

            let mut w: Vec<usize> = headers.iter().map(|h| h.len()).collect();
            for r in &rows {
                for (i, cell) in r.iter().enumerate() {
                    w[i] = w[i].max(cell.chars().count());
                }
            }

            let mut inner: usize = w.iter().sum::<usize>() + 3 * (w.len() - 1) + 2;
            let title = format!(" Scope {} | {} | Parent: {} ", scope.id, scope.label, parent_str);
            let empty_msg = " (empty scope, no declarations) ";
            inner = inner.max(title.chars().count()).max(empty_msg.len());

            let used: usize = w.iter().sum::<usize>() + 3 * (w.len() - 1) + 2;
            if inner > used { w[5] += inner - used; }

            let rule = |out: &mut String| {
                out.push('+');
                for cw in w.iter() {
                    out.push_str(&"-".repeat(cw + 2));
                    out.push('+');
                }
                out.push('\n');
            };
            let row = |out: &mut String, cells: &[String]| {
                out.push('|');
                for (i, c) in cells.iter().enumerate() {
                    out.push_str(&format!(" {:<width$} |", c, width = w[i]));
                }
                out.push('\n');
            };

            out.push_str(&format!("+{}+\n", "-".repeat(inner)));
            out.push_str(&format!("|{:<width$}|\n", title, width = inner));
            rule(&mut out);
            row(&mut out, &headers.map(|h| h.to_string()));
            rule(&mut out);
            if rows.is_empty() {
                out.push_str(&format!("|{:<width$}|\n", empty_msg, width = inner));
            } else {
                for r in &rows { row(&mut out, r); }
            }
            rule(&mut out);
            out.push('\n');
        }
        out
    }
}
