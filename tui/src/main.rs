use ratatui::{
    DefaultTerminal, Frame,
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent, KeyEventKind,
            KeyModifiers, MouseButton, MouseEventKind,
        },
        execute,
    },
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Clear, Padding, Paragraph, Scrollbar, ScrollbarOrientation,
        ScrollbarState,
    },
};
use kalaam::ast::PTNode;
use kalaam::lexer::{LexError, Lexer};
use kalaam::parser::{Parser, SyntaxErr};
use kalaam::semantic::{Checker, SemError};
use kalaam::symbol_table::{ScopeLevel, SymKind};
use kalaam::tac::{CodeGen, Instr};
use kalaam::token::{TokCategory, Token};
use std::collections::{HashMap, HashSet};
use std::io::stdout;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

static LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn light() -> bool {
    LIGHT.load(std::sync::atomic::Ordering::Relaxed)
}
macro_rules! palette {
    ($($name:ident: $dark:expr, $light:expr;)*) => {
        $( #[allow(non_snake_case)] fn $name() -> Color { let (r, g, b) = if light() { $light } else { $dark }; Color::Rgb(r, g, b) } )*
    };
}
palette! {
    FG: (222, 218, 208), (30, 29, 27);
    DIM: (140, 136, 127), (92, 89, 82);
    FAINT: (88, 86, 80), (138, 134, 126);
    RULE: (62, 61, 57), (206, 202, 193);
    SELBG: (46, 45, 41), (234, 231, 222);
    RANGEBG: (58, 54, 40), (252, 234, 176);
    ACCENT: (236, 196, 120), (168, 104, 0);
    C_KW: (196, 160, 222), (122, 52, 168);
    C_TYPE: (132, 170, 232), (24, 86, 186);
    C_LIT: (226, 146, 104), (176, 70, 16);
    C_OP: (122, 190, 176), (0, 118, 106);
    C_DEL: (128, 124, 116), (118, 114, 106);
    C_CMT: (96, 94, 88), (140, 136, 128);
    LEX: (236, 116, 86), (196, 56, 20);
    SYN: (228, 184, 80), (150, 104, 0);
    SEM: (222, 106, 150), (184, 28, 88);
    OK: (140, 196, 126), (36, 128, 48);
    FOCUS: (110, 104, 86), (150, 140, 112);
}

fn st(c: Color) -> Style {
    Style::new().fg(c)
}
fn bold(c: Color) -> Style {
    Style::new().fg(c).add_modifier(Modifier::BOLD)
}
fn s<T: Into<String>>(t: T, style: Style) -> Span<'static> {
    Span::styled(t.into(), style)
}
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", n, if n == 1 { one } else { many })
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Phase {
    Lex,
    Syn,
    Sem,
}
impl Phase {
    fn color(self) -> Color {
        match self {
            Phase::Lex => LEX(),
            Phase::Syn => SYN(),
            Phase::Sem => SEM(),
        }
    }
    fn name(self) -> &'static str {
        match self {
            Phase::Lex => "lafzi",
            Phase::Syn => "nahvi",
            Phase::Sem => "maanvi",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Sel {
    l1: usize,
    c1: usize,
    l2: usize,
    c2: usize,
}
impl Sel {
    fn line(l: usize) -> Sel {
        Sel { l1: l, c1: 1, l2: l, c2: usize::MAX }
    }
    fn contains(&self, l: usize, c: usize) -> bool {
        (l > self.l1 || (l == self.l1 && c >= self.c1)) && (l < self.l2 || (l == self.l2 && c < self.c2))
    }
}

struct Diag {
    phase: Phase,
    line: usize,
    col: usize,
    len: usize,
    msg: String,
    note: Option<String>,
    whole: bool,
}

struct TNode {
    label: String,
    depth: usize,
    parent: Option<usize>,
    kids: Vec<usize>,
    open: bool,
    toks: Vec<usize>,
    span: Option<(usize, usize)>,
    term: bool,
}

struct Analysis {
    path: PathBuf,
    lines: Vec<String>,
    tokens: Vec<Token>,
    by_line: HashMap<usize, Vec<usize>>,
    lex_errors: Vec<LexError>,
    syn_errors: Vec<SyntaxErr>,
    sem_errors: Vec<SemError>,
    nodes: Vec<TNode>,
    scopes: Vec<ScopeLevel>,
    tac: Vec<Instr>,
    diags: Vec<Diag>,
    line_phase: HashMap<usize, Phase>,
    ms: f64,
}

impl Analysis {
    fn load(path: &Path) -> Result<Analysis, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
        let src = raw.replace("\r\n", "\n");
        let t0 = Instant::now();

        let mut lexer = Lexer::new(&src);
        let (tokens, lex_errors) = lexer.scan_all();
        let mut parser = Parser::new(tokens.clone());
        let (program, tree) = parser.parse_program();
        let mut checker = Checker::new();
        checker.run(&program);
        let mut cg = CodeGen::new();
        let tac = cg.generate(&program);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;

        let lines: Vec<String> = src.split('\n').map(|l| l.replace('\t', " ")).collect();
        let mut by_line: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, t) in tokens.iter().enumerate() {
            if t.get_category() != TokCategory::Eof {
                by_line.entry(t.loc.line).or_default().push(i);
            }
        }
        let mut a = Analysis {
            path: path.to_path_buf(),
            lines,
            tokens,
            by_line,
            lex_errors,
            syn_errors: parser.problems.clone(),
            sem_errors: checker.errors.clone(),
            nodes: Vec::new(),
            scopes: checker.table.scopes.clone(),
            tac,
            diags: Vec::new(),
            line_phase: HashMap::new(),
            ms,
        };
        a.build_tree(&tree);
        a.build_diags();
        Ok(a)
    }

    fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
    }
    fn errors(&self) -> usize {
        self.lex_errors.len() + self.syn_errors.len() + self.sem_errors.len()
    }
    fn token_at(&self, line: usize, col: usize) -> Option<usize> {
        self.by_line.get(&line)?.iter().copied().find(|&i| {
            let t = &self.tokens[i];
            col >= t.loc.col && col < t.loc.col + t.text.chars().count().max(1)
        })
    }
    fn tok_sel(&self, i: usize) -> Sel {
        let t = &self.tokens[i];
        Sel { l1: t.loc.line, c1: t.loc.col, l2: t.loc.line, c2: t.loc.col + t.text.chars().count().max(1) }
    }

    fn build_tree(&mut self, root: &PTNode) {
        enum W {
            Text(String),
            Num(f64),
        }
        fn words(label: &str) -> Option<Vec<W>> {
            for p in ["Kw: ", "Type: ", "Id: ", "Op: "] {
                if let Some(rest) = label.strip_prefix(p) {
                    return Some(rest.split(' ').map(|w| W::Text(w.to_string())).collect());
                }
            }
            if let Some(rest) = label.strip_prefix("Lit: ") {
                let (kind, v) = rest.split_once('(')?;
                let v = v.strip_suffix(')')?;
                return Some(vec![match kind {
                    "adad" | "kasr" => W::Num(v.parse().ok()?),
                    _ => W::Text(v.to_string()),
                }]);
            }
            if matches!(label, "(" | ")" | "{" | "}" | ";" | ",") {
                return Some(vec![W::Text(label.to_string())]);
            }
            None
        }
        fn is_term(label: &str) -> bool {
            ["Kw: ", "Type: ", "Id: ", "Op: ", "Lit: "].iter().any(|p| label.starts_with(p))
                || matches!(label, "(" | ")" | "{" | "}" | ";" | ",")
        }
        fn walk(n: &PTNode, depth: usize, parent: Option<usize>, out: &mut Vec<TNode>, toks: &[Token], k: &mut usize) -> usize {
            let id = out.len();
            out.push(TNode {
                label: n.label.clone(),
                depth,
                parent,
                kids: vec![],
                open: depth == 0,
                toks: vec![],
                span: None,
                term: n.kids.is_empty() && is_term(&n.label),
            });
            if n.kids.is_empty() {
                if let Some(ws) = words(&n.label) {
                    for w in ws {
                        for j in *k..(*k + 4).min(toks.len()) {
                            let ok = match &w {
                                W::Text(t) => toks[j].text == *t,
                                W::Num(v) => toks[j].get_category() == TokCategory::Literal
                                    && toks[j].text.parse::<f64>().ok() == Some(*v),
                            };
                            if ok {
                                out[id].toks.push(j);
                                *k = j + 1;
                                break;
                            }
                        }
                    }
                }
            }
            let kids: Vec<usize> = n.kids.iter().map(|c| walk(c, depth + 1, Some(id), out, toks, k)).collect();
            out[id].kids = kids;
            id
        }
        let mut nodes = Vec::new();
        let mut k = 0;
        walk(root, 0, None, &mut nodes, &self.tokens, &mut k);
        for i in (0..nodes.len()).rev() {
            let mut lo = usize::MAX;
            let mut hi = 0;
            let mut any = false;
            for &t in &nodes[i].toks {
                lo = lo.min(t);
                hi = hi.max(t);
                any = true;
            }
            for kk in nodes[i].kids.clone() {
                if let Some((a, b)) = nodes[kk].span {
                    lo = lo.min(a);
                    hi = hi.max(b);
                    any = true;
                }
            }
            nodes[i].span = if any { Some((lo, hi)) } else { None };
        }
        self.nodes = nodes;
    }

    fn build_diags(&mut self) {
        let mut d = Vec::new();
        for e in &self.lex_errors {
            d.push(Diag {
                phase: Phase::Lex,
                line: e.loc.line,
                col: e.loc.col,
                len: e.bad_text.chars().count().max(1),
                msg: e.msg.clone(),
                note: Some(format!("mila '{}'", e.bad_text)),
                whole: false,
            });
        }
        for e in &self.syn_errors {
            let len = self.token_at(e.loc.line, e.loc.col).map(|i| self.tokens[i].text.chars().count().max(1)).unwrap_or(1);
            d.push(Diag {
                phase: Phase::Syn,
                line: e.loc.line,
                col: e.loc.col,
                len,
                msg: e.detail.clone(),
                note: Some(format!("darkaar {}, mila '{}'", e.expected, e.got)),
                whole: false,
            });
        }
        for e in &self.sem_errors {
            let src = self.lines.get(e.line.saturating_sub(1)).cloned().unwrap_or_default();
            let ind = src.len() - src.trim_start().len();
            d.push(Diag {
                phase: Phase::Sem,
                line: e.line,
                col: ind + 1,
                len: src.trim().chars().count().max(1),
                msg: e.msg.clone(),
                note: None,
                whole: true,
            });
        }
        d.sort_by_key(|x| (x.line, x.col, x.phase));
        for x in &d {
            let e = self.line_phase.entry(x.line).or_insert(x.phase);
            if x.phase < *e {
                *e = x.phase;
            }
        }
        self.diags = d;
    }

    fn node_sel(&self, id: usize) -> Option<Sel> {
        let (a, b) = self.nodes[id].span?;
        let (ta, tb) = (&self.tokens[a], &self.tokens[b]);
        Some(Sel { l1: ta.loc.line, c1: ta.loc.col, l2: tb.loc.line, c2: tb.loc.col + tb.text.chars().count().max(1) })
    }

    fn decl_sel(&self, name: &str, line: usize) -> Sel {
        let src = self.lines.get(line.saturating_sub(1)).cloned().unwrap_or_default();
        let b = src.as_bytes();
        let mut from = 0;
        while let Some(p) = src[from..].find(name) {
            let at = from + p;
            let before = at == 0 || !(b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_');
            let end = at + name.len();
            let after = end >= b.len() || !(b[end].is_ascii_alphanumeric() || b[end] == b'_');
            if before && after {
                return Sel { l1: line, c1: at + 1, l2: line, c2: end + 1 };
            }
            from = at + 1;
        }
        Sel::line(line)
    }

    fn fn_line(&self, name: &str) -> Option<usize> {
        self.scopes.first()?.entries.get(name).filter(|e| e.kind == SymKind::Func).map(|e| e.line)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Overview,
    Tokens,
    Tree,
    Symbols,
    Tac,
    Diags,
}
const VIEWS: [View; 6] = [View::Overview, View::Tokens, View::Tree, View::Symbols, View::Tac, View::Diags];
impl View {
    fn idx(self) -> usize {
        VIEWS.iter().position(|v| *v == self).unwrap()
    }
    fn title(self) -> &'static str {
        match self {
            View::Overview => "Overview",
            View::Tokens => "Tokens",
            View::Tree => "Parse tree",
            View::Symbols => "Symbols",
            View::Tac => "TAC",
            View::Diags => "Diagnostics",
        }
    }
}

struct Item {
    lines: Vec<Line<'static>>,
    sel: Option<Sel>,
    selectable: bool,
    key: usize,
}
impl Item {
    fn row(line: Line<'static>, sel: Option<Sel>, key: usize) -> Item {
        Item { lines: vec![line], sel, selectable: true, key }
    }
    fn deco(line: Line<'static>) -> Item {
        Item { lines: vec![line], sel: None, selectable: false, key: 0 }
    }
}

#[derive(Default, Clone, Copy)]
struct ListState {
    sel: usize,
    offset: usize,
}

fn cat_color(c: TokCategory) -> Color {
    match c {
        TokCategory::Keyword => C_KW(),
        TokCategory::Identifier => FG(),
        TokCategory::Operator => C_OP(),
        TokCategory::Literal => C_LIT(),
        TokCategory::Delimiter => C_DEL(),
        TokCategory::Eof => FAINT(),
    }
}
fn pad(t: &str, w: usize) -> String {
    let n = t.chars().count();
    if n >= w {
        let mut o: String = t.chars().take(w.saturating_sub(1)).collect();
        if n > w {
            o.push('…');
        } else {
            o = t.to_string();
        }
        o
    } else {
        format!("{}{}", t, " ".repeat(w - n))
    }
}
fn rpad(t: &str, w: usize) -> String {
    format!("{:>w$}", t, w = w)
}
fn section(title: &str, extra: &str, width: usize) -> Line<'static> {
    let used = title.chars().count() + extra.chars().count() + 3;
    Line::from(vec![
        s(title.to_string(), bold(FG())),
        s(if extra.is_empty() { String::new() } else { format!("  {}", extra) }, st(DIM())),
        s(format!(" {}", "─".repeat(width.saturating_sub(used))), st(RULE())),
    ])
}

fn tac_spans(text: &str, marks: &HashSet<String>) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    let ch: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        let start = i;
        let (word, style) = if c.is_alphanumeric() || c == '_' || c == '.' {
            while i < ch.len() && (ch[i].is_alphanumeric() || ch[i] == '_' || ch[i] == '.') {
                i += 1;
            }
            let w: String = ch[start..i].iter().collect();
            let is_temp = w.len() > 1 && w.starts_with('t') && w[1..].chars().all(|c| c.is_ascii_digit());
            let is_label = w.len() > 1 && w.starts_with('L') && w[1..].chars().all(|c| c.is_ascii_digit());
            let style = if is_temp {
                st(C_OP())
            } else if is_label {
                st(ACCENT())
            } else if matches!(w.as_str(), "goto" | "ifFalse" | "if" | "call" | "param" | "receive" | "nazrana" | "kalaam" | "shuru" | "khatam") {
                st(C_KW())
            } else if w.chars().next().unwrap().is_ascii_digit() || w == "haq" || w == "batil" {
                st(C_LIT())
            } else {
                st(FG())
            };
            (w, style)
        } else if c == '\'' && i + 2 < ch.len() && ch[i + 2] == '\'' {
            i += 3;
            (ch[start..i].iter().collect(), st(C_LIT()))
        } else {
            i += 1;
            (c.to_string(), st(if c == ' ' { FG() } else { DIM() }))
        };
        let style = if marks.contains(&word) { style.bg(RANGEBG()).add_modifier(Modifier::BOLD) } else { style };
        out.push(Span::styled(word, style));
    }
    out
}

fn tac_refs(text: &str) -> HashSet<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.len() > 1 && (w.starts_with('t') || w.starts_with('L')) && w[1..].chars().all(|c| c.is_ascii_digit()))
        .map(|w| w.to_string())
        .collect()
}

struct App {
    a: Analysis,
    view: View,
    lists: [ListState; 6],
    help: bool,
    show_src: bool,
    src_scroll: usize,
    follow: bool,
    msg: Option<(String, Instant, Color)>,
    mtime: Option<SystemTime>,
    tab_hits: Vec<(u16, u16, View)>,
    list_area: Rect,
    list_rows: Vec<Option<usize>>,
    src_area: Rect,
    quit: bool,
    width: usize,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).ok()?.modified().ok()
}

impl App {
    fn new(a: Analysis) -> App {
        let m = mtime(&a.path);
        let view = if a.errors() > 0 { View::Diags } else { View::Overview };
        App {
            a,
            view,
            lists: [ListState::default(); 6],
            help: false,
            show_src: true,
            src_scroll: 0,
            follow: true,
            msg: None,
            mtime: m,
            tab_hits: vec![],
            list_area: Rect::default(),
            list_rows: vec![],
            src_area: Rect::default(),
            quit: false,
            width: 80,
        }
    }

    fn flash(&mut self, m: impl Into<String>, c: Color) {
        self.msg = Some((m.into(), Instant::now(), c));
    }

    fn reload(&mut self, path: PathBuf, why: &str) {
        match Analysis::load(&path) {
            Ok(mut na) => {
                if na.nodes.len() == self.a.nodes.len() {
                    for (n, o) in na.nodes.iter_mut().zip(self.a.nodes.iter()) {
                        if n.label == o.label {
                            n.open = o.open;
                        }
                    }
                }
                let same_file = na.path == self.a.path;
                self.a = na;
                self.mtime = mtime(&self.a.path);
                if !same_file {
                    self.lists = [ListState::default(); 6];
                    self.src_scroll = 0;
                }
                let n = self.a.errors();
                let txt = format!("{} {} · {}", why, self.a.name(), if n == 0 { "no errors".into() } else { plural(n, "error", "errors") });
                self.flash(txt, if n == 0 { OK() } else { LEX() });
            }
            Err(e) => self.flash(e, LEX()),
        }
    }

    fn check_watch(&mut self) {
        let m = mtime(&self.a.path);
        if m.is_some() && m != self.mtime {
            self.mtime = m;
            let p = self.a.path.clone();
            self.reload(p, "recompiled");
        }
    }

    fn next_file(&mut self, dir: i32) {
        let parent = self.a.path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        let Ok(rd) = std::fs::read_dir(&parent) else { return };
        let mut files: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|x| x.to_str()) == Some("sl")).collect();
        files.sort();
        if files.len() < 2 {
            self.flash("no other .sl files in this folder", DIM());
            return;
        }
        let cur = files.iter().position(|p| p.file_name() == self.a.path.file_name()).unwrap_or(0) as i32;
        let n = files.len() as i32;
        let nxt = files[((cur + dir).rem_euclid(n)) as usize].clone();
        self.reload(nxt, "opened");
    }

    fn items(&self, v: View) -> (Vec<Line<'static>>, Vec<Item>) {
        let a = &self.a;
        let w = self.width;
        match v {
            View::Overview => (vec![], vec![]),
            View::Tokens => {
                let lw = a.tokens.iter().map(|t| t.text.chars().count()).max().unwrap_or(6).clamp(6, 22);
                let head = vec![Line::from(vec![s(
                    format!("{}  {}  {}  {}  {}", rpad("#", 4), pad("line:col", 8), pad("category", 10), pad("lexeme", lw), "kind"),
                    st(DIM()),
                )])];
                let items = a.tokens.iter().enumerate().map(|(i, t)| {
                    let cat = t.get_category();
                    let lex = if t.text.is_empty() { "<EOF>".to_string() } else { t.text.clone() };
                    let line = Line::from(vec![
                        s(rpad(&(i + 1).to_string(), 4), st(FAINT())),
                        s("  ", st(FG())),
                        s(pad(&format!("{}:{}", t.loc.line, t.loc.col), 8), st(DIM())),
                        s("  ", st(FG())),
                        s(pad(&cat.to_string(), 10), st(cat_color(cat))),
                        s("  ", st(FG())),
                        s(pad(&lex, lw), if cat == TokCategory::Keyword { bold(FG()) } else { st(FG()) }),
                        s("  ", st(FG())),
                        s(t.kind.to_string(), st(DIM())),
                    ]);
                    let sel = if cat == TokCategory::Eof { None } else { Some(a.tok_sel(i)) };
                    Item::row(line, sel, i)
                });
                (head, items.collect())
            }
            View::Tree => {
                let mut items = Vec::new();
                let mut stack = vec![(0usize, String::new(), true)];
                while let Some((id, prefix, last)) = stack.pop() {
                    let n = &a.nodes[id];
                    let mut spans = vec![];
                    if n.depth > 0 {
                        spans.push(s(format!("{}{}", prefix, if last { "└─" } else { "├─" }), st(RULE())));
                    }
                    if !n.kids.is_empty() {
                        spans.push(s(if n.open { "▾ " } else { "▸ " }, st(if n.open { DIM() } else { ACCENT() })));
                    } else {
                        spans.push(s(if n.term { " " } else { "◦ " }, st(FAINT())));
                    }
                    if n.term {
                        let (k, rest) = n.label.split_once(": ").unwrap_or(("", &n.label));
                        let col = match k {
                            "Kw" => C_KW(),
                            "Type" => C_TYPE(),
                            "Lit" => C_LIT(),
                            "Op" => C_OP(),
                            "Id" => FG(),
                            _ => C_DEL(),
                        };
                        if !k.is_empty() {
                            spans.push(s(format!("{} ", k.to_lowercase()), st(FAINT())));
                        }
                        spans.push(s(rest.to_string(), st(col)));
                    } else {
                        let (head, tail) = match n.label.split_once(": ") {
                            Some((h, t)) => (h.to_string(), format!(" {}", t)),
                            None => (n.label.clone(), String::new()),
                        };
                        spans.push(s(head, bold(FG())));
                        spans.push(s(tail, st(DIM())));
                        if !n.open && !n.kids.is_empty() {
                            spans.push(s(format!("  +{}", count_desc(&a.nodes, id)), st(FAINT())));
                        }
                    }
                    if let Some((lo, _)) = n.span {
                        if !n.term {
                            spans.push(s(format!("  :{}", a.tokens[lo].loc.line), st(FAINT())));
                        }
                    }
                    items.push(Item::row(Line::from(spans), a.node_sel(id), id));
                    if n.open {
                        let child_prefix = if n.depth == 0 { String::new() } else { format!("{}{}", prefix, if last { "  " } else { "│ " }) };
                        let k = n.kids.len();
                        for (i, &c) in n.kids.iter().enumerate().rev() {
                            stack.push((c, child_prefix.clone(), i + 1 == k));
                        }
                    }
                }
                (vec![], items)
            }
            View::Symbols => {
                let mut items = Vec::new();
                let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
                for (i, sc) in a.scopes.iter().enumerate() {
                    if let Some(p) = sc.parent {
                        kids.entry(p).or_default().push(i);
                    }
                }
                let nw = a.scopes.iter().flat_map(|s| s.entries.keys()).map(|k| k.chars().count()).max().unwrap_or(4).clamp(4, 22);
                let mut stack = vec![(0usize, 0usize)];
                let mut key = 0;
                while let Some((si, depth)) = stack.pop() {
                    let sc = &a.scopes[si];
                    let ind = "│ ".repeat(depth);
                    if !items.is_empty() {
                        items.push(Item::deco(Line::from(s(format!("{}", ind), st(RULE())))));
                    }
                    let parent = match sc.parent {
                        Some(p) => format!("in scope {}", p),
                        None => "root".to_string(),
                    };
                    items.push(Item::deco(Line::from(vec![
                        s(ind.clone(), st(RULE())),
                        s(format!("scope {} ", sc.id), st(FAINT())),
                        s(sc.label.clone(), bold(ACCENT())),
                        s(format!("   {} · {}", parent, plural(sc.entries.len(), "symbol", "symbols")), st(DIM())),
                    ])));
                    if sc.entries.is_empty() {
                        items.push(Item::deco(Line::from(vec![s(ind.clone(), st(RULE())), s("  no declarations", st(FAINT()))])));
                    } else {
                        items.push(Item::deco(Line::from(vec![
                            s(ind.clone(), st(RULE())),
                            s(format!("  {}  {}  {}  {}  {}  {}", pad("name", nw), pad("kind", 9), pad("type", 5), pad("const", 5), rpad("line", 4), "info"), st(FAINT())),
                        ])));
                        for e in sc.entries.values() {
                            let kc = match e.kind {
                                SymKind::Func => C_TYPE(),
                                SymKind::Const => C_LIT(),
                                SymKind::Param => C_OP(),
                                SymKind::Var => DIM(),
                            };
                            let info = match e.kind {
                                SymKind::Func => format!("({}) → {}", e.arg_types.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", "), e.dtype),
                                SymKind::Const => "immutable".into(),
                                SymKind::Param => "parameter".into(),
                                SymKind::Var => "mutable".into(),
                            };
                            let line = Line::from(vec![
                                s(ind.clone(), st(RULE())),
                                s("  ", st(FG())),
                                s(pad(&e.name, nw), st(FG())),
                                s("  ", st(FG())),
                                s(pad(&e.kind.to_string(), 9), st(kc)),
                                s("  ", st(FG())),
                                s(pad(&e.dtype.to_string(), 5), st(C_TYPE())),
                                s("  ", st(FG())),
                                s(pad(if e.immutable { "yes" } else { "no" }, 5), st(if e.immutable { C_LIT() } else { FAINT() })),
                                s("  ", st(FG())),
                                s(rpad(&e.line.to_string(), 4), st(DIM())),
                                s("  ", st(FG())),
                                s(info, st(DIM())),
                            ]);
                            items.push(Item::row(line, Some(a.decl_sel(&e.name, e.line)), key));
                            key += 1;
                        }
                    }
                    if let Some(ks) = kids.get(&si) {
                        for &k in ks.iter().rev() {
                            stack.push((k, depth + 1));
                        }
                    }
                }
                (vec![], items)
            }
            View::Tac => {
                enum P {
                    Gap,
                    Sec(String, String),
                    Lbl(String, Option<Sel>, usize),
                    Ins(usize, String, String, bool, Option<Sel>, usize),
                }
                let mut rows: Vec<P> = Vec::new();
                let mut num = 0;
                let mut pending: Option<String> = None;
                let mut cur_fn: Option<Sel> = None;
                for (i, ins) in a.tac.iter().enumerate() {
                    match ins {
                        Instr::Note(n) => {
                            let t = n.trim_matches(|c: char| c == '-' || c == ' ');
                            let (title, extra) = match t.strip_prefix("Kalaam: ") {
                                Some(r) => match r.split_once(" (") {
                                    Some((name, ty)) => (name.to_string(), format!("nazrana {}", ty.trim_end_matches(')'))),
                                    None => (r.to_string(), String::new()),
                                },
                                None => (t.to_string(), String::new()),
                            };
                            cur_fn = a.fn_line(&title).map(Sel::line);
                            if !rows.is_empty() {
                                rows.push(P::Gap);
                            }
                            rows.push(P::Sec(title, extra));
                        }
                        Instr::Label(l) => {
                            if let Some(p) = pending.take() {
                                rows.push(P::Lbl(p, cur_fn, i));
                            }
                            pending = Some(l.clone());
                        }
                        other => {
                            num += 1;
                            let label = pending.take().unwrap_or_default();
                            rows.push(P::Ins(num, label, other.to_string(), matches!(other, Instr::FnStart(_) | Instr::FnEnd(_)), cur_fn, i));
                        }
                    }
                }
                if let Some(p) = pending {
                    rows.push(P::Lbl(p, None, a.tac.len()));
                }

                let marks: HashSet<String> = match rows.get(self.lists[View::Tac.idx()].sel) {
                    Some(P::Ins(_, l, t, ..)) => tac_refs(&format!("{} {}", l, t)),
                    Some(P::Lbl(l, ..)) => tac_refs(l),
                    _ => HashSet::new(),
                };
                let lab = |l: &str| if marks.contains(l) { bold(ACCENT()).bg(RANGEBG()) } else { st(ACCENT()) };
                let items = rows
                    .into_iter()
                    .map(|r| match r {
                        P::Gap => Item::deco(Line::from("")),
                        P::Sec(t, e) => Item::deco(section(&t, &e, w.saturating_sub(4))),
                        P::Lbl(l, sel, i) => Item::row(Line::from(vec![s("     ", st(FG())), s(format!("{}:", l), lab(&l))]), sel, i),
                        P::Ins(n, l, t, edge, sel, i) => {
                            let lt = if l.is_empty() { String::new() } else { format!("{}:", l) };
                            let mut spans = vec![s(rpad(&format!("{:02}", n), 3), st(FAINT())), s("  ", st(FG())), s(pad(&lt, 6), lab(&l)), s(if edge { "" } else { "  " }, st(FG()))];
                            spans.extend(tac_spans(&t, &marks));
                            Item::row(Line::from(spans), sel, i)
                        }
                    })
                    .collect();
                (vec![], items)
            }
            View::Diags => {
                let mut items = Vec::new();
                for (k, d) in a.diags.iter().enumerate() {
                    let src = a.lines.get(d.line.saturating_sub(1)).cloned().unwrap_or_default();
                    let lw = d.line.to_string().len();
                    let padl = " ".repeat(lw);
                    let pc = d.phase.color();
                    let marks = if d.whole { "~" } else { "^" }.repeat(d.len);
                    let mut lines = vec![
                        Line::from(vec![s(format!("ghalti[{}]", d.phase.name()), bold(pc)), s(": ", st(FG())), s(d.msg.clone(), bold(FG()))]),
                        Line::from(vec![s(format!("{}--> ", padl), st(FAINT())), s(format!("{}:{}:{}", a.name(), d.line, d.col), st(DIM()))]),
                        Line::from(s(format!("{} │", padl), st(FAINT()))),
                        Line::from(vec![s(format!("{} │ ", d.line), st(FAINT())), s(src, st(FG()))]),
                    ];
                    let mut last = vec![s(format!("{} │ ", padl), st(FAINT())), s(" ".repeat(d.col.saturating_sub(1)), st(FG())), s(marks, bold(pc))];
                    if let Some(n) = &d.note {
                        last.push(s(format!(" {}", n), st(DIM())));
                    }
                    lines.push(Line::from(last));
                    lines.push(Line::from(""));
                    items.push(Item {
                        lines,
                        sel: Some(Sel { l1: d.line, c1: d.col, l2: d.line, c2: d.col + d.len }),
                        selectable: true,
                        key: k,
                    });
                }
                (vec![], items)
            }
        }
    }

    fn current_sel(&self) -> Option<Sel> {
        if self.view == View::Overview {
            return None;
        }
        let (_, items) = self.items(self.view);
        items.get(self.lists[self.view.idx()].sel).and_then(|i| i.sel)
    }

    fn move_sel(&mut self, delta: i64) {
        if self.view == View::Overview {
            return;
        }
        let (_, items) = self.items(self.view);
        if items.is_empty() {
            return;
        }
        let vi = self.view.idx();
        let mut i = self.lists[vi].sel.min(items.len() - 1) as i64;
        let step = if delta < 0 { -1 } else { 1 };
        let mut left = delta.abs();
        let mut last_ok = i;
        while left > 0 {
            let nx = i + step;
            if nx < 0 || nx >= items.len() as i64 {
                break;
            }
            i = nx;
            if items[i as usize].selectable {
                last_ok = i;
                left -= 1;
            }
        }
        self.lists[vi].sel = last_ok as usize;
        self.fix_sel();
        self.follow = true;
    }

    fn fix_sel(&mut self) {
        if self.view == View::Overview {
            return;
        }
        let (_, items) = self.items(self.view);
        let vi = self.view.idx();
        if items.is_empty() {
            self.lists[vi].sel = 0;
            return;
        }
        let mut i = self.lists[vi].sel.min(items.len() - 1);
        if !items[i].selectable {
            if let Some(j) = (i..items.len()).find(|&j| items[j].selectable).or_else(|| (0..i).rev().find(|&j| items[j].selectable)) {
                i = j;
            }
        }
        self.lists[vi].sel = i;
    }

    fn jump_edge(&mut self, end: bool) {
        self.move_sel(if end { 1_000_000 } else { -1_000_000 });
    }

    fn tree_key(&mut self, code: KeyCode) {
        let (_, items) = self.items(View::Tree);
        let vi = View::Tree.idx();
        let Some(it) = items.get(self.lists[vi].sel) else { return };
        let id = it.key;
        match code {
            KeyCode::Enter | KeyCode::Char(' ') => {
                if !self.a.nodes[id].kids.is_empty() {
                    self.a.nodes[id].open = !self.a.nodes[id].open;
                }
            }
            KeyCode::Right | KeyCode::Char('l') => {
                if !self.a.nodes[id].kids.is_empty() {
                    if self.a.nodes[id].open {
                        self.move_sel(1);
                    } else {
                        self.a.nodes[id].open = true;
                    }
                }
            }
            KeyCode::Left | KeyCode::Char('h') => {
                if self.a.nodes[id].open && !self.a.nodes[id].kids.is_empty() {
                    self.a.nodes[id].open = false;
                } else if let Some(p) = self.a.nodes[id].parent {
                    let (_, items) = self.items(View::Tree);
                    if let Some(pos) = items.iter().position(|x| x.key == p) {
                        self.lists[vi].sel = pos;
                    }
                }
            }
            KeyCode::Char('E') => self.a.nodes.iter_mut().for_each(|n| n.open = true),
            KeyCode::Char('C') => {
                self.a.nodes.iter_mut().for_each(|n| n.open = n.depth == 0);
                self.lists[vi].sel = 0;
            }
            _ => {}
        }
        self.fix_sel();
        self.follow = true;
    }

    fn set_view(&mut self, v: View) {
        self.view = v;
        self.fix_sel();
        self.follow = true;
    }

    fn on_key(&mut self, k: KeyEvent, term: &mut DefaultTerminal) {
        if k.kind != KeyEventKind::Press {
            return;
        }
        if self.help {
            self.help = false;
            return;
        }
        let page = (self.list_area.height as i64 - 2).max(1);
        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('?') => self.help = true,
            KeyCode::Char(c @ '1'..='6') => self.set_view(VIEWS[(c as usize) - ('1' as usize)]),
            KeyCode::Tab => self.set_view(VIEWS[(self.view.idx() + 1) % 6]),
            KeyCode::BackTab => self.set_view(VIEWS[(self.view.idx() + 5) % 6]),
            KeyCode::Char(']') => self.set_view(VIEWS[(self.view.idx() + 1) % 6]),
            KeyCode::Char('[') => self.set_view(VIEWS[(self.view.idx() + 5) % 6]),
            KeyCode::Down | KeyCode::Char('j') => self.move_sel(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_sel(-1),
            KeyCode::PageDown => self.move_sel(page),
            KeyCode::PageUp => self.move_sel(-page),
            KeyCode::Char('d') if k.modifiers.contains(KeyModifiers::CONTROL) => self.move_sel(page / 2),
            KeyCode::Char('u') if k.modifiers.contains(KeyModifiers::CONTROL) => self.move_sel(-page / 2),
            KeyCode::Home | KeyCode::Char('g') => self.jump_edge(false),
            KeyCode::End | KeyCode::Char('G') => self.jump_edge(true),
            KeyCode::Char('J') => {
                self.src_scroll += 3;
                self.follow = false;
            }
            KeyCode::Char('K') => {
                self.src_scroll = self.src_scroll.saturating_sub(3);
                self.follow = false;
            }
            KeyCode::Char('s') => self.show_src = !self.show_src,
            KeyCode::Char('t') => {
                let l = !light();
                LIGHT.store(l, std::sync::atomic::Ordering::Relaxed);
                let name = if l { "light" } else { "dark" };
                if let Some(f) = theme_file() {
                    let _ = std::fs::write(f, name);
                }
                self.flash(format!("{} theme (remembered)", name), DIM());
            }
            KeyCode::Char('r') => {
                let p = self.a.path.clone();
                self.reload(p, "reloaded");
            }
            KeyCode::Char('n') => self.next_file(1),
            KeyCode::Char('p') => self.next_file(-1),
            KeyCode::Char('e') => self.edit(term),
            code if self.view == View::Tree => self.tree_key(code),
            _ => {}
        }
    }

    fn on_mouse(&mut self, kind: MouseEventKind, col: u16, row: u16) {
        let inside = |r: Rect| col >= r.x && col < r.x + r.width && row >= r.y && row < r.y + r.height;
        match kind {
            MouseEventKind::ScrollDown if inside(self.src_area) => {
                self.src_scroll += 3;
                self.follow = false;
            }
            MouseEventKind::ScrollUp if inside(self.src_area) => {
                self.src_scroll = self.src_scroll.saturating_sub(3);
                self.follow = false;
            }
            MouseEventKind::ScrollDown => self.move_sel(3),
            MouseEventKind::ScrollUp => self.move_sel(-3),
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some(&(_, _, v)) = self.tab_hits.iter().find(|(x0, x1, _)| row == 1 && col >= *x0 && col < *x1) {
                    self.set_view(v);
                    return;
                }
                if inside(self.list_area) {
                    let r = (row - self.list_area.y) as usize;
                    if let Some(Some(i)) = self.list_rows.get(r) {
                        let (_, items) = self.items(self.view);
                        if items.get(*i).map(|x| x.selectable).unwrap_or(false) {
                            let vi = self.view.idx();
                            let was = self.lists[vi].sel == *i;
                            self.lists[vi].sel = *i;
                            self.follow = true;
                            if was && self.view == View::Tree {
                                self.tree_key(KeyCode::Enter);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn edit(&mut self, term: &mut DefaultTerminal) {
        let editor = std::env::var("VISUAL").or_else(|_| std::env::var("EDITOR")).unwrap_or_else(|_| if cfg!(windows) { "notepad".into() } else { "nano".into() });
        let line = self.current_sel().map(|s| s.l1).unwrap_or(1);
        let _ = execute!(stdout(), DisableMouseCapture);
        ratatui::restore();
        let mut cmd = std::process::Command::new(&editor);
        let base = Path::new(&editor).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        if matches!(base.as_str(), "vi" | "vim" | "nvim" | "nano" | "micro" | "hx" | "kak" | "emacs") {
            cmd.arg(format!("+{}", line));
        }
        let res = cmd.arg(&self.a.path).status();
        *term = ratatui::init();
        let _ = execute!(stdout(), EnableMouseCapture);
        let _ = term.clear();
        match res {
            Ok(_) => {
                let p = self.a.path.clone();
                self.reload(p, "recompiled");
            }
            Err(e) => self.flash(format!("could not start '{}': {} (set $EDITOR)", editor, e), LEX()),
        }
    }

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        self.width = area.width as usize;
        let [top, tabs, gap, body, foot] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(3),
            Constraint::Length(1),
        ])
        .areas(area);
        let _ = gap;
        self.draw_top(f, top);
        self.draw_tabs(f, tabs);
        let body = body.inner(Margin { horizontal: 1, vertical: 0 });
        let show_src = self.show_src && body.width >= 70;
        if show_src {
            let [left, _, right] = Layout::horizontal([Constraint::Percentage(44), Constraint::Length(1), Constraint::Fill(1)]).areas(body);
            self.draw_source(f, left);
            self.draw_view(f, right);
        } else {
            self.src_area = Rect::default();
            self.draw_view(f, body);
        }
        self.draw_footer(f, foot);
        if self.help {
            self.draw_help(f, area);
        }
    }

    fn draw_top(&self, f: &mut Frame, r: Rect) {
        let n = self.a.errors();
        let left = Line::from(vec![
            s(" ◆ ", bold(ACCENT())),
            s("Kalaam", bold(FG())),
            s("  SmartLang", st(DIM())),
            s("  · mehfil-e-compiler", st(DIM())),
            s("   ", st(FG())),
            s(self.a.path.display().to_string(), st(FAINT())),
        ]);
        let verdict = if n == 0 {
            vec![s("● ", st(OK())), s("compiled", bold(FG())), s(format!("  {:.1} ms ", self.a.ms), st(FAINT()))]
        } else {
            vec![s("● ", st(LEX())), s("failed", bold(FG())), s(format!("  {}  ", plural(n, "error", "errors")), st(DIM())), s(format!("{:.1} ms ", self.a.ms), st(FAINT()))]
        };
        let right = Line::from(verdict).right_aligned();
        f.render_widget(Paragraph::new(left), r);
        f.render_widget(Paragraph::new(right), r);
    }

    fn draw_tabs(&mut self, f: &mut Frame, r: Rect) {
        let a = &self.a;
        let syms: usize = a.scopes.iter().map(|s| s.entries.len()).sum();
        let instrs = a.tac.iter().filter(|i| !matches!(i, Instr::Note(_) | Instr::Label(_))).count();
        let counts = [
            (String::new(), 0usize),
            (a.tokens.len().to_string(), a.lex_errors.len()),
            (a.nodes.len().to_string(), a.syn_errors.len()),
            (syms.to_string(), a.sem_errors.len()),
            (instrs.to_string(), 0),
            (a.diags.len().to_string(), a.diags.len()),
        ];
        let mut spans = vec![s(" ", st(FG()))];
        let mut x = r.x + 1;
        self.tab_hits.clear();
        for (i, v) in VIEWS.iter().enumerate() {
            let on = *v == self.view;
            let (ct, errs) = &counts[i];
            let mut part = vec![
                s(format!(" {} ", i + 1), st(if on { ACCENT() } else { FAINT() })),
                s(v.title().to_string(), if on { bold(FG()).add_modifier(Modifier::UNDERLINED) } else { st(DIM()) }),
            ];
            if *v == View::Diags {
                part.push(s(format!(" {}", ct), if *errs > 0 { bold(LEX()) } else { st(FAINT()) }));
            } else if !ct.is_empty() {
                part.push(s(format!(" {}", ct), st(FAINT())));
                if *errs > 0 {
                    part.push(s(format!(" ✕{}", errs), st(LEX())));
                }
            }
            part.push(s("  ", st(FG())));
            let w: u16 = part.iter().map(|p| p.width() as u16).sum();
            self.tab_hits.push((x, x + w, *v));
            x += w;
            spans.extend(part);
        }
        f.render_widget(Paragraph::new(Line::from(spans)), r);
    }

    fn panel(&self, title: Vec<Span<'static>>, focused: bool) -> Block<'static> {
        let mut t = vec![s(" ", st(FG()))];
        t.extend(title);
        t.push(s(" ", st(FG())));
        Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(st(if focused { FOCUS() } else { RULE() }))
            .title(Line::from(t))
            .padding(Padding::horizontal(1))
    }

    fn draw_source(&mut self, f: &mut Frame, r: Rect) {
        let a = &self.a;
        let block = self.panel(vec![s("source", bold(FG())), s(format!("  {} · {}", a.name(), plural(a.lines.len(), "line", "lines")), st(DIM()))], false);
        let inner = block.inner(r);
        self.src_area = inner;
        f.render_widget(block, r);
        let h = inner.height as usize;
        let sel = self.current_sel();
        if self.follow {
            if let Some(s0) = sel {
                let l = s0.l1.saturating_sub(1);
                if l < self.src_scroll + 2 || l + 3 > self.src_scroll + h {
                    self.src_scroll = l.saturating_sub(h / 3);
                }
            }
        }
        let max_scroll = a.lines.len().saturating_sub(h.min(a.lines.len()));
        self.src_scroll = self.src_scroll.min(max_scroll.max(0));
        let gw = a.lines.len().to_string().len().max(2);
        let mut out = Vec::new();
        for ln in self.src_scroll + 1..=(self.src_scroll + h).min(a.lines.len()) {
            out.push(self.source_line(ln, gw, sel));
        }
        f.render_widget(Paragraph::new(out), inner);
        if a.lines.len() > h {
            let mut ss = ScrollbarState::new(max_scroll).position(self.src_scroll);
            f.render_stateful_widget(
                Scrollbar::new(ScrollbarOrientation::VerticalRight).begin_symbol(None).end_symbol(None).track_symbol(Some("│")).thumb_symbol("┃").track_style(st(RULE())).thumb_style(st(DIM())),
                r.inner(Margin { horizontal: 0, vertical: 1 }),
                &mut ss,
            );
        }
    }

    fn source_line(&self, ln: usize, gw: usize, sel: Option<Sel>) -> Line<'static> {
        let a = &self.a;
        let text = &a.lines[ln - 1];
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        let mut cls: Vec<Style> = vec![st(FG()); n];
        let mut tokmark = vec![false; n];
        if let Some(ts) = a.by_line.get(&ln) {
            for &i in ts {
                let t = &a.tokens[i];
                let cat = t.get_category();
                let style = match cat {
                    TokCategory::Keyword if matches!(t.text.as_str(), "adad" | "kasr" | "harf" | "haqeeqat") => st(C_TYPE()),
                    TokCategory::Keyword => bold(C_KW()),
                    TokCategory::Literal if t.text == "haq" || t.text == "batil" => bold(C_LIT()),
                    c => st(cat_color(c)),
                };
                for k in 0..t.text.chars().count() {
                    let p = t.loc.col - 1 + k;
                    if p < n {
                        cls[p] = style;
                        tokmark[p] = true;
                    }
                }
            }
        }
        if let Some(p) = (0..n.saturating_sub(1)).find(|&p| !tokmark[p] && chars[p] == '/' && chars[p + 1] == '/') {
            for c in cls.iter_mut().skip(p) {
                *c = st(C_CMT()).add_modifier(Modifier::ITALIC);
            }
        }
        for d in a.diags.iter().filter(|d| d.line == ln && !d.whole) {
            for k in 0..d.len {
                let p = d.col - 1 + k;
                if p < n {
                    cls[p] = cls[p].underline_color(d.phase.color()).add_modifier(Modifier::UNDERLINED);
                }
            }
        }
        let in_sel = sel.map(|s0| ln >= s0.l1 && ln <= s0.l2).unwrap_or(false);
        if let Some(s0) = sel {
            for (p, c) in cls.iter_mut().enumerate() {
                if s0.contains(ln, p + 1) {
                    *c = c.bg(RANGEBG());
                }
            }
        }
        let phase = a.line_phase.get(&ln).copied();
        let mut spans = vec![
            s(if phase.is_some() { "▌" } else { " " }, st(phase.map(|p| p.color()).unwrap_or(FG()))),
            s(
                format!("{:>gw$} ", ln, gw = gw),
                if phase.is_some() { bold(phase.unwrap().color()) } else if in_sel { st(ACCENT()) } else { st(FAINT()) },
            ),
            s(" ", st(FG())),
        ];
        let mut run = String::new();
        let mut cur: Option<Style> = None;
        for (p, ch) in chars.iter().enumerate() {
            if Some(cls[p]) != cur {
                if let Some(c) = cur {
                    spans.push(Span::styled(std::mem::take(&mut run), c));
                }
                cur = Some(cls[p]);
            }
            run.push(*ch);
        }
        if let Some(c) = cur {
            spans.push(Span::styled(run, c));
        }
        Line::from(spans)
    }

    fn draw_view(&mut self, f: &mut Frame, r: Rect) {
        let v = self.view;
        let (title, sub) = self.view_heading();
        let block = self.panel(vec![s(title, bold(FG())), s(sub, st(DIM()))], true);
        let inner = block.inner(r);
        f.render_widget(block, r);
        self.width = inner.width as usize;
        if v == View::Overview {
            self.list_area = Rect::default();
            self.draw_overview(f, inner);
            return;
        }
        let (head, items) = self.items(v);
        let [ha, la] = Layout::vertical([Constraint::Length(if head.is_empty() { 0 } else { head.len() as u16 + 1 }), Constraint::Fill(1)]).areas(inner);
        if !head.is_empty() {
            let mut hl: Vec<Line> = head.into_iter().map(|l| {
                let mut sp = vec![s("  ", st(FG()))];
                sp.extend(l.spans);
                Line::from(sp)
            }).collect();
            hl.push(Line::from(s(format!("  {}", "─".repeat(inner.width.saturating_sub(2) as usize)), st(RULE()))));
            f.render_widget(Paragraph::new(hl), ha);
        }
        self.list_area = la;
        if items.is_empty() {
            let msg = match v {
                View::Diags => vec![
                    Line::from(""),
                    Line::from(vec![s("  ✓ ", bold(OK())), s("No problems found.", bold(FG()))]),
                    Line::from(s("    The lexer, parser and semantic checker have nothing to report.", st(DIM()))),
                ],
                _ => vec![Line::from(s("  nothing to show", st(FAINT())))],
            };
            f.render_widget(Paragraph::new(msg), la);
            self.list_rows.clear();
            return;
        }
        let vi = v.idx();
        let sel = self.lists[vi].sel.min(items.len() - 1);
        let h = la.height as usize;
        let mut starts = Vec::with_capacity(items.len());
        let mut total = 0;
        for it in &items {
            starts.push(total);
            total += it.lines.len();
        }
        let (s0, e0) = (starts[sel], starts[sel] + items[sel].lines.len());

        let margin = if e0 - s0 == 1 { 3.min(h / 4) } else { 0 };
        let mut off = self.lists[vi].offset;
        if s0 < off + margin {
            off = s0.saturating_sub(margin);
        }
        if e0 + margin > off + h {
            off = if e0 - s0 > h { s0 } else { e0 + margin - h };
        }
        off = off.min(total.saturating_sub(h));
        self.lists[vi].offset = off;
        let wdt = la.width as usize;
        let mut out = Vec::new();
        self.list_rows = vec![None; h];
        let mut row = 0;
        'outer: for (ii, it) in items.iter().enumerate() {
            for (li, line) in it.lines.iter().enumerate() {
                let g = starts[ii] + li;
                if g < off {
                    continue;
                }
                if row >= h {
                    break 'outer;
                }
                self.list_rows[row] = Some(ii);
                let is_sel = ii == sel;
                let mut sp = vec![s(if is_sel { "▌ " } else { "  " }, st(ACCENT()))];
                if is_sel {
                    for x in line.spans.iter() {
                        let mut x = x.clone();
                        x.style = x.style.bg(SELBG());
                        sp.push(x);
                    }
                    let used: usize = sp.iter().map(|x| x.width()).sum();
                    if used < wdt {
                        sp.push(Span::styled(" ".repeat(wdt - used), Style::new().bg(SELBG())));
                    }
                } else {
                    sp.extend(line.spans.iter().cloned());
                }
                out.push(Line::from(sp));
                row += 1;
            }
        }
        f.render_widget(Paragraph::new(out), la);
        if total > h {
            let mut ss = ScrollbarState::new(total.saturating_sub(h)).position(off);
            f.render_stateful_widget(
                Scrollbar::new(ScrollbarOrientation::VerticalRight).begin_symbol(None).end_symbol(None).track_symbol(Some("│")).thumb_symbol("┃").track_style(st(RULE())).thumb_style(st(DIM())),
                Rect { x: r.x, y: la.y, width: r.width, height: la.height },
                &mut ss,
            );
        }
    }

    fn view_heading(&self) -> (String, String) {
        let a = &self.a;
        match self.view {
            View::Overview => ("overview".into(), format!("  four phases of {}", a.name())),
            View::Tokens => ("tokens".into(), format!("  phase 1 · lexical analysis · {}", plural(a.tokens.len(), "token", "tokens"))),
            View::Tree => ("parse tree".into(), format!("  phase 2 · syntax analysis · {}", plural(a.nodes.len(), "node", "nodes"))),
            View::Symbols => ("symbol tables".into(), format!("  phase 3 · semantic analysis · {}", plural(a.scopes.len(), "scope", "scopes"))),
            View::Tac => ("three-address code".into(), "  phase 4 · intermediate code".into()),
            View::Diags => ("diagnostics".into(), format!("  {}", if a.diags.is_empty() { "clean".into() } else { plural(a.diags.len(), "problem", "problems") })),
        }
    }

    fn draw_overview(&self, f: &mut Frame, r: Rect) {
        let a = &self.a;
        let syms: usize = a.scopes.iter().map(|s| s.entries.len()).sum();
        let instrs = a.tac.iter().filter(|i| !matches!(i, Instr::Note(_) | Instr::Label(_))).count();
        let n = a.errors();
        let narrow = r.width < 72;
        let [_, stages, _, bottom, verdict] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(if narrow { 10 } else { 5 }),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(2),
        ])
        .areas(r);

        let stage_data: [(&str, &str, usize, &str, usize, Color); 4] = [
            ("01", "Lexer", a.tokens.len(), "tokens", a.lex_errors.len(), LEX()),
            ("02", "Parser", a.nodes.len(), "nodes", a.syn_errors.len(), SYN()),
            ("03", "Checker", syms, "symbols", a.sem_errors.len(), SEM()),
            ("04", "Codegen", instrs, "instrs", 0, SYN()),
        ];

        let cols: Vec<Rect> = if narrow {
            let [r1, r2] = Layout::vertical([Constraint::Length(5), Constraint::Length(5)]).areas(stages);
            let row = |r: Rect| Layout::horizontal([Constraint::Fill(1), Constraint::Length(3), Constraint::Fill(1)]).split(r);
            let (a, b) = (row(r1), row(r2));
            vec![a[0], a[1], a[2], Rect { height: 0, ..a[1] }, b[0], b[1], b[2]]
        } else {
            Layout::horizontal([
                Constraint::Fill(1),
                Constraint::Length(3),
                Constraint::Fill(1),
                Constraint::Length(3),
                Constraint::Fill(1),
                Constraint::Length(3),
                Constraint::Fill(1),
            ])
            .split(stages)
            .to_vec()
        };
        for (i, (no, name, count, unit, errs, pc)) in stage_data.iter().enumerate() {
            let rect = cols[i * 2];
            let bad = *errs > 0;
            let tac_partial = i == 3 && n > 0;
            let border = if bad { *pc } else { RULE() };
            let b = Block::bordered().border_type(BorderType::Rounded).border_style(st(border)).padding(Padding::horizontal(1));
            let status = if bad {
                Line::from(vec![s("✕ ", bold(*pc)), s(plural(*errs, "error", "errors"), st(*pc))])
            } else if tac_partial {
                Line::from(vec![s("~ ", st(SYN())), s("best effort", st(SYN()))])
            } else {
                Line::from(vec![s("✓ ", st(OK())), s("clean", st(DIM()))])
            };
            let p = Paragraph::new(vec![
                Line::from(vec![s(format!("{} ", no), st(FAINT())), s(name.to_string(), bold(FG()))]),
                Line::from(vec![s(count.to_string(), bold(ACCENT())), s(format!(" {}", unit), st(DIM()))]),
                status,
            ])
            .block(b);
            f.render_widget(p, rect);
            if i < 3 && cols[i * 2 + 1].height > 0 {
                let ar = cols[i * 2 + 1];
                f.render_widget(Paragraph::new(vec![Line::from(""), Line::from(""), Line::from(s("─▶", st(FAINT()))).centered()]), ar);
            }
        }

        let [left, _, right] = Layout::horizontal([Constraint::Percentage(42), Constraint::Length(3), Constraint::Fill(1)]).areas(bottom);
        let lw = left.width as usize;
        let mut ll = vec![section("Token categories", "", lw), Line::from("")];
        let cats = [TokCategory::Keyword, TokCategory::Identifier, TokCategory::Operator, TokCategory::Literal, TokCategory::Delimiter];
        let counts: Vec<usize> = cats.iter().map(|c| a.tokens.iter().filter(|t| t.get_category() == *c).count()).collect();
        let maxc = *counts.iter().max().unwrap_or(&1).max(&1);
        let barw = lw.saturating_sub(18).max(4);
        for (c, k) in cats.iter().zip(counts.iter()) {
            let filled = (k * barw + maxc - 1) / maxc;
            ll.push(Line::from(vec![
                s(pad(&c.to_string(), 11), st(DIM())),
                s(rpad(&k.to_string(), 4), bold(FG())),
                s("  ", st(FG())),
                s("━".repeat(filled), st(cat_color(*c))),
                s("━".repeat(barw - filled.min(barw)), st(RULE())),
            ]));
        }
        ll.push(Line::from(""));
        ll.push(section("Diagnostics", "", lw));
        ll.push(Line::from(""));
        let ph = [(Phase::Lex, a.lex_errors.len()), (Phase::Syn, a.syn_errors.len()), (Phase::Sem, a.sem_errors.len())];
        let maxe = ph.iter().map(|x| x.1).max().unwrap_or(0).max(1);
        for (p, k) in ph {
            let filled = (k * barw + maxe - 1) / maxe;
            ll.push(Line::from(vec![
                s(pad(p.name(), 11), st(DIM())),
                s(rpad(&k.to_string(), 4), if k > 0 { bold(p.color()) } else { st(FAINT()) }),
                s("  ", st(FG())),
                s("━".repeat(filled), st(p.color())),
                s("━".repeat(barw - filled.min(barw)), st(RULE())),
            ]));
        }
        f.render_widget(Paragraph::new(ll), left);

        let rw = right.width as usize;
        let mut rl = vec![section("Kalaam", "", rw), Line::from("")];
        if let Some(g) = a.scopes.first() {
            let funcs: Vec<_> = g.entries.values().filter(|e| e.kind == SymKind::Func).collect();
            let nw = funcs.iter().map(|e| e.name.len()).max().unwrap_or(4).clamp(4, 24);
            rl.push(Line::from(s(format!("{}  {}  {}", pad("name", nw), rpad("tac", 4), "signature"), st(FAINT()))));
            let mut funcs = funcs;
            funcs.sort_by_key(|e| e.line);
            for e in funcs {
                let mut count = 0;
                let mut inside = false;
                for i in &a.tac {
                    match i {
                        Instr::FnStart(nm) if *nm == e.name => inside = true,
                        Instr::FnEnd(nm) if *nm == e.name => inside = false,
                        Instr::Note(_) | Instr::Label(_) => {}
                        _ if inside => count += 1,
                        _ => {}
                    }
                }
                let args = e.arg_types.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(", ");
                rl.push(Line::from(vec![
                    s(pad(&e.name, nw), bold(FG())),
                    s("  ", st(FG())),
                    s(rpad(&count.to_string(), 4), st(DIM())),
                    s("  (", st(FAINT())),
                    s(args, st(C_TYPE())),
                    s(") → ", st(FAINT())),
                    s(e.dtype.to_string(), st(C_TYPE())),
                ]));
            }
            let globals = g.entries.values().filter(|e| e.kind != SymKind::Func).count();
            rl.push(Line::from(""));
            rl.push(Line::from(vec![
                s(format!("{} ", globals), bold(FG())),
                s("globals   ", st(DIM())),
                s(format!("{} ", a.scopes.len()), bold(FG())),
                s("scopes   ", st(DIM())),
                s(format!("{} ", a.lines.len()), bold(FG())),
                s("lines", st(DIM())),
            ]));
        }
        f.render_widget(Paragraph::new(rl), right);

        let v = if n == 0 {
            Line::from(vec![s("✓ ", bold(OK())), s("Compilation succeeded", bold(FG())), s(" with no errors", st(DIM()))])
        } else {
            Line::from(vec![
                s("✕ ", bold(LEX())),
                s("Compilation failed", bold(FG())),
                s(format!(" with {}", plural(n, "error", "errors")), st(DIM())),
                s("   press ", st(FAINT())),
                s("6", bold(ACCENT())),
                s(" to see them", st(FAINT())),
            ])
        };
        f.render_widget(Paragraph::new(vec![Line::from(s("─".repeat(r.width as usize), st(RULE()))), v]), verdict);
    }

    fn draw_footer(&self, f: &mut Frame, r: Rect) {
        let key = |k: &str, d: &str| vec![s(format!(" {}", k), st(ACCENT())), s(format!(" {} ", d), st(DIM()))];
        let mut sp = vec![s(" ", st(FG()))];
        let hints: Vec<(&str, &str)> = match self.view {
            View::Tree => vec![("↑↓", "move"), ("←→", "fold"), ("⏎", "toggle"), ("E/C", "all"), ("tab", "view"), ("e", "edit"), ("n", "next file"), ("?", "help"), ("q", "quit")],
            _ => vec![("↑↓", "move"), ("1-6", "view"), ("J/K", "scroll source"), ("e", "edit"), ("n", "next file"), ("t", "theme"), ("?", "help"), ("q", "quit")],
        };
        let msg = match &self.msg {
            Some((m, t, c)) if t.elapsed() < Duration::from_secs(4) => Line::from(vec![s(m.clone(), st(*c)), s(" ", st(FG()))]),
            _ => Line::from(vec![s("watching for changes ", st(FAINT()))]),
        };
        let room = (r.width as usize).saturating_sub(msg.width() + 2);
        for (k, d) in hints {
            let part = key(k, d);
            let w: usize = sp.iter().chain(part.iter()).map(|x| x.width()).sum();
            if w > room {
                break;
            }
            sp.extend(part);
        }
        f.render_widget(Paragraph::new(Line::from(sp)), r);
        f.render_widget(Paragraph::new(msg.right_aligned()), r);
    }

    fn draw_help(&self, f: &mut Frame, area: Rect) {
        let w = 76.min(area.width.saturating_sub(4));
        let h = 25.min(area.height.saturating_sub(2));
        let r = Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h };
        f.render_widget(Clear, r);
        let row = |k: &str, d: &str| Line::from(vec![s(pad(k, 14), st(ACCENT())), s(d.to_string(), st(FG()))]);
        let lines = vec![
            Line::from(s("Navigation", bold(FG()))),
            row("1 … 6", "overview, tokens, tree, symbols, TAC, diagnostics"),
            row("tab  [ ]", "next / previous view"),
            row("↑ ↓  j k", "move the cursor; the source follows"),
            row("PgUp PgDn", "move a page"),
            row("g G", "first / last"),
            row("J K, wheel", "scroll the source on its own"),
            row("click", "select a row or switch tab"),
            Line::from(""),
            Line::from(s("Parse tree", bold(FG()))),
            row("⏎ space", "open or close a node"),
            row("← →  h l", "close / open, go to parent / child"),
            row("E C", "expand everything / collapse to top"),
            Line::from(""),
            Line::from(s("Files", bold(FG()))),
            row("e", "edit in $EDITOR, recompile on exit"),
            row("n p", "next / previous .sl file in the folder"),
            row("r", "recompile now (saving the file also does)"),
            row("s", "show or hide the source pane"),
            row("t", "light / dark theme (also --light, --dark)"),
            row("q esc", "quit"),
        ];
        let b = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(st(DIM()))
            .title(Line::from(vec![s(" keys ", bold(FG()))]))
            .padding(Padding::new(2, 2, 1, 0));
        f.render_widget(Paragraph::new(lines).block(b), r);
    }
}

fn count_desc(nodes: &[TNode], id: usize) -> usize {
    nodes[id].kids.iter().map(|&k| 1 + count_desc(nodes, k)).sum()
}

fn theme_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".kalaam-tui-theme"))
}

fn pick_theme(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--light") {
        return true;
    }
    if args.iter().any(|a| a == "--dark") {
        return false;
    }
    if let Ok(t) = std::env::var("KALAAM_THEME") {
        return t.eq_ignore_ascii_case("light");
    }
    if let Some(t) = theme_file().and_then(|f| std::fs::read_to_string(f).ok()) {
        return t.trim() == "light";
    }
    if let Ok(c) = std::env::var("COLORFGBG") {
        if let Some(bg) = c.rsplit(';').next().and_then(|b| b.parse::<u8>().ok()) {
            return bg == 7 || bg == 15;
        }
    }
    false
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    LIGHT.store(pick_theme(&args), std::sync::atomic::Ordering::Relaxed);
    let path = match args.iter().find(|a| !a.starts_with("--")) {
        Some(p) => PathBuf::from(p),
        None => {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            ["../samples/valid.sl", "../kalaam/samples/valid.sl"]
                .iter()
                .map(|rel| dir.join(rel))
                .find(|p| p.exists())
                .unwrap_or_else(|| PathBuf::from("samples/valid.sl"))
        }
    };
    let analysis = match Analysis::load(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("kalaam-tui: {}", e);
            eprintln!("usage: kalaam-tui [--light | --dark] <file.sl>");
            std::process::exit(1);
        }
    };
    let mut app = App::new(analysis);
    let mut term = ratatui::init();
    let _ = execute!(stdout(), EnableMouseCapture);
    let res = run(&mut app, &mut term);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
    if let Err(e) = res {
        eprintln!("kalaam-tui: {}", e);
    }
}

fn run(app: &mut App, term: &mut DefaultTerminal) -> std::io::Result<()> {
    app.fix_sel();
    let mut last_watch = Instant::now();
    while !app.quit {
        term.draw(|f| app.draw(f))?;
        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(k) => app.on_key(k, term),
                Event::Mouse(m) => app.on_mouse(m.kind, m.column, m.row),
                _ => {}
            }
        }
        if last_watch.elapsed() > Duration::from_millis(400) {
            app.check_watch();
            last_watch = Instant::now();
        }
    }
    Ok(())
}
