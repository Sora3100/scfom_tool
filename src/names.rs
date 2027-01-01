//! Names for what a script does not name itself: taken from the game functions a value goes to or comes from.

use crate::ast::*;
use crate::hosts::{Constants, Game, Hosts, Shape, Signature, shapes, signatures};
use crate::isa::calc;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// A function known from many scripts: its name and those of its parameters.
pub struct Known { pub name: Name, pub params: Vec<Name> }

pub struct Program<'a> {
    pub funcs: &'a mut [(u32, Func)],
    pub names: &'a mut HashMap<u32, Name>,
    pub globals: &'a mut BTreeMap<u32, (Name, Ty)>,
    pub types: &'a mut Types,
    pub hosts: &'a Hosts,
    pub game: Game,
    pub constants: &'a Constants,
    /// Names that stay: `main`, those the script tells, those from the library.
    pub fixed: HashMap<u32, Known>,
    pub exports: HashMap<u32, u16>,
    pub entry: u32,
    pub interrupts: bool,
    /// 2.01: only braces make a block.
    pub loose: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum What { Local(usize), Param(usize, usize), Global(u32), Func(usize), Field(usize, usize) }

struct Ent {
    what: What,
    ty: Ty,
    hints: BTreeMap<Rc<str>, f32>,
    /// Constants its values are from; `None` in it: from different ones.
    values: Option<Option<&'static str>>,
    counter: bool,
    /// only ever 0 or 1
    flag: Option<bool>,
    /// was 1
    one: bool,
    /// Its name is certain and says nothing about others.
    still: bool,
}

/// What an expression is.
#[derive(Clone, Default)]
struct Info { ty: Option<Ty>, ent: Option<usize>, hint: Option<(Rc<str>, f32)>, values: Option<&'static str> }

const WORDS: &[&str] = &["void", "char", "s8", "u8", "short", "s16", "u16", "int", "s32", "u32", "s64", "u64", "float", "struct", "if", "else", "while", "do", "for", "switch", "case", "default", "break",
    "continue", "goto", "return", "sizeof", "auto", "register", "host", "export", "resource", "thread", "va_args", "va_count", "main", "_", "__float", "static", "const", "enum", "union", "typedef", "extern", "long", "double", "signed", "unsigned", "volatile", "inline"];

/// Constants that are bits of a number.
const FLAGS: &[&str] = &["SYSTEM_WINDOW_FLAG", "MESSAGE_WINDOW_FLAG", "SCOPE_FLAG", "FCHAT_FLAG", "GROWTH_DISPLAY_FLAG"];

/// Game functions that say little about the function that uses them.
const COMMON: &[&str] = &["suspend", "printf", "printf_", "print_debug", "rand", "rand_f", "rand_range", "strcmp", "strlen", "strcpy", "strcat", "sprintf", "sprintf_", "memset", "memcpy", "exit", "wait", "env", "thread"];

fn constant(e: &E, c: &Constants) -> Option<i64> {
    match e { E::Int(v, false, false) => Some(*v), E::Name(n) => c.value(n), _ => None }
}

impl Ent { fn kind(&self) -> Option<bool> { self.flag.map(|f| f && self.one) } }

struct Walk<'a> {
    ents: Vec<Ent>,
    of: HashMap<Name, usize>,
    fields: HashMap<(usize, Name), usize>,
    links: Vec<(usize, usize)>,
    /// Structure members whose place is not known by name.
    unclear: HashSet<Name>,
    /// Functions that use a member of each structure, and the game functions each function calls, by their own names.
    touched: HashMap<usize, HashSet<usize>>,
    hosted: Vec<HashSet<Name>>,
    hosts: &'a Hosts,
    host_ids: HashMap<Name, u32>,
    constants: &'a Constants,
    sigs: &'static HashMap<&'static str, Signature>,
    funcs: HashMap<Name, usize>,
    params: Vec<Vec<usize>>,
    /// Functions whose address goes somewhere: (function, where to).
    handed: Vec<(usize, usize)>,
    started: HashSet<usize>,
    /// Functions each one starts as threads.
    starts: Vec<Vec<usize>>,
    /// Game functions each function calls.
    calls: Vec<Vec<Name>>,
    /// Functions of the script each one calls.
    uses: Vec<Vec<usize>>,
    func: usize,
    interrupt: Option<usize>,
    /// Functions of the script called for one kind of event of a menu, and for which.
    event_calls: Vec<(usize, &'static str)>,
    /// Values of the `switch` around and the constant of the last `case`.
    cases: Vec<(Option<&'static str>, Option<&'static str>)>,
    apply: bool,
    types: Types,
}

impl Walk<'_> {
    /// The structure the scripts of the game share that this one is, by its members and by what is done with it.
    fn shape(&self, game: Game, s: usize, d: &StructDef, named: &str) -> Option<&'static Shape> {
        fn float(t: &Ty) -> bool { match t { Ty::Array(t, _) => float(t), t => *t == Ty::Float } }
        let at = self.touched.get(&s)?;
        let calls = |h: &str| at.iter().any(|&k| self.hosted[k].contains(h) || self.uses[k].iter().any(|&u| self.hosted[u].contains(h)));
        shapes().iter().find(|x| x.game == game && {
            let used: Vec<_> = d.fields.iter().filter(|f| !f.name.starts_with('u')).collect();
            (used.len() > 1 || !x.needed.is_empty()) && x.needed.iter().all(|o| used.iter().any(|f| f.off == *o)) && used.iter().all(|f| x.members.iter().any(|m| m.0 == f.off && (m.1 == "?" || (m.2 == Some('~')) == float(&f.ty) && (m.2 != Some('+') || f.ty == Ty::Int(4, false)))))
        } && x.calls.iter().all(|&h| if h == "event_info" { named == "EventInfo" } else { calls(h) }))
    }

    fn hint(&mut self, e: usize, w: &str, by: f32) { if !self.ents[e].still && !w.is_empty() && w != "-" { *self.ents[e].hints.entry(w.into()).or_default() += by } }

    fn values(&mut self, e: usize, v: &'static str) {
        if self.ents[e].still { return }
        let x = &mut self.ents[e].values;
        *x = match *x { None => Some(Some(v)), Some(Some(o)) if o == v => return, _ => Some(None) };
    }

    /// `e`, described by `i`, is one of the constants `v`.
    fn expect(&mut self, e: &mut E, i: &Info, v: &'static str) {
        if !self.apply { if let Some(x) = i.ent { self.values(x, v) } return }
        match e {
            E::Int(n, false, false) => if let Some(c) = self.constants.name(v, *n) { *e = E::Name(c.into()) } else if FLAGS.contains(&v) && *n > 0 {
                // several bits: their names in a comment, as the script has one number
                let bits: Option<Vec<_>> = (0..63).filter(|b| *n >> b & 1 != 0).map(|b| self.constants.name(v, 1 << b)).collect();
                if let Some(b) = bits { *e = E::Name(format!("0x{n:x} /* {} */", b.join(" | ")).into()) }
            },
            E::Bin(calc::AND | calc::OR, a, b) if FLAGS.contains(&v) => { self.expect(a, &Info::default(), v); self.expect(b, &Info::default(), v) }
            E::Cond(_, a, b) => { self.expect(a, &Info::default(), v); self.expect(b, &Info::default(), v) }
            _ => {}
        }
    }

    fn known_values(&self, i: &Info) -> Option<&'static str> { i.values.or_else(|| self.ents[i.ent?].values.flatten()) }

    /// One value goes to both places.
    fn same(&mut self, a: &mut E, ia: &Info, b: &mut E, ib: &Info) {
        if let Some(v) = self.known_values(ia) { self.expect(b, ib, v) }
        if let Some(v) = self.known_values(ib) { self.expect(a, ia, v) }
        if self.apply { return }
        for (x, y) in [(ia, ib), (ib, ia)] {
            let Some(e) = x.ent else { continue };
            if let Some((w, by)) = &y.hint { self.hint(e, &w.clone(), *by) }
            if let Some(o) = y.ent && x.ent < y.ent { self.links.push((e, o)) }
        }
    }

    fn field(&mut self, t: Option<Ty>, n: &Name) -> Info {
        let Some(Ty::Struct(s)) = t else { self.unclear.insert(n.clone()); return Info::default() };
        let Some(&e) = self.fields.get(&(s, n.clone())) else { self.unclear.insert(n.clone()); return Info::default() };
        self.touched.entry(s).or_default().insert(self.func);
        Info { ty: Some(self.ents[e].ty.clone()), ent: Some(e), ..Default::default() }
    }

    fn name(&mut self, n: &Name) -> Info {
        if let Some(&e) = self.of.get(n) { return Info { ty: Some(self.ents[e].ty.clone()), ent: Some(e), ..Default::default() } }
        if &**n == "va_args" { return Info { ty: Some(INT.ptr()), ..Default::default() } }
        Info { ty: Some(INT), ..Default::default() }
    }

    /// Name of a game function; one that does many things is named after what it is told to do.
    fn told(&self, n: &Name, args: &[E]) -> Name {
        let short = n.strip_prefix("btl_").unwrap_or(n);
        // one of many values: the argument that says which
        let say = |k: usize, v| args.get(k).and_then(|a| constant(a, self.constants)).and_then(|x| self.constants.lower(v, x));
        if let Some(a) = self.sigs.get(&**n).map(|s| &s.args) {
            if let Some((k, Some(v))) = a.iter().enumerate().find(|(_, a)| matches!(a.word, "param" | "status")).map(|(k, a)| (k, a.values)) && !matches!(v, "PARAM" | "EFFECT_PARAM" | "EFFECT_GET") && let Some(c) = say(k, v) {
                let what = ["_unsigned_i", "_i", "_f", "_s", "_v", "_m", "_a", "_color", "_matrix"].iter().find_map(|w| short.strip_suffix(w)).unwrap_or(short);
                let what = ["_param", "_parameter", "_paramater", "_status"].iter().find_map(|w| what.strip_suffix(w)).unwrap_or(what);
                return format!("{what}_{c}").into()
            }
            if let Some((k, Some(v))) = a.iter().enumerate().find(|(_, a)| matches!(a.word, "fade_type" | "request")).map(|(k, a)| (k, a.values)) && let Some(c) = say(k, v) { return format!("{short}_{c}").into() }
        }
        let Some(v) = self.sigs.get(&**n).and_then(|s| s.args.get(1)?.values).filter(|v| matches!(*v, "PARAM" | "UNIT_FLAG" | "UNIT_VAR" | "GADGET_FLAG" | "EFFECT_PARAM" | "EFFECT_GET") || v.ends_with("_PARAM")) else { return short.into() };
        let Some(c) = args.get(1).and_then(|a| constant(a, self.constants)).and_then(|x| self.constants.lower(v, x)) else { return short.into() };
        let what = ["param_i", "param_f", "param_p", "param", "flag", "var"].iter().find_map(|w| short.strip_suffix(w)).unwrap_or(short);
        format!("{what}{c}").into()
    }

    /// The number that means the one the script belongs to.
    fn myself(&self, f: &E, args: &mut [E]) {
        let E::Name(n) = f else { return };
        if n.contains("suspend") || n.contains("wait") { return }
        for (j, a) in args.iter_mut().enumerate() {
            let E::Int(v @ 0x7fff_ffff, false, false) = *a else { continue };
            // a parameter of the script: only where its use says so
            if let Some(&k) = self.funcs.get(n) && j > 0 && !self.params[k].get(j).and_then(|&p| best(&self.ents[p])).is_some_and(|(w, _)| matches!(&**w, "unit" | "id" | "chara" | "gadget" | "target" | "chara_id" | "user" | "owner")) { continue }
            if let Some(c) = self.constants.name("SELF", v) { *a = E::Name(c.into()) }
        }
    }

    fn call(&mut self, f: &mut E, args: &mut [E]) -> Info {
        let r = self.called(f, args);
        if self.apply { self.myself(f, args) }
        r
    }

    fn called(&mut self, f: &mut E, args: &mut [E]) -> Info {
        let mut infos = vec![];
        for a in args.iter_mut() { let i = self.expr(a); infos.push(i) }
        let E::Name(n) = &*f else {
            let i = self.expr(f);
            if let Some(e) = i.ent && !self.apply {
                match self.cases.last() { Some((_, Some(c))) => { let w = format!("on_{c}"); self.hint(e, &w, 3.0) } _ => self.hint(e, "callback", 1.5) }
            }
            return Info { ty: match i.ty { Some(Ty::Ptr(t)) => match &*t { Ty::Func(r) | Ty::Host(r) => Some((**r).clone()), _ => Some(INT) }, _ => Some(INT) }, ..Default::default() };
        };
        let n = n.clone();
        if let Some(&k) = self.funcs.get(&n) {
            self.uses[self.func].push(k);
            for (j, i) in infos.iter().enumerate() {
                let Some(&p) = self.params[k].get(j) else { break };
                let pi = Info { ent: Some(p), ..Default::default() };
                self.same(&mut E::Name("".into()), &pi, &mut args[j], i);
                if let (E::Name(g), false) = (&args[j], self.apply) && let Some(&g) = self.funcs.get(g) { self.handed.push((g, p)) }
            }
            let e = self.of[&n];
            return Info { ty: Some(self.ents[e].ty.clone()), ent: Some(e), ..Default::default() };
        }
        if let Some(&e) = self.of.get(&n) {
            // a variable that holds a function
            if !self.apply { match self.cases.last() { Some((_, Some(c))) => { let w = format!("on_{c}"); self.hint(e, &w, 3.0) } _ => self.hint(e, "callback", 1.5) } }
            return Info { ty: Some(match &self.ents[e].ty { Ty::Ptr(t) => match &**t { Ty::Func(r) | Ty::Host(r) => (**r).clone(), _ => INT }, _ => INT }), ..Default::default() };
        }
        self.hosted[self.func].insert(n.clone());
        if let Some(v) = args.get(1).and_then(|a| constant(a, self.constants)) { self.hosted[self.func].insert(format!("{n}:{v}").into()); }
        let told = self.told(&n, args);
        self.calls[self.func].push(told);
        // started functions get the rest of the arguments
        if matches!(&*n, "thread" | "create_thread" | "exec_local") && let Some(E::Name(g)) = args.first() && let Some(&g) = self.funcs.get(g) {
            self.started.insert(g);
            self.starts[self.func].push(g);
            for j in 1..args.len() { if let Some(&p) = self.params[g].get(j - 1) { let pi = Info { ent: Some(p), ..Default::default() }; self.same(&mut E::Name("".into()), &pi, &mut args[j], &infos[j]) } }
        }
        let ty = if &*n == "thread" { INT } else { self.host_ids.get(&n).and_then(|k| self.hosts.ty(*k)).cloned().unwrap_or(INT) };
        let mut r = Info { ty: Some(ty), ..Default::default() };
        let Some(s) = self.sigs.get(&*n) else { return r };
        // what a parameter's number says about its value
        let by_number = |w: &Self, k: usize| -> (Option<Rc<str>>, Option<&'static str>) {
            let Some(v) = s.args.get(k - 1).and_then(|a| a.values) else { return (None, None) };
            let Some(c) = args.get(k - 1).and_then(|a| constant(a, w.constants)).and_then(|x| w.constants.lower(v, x)) else { return (None, None) };
            (Some(c.into()), if v == "PARAM" { w.constants.of_param(c) } else { None })
        };
        let mut found = vec![];
        for a in s.args.iter().take(infos.len()) {
            found.push(if let Some(k) = a.like { by_number(self, k) } else { (Some(a.word.into()), a.values) });
        }
        let (word, values) = match s.result.like { Some(k) => by_number(self, k), None => (Some(s.result.word.into()), s.result.values) };
        for (j, (w, v)) in found.into_iter().enumerate() {
            if let (Some(w), Some(e), false) = (w, infos[j].ent, self.apply) { let by = if s.args[j].output { 1.6 } else { 1.0 }; self.hint(e, &w, by) }
            if let Some(v) = v { self.expect(&mut args[j], &infos[j].clone(), v) }
        }
        if let Some(w) = word && !w.is_empty() && &*w != "-" { r.hint = Some((w, 1.6)) }
        r.values = values;
        r
    }

    fn expr(&mut self, e: &mut E) -> Info {
        match e {
            E::Int(..) => Info { ty: Some(INT), ..Default::default() },
            E::Float(_) => Info { ty: Some(Ty::Float), ..Default::default() },
            E::Str(_) | E::Resource(_) => Info { ty: Some(Ty::Int(1, true).ptr()), ..Default::default() },
            E::Name(n) => { let n = n.clone(); self.name(&n) }
            E::Un(op, a) => { let i = self.expr(a); Info { ty: if *op == calc::NOT { Some(INT) } else { i.ty }, ..Default::default() } }
            E::Deref(a) => { let i = self.expr(a); Info { ty: i.ty.and_then(element), ..i } }
            E::Addr(a) => { let i = self.expr(a); Info { ty: i.ty.map(Ty::ptr), ..i } }
            E::IncDec(_, _, a) => {
                let i = self.expr(a);
                if let Some(x) = i.ent && !self.apply { self.ents[x].flag = Some(false); if !matches!(self.ents[x].ty, Ty::Ptr(_)) { self.hint(x, "count", 0.4) } }
                Info { ty: i.ty, ent: i.ent, ..Default::default() }
            }
            E::Bin(op, a, b) => {
                let (ia, ib) = (self.expr(a), self.expr(b));
                if matches!(*op, calc::AND | calc::OR) && let Some(v) = self.known_values(&ia).filter(|v| FLAGS.contains(v)) { self.expect(b, &ib, v) }
                if (17..=22).contains(op) { self.same(a, &ia, b, &ib); return Info { ty: Some(INT), ..Default::default() } }
                let pointer = |i: &Info| matches!(i.ty, Some(Ty::Ptr(_) | Ty::Array(..)));
                let i = if pointer(&ib) && !pointer(&ia) { ib } else if pointer(&ia) || *op <= 1 { ia } else { return Info { ty: if ia.ty == Some(Ty::Float) || ib.ty == Some(Ty::Float) { Some(Ty::Float) } else { ia.ty }, ..Default::default() } };
                // an element is not what the list is
                Info { ty: i.ty, ..Default::default() }
            }
            E::And(v) | E::Or(v) => { for e in v { self.expr(e); } Info { ty: Some(INT), ..Default::default() } }
            E::Assign(op, a, b) => {
                let (ia, ib) = (self.expr(a), self.expr(b));
                if *op == calc::SET || *op == calc::COPY {
                    if let (Some(x), false) = (ia.ent, self.apply) {
                        self.ents[x].one |= !matches!(**b, E::Int(0, ..));
                        let f = &mut self.ents[x].flag;
                        *f = Some(f.unwrap_or(true) && (matches!(**b, E::Int(0 | 1, ..)) || matches!(&**b, E::Un(calc::NOT, _) | E::Bin(17..=22, ..) | E::And(_) | E::Or(_))));
                        if let E::Name(g) = &**b && let Some(&g) = self.funcs.get(g) { self.handed.push((g, x)) }
                    }
                    self.same(a, &ia, b, &ib);
                } else if let (Some(x), false) = (ia.ent, self.apply) {
                    self.ents[x].flag = Some(false);
                    if ib.hint.as_ref().is_some_and(|h| &*h.0 == "frame_time") { self.hint(x, "timer", 2.5) }
                }
                Info { ty: ia.ty, ent: ia.ent, ..Default::default() }
            }
            E::AssignList(a, v) => { let i = self.expr(a); let t = i.ty.clone(); self.inits(t.as_ref(), v); i }
            E::Cond(c, a, b) => {
                self.expr(c);
                let (ia, ib) = (self.expr(a), self.expr(b));
                self.same(a, &ia, b, &ib);
                if ia.ty.is_some() && !matches!(**a, E::Int(0, ..)) { Info { ty: ia.ty, hint: ia.hint, ..Default::default() } } else { Info { ty: ib.ty, hint: ib.hint, ..Default::default() } }
            }
            E::SizeOf(a) => { self.expr(a); Info { ty: Some(INT), ..Default::default() } }
            E::Comma(v) => v.iter_mut().map(|e| self.expr(e)).last().unwrap_or_default(),
            E::Call(f, v) => self.call(f, v),
            E::Cast(t, a) => { let i = self.expr(a); Info { ty: Some(t.clone()), ..i } }
            E::Index(a, k) => {
                let (i, ik) = (self.expr(a), self.expr(k));
                if let (Some(x), false) = (ik.ent, self.apply) { self.hint(x, "index", 0.8) }
                let mut r = Info { ty: i.ty.and_then(element), ..Default::default() };
                if let (Some(_), Some(n)) = (i.ent.filter(|x| Some(*x) == self.interrupt), constant(k, self.constants)) {
                    if n == 0 { (r.hint, r.values) = (Some(("kind".into(), 2.0)), Some("INTERRUPT")) }
                    if n == 1 { r.hint = Some(("event_info".into(), 1.0)) }
                }
                r
            }
            E::Member(a, n) => { let i = self.expr(a); self.field(i.ty, &n.clone()) }
            E::Arrow(a, n) => { let i = self.expr(a); self.field(i.ty.and_then(element), &n.clone()) }
            E::Compound(t, v) => { let t = t.clone(); self.inits(Some(&t), v); Info { ty: Some(t), ..Default::default() } }
        }
    }

    fn init(&mut self, t: Option<&Ty>, i: &mut Init) -> Info {
        match i {
            Init::Expr(e) => self.expr(e),
            Init::List(v) => { self.inits(t, v); Info::default() }
            Init::Named(_, i) => self.init(None, i),
            Init::Skip => Info::default(),
        }
    }

    fn inits(&mut self, t: Option<&Ty>, v: &mut [Init]) {
        let fields: Vec<Name> = if let Some(Ty::Struct(s)) = t { self.types.structs[*s].fields.iter().map(|f| f.name.clone()).collect() } else { vec![] };
        for (k, i) in v.iter_mut().enumerate() {
            let f = if let Init::Named(n, _) = i { Some(n.clone()) } else { fields.get(k).cloned() };
            let fi = if let (Some(n), Some(Ty::Struct(_))) = (&f, t) { self.field(t.cloned(), n) } else { if let Some(n) = f { self.unclear.insert(n); } Info { ty: t.cloned().and_then(element), ..Default::default() } };
            let i = if let Init::Named(_, i) = i { &mut **i } else { i };
            let ei = self.init(fi.ty.as_ref(), i);
            if let Init::Expr(e) = i { self.same(&mut E::Name("".into()), &fi, e, &ei) }
        }
    }

    fn stmts(&mut self, v: &mut [Stmt]) { for s in v { self.stmt(s) } }

    fn stmt(&mut self, s: &mut Stmt) {
        match s {
            Stmt::Decl(v) => {
                let e = self.of[&v.name];
                let Some(i) = &mut v.init else { return };
                let t = v.ty.clone();
                let r = self.init(t.as_ref(), i);
                if v.ty.is_none() && let Some(t) = r.ty.clone() { self.ents[e].ty = t }
                if let Init::Expr(x) = i {
                    if !self.apply && let E::Name(g) = &*x && let Some(&g) = self.funcs.get(g) { self.handed.push((g, e)) }
                    let ei = Info { ent: Some(e), ..Default::default() };
                    self.same(&mut E::Name("".into()), &ei, x, &r)
                }
            }
            Stmt::Block(v) => self.stmts(v),
            Stmt::Expr(e) => {
                if !self.apply && let E::Call(f, _) = &*e && let E::Name(f) = &**f && let Some(&f) = self.funcs.get(f) && let Some(&(Some("EVENT_TYPE"), Some(c))) = self.cases.last() { self.event_calls.push((f, c)) }
                self.expr(e);
            }
            Stmt::Return(Some(e)) => {
                let i = self.expr(e);
                let f = Info { ent: Some(self.ents.iter().position(|x| x.what == What::Func(0)).unwrap() + self.func), ..Default::default() };
                self.same(&mut E::Name("".into()), &f, e, &i);
            }
            Stmt::If(arms, els) => { for (c, b) in arms { self.expr(c); self.stmts(b) } if let Some(b) = els { self.stmts(b) } }
            Stmt::While(c, b) => { self.expr(c); self.stmts(b) }
            Stmt::DoWhile(b, c) => { self.stmts(b); self.expr(c); }
            Stmt::For { init, cond, inc, body } => {
                if let Some(i) = init { self.stmt(i) }
                if let Some(e) = cond { self.expr(e); }
                if let Some(e) = inc {
                    if !self.apply { self.counter(e, cond.as_ref()) }
                    self.expr(e);
                }
                self.stmts(body)
            }
            Stmt::Switch(e, b) => {
                let i = self.expr(e);
                self.cases.push((self.known_values(&i), None));
                self.stmts(b);
                self.cases.pop();
            }
            Stmt::Case(a, b) => {
                for e in [Some(a), b.as_mut()].into_iter().flatten() {
                    self.expr(e);
                    let Some(&(Some(v), _)) = self.cases.last() else { continue };
                    let c = constant(e, self.constants).and_then(|n| self.constants.lower(v, n));
                    self.cases.last_mut().unwrap().1 = c;
                    self.expect(e, &Info::default(), v)
                }
            }
            Stmt::Default => if let Some(c) = self.cases.last_mut() { c.1 = None },
            Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Goto(_) | Stmt::Label(_) | Stmt::Text(_) => {}
        }
    }

    /// The variable a loop counts with.
    fn counter(&mut self, inc: &E, cond: Option<&E>) {
        let v = match inc { E::Comma(v) => &v[..], e => std::slice::from_ref(e) };
        for e in v {
            let (E::IncDec(_, _, a) | E::Assign(calc::ADDSET | 26, a, _)) = e else { continue };
            let E::Name(n) = &**a else { continue };
            let Some(&x) = self.of.get(n) else { continue };
            if let Some(E::Bin(17..=22, a, b)) = cond && matches!(&**a, E::Name(m) if m == n) && let Some(l) = self.expr(&mut b.clone()).ent { self.hint(l, "count", 0.9) }
            if matches!(self.ents[x].ty, Ty::Int(..)) && matches!(self.ents[x].what, What::Local(_)) && cond.is_some_and(|c| mentions(c, n)) { self.ents[x].counter = true }
        }
    }
}

/// What an interrupt function is told.
fn event(t: &Ty, types: &Types) -> bool { matches!(t, Ty::Ptr(t) if matches!(**t, Ty::Struct(s) if crate::hosts::EVENTS.iter().chain(crate::hosts::MENU_EVENTS).any(|e| *e.1 == *types.structs[s].name) || &*types.structs[s].name == "SEventData")) }

fn element(t: Ty) -> Option<Ty> { match t { Ty::Ptr(t) | Ty::Array(t, _) => Some((*t).clone()), _ => None } }

fn mentions(e: &E, n: &Name) -> bool {
    match e { E::Name(m) => m == n, E::Bin(_, a, b) => mentions(a, n) || mentions(b, n), E::And(v) | E::Or(v) => v.iter().any(|e| mentions(e, n)), E::IncDec(_, _, a) | E::Un(_, a) | E::Cast(_, a) => mentions(a, n), _ => false }
}

/// Calls `f` for every variable, name and structure member; `scope` when a block opens or closes.
struct Visit<'a> { decl: &'a mut dyn FnMut(&mut Name, bool), name: &'a mut dyn FnMut(&mut Name), scope: &'a mut dyn FnMut(bool), loose: bool }
impl Visit<'_> {
    fn expr(&mut self, e: &mut E) {
        match e {
            E::Name(n) => (self.name)(n),
            E::Un(_, a) | E::Deref(a) | E::Addr(a) | E::IncDec(_, _, a) | E::SizeOf(a) | E::Cast(_, a) | E::Member(a, _) | E::Arrow(a, _) => self.expr(a),
            E::Bin(_, a, b) | E::Assign(_, a, b) | E::Index(a, b) => { self.expr(a); self.expr(b) }
            E::And(v) | E::Or(v) | E::Comma(v) => v.iter_mut().for_each(|e| self.expr(e)),
            E::AssignList(a, v) => { self.expr(a); v.iter_mut().for_each(|i| self.init(i)) }
            E::Cond(a, b, c) => { self.expr(a); self.expr(b); self.expr(c) }
            E::Call(f, v) => { self.expr(f); v.iter_mut().for_each(|e| self.expr(e)) }
            E::Compound(_, v) => v.iter_mut().for_each(|i| self.init(i)),
            E::Int(..) | E::Float(_) | E::Str(_) | E::Resource(_) => {}
        }
    }
    fn init(&mut self, i: &mut Init) { match i { Init::Expr(e) => self.expr(e), Init::List(v) => v.iter_mut().for_each(|i| self.init(i)), Init::Named(_, i) => self.init(i), Init::Skip => {} } }
    fn part(&mut self, v: &mut [Stmt]) { if self.loose { for s in v { self.stmt(s) } } else { self.block(v) } }
    fn block(&mut self, v: &mut [Stmt]) { (self.scope)(true); for s in v { self.stmt(s) } (self.scope)(false) }
    fn stmt(&mut self, s: &mut Stmt) {
        match s {
            // a variable is known in its own value
            Stmt::Decl(v) => { (self.decl)(&mut v.name, true); if let Some(i) = &mut v.init { self.init(i) } }
            Stmt::Block(v) => self.block(v),
            Stmt::Expr(e) | Stmt::Return(Some(e)) => self.expr(e),
            Stmt::If(arms, els) => { for (c, b) in arms { self.expr(c); self.part(b) } if let Some(b) = els { self.part(b) } }
            Stmt::While(c, b) => { self.expr(c); self.part(b) }
            Stmt::DoWhile(b, c) => { self.part(b); self.expr(c) }
            Stmt::For { init, cond, inc, body } => { if let Some(s) = init { self.stmt(s) } for e in [cond, inc].into_iter().flatten() { self.expr(e) } self.part(body) }
            Stmt::Switch(e, b) => { self.expr(e); self.part(b) }
            Stmt::Case(a, b) => { self.expr(a); if let Some(b) = b { self.expr(b) } }
            _ => {}
        }
    }
}

/// Gives members their new names.
fn members(v: &mut [Stmt], names: &HashMap<(usize, Name), Name>, w: &mut Walk) { let mut m = Members { names, w }; m.stmts(v) }
struct Members<'a, 'b, 'c> { names: &'a HashMap<(usize, Name), Name>, w: &'b mut Walk<'c> }
impl Members<'_, '_, '_> {
    fn ty(&mut self, e: &E) -> Option<Ty> { self.w.expr(&mut e.clone()).ty }
    fn put(&self, t: Option<Ty>, n: &mut Name) { if let Some(Ty::Struct(s)) = t && let Some(x) = self.names.get(&(s, n.clone())) { *n = x.clone() } }
    /// The type of `e`, whose members get their new names after their types are known.
    fn expr(&mut self, e: &mut E) {
        match e {
            E::Member(a, n) => {
                let t = self.ty(a);
                self.put(t, n);
                self.expr(a);
                // the same code in a shorter way
                if let E::Deref(p) = &mut **a && !fixed(p) && matches!(self.ty(p), Some(Ty::Ptr(_))) { *e = E::Arrow(std::mem::replace(p, E::Int(0, false, false).into()), n.clone()) }
            }
            E::Arrow(a, n) => { let t = self.ty(a).and_then(element); self.put(t, n); self.expr(a) }
            E::Un(_, a) | E::Deref(a) | E::Addr(a) | E::IncDec(_, _, a) | E::SizeOf(a) | E::Cast(_, a) => self.expr(a),
            E::Bin(_, a, b) | E::Assign(_, a, b) | E::Index(a, b) => { self.expr(a); self.expr(b) }
            E::And(v) | E::Or(v) | E::Comma(v) => v.iter_mut().for_each(|e| self.expr(e)),
            E::AssignList(a, v) => { let t = self.ty(a); self.list(t, v); self.expr(a) }
            E::Cond(a, b, c) => { self.expr(a); self.expr(b); self.expr(c) }
            E::Call(f, v) => { self.expr(f); v.iter_mut().for_each(|e| self.expr(e)) }
            E::Compound(t, v) => { let t = t.clone(); self.list(Some(t), v) }
            _ => {}
        }
    }
    fn list(&mut self, t: Option<Ty>, v: &mut [Init]) {
        for (k, i) in v.iter_mut().enumerate() {
            let part = match (&t, &*i) {
                (Some(Ty::Struct(s)), Init::Named(n, _)) => self.w.types.structs[*s].fields.iter().find(|f| f.name == *n).map(|f| f.ty.clone()),
                (Some(Ty::Struct(s)), _) => self.w.types.structs[*s].fields.get(k).map(|f| f.ty.clone()),
                (t, _) => t.clone().and_then(element),
            };
            if let Init::Named(n, _) = i { self.put(t.clone(), n) }
            self.init(part, if let Init::Named(_, i) = i { i } else { i });
        }
    }
    fn init(&mut self, t: Option<Ty>, i: &mut Init) { match i { Init::Expr(e) => self.expr(e), Init::List(v) => self.list(t, v), _ => {} } }
    fn stmts(&mut self, v: &mut [Stmt]) {
        for s in v {
            match s {
                Stmt::Decl(v) => { let t = v.ty.clone(); if let Some(i) = &mut v.init { self.init(t, i) } }
                Stmt::Block(v) => self.stmts(v),
                Stmt::Expr(e) | Stmt::Return(Some(e)) => self.expr(e),
                Stmt::If(arms, els) => { for (c, b) in arms { self.expr(c); self.stmts(b) } if let Some(b) = els { self.stmts(b) } }
                Stmt::While(c, b) => { self.expr(c); self.stmts(b) }
                Stmt::DoWhile(b, c) => { self.stmts(b); self.expr(c) }
                Stmt::For { init, cond, inc, body } => { if let Some(s) = init { self.stmts(std::slice::from_mut(&mut **s)) } for e in [cond, inc].into_iter().flatten() { self.expr(e) } self.stmts(body) }
                Stmt::Switch(e, b) => { self.expr(e); self.stmts(b) }
                Stmt::Case(a, b) => { self.expr(a); if let Some(b) = b { self.expr(b) } }
                _ => {}
            }
        }
    }
}

/// An address the compiler knows: a member of it is one too.
fn fixed(e: &E) -> bool { match e { E::Addr(_) | E::Str(_) => true, E::Cast(_, e) => fixed(e), _ => false } }

/// `S12`, `m1c`: made by the decompiler, not one of the names that are known.
fn made(n: &str, first: &[char]) -> bool { n.len() > 1 && n.starts_with(first) && n[1..].chars().all(|c| c.is_ascii_hexdigit()) }

fn best(e: &Ent) -> Option<(&Rc<str>, f32)> { e.hints.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map(|(w, s)| (w, *s)) }

fn unique(want: String, taken: &mut HashSet<Name>) -> Name {
    let mut n: Name = want.as_str().into();
    let mut k = 2;
    let gap = if want.ends_with(|c: char| c.is_ascii_digit()) { "_" } else { "" };
    while !taken.insert(n.clone()) { n = format!("{want}{gap}{k}").into(); k += 1 }
    n
}

fn camel(w: &str) -> String { w.split('_').map(|p| { let mut c = p.chars(); c.next().map(|f| f.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default() }).collect() }
fn snake(w: &str) -> String {
    let mut o = String::new();
    for c in w.chars() { if c.is_ascii_uppercase() && !o.is_empty() && !o.ends_with('_') && !o.ends_with(|c: char| c.is_ascii_digit()) { o.push('_') } o.push(c.to_ascii_lowercase()) }
    o
}

pub fn give(p: Program) {
    let Program { funcs, names, globals, types, hosts, game, constants, fixed, exports, entry, interrupts, loose } = p;
    let mut reserved: HashSet<Name> = WORDS.iter().map(|w| Name::from(*w)).collect();
    reserved.extend(hosts.all().map(|h| h.1.clone()));

    // every variable gets a name of its own first
    let mut w = Walk { ents: vec![], of: HashMap::new(), fields: HashMap::new(), links: vec![], unclear: HashSet::new(), touched: HashMap::new(), hosted: vec![HashSet::new(); funcs.len()], host_ids: hosts.all().map(|h| (h.1.clone(), h.0)).collect(), hosts, constants, sigs: signatures(game),
        funcs: HashMap::new(), params: vec![], handed: vec![], started: HashSet::new(), starts: vec![vec![]; funcs.len()], calls: vec![vec![]; funcs.len()], uses: vec![vec![]; funcs.len()], func: 0, interrupt: None, event_calls: vec![], cases: vec![], apply: false, types: types.clone() };
    let ent = |what, ty| Ent { what, ty, hints: BTreeMap::new(), values: None, counter: false, flag: None, one: false, still: false };
    for (k, (_, f)) in funcs.iter().enumerate() {
        w.funcs.insert(f.name.clone(), k);
        w.of.insert(f.name.clone(), k);
        w.ents.push(ent(What::Func(k), f.ret.clone()));
    }
    for (&o, (n, t)) in globals.iter() { w.of.insert(n.clone(), w.ents.len()); w.ents.push(ent(What::Global(o), t.clone())); }
    for (s, d) in types.structs.iter().enumerate() { for (k, f) in d.fields.iter().enumerate() { w.fields.insert((s, f.name.clone()), w.ents.len()); w.ents.push(ent(What::Field(s, k), f.ty.clone())); } }
    for (k, (at, f)) in funcs.iter_mut().enumerate() {
        let mut scopes: Vec<HashMap<Name, Name>> = vec![HashMap::new()];
        let mut params = vec![];
        for (j, (n, t)) in f.params.iter_mut().enumerate() {
            let own: Name = format!("%{}", w.ents.len()).into();
            scopes[0].insert(std::mem::replace(n, own.clone()), own.clone());
            params.push(w.ents.len());
            w.of.insert(own, w.ents.len());
            w.ents.push(ent(What::Param(k, j), t.clone()));
            if let Some(known) = fixed.get(at).and_then(|x| x.params.get(j)) { let e = w.ents.len() - 1; w.hint(e, known, 50.0) }
        }
        w.params.push(params);
        let mut types: Vec<Ty> = vec![];
        declared(&f.body, &mut types);
        let mut types = types.into_iter();
        let scopes = std::cell::RefCell::new(scopes);
        let w = &mut w;
        Visit {
            decl: &mut |n, _| {
                let own: Name = format!("%{}", w.ents.len()).into();
                scopes.borrow_mut().last_mut().unwrap().insert(std::mem::replace(n, own.clone()), own.clone());
                w.of.insert(own, w.ents.len());
                w.ents.push(ent(What::Local(k), types.next().unwrap()));
            },
            name: &mut |n| if let Some(o) = scopes.borrow().iter().rev().find_map(|s| s.get(n)) { *n = o.clone() },
            scope: &mut |open| { let mut s = scopes.borrow_mut(); if open { s.push(HashMap::new()) } else { s.pop(); } },
            loose,
        }.block(&mut f.body);
    }

    // the members of vectors
    let vectors: Vec<bool> = types.structs.iter().map(|d| d.size <= 16 && d.fields.iter().all(|f| f.ty == Ty::Float || f.name.starts_with('u') && f.ty == INT) && d.fields.iter().any(|f| f.ty == Ty::Float)).collect();
    for (s, d) in types.structs.iter().enumerate() {
        for f in &d.fields {
            let e = w.fields[&(s, f.name.clone())];
            if !made(&d.name, &['S']) && !made(&f.name, &['m', 'u']) { w.hint(e, &f.name, 3.0) } else if vectors[s] && f.off < 16 { w.hint(e, ["x", "y", "z", "w"][f.off as usize / 4], 3.0) } else { continue }
            w.ents[e].still = true;
            if let Some(v) = constants.of_field(&d.name, &f.name) { w.ents[e].values = Some(Some(v)) }
        }
    }

    for e in 0..w.ents.len() { if !matches!(w.ents[e].what, What::Func(_)) && event(&w.ents[e].ty, types) { w.hint(e, "event_info", 50.0) } }

    // what is known from their use
    let walk = |w: &mut Walk, funcs: &mut [(u32, Func)]| for (k, (at, f)) in funcs.iter_mut().enumerate() {
        w.func = k;
        w.interrupt = if interrupts && exports.get(at) == Some(&0xffff) { w.params[k].get(1).copied() } else { None };
        w.stmts(&mut f.body);
    };
    walk(&mut w, funcs);
    for (at, id) in &exports { if interrupts && *id == 0xffff && let Some(k) = funcs.iter().position(|f| f.0 == *at) { for (j, n) in ["arg_count", "args"].iter().enumerate() { if let Some(&e) = w.params[k].get(j) { w.hint(e, n, 50.0) } } } }
    w.links.sort();
    w.links.dedup();
    let links = std::mem::take(&mut w.links);
    for _ in 0..4 {
        for &(a, b) in &links { for (a, b) in [(a, b), (b, a)] {
            match w.ents[a].values { _ if w.ents[a].still => {} Some(Some(v)) => w.values(b, v), Some(None) => w.ents[b].values = Some(None), None => {} }
        } }
    }
    let mut struct_names: HashMap<usize, (String, f32)> = HashMap::new();
    // hints that depend on constants found only now
    for e in &mut w.ents { if !e.still { e.hints.retain(|_, s| *s >= 50.0) } }
    (w.calls, w.uses, w.starts, w.handed) = (vec![vec![]; funcs.len()], vec![vec![]; funcs.len()], vec![vec![]; funcs.len()], vec![]);
    walk(&mut w, funcs);
    for _ in 0..3 {
        let mut more: Vec<(usize, Rc<str>, f32)> = vec![];
        for &(a, b) in &links { for (a, b) in [(a, b), (b, a)] {
            // what a function returns is not its name
            if !w.ents[b].still && let Some((n, s)) = best(&w.ents[a]) && w.ents[b].hints.get(n).is_none_or(|o| *o < s * 0.5) { more.push((b, n.clone(), s.min(8.0) * 0.5)) }
        } }
        for (e, n, s) in more { let h = w.ents[e].hints.entry(n).or_default(); *h = h.max(s) }
    }

    // structures: plain vectors, or what the variables that hold them are
    let mut colors = HashSet::new();
    for e in &w.ents {
        let t = match &e.ty { Ty::Ptr(t) | Ty::Array(t, _) => match &**t { Ty::Ptr(t) => t, _ => t }, t => t };
        let Ty::Struct(s) = t else { continue };
        let Some((n, by)) = best(e) else { continue };
        if n.contains("color") { colors.insert(*s); }
        if matches!(&**n, "count" | "index" | "args" | "text" | "length" | "size" | "string" | "motion_name" | "callback" | "value" | "id") { continue }
        let by = by.min(8.0);
        if struct_names.get(s).is_none_or(|o| by > o.1 || by == o.1 && camel(n) < o.0) { struct_names.insert(*s, (camel(n), by)); }
    }
    let mut taken = reserved.clone();
    taken.extend(types.structs.iter().filter(|d| !made(&d.name, &['S'])).map(|d| d.name.clone()));
    let mut renamed: HashMap<(usize, Name), Name> = HashMap::new();
    let known = types.structs.iter().take_while(|d| !made(&d.name, &['S'])).count();
    let mut plain: Vec<(StructDef, Name)> = types.structs.iter().filter(|d| !made(&d.name, &['S'])).map(|d| (StructDef { name: "".into(), ..d.clone() }, d.name.clone())).collect();
    for s in 0..types.structs.len() {
        let d = types.structs[s].clone();
        let shape_known = if made(&d.name, &['S']) { w.shape(game, s, &d, struct_names.get(&s).map_or("", |n| &n.0)) } else { None };
        let vector = vectors[s] && !struct_names.get(&s).is_some_and(|n| n.1 >= 50.0);
        let color = vector && d.size == 16 && colors.contains(&s);
        let mut own = HashSet::new();
        for f in &d.fields {
            let new = if !made(&d.name, &['S']) || !made(&f.name, &['m', 'u']) || w.unclear.contains(&f.name) { f.name.clone() }
                else if let Some(n) = shape_known.and_then(|x| x.member(f.off)) { n.into() }
                else if let [a, b] = &d.fields[..] && a.name == f.name && matches!(&f.ty, Ty::Ptr(t) if matches!(**t, Ty::Struct(_))) && best(&w.ents[w.fields[&(s, b.name.clone())]]).is_some_and(|b| &**b.0 == "count") { "entries".into() }
                else if vector && f.off / 4 < 4 { (if color { ["r", "g", "b", "a"] } else { ["x", "y", "z", "w"] })[f.off as usize / 4].into() }
                else if f.name.starts_with('u') { format!("unknown_{:x}", f.off).into() }
                else {
                    let e = &w.ents[w.fields[&(s, f.name.clone())]];
                    match best(e).filter(|b| b.1 >= 0.8) {
                        Some((n, _)) => { let n = if own.contains(n) { format!("{n}_{:x}", f.off) } else { n.to_string() }; if WORDS.contains(&&*n) { format!("{n}_{:x}", f.off).into() } else { n.into() } }
                        None => format!("{}_{:x}", kind_word(&f.ty, e.kind(), "field"), f.off).into(),
                    }
                };
            let new = unique(new.to_string(), &mut own);
            if new != f.name { renamed.insert((s, f.name.clone()), new); }
        }
        if !made(&d.name, &['S']) { continue }
        let want = if let Some(x) = shape_known { x.name.into() } else if vector { if color { "Color".into() } else { format!("Vec{}", d.size / 4) } } else {
            match struct_names.get(&s) { Some((n, by)) if *by >= 0.8 && !n.is_empty() => n.clone(), _ => format!("Struct{}", s - known) }
        };
        // vectors of one kind are one structure
        let shape = StructDef { name: "".into(), fields: d.fields.iter().map(|f| Field { name: renamed.get(&(s, f.name.clone())).unwrap_or(&f.name).clone(), ..f.clone() }).collect(), ..d.clone() };
        if vector && let Some((_, n)) = plain.iter().find(|p| p.0 == shape) { types.structs[s].name = n.clone(); continue }
        let n = unique(want, &mut taken);
        if vector { plain.push((shape, n.clone())) }
        types.structs[s].name = n;
    }

    // functions
    let mut new: HashMap<Name, Name> = HashMap::new();
    let mut global_names: HashMap<usize, String> = HashMap::new();
    for (e, x) in w.ents.iter().enumerate() {
        let What::Global(o) = x.what else { continue };
        global_names.insert(e, match best(x).filter(|b| b.1 >= 0.8) { Some((n, _)) => format!("g_{n}"), None => { let k = kind_word(&x.ty, x.kind(), ""); if k.is_empty() { format!("g_{o:x}") } else { format!("g_{k}_{o:x}") } } });
    }
    for (_, k) in fixed.iter().filter(|x| names.contains_key(x.0)) { taken.insert(k.name.clone()); }
    taken.insert("main".into());
    let told: HashMap<usize, Name> = funcs.iter().enumerate().filter_map(|(k, f)| Some((k, fixed.get(&f.0)?.name.clone()))).collect();
    let mut on: HashMap<usize, Rc<str>> = HashMap::new();
    for &(f, x) in &w.handed { if let Some((n, _)) = best(&w.ents[x]) && n.starts_with("on_") { on.entry(f).or_insert(n.clone()); } }
    // a menu: the game calls its functions by number, for one kind of event there often is one
    let once = |k: usize| w.uses.iter().flatten().filter(|&&u| u == k).count() == 1;
    for &(f, c) in &w.event_calls { if once(f) { on.entry(f).or_insert(format!("on_{c}").into()); } }
    let mut callbacks: HashMap<u32, &str> = HashMap::new();
    let menu = if exports.values().any(|i| *i == 1) { "MENU_CALLBACK" } else { "MENU_SYSTEM_CALLBACK" };
    if exports.values().any(|i| !matches!(i, 0 | 0xffff)) && exports.values().all(|i| constants.name(menu, *i as i64).is_some()) {
        for (at, i) in &exports {
            let (Some(n), Some(k)) = (constants.lower(menu, *i as i64), funcs.iter().position(|f| f.0 == *at)) else { continue };
            callbacks.insert(*at, n);
            // the work is often done by another
            if let [c] = w.uses[k][..] && once(c) { on.insert(c, n.into()); }
        }
    }
    for (k, (at, f)) in funcs.iter_mut().enumerate() {
        let old = f.name.clone();
        if *at == entry { continue }
        let n = if let Some(x) = fixed.get(at) { x.name.clone() }
        else if interrupts && exports.get(at) == Some(&0xffff) { unique("interrupt".into(), &mut taken) }
        else if let Some(n) = callbacks.get(at) { unique(n.to_string(), &mut taken) }
        else {
            let mut return_base = None;
            let base = if f.body.is_empty() { "empty".to_string() } else if let Some(n) = on.get(&k) { n.to_string() } else {
                let (rank, n) = purpose(&w, k, &told, 0).unwrap_or((0, "func".into()));
                let event = w.params[k].iter().any(|&p| event(&w.ents[p].ty, types));
                if rank == 0 && !event && w.starts[k].is_empty() && !w.calls[k].iter().any(|c| &**c == "suspend") && let Some(s) = shape(&w, k, f, &global_names, types) { return_base = Some(s) }
                // only calls another function of the script: has its name
                if let Some(c) = only_call(&f.body) && let Some(c) = new.get(c) && let Some((c, _)) = c.rsplit_once('_') && !matches!(c, "func" | "empty") { return_base = Some(c.strip_prefix("thread_").unwrap_or(c).to_string()) }
                let plain = n.strip_prefix("get_").or(n.strip_prefix("is_")).unwrap_or(&n);
                if let Some(s) = return_base { s } else if rank > 2 { n } else if let Some(&s) = w.starts[k].first() { format!("start_{}", purpose(&w, s, &told, 1).filter(|x| x.0 > 0).map(|x| x.1).unwrap_or_else(|| "thread".into())) }
                else if event { "handle_event".into() }
                else if w.calls[k].iter().any(|c| &**c == "suspend") { if rank > 0 { format!("wait_{plain}") } else { "wait".into() } }
                else if rank == 2 && f.ret == Ty::Void { format!("check_{plain}") } else { n }
            };
            let base = if w.started.contains(&k) { format!("thread_{base}") } else { base };
            unique(format!("{base}_{at:x}"), &mut taken)
        };
        new.insert(old, n.clone());
        names.insert(*at, n.clone());
        f.name = n;
    }
    for (e, x) in w.ents.iter().enumerate() {
        let What::Global(o) = x.what else { continue };
        let g = globals.get_mut(&o).unwrap();
        let n = unique(global_names.remove(&e).unwrap(), &mut taken);
        new.insert(std::mem::replace(&mut g.0, n.clone()), n);
    }

    // constants, then members, then variables
    w.apply = true;
    walk(&mut w, funcs);
    for (_, f) in funcs.iter_mut() { members(&mut f.body, &renamed, &mut w) }
    for ((s, o), n) in &renamed { if let Some(f) = types.structs[*s].fields.iter_mut().find(|f| f.name == *o) { f.name = n.clone() } }
    for (k, (_, f)) in funcs.iter_mut().enumerate() {
        let scopes: std::cell::RefCell<Vec<HashSet<Name>>> = std::cell::RefCell::new(vec![HashSet::new()]);
        let own: std::cell::RefCell<HashMap<Name, Name>> = Default::default();
        let mut generic = 0;
        let mut pick = |n: &mut Name, param: Option<usize>| {
            let x = &w.ents[w.of[n]];
            let mut scopes = scopes.borrow_mut();
            let free = |n: &str| !taken.contains(n) && !constants.has(n) && !scopes.iter().any(|s| s.contains(n));
            let want = if x.counter { ["i", "j", "k", "l", "m", "n"].iter().find(|c| free(c)).map(|c| c.to_string()) } else { None }
                .or_else(|| best(x).filter(|b| b.1 >= 0.8).map(|b| if reserved.contains(b.0) { format!("{}_", b.0) } else { b.0.to_string() }))
                .or_else(|| { let mut t = &x.ty; while let Ty::Ptr(e) | Ty::Array(e, _) = t { t = e } if let Ty::Struct(s) = t && !types.structs[*s].name.starts_with("Struct") { Some(snake(&types.structs[*s].name)) } else { None } });
            let new = match want {
                Some(n) => { let gap = if n.ends_with(|c: char| c.is_ascii_digit()) { "_" } else { "" }; std::iter::once(n.clone()).chain((2..).map(|k| format!("{n}{gap}{k}"))).find(|n| free(n)).unwrap() }
                None if let Some(j) = param => format!("arg{}", j + 1),
                None => loop { generic += 1; let n = format!("{}{generic}", kind_word(&x.ty, x.kind(), "var")); if free(&n) { break n } },
            };
            let new: Name = new.into();
            scopes.last_mut().unwrap().insert(new.clone());
            own.borrow_mut().insert(std::mem::replace(n, new.clone()), new);
        };
        for (j, (n, _)) in f.params.iter_mut().enumerate() { pick(n, Some(j)) }
        let _ = k;
        Visit {
            decl: &mut |n, _| pick(n, None),
            name: &mut |n| if let Some(x) = own.borrow().get(n).or_else(|| new.get(n)) { *n = x.clone() },
            scope: &mut |open| { let mut s = scopes.borrow_mut(); if open { s.push(HashSet::new()) } else { s.pop(); } },
            loose,
        }.block(&mut f.body);
    }
}

/// The function a body calls, if it does nothing else.
fn only_call(v: &[Stmt]) -> Option<&Name> {
    let [Stmt::Expr(e) | Stmt::Return(Some(e))] = v else { return None };
    let mut e = e;
    while let E::Cast(_, x) = e { e = x }
    match e { E::Call(f, _) => match &**f { E::Name(n) => Some(n), _ => None }, _ => None }
}

/// What a function without calls of the game does with the variables of the script.
fn shape(w: &Walk, k: usize, f: &Func, globals: &HashMap<usize, String>, types: &Types) -> Option<String> {
    // `g_count` -> `count`; those named after their position say nothing
    let word = |e: &E| -> Option<String> {
        let mut e = e;
        loop { match e { E::Member(a, _) | E::Arrow(a, _) | E::Index(a, _) | E::Deref(a) | E::Addr(a) | E::Cast(_, a) => e = a, E::Bin(calc::ADD, a, _) => e = a, _ => break } }
        let E::Name(n) = e else { return None };
        let n = globals.get(w.of.get(n)?)?.strip_prefix("g_")?;
        let known = |n: &str| !n.is_empty() && !n.chars().all(|c| c.is_ascii_hexdigit());
        let n = n.rsplit_once('_').filter(|(a, b)| !known(b) || !known(a)).map(|x| x.0).unwrap_or(n);
        Some(if known(n) { n.to_string() } else { "value".into() })
    };
    let param = |e: &E| matches!(e, E::Name(n) if w.of.get(n).is_some_and(|x| w.params[k].contains(x)));
    let structure = |t: &Ty| match t { Ty::Ptr(t) => match &**t { Ty::Struct(s) => Some(snake(&types.structs[*s].name)), _ => None }, _ => None };
    let zero = |e: &E| matches!(e, E::Int(..) | E::Float(_));
    if let [Stmt::Return(Some(e))] = &f.body[..] {
        return match e {
            E::Bin(calc::AND, a, b) if param(b) => Some(format!("check_{}", word(a)?)),
            E::Bin(..) | E::Call(..) => None,
            e => Some(format!("get_{}", word(e)?)),
        };
    }
    let sets: Option<Vec<(&E, Option<&E>)>> = f.body.iter().map(|s| match s { Stmt::Expr(E::Assign(calc::SET, a, b)) => Some((&**a, Some(&**b))), Stmt::Expr(E::AssignList(a, _)) => Some((&**a, None)), _ => None }).collect();
    if let Some(v) = sets && !v.is_empty() {
        let clears = v.iter().all(|x| x.1.is_none_or(zero));
        let first = v[0].0;
        if let Some(p) = match first { E::Arrow(p, _) => Some(p), E::Member(d, _) => match &**d { E::Deref(p) => Some(p), _ => None }, _ => None } && param(p) { return Some(format!("{}_{}", if clears { "init" } else { "set" }, structure(&f.params.first()?.1)?)) }
        return Some(format!("{}_{}", if clears { "reset" } else { "set" }, word(first)?));
    }
    // yes or no for a list of values
    fn only(v: &[Stmt]) -> bool { v.iter().all(|s| match s { Stmt::Return(Some(E::Int(0 | 1, ..))) | Stmt::Case(..) | Stmt::Default | Stmt::Break => true, Stmt::Block(v) => only(v), _ => false }) }
    fn returns(v: &[Stmt], out: &mut Vec<E>) {
        for s in v { match s {
            Stmt::Return(Some(e)) => out.push(e.clone()),
            Stmt::Block(v) | Stmt::While(_, v) | Stmt::DoWhile(v, _) | Stmt::Switch(_, v) | Stmt::For { body: v, .. } => returns(v, out),
            Stmt::If(a, e) => { a.iter().for_each(|x| returns(&x.1, out)); if let Some(e) = e { returns(e, out) } }
            _ => {}
        } }
    }
    if let Some(Stmt::Switch(e, v)) = f.body.first() && only(v) && only(&f.body[1..]) && let E::Name(n) = e && let Some((h, _)) = w.of.get(n).and_then(|&e| best(&w.ents[e])) { return Some(format!("is_listed_{h}")) }
    // searches a list
    let mut found = vec![];
    returns(&f.body, &mut found);
    let loops = f.body.iter().any(|s| matches!(s, Stmt::For { .. } | Stmt::While(..)));
    if loops && found.len() > 1 {
        if let Some(s) = structure(&f.ret) { return Some(if s.starts_with("struct") { "find_entry".into() } else { format!("find_{s}") }) }
        if found.iter().any(zero) { return Some("find".into()) }
    }
    // a new entry: the number of them goes up
    let up = f.body.iter().any(|s| matches!(s, Stmt::Expr(E::IncDec(_, false, a)) if word(a).is_some()));
    if up && !loops {
        let at = f.body.iter().find_map(|s| match s { Stmt::Expr(E::Assign(calc::SET, a, b)) => word(a).filter(|_| !matches!(**a, E::Name(_))).or_else(|| word(b).filter(|_| matches!(**b, E::Bin(..)))), _ => None })?;
        return Some(format!("add_{}", if at == "value" || at == "list" { "entry" } else { &at }));
    }
    None
}

/// What a function is there for: the game function that says most, its own or one of those it calls.
fn purpose(w: &Walk, k: usize, told: &HashMap<usize, Name>, depth: u32) -> Option<(u32, String)> {
    if depth > 0 && let Some(n) = told.get(&k) { return Some((5, snake(n.strip_prefix("RTFunc_").unwrap_or(n)))) }
    let mut count: Vec<(&str, i32)> = vec![];
    for c in &w.calls[k] { let c = c.trim_end_matches('_'); if let Some(x) = count.iter_mut().find(|x| x.0 == c) { x.1 += 1 } else { count.push((c, 1)) } }
    let rank = |n: &str| if COMMON.contains(&n) { 0 } else if n.starts_with("vec_") || n.starts_with("mtx_") { 1 } else if n.starts_with("get_") || n.starts_with("is_") { 2 } else { 4 };
    let own = count.iter().enumerate().max_by_key(|(i, (n, c))| (rank(n), *c, -(*i as i32))).map(|(_, (n, _))| (rank(n), n.to_string()));
    if own.as_ref().is_some_and(|o| o.0 >= 3) || depth > 4 { return own }
    // only passes the work on
    let below = w.uses[k].iter().filter_map(|&u| if u == k { None } else { purpose(w, u, told, depth + 1) }).reduce(|a, b| if b.0 > a.0 { b } else { a });
    match (own, below) { (Some(a), Some(b)) => Some(if b.0 > a.0 { b } else { a }), (a, b) => a.or(b) }
}

/// A word for something only its type is known of.
fn kind_word(t: &Ty, flag: Option<bool>, other: &'static str) -> &'static str {
    match t {
        Ty::Int(..) if flag == Some(true) => "flag",
        Ty::Ptr(e) if matches!(**e, Ty::Func(_) | Ty::Host(_)) => "callback",
        Ty::Ptr(e) if matches!(**e, Ty::Int(1, true)) => "text",
        Ty::Ptr(_) => "ptr",
        Ty::Array(e, _) if matches!(**e, Ty::Int(1, _)) => "buffer",
        Ty::Array(..) => "list",
        Ty::Float => "num",
        _ => other,
    }
}

/// Types of the variables, in the order `Visit` comes to them.
fn declared(v: &[Stmt], out: &mut Vec<Ty>) {
    for s in v {
        match s {
            Stmt::Decl(v) => out.push(v.ty.clone().unwrap_or(INT)),
            Stmt::Block(v) | Stmt::While(_, v) | Stmt::DoWhile(v, _) | Stmt::Switch(_, v) => declared(v, out),
            Stmt::If(arms, els) => { for (_, b) in arms { declared(b, out) } if let Some(b) = els { declared(b, out) } }
            Stmt::For { init, body, .. } => { if let Some(s) = init { declared(std::slice::from_ref(&**s), out) } declared(body, out) }
            _ => {}
        }
    }
}
