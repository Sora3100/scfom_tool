//! C source text.

use crate::ast::*;
use crate::charset::Charset;
use crate::isa::calc;
use std::fmt::Write;

pub struct Printer<'a> { pub types: &'a Types, pub out: String, indent: usize, /// How text is stored.
    pub charset: Charset, /// 2.01: braces have code of their own
    pub v2: bool }

const WIDTH: usize = 130;

/// Best place to split a line that is longer than `room`: outside of as many parentheses as possible, as late as possible.
fn split(s: &str, room: usize) -> Option<usize> {
    if s.chars().count() <= room { return None }
    let b = s.as_bytes();
    let (mut depth, mut i, mut seen) = (0, 0, 0);
    let mut best: Option<(i32, usize)> = None;
    while i < b.len() && seen < room {
        match b[i] {
            b'"' => { i += 1; seen += 1; while i < b.len() && b[i] != b'"' { if b[i] == b'\\' { i += 1; seen += 1 } if b[i] & 0xc0 != 0x80 { seen += 1 } i += 1 } }
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            _ => {}
        }
        // behind a comma, in front of && and ||
        let at = if b[i] == b',' { i + 1 } else if s.is_char_boundary(i) && (s[i..].starts_with("&& ") || s[i..].starts_with("|| ")) { i } else { 0 };
        if at > 0 && at < b.len() && seen < room && (at > room / 3 || best.is_none()) && best.is_none_or(|x| depth <= x.0 || x.1 <= room / 3) { best = Some((depth, at)) }
        if b[i] & 0xc0 != 0x80 { seen += 1 }
        i += 1;
    }
    best.map(|x| x.1).filter(|n| s[*n..].trim().len() > 3)
}

/// Operator text and binding strength of a `calc` operation.
pub fn binary(op: u8) -> (&'static str, u8) {
    match op {
        2 => ("*", 12), 3 => ("/", 12), 4 => ("%", 12),
        0 => ("+", 11), 1 => ("-", 11),
        8 => (">>>", 10), 9 => ("<<<", 10), 10 => (">>", 10), 11 => ("<<", 10),
        21 => (">", 9), 22 => ("<", 9), 19 => (">=", 9), 20 => ("<=", 9),
        17 => ("==", 8), 18 => ("!=", 8),
        5 => ("&", 7), 7 => ("^", 6), 6 => ("|", 5),
        _ => ("?", 0),
    }
}

impl<'a> Printer<'a> {
    pub fn new(types: &'a Types) -> Self { Printer { types, out: String::new(), indent: 0, charset: Charset::Utf8, v2: false } }

    /// `int *x[3]`: type around a name.
    pub fn typed(&self, t: &Ty, name: &str) -> String {
        match t {
            Ty::Void => self.named("void", name),
            Ty::Int(n, s) => self.named(match (n, s) {
                (1, true) => "char", (1, false) => "u8", (2, true) => "short", (2, false) => "u16",
                (4, true) => "int", (4, false) => "u32", (_, true) => "s64", _ => "u64",
            }, name),
            Ty::Float => self.named("float", name),
            Ty::Struct(s) => self.named(&self.types.structs[*s].name, name),
            Ty::Ptr(t) => match &**t {
                Ty::Array(..) | Ty::Func(_) | Ty::Host(_) => self.typed(t, &format!("({}*{name})", if matches!(**t, Ty::Host(_)) { "host " } else { "" })),
                t => self.typed(t, &format!("*{name}")),
            },
            Ty::Array(t, n) => self.typed(t, &if *n == 0 { format!("{name}[]") } else { format!("{name}[{n}]") }),
            Ty::Func(t) | Ty::Host(t) => self.typed(t, &format!("{name}()")),
        }
    }

    fn named(&self, t: &str, name: &str) -> String { if name.is_empty() { t.into() } else { format!("{t} {name}") } }

    pub fn line(&mut self, s: &str) {
        let mut rest = s;
        let mut more = 0;
        // long lines go on in the next one
        loop {
            for _ in 0..self.indent + more { self.out.push('\t') }
            let Some(n) = (if s.starts_with('#') { None } else { split(rest, WIDTH.saturating_sub((self.indent + more) * 4).max(40)) }) else { break };
            self.out.push_str(rest[..n].trim_end());
            self.out.push('\n');
            rest = rest[n..].trim_start();
            more = 2;
        }
        self.out.push_str(rest);
        self.out.push('\n');
    }

    /// What `f` prints, by itself.
    pub fn apart(&mut self, f: impl FnOnce(&mut Self)) -> String {
        let before = std::mem::take(&mut self.out);
        f(self);
        std::mem::replace(&mut self.out, before)
    }

    pub fn quote(&self, b: &[u8]) -> String { quote(b, self.charset) }

    /// Global variable; lists of lists get a line for each part.
    pub fn global(&mut self, v: &Var) {
        if let Some(Init::List(l)) = &v.init && self.list(l).len() > 120 {
            let t = self.typed(v.ty.as_ref().unwrap(), &v.name);
            self.line(&format!("{t} = {{"));
            self.items(l);
            self.line("};");
        } else { let l = self.var(v); self.line(&l) }
    }

    fn items(&mut self, l: &[Init]) {
        self.indent += 1;
        let mut row = String::new();
        for i in l {
            let s = self.init(i);
            if let Init::List(v) = i {
                if !row.is_empty() { let r = std::mem::take(&mut row); self.line(r.trim_end()) }
                if s.len() > 160 { self.line("{"); self.items(v); self.line("},") } else { self.line(&(s + ",")) }
                continue;
            }
            if row.len() + s.len() > 118 { let r = std::mem::take(&mut row); self.line(r.trim_end()) }
            row += &s;
            row += ", ";
        }
        if !row.is_empty() { self.line(row.trim_end()) }
        self.indent -= 1;
    }

    pub fn structure(&mut self, s: &StructDef) {
        self.line(&format!("struct {} {{", s.name));
        self.indent += 1;
        for f in &s.fields { let l = self.typed(&f.ty, &f.name) + ";"; self.line(&l) }
        self.indent -= 1;
        self.line("};");
    }

    pub fn header(&self, f: &Func) -> String {
        let p = f.params.iter().map(|(n, t)| self.typed(t, n)).collect::<Vec<_>>().join(", ");
        self.typed(&f.ret, &format!("{}({})", f.name, if p.is_empty() { "void" } else { &p }))
    }

    pub fn function(&mut self, f: &Func) {
        let h = self.header(f);
        let start = self.out.len();
        self.line(&format!("{h} {{"));
        let body = self.out.len();
        self.stmts(&f.body);
        // a function that only calls another one takes one line
        let call = match &f.body[..] { [Stmt::Expr(e) | Stmt::Return(Some(e))] => { let mut e = e; while let E::Cast(_, x) = e { e = x } matches!(e, E::Call(..)) } _ => false };
        let text = self.out[body..].trim();
        if call && !text.contains(['\n', '#']) && h.chars().count() + text.chars().count() + 6 <= WIDTH {
            let l = format!("{h} {{ {text} }}\n");
            self.out.truncate(start);
            self.out.push_str(&l);
            return;
        }
        self.line("}");
    }

    /// The text of the next function: those of one line stay together.
    pub fn next(&mut self, t: &str) {
        let one = |l: &str| l.ends_with(" }") && !l.starts_with(['\t', '}']);
        if !(one(t.trim_end()) && !t.trim_end().contains('\n') && self.out.lines().next_back().is_some_and(one)) { self.line("") }
        self.out.push_str(t);
    }

    fn stmts(&mut self, v: &[Stmt]) {
        self.indent += 1;
        let mut i = 0;
        let mut from = self.out.len();
        while i < v.len() {
            // space behind blocks
            let block = self.out[from..].trim_end().ends_with('}') && self.out[from..].trim_end().contains('\n');
            if i > 0 && block && !matches!(v[i], Stmt::Case(..) | Stmt::Default | Stmt::Break | Stmt::Label(_)) { self.out.push('\n') }
            from = self.out.len();
            // the assignment in front of a loop belongs to it
            if let (Stmt::Expr(e @ (E::Assign(..) | E::Comma(_))), Some(Stmt::For { init: None, cond, inc, body })) = (&v[i], v.get(i + 1)) {
                let init = self.expr(e);
                self.for_loop(&init, cond, inc, body);
                i += 2;
                continue;
            }
            // 2.01: a variable of the loop belongs to the block around it
            if let (true, Stmt::Decl(d @ Var { init: Some(_), .. }), Some(Stmt::For { init: None, cond, inc, body })) = (self.v2, &v[i], v.get(i + 1))
                && [cond, inc].into_iter().flatten().any(|e| self.expr(e).split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| *w == *d.name)) {
                let init = self.var(d);
                self.for_loop(init.trim_end_matches(';'), cond, inc, body);
                i += 2;
                continue;
            }
            self.stmt(&v[i]);
            i += 1;
        }
        self.indent -= 1;
    }

    fn for_loop(&mut self, init: &str, cond: &Option<E>, inc: &Option<E>, body: &[Stmt]) {
        let part = |e: &Option<E>| e.as_ref().map(|e| format!(" {}", self.expr(e))).unwrap_or_default();
        let l = format!("for ({init};{};{})", part(cond), part(inc));
        if self.open(&l, body) { self.line("}") }
    }

    /// `head` and the statements that belong to it; tells if there is a brace to close.
    fn open(&mut self, head: &str, body: &[Stmt]) -> bool {
        let body = match body {
            [Stmt::Block(b)] if self.v2 => b,
            b if self.v2 => {
                self.line(head);
                if b.is_empty() { self.indent += 1; self.line(";"); self.indent -= 1 }
                self.stmts(b);
                return false;
            }
            b => b,
        };
        self.line(&format!("{head} {{"));
        self.stmts(body);
        true
    }

    fn init(&self, i: &Init) -> String {
        match i {
            Init::Expr(e) => self.prec(e, 1),
            Init::Skip => "_".into(),
            Init::Named(n, i) => format!(".{n} = {}", self.init(i)),
            Init::List(v) => self.list(v),
        }
    }
    fn list(&self, v: &[Init]) -> String { format!("{{{}}}", v.iter().map(|i| match i {
        // a list of numbers with a float in it
        Init::Expr(E::Int(v, false, false)) if let Some(f) = hidden(*v) => format!("{} /* {f} */", self.init(i)),
        i => self.init(i),
    }).collect::<Vec<_>>().join(", ")) }

    pub fn var(&self, v: &Var) -> String {
        let t = match &v.ty { Some(t) => self.typed(t, &v.name), None => format!("auto {}", v.name) };
        let t = if v.register { format!("register {t}") } else { t };
        match &v.init { Some(i) => format!("{t} = {};", self.init(i)), None => t + ";" }
    }

    fn stmt(&mut self, s: &Stmt) {
        let l = match s {
            Stmt::Decl(v) => self.var(v),
            Stmt::Block(v) => {
                if let [d @ Stmt::Decl(Var { init: Some(_), .. }), Stmt::For { init: None, cond, inc, body }] = &v[..] && !self.v2 {
                    let Stmt::Decl(d) = d else { unreachable!() };
                    let init = self.var(d);
                    return self.for_loop(init.trim_end_matches(';'), cond, inc, body);
                }
                self.line("{");
                self.stmts(v);
                "}".into()
            }
            Stmt::Expr(e) => self.expr(e) + ";",
            Stmt::Return(None) => "return;".into(),
            Stmt::Return(Some(e)) => format!("return {};", self.expr(e)),
            Stmt::If(arms, els) => {
                let mut brace = false;
                for (i, (c, b)) in arms.iter().enumerate() {
                    let l = format!("{}{}if ({})", if brace { "} " } else { "" }, if i > 0 { "else " } else { "" }, self.expr(c));
                    brace = self.open(&l, b);
                }
                if let Some(b) = els { brace = self.open(if brace { "} else" } else { "else" }, b) }
                if !brace { return }
                "}".into()
            }
            Stmt::While(c, b) => { let l = format!("while ({})", self.expr(c)); if !self.open(&l, b) { return } "}".into() }
            Stmt::For { init: _, cond, inc, body } => return self.for_loop("", cond, inc, body),
            Stmt::DoWhile(b, c) => { let brace = self.open("do", b); format!("{}while ({});", if brace { "} " } else { "" }, self.expr(c)) }
            Stmt::Switch(e, b) => {
                let l = format!("switch ({}) {{", self.expr(e));
                self.line(&l);
                self.stmts(b);
                "}".into()
            }
            Stmt::Case(lo, hi) => {
                self.indent -= 1;
                let l = match hi { Some(h) => format!("case {} ... {}:", self.expr(lo), self.expr(h)), None => format!("case {}:", self.expr(lo)) };
                self.line(&l);
                self.indent += 1;
                return;
            }
            Stmt::Default => { self.indent -= 1; self.line("default:"); self.indent += 1; return }
            Stmt::Break => "break;".into(),
            Stmt::Continue => "continue;".into(),
            Stmt::Goto(l) => format!("goto {l};"),
            Stmt::Text(v) => { let l = format!("#resource {}", v.iter().map(|s| quote(s, self.charset)).collect::<Vec<_>>().join(" ")); self.line(&l); return }
            Stmt::Label(l) => { self.indent -= 1; self.line(&format!("{l}:")); self.indent += 1; return }
        };
        self.line(&l);
    }

    pub fn expr(&self, e: &E) -> String { self.prec(e, 0) }

    fn args(&self, v: &[E]) -> String { v.iter().map(|e| self.prec(e, 1)).collect::<Vec<_>>().join(", ") }

    fn prec(&self, e: &E, p: u8) -> String {
        let (s, q) = match e {
            E::Int(v, u, l) => (int(*v, *u, *l), if *v < 0 { 13 } else { 15 }),
            E::Float(b) => (float(*b), if *b >> 31 == 1 { 13 } else { 15 }),
            E::Str(s) => (self.quote(s), 15),
            E::Resource(v) => (format!("resource({})", v.iter().map(|s| self.quote(s)).collect::<Vec<_>>().join(", ")), 15),
            E::Name(n) => (n.to_string(), 15),
            E::Un(op, a) => {
                let o = match *op { calc::NEG => "-", calc::NOT => "!", _ => "~" };
                let a = match **a {
                    // a negated number is not the same as a negative number
                    E::Int(..) | E::Float(_) => format!("({})", self.expr(a)),
                    _ => self.prec(a, 13),
                };
                (if a.starts_with(o) { format!("{o}({a})") } else { format!("{o}{a}") }, 13)
            }
            E::Deref(a) => (format!("*{}", self.prec(a, 13)), 13),
            E::Addr(a) => (format!("&{}", self.prec(a, 13)), 13),
            E::IncDec(post, dec, a) => {
                let o = if *dec { "--" } else { "++" };
                if *post { (format!("{}{o}", self.prec(a, 14)), 14) } else { (format!("{o}{}", self.prec(a, 13)), 13) }
            }
            E::Bin(op, a, b) => {
                let (o, q) = binary(*op);
                (format!("{} {o} {}", self.prec(a, q), self.prec(b, q + 1)), q)
            }
            E::And(v) => (v.iter().enumerate().map(|(i, e)| self.prec(e, if i == 0 && v.len() == 2 && matches!(e, E::And(w) if w.len() == 2) { 4 } else { 5 })).collect::<Vec<_>>().join(" && "), 4),
            E::Or(v) => (v.iter().enumerate().map(|(i, e)| self.prec(e, if i == 0 && v.len() == 2 && matches!(e, E::Or(w) if w.len() == 2) { 3 } else { 4 })).collect::<Vec<_>>().join(" || "), 3),
            E::Assign(op, a, b) => (format!("{} {} {}", self.prec(a, 13), calc::NAMES[*op as usize], self.prec(b, 1)), 1),
            E::AssignList(a, v) => (format!("{} := {}", self.prec(a, 13), self.list(v)), 1),
            E::Cond(c, a, b) => (format!("{} ? {} : {}", self.prec(c, 3), self.prec(a, 1), self.prec(b, 2)), 2),
            E::Comma(v) => (self.args(v), 0),
            E::SizeOf(a) => (format!("sizeof({})", self.expr(a)), 15),
            E::Call(f, v) => (format!("{}({})", self.prec(f, 14), self.args(v)), 14),
            E::Cast(t, a) => (format!("({}){}", self.typed(t, ""), self.prec(a, 13)), 13),
            E::Index(a, i) => (format!("{}[{}]", self.prec(a, 14), self.expr(i)), 14),
            E::Member(a, n) => (format!("{}.{n}", self.prec(a, 14)), 14),
            E::Arrow(a, n) => (format!("{}->{n}", self.prec(a, 14)), 14),
            E::Compound(t, v) => (format!("({}){}", self.typed(t, ""), self.list(v)), 14),
        };
        if q < p { format!("({s})") } else { s }
    }
}

fn int(v: i64, u: bool, l: bool) -> String {
    let hex = !(-100_000..100_000).contains(&v) && v % 1000 != 0 || l;
    let s = if hex && (v >= 0 || !l) { format!("0x{:x}", if l { v as u64 } else { v as u32 as u64 }) } else { v.to_string() };
    s + if u { "u" } else { "" } + if l { "ll" } else { "" }
}

/// The float a number stands for, if it is one without doubt.
fn hidden(v: i64) -> Option<String> {
    let f = f32::from_bits(v as u32);
    if !(-0x8000_0000..=0xffff_ffff).contains(&v) || (v as u32).count_ones() < 2 || !(1e-3..1e6).contains(&f.abs()) { return None }
    let s = float(v as u32);
    (s.len() <= 9).then_some(s)
}

pub fn float(b: u32) -> String {
    let f = f32::from_bits(b);
    if !f.is_finite() || f != 0.0 && !(1e-6..1e15).contains(&f.abs()) { return if f.is_finite() { format!("{f:e}f") } else { format!("__float(0x{b:08x})") } }
    let s = format!("{f}");
    if s.contains('.') { s + "f" } else { s + ".0f" }
}

pub fn quote(b: &[u8], charset: Charset) -> String {
    let mut o = String::from("\"");
    let mut i = 0;
    while i < b.len() {
        match charset.first(&b[i..]) {
            Some((c, n)) => {
                match c {
                    '\n' => o.push_str("\\n"), '\t' => o.push_str("\\t"), '\r' => o.push_str("\\r"),
                    '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"),
                    '\0' if !b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) => o.push_str("\\0"),
                    c if (c as u32) < 32 || c as u32 == 127 || !c.is_ascii() && (c.is_control() || c == '\u{feff}') => for b in &b[i..i + n] { let _ = write!(o, "\\{b:03o}"); },
                    c => o.push(c),
                }
                i += n;
            }
            None => { let _ = write!(o, "\\{:03o}", b[i]); i += 1 }
        }
    }
    o + "\""
}
