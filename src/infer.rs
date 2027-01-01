//! Finds out the types behind memory accesses: which places hold pointers, what structures and arrays look like.
//! Only the readability of the result depends on this: where types do not fit, the builder writes casts.

use crate::ast::*;
use crate::isa::{base, calc, kind};
use crate::low::{Ex, Order, THREAD};
use crate::lower::Dialect;
use crate::tree::{each, Ct, N};
use std::collections::{BTreeMap, HashMap, HashSet};

pub type Id = usize;

/// In place of a structure: a text.
pub const TEXT: usize = usize::MAX;

/// A game function that gets a structure: number, structure, positions of the kind and of the pointer in it, what is there by kind.
pub struct Command { pub host: u32, pub shape: usize, pub kind: i32, pub data: u32, pub kinds: Vec<(i64, usize)> }

#[derive(Default, Clone, Debug)]
struct Node {
    /// How often a place was read or written with each kind.
    kinds: BTreeMap<u8, u32>,
    /// What a pointer stored here points to.
    ptr: Option<Id>,
    sig: Option<Sig>,
    members: BTreeMap<u32, Id>,
    /// Array: size (0: unknown) and type of its elements, greatest common divisor of constant positions.
    elem: Option<(u32, Id)>,
    gcd: u32,
    /// Known size (elements of arrays, copies).
    size: u32,
    /// Its structure is known.
    fixed: bool,
    /// The structure of the game it is.
    given: Option<usize>,
}

/// Positions of an interrupt function that handle one kind of interrupt: from, to, kind.
type Spans = Vec<(u32, u32, i64)>;

#[derive(Clone, Debug)]
struct Sig { host: bool, ret: Id, params: Vec<Id> }

/// What an expression gives.
#[derive(Clone, Copy, Debug)]
pub enum V {
    None,
    /// Like the contents of this place.
    Content(Id),
    /// Address of this place.
    Addr(Id),
}

#[derive(Clone, Debug)]
pub struct Slot { pub off: i32, pub size: i32, pub node: Id }

/// A piece of the stack frame made by one declaration.
#[derive(Clone, Copy)]
struct Chunk { at: u32, lo: i32, hi: i32 }

#[derive(Default)]
pub struct Infer {
    d: Dialect,
    /// Host functions that take the address of a known structure.
    taken: HashMap<u32, Vec<(Option<i64>, usize, Option<Id>)>>,
    /// Structures of the game.
    known: HashMap<usize, Id>,
    /// Interrupt functions, the parameter with the arguments and what these are.
    pub events: HashMap<i64, usize>,
    event_nodes: HashMap<i64, Id>,
    /// The battle events may be those of Xillia 2.
    pub either: bool,
    pub handlers: HashMap<u32, u32>,
    /// What the event functions of a menu get.
    pub event_data: Option<usize>,
    /// Game functions that get a structure with a kind and a pointer to data that depends on it.
    pub commands: Vec<Command>,
    /// The one each function of the script uses and the structure of its data.
    command: HashMap<u32, (usize, usize)>,
    spans: HashMap<u32, Spans>,
    /// Position of the statement.
    pub at: u32,
    /// What a script may keep in the memory a function gives.
    pub buffers: (u32, Vec<usize>),
    nodes: Vec<Node>,
    up: Vec<Id>,
    /// Sizes the code gives with sizeof.
    stated: Vec<(Id, u32)>,
    funcs: HashMap<u32, Id>,
    hosts: HashMap<u32, Id>,
    /// data section offset
    globals: BTreeMap<u32, Id>,
    /// function, declaration, frame offset
    locals: HashMap<(u32, u32), BTreeMap<i32, Id>>,
    /// Frame offsets of the declarations.
    rooms: HashMap<u32, (i32, i32)>,
    /// Second pass: values flow between places.
    flow: bool,
    func: u32,
    chunks: Vec<Chunk>,
    target: Vec<Id>,
    types: HashMap<Id, Ty>,
    pub structs: Types,
    /// Types of places that are elements of a certain size.
    sized: HashMap<(Id, u32), Ty>,
    /// Structures only pointers were seen of so far, and the ones being laid out.
    pending: BTreeMap<usize, (Id, Node)>,
    open: HashSet<usize>,
    /// Host functions that get an address first.
    pub addressed: HashSet<u32>,
    /// Functions that return a structure: (host, id)
    by_value: HashSet<(bool, u32)>,
    /// Functions whose result is used.
    valued: HashSet<(bool, u32)>,
    /// Kinds of returned values without a conversion: 1 number, 2 float, 4 converted.
    raw: HashMap<u32, u8>,
}

impl Infer {
    pub fn new(d: Dialect) -> Infer { Infer { d, ..Default::default() } }
    fn new_node(&mut self) -> Id {
        self.nodes.push(Node::default());
        self.up.push(self.nodes.len() - 1);
        self.nodes.len() - 1
    }
    pub fn find(&self, mut a: Id) -> Id { while self.up[a] != a { a = self.up[a] } a }

    fn n(&mut self, a: Id) -> &mut Node { let a = self.find(a); &mut self.nodes[a] }

    pub fn pointee(&mut self, a: Id) -> Id {
        if let Some(p) = self.n(a).ptr { return self.find(p) }
        let p = self.new_node();
        self.n(a).ptr = Some(p);
        p
    }

    pub fn member(&mut self, a: Id, off: u32) -> Id {
        if off == 0 { return self.find(a) }
        if let Some(&m) = self.n(a).members.get(&off) { return self.find(m) }
        let m = self.new_node();
        self.n(a).members.insert(off, m);
        m
    }

    fn elem(&mut self, a: Id, size: u32) -> Id {
        match self.n(a).elem {
            Some((s, e)) => { if s == 0 && size != 0 { self.n(a).elem = Some((size, e)) } self.find(e) }
            None => {
                let e = self.new_node();
                self.n(a).elem = Some((size, e));
                e
            }
        }
    }

    fn sig(&mut self, a: Id, host: bool) -> Sig {
        if let Some(s) = &self.n(a).sig { return s.clone() }
        let s = Sig { host, ret: self.new_node(), params: vec![] };
        self.n(a).sig = Some(s.clone());
        s
    }

    pub fn func(&mut self, k: u32) -> Id {
        if let Some(&f) = self.funcs.get(&k) { return f }
        let f = self.new_node();
        self.sig(f, false);
        self.funcs.insert(k, f);
        f
    }
    fn param(&mut self, f: Id, i: usize) -> Id {
        let mut s = self.sig(f, false);
        while s.params.len() <= i { let p = self.new_node(); s.params.push(p) }
        let p = s.params[i];
        self.n(f).sig = Some(s);
        p
    }

    fn main_kind(&self, a: Id) -> Option<u8> {
        self.nodes[self.find(a)].kinds.iter().max_by_key(|x| *x.1).map(|x| *x.0)
    }

    /// Can both be the same type?
    fn fits(&self, a: Id, b: Id, seen: &mut HashSet<(Id, Id)>) -> bool {
        let (a, b) = (self.find(a), self.find(b));
        if a == b || !seen.insert((a, b)) { return true }
        let (x, y) = (&self.nodes[a], &self.nodes[b]);
        // a structure of the game stays what it is
        if x.given.is_some() && y.given.is_some() { return x.given == y.given }
        for (p, q) in [(x, y), (y, x)] {
            if p.given.is_some() && !p.fixed { return q.sig.is_none() && q.elem.is_none() && q.size <= p.size && q.members.keys().next_back().is_none_or(|&m| m < p.size) }
        }
        if let (Some(k), Some(l)) = (self.main_kind(a), self.main_kind(b)) && k != l { return false }
        for (p, q) in [(x, y), (y, x)] {
            if p.fixed && (q.elem.is_some() || q.ptr.is_some() || q.sig.is_some()) { return false }
            if p.ptr.is_some() || p.sig.is_some() {
                if q.kinds.keys().any(|&k| k != kind::S4) { return false }
            }
            if p.sig.is_some() && (!q.members.is_empty() || q.elem.is_some()) { return false }
            if p.size > 0 && q.members.keys().next_back().is_some_and(|&m| m >= p.size) { return false }
            if let Some((s, _)) = p.elem && s > 0 && q.size > 0 && p.members.is_empty() && q.size % s != 0 { return false }
        }
        if x.size > 0 && y.size > 0 && x.size != y.size { return false }
        if let (Some((s, e)), Some((t, f))) = (x.elem, y.elem) {
            if s != t && s != 0 && t != 0 { return false }
            if !self.fits(e, f, seen) { return false }
        }
        if let (Some(p), Some(q)) = (x.ptr, y.ptr) && !self.fits(p, q, seen) { return false }
        x.members.iter().all(|(o, m)| y.members.get(o).is_none_or(|n| self.fits(*m, *n, seen)))
    }

    pub fn union(&mut self, a: Id, b: Id) -> bool {
        let (a, b) = (self.find(a), self.find(b));
        if a == b { return true }
        if !self.fits(a, b, &mut HashSet::new()) { return false }
        self.merge(a, b);
        true
    }

    fn merge(&mut self, a: Id, b: Id) {
        let (a, b) = (self.find(a), self.find(b));
        if a == b { return }
        self.up[b] = a;
        let y = std::mem::take(&mut self.nodes[b]);
        let x = &mut self.nodes[a];
        for (k, n) in y.kinds { *x.kinds.entry(k).or_default() += n }
        x.size = x.size.max(y.size);
        x.fixed |= y.fixed;
        x.given = x.given.or(y.given);
        x.gcd = gcd(x.gcd, y.gcd);
        let mut todo = vec![];
        match (x.ptr, y.ptr) { (Some(p), Some(q)) => todo.push((p, q)), (None, q) => x.ptr = q, _ => {} }
        match (x.elem, y.elem) {
            (Some((s, e)), Some((t, f))) => { x.elem = Some((if s == 0 { t } else { s }, e)); todo.push((e, f)) }
            (None, q) => x.elem = q,
            _ => {}
        }
        for (o, m) in y.members {
            match x.members.get(&o) { Some(&n) => todo.push((n, m)), None => { x.members.insert(o, m); } }
        }
        match (&mut x.sig, y.sig) {
            (Some(s), Some(t)) => {
                todo.push((s.ret, t.ret));
                for (i, p) in t.params.iter().enumerate() { if let Some(&q) = s.params.get(i) { todo.push((q, *p)) } else { s.params.push(*p) } }
            }
            (s @ None, t) => *s = t,
            _ => {}
        }
        for (p, q) in todo { self.union(p, q); }
    }

    /// The address of an array is the address of its first element.
    fn decay(&self, a: Id) -> Id {
        let mut a = self.find(a);
        for _ in 0..8 {
            let Some((_, e)) = self.nodes[a].elem else { break };
            if !self.nodes[a].members.is_empty() { break }
            a = self.find(e);
        }
        a
    }

    /// A value is stored into a place.
    fn store(&mut self, v: V, to: Id) {
        if !self.flow { return }
        match v {
            V::None => {}
            V::Content(a) => {
                let (a, to) = (self.find(a), self.find(to));
                // the pointer a structure begins with
                if [a, to].iter().any(|&n| self.nodes[n].given.is_some() || !self.nodes[n].members.is_empty()) {
                    // scripts keep functions in members that are numbers in their data
                    let function = |s: &Self, n: Id| s.nodes[n].ptr.is_some_and(|p| s.nodes[s.find(p)].sig.is_some());
                    if [a, to].iter().all(|&n| self.nodes[n].given.is_none()) && (function(self, a) || function(self, to)) { return }
                    if let (Some(p), Some(q)) = (self.nodes[a].ptr, self.nodes[to].ptr) { self.union(p, q); }
                    else if let Some(p) = self.nodes[a].ptr { if self.main_kind(to).is_none_or(|k| k == kind::S4) { self.n(to).ptr = Some(p) } }
                    else if let Some(p) = self.nodes[to].ptr && self.nodes[a].given.is_none() && self.main_kind(a).is_none_or(|k| k == kind::S4) { self.n(a).ptr = Some(p) }
                    else if self.main_kind(to).is_none() && let Some(k) = self.main_kind(a) { self.n(to).kinds.insert(k, 1); }
                    return;
                }
                // a number, maybe the first member of a structure: says nothing about what is around it
                let number = |s: &Self, n: Id| s.main_kind(n).is_some_and(|k| k != kind::S4) || !s.nodes[n].members.is_empty() && s.nodes[n].ptr.is_none();
                if number(self, a) || number(self, to) {
                    if self.main_kind(to).is_none() && let Some(k) = self.main_kind(a) { self.n(to).kinds.insert(k, 1); }
                    return;
                }
                self.union(a, to);
            }
            V::Addr(a) => {
                if self.main_kind(to).is_some_and(|k| k != kind::S4) { return }
                let p = self.pointee(to);
                let (p, a) = (self.decay(p), self.decay(a));
                self.union(p, a);
            }
        }
    }

    // ---- code

    fn local(&mut self, off: i32) -> Id {
        let c = self.chunks.iter().rev().find(|c| off > c.lo && off <= c.hi).copied().unwrap_or(Chunk { at: u32::MAX, lo: 0, hi: 0 });
        let key = (self.func, c.at);
        if let Some(&n) = self.locals.entry(key).or_default().get(&off) { return self.find(n) }
        let n = self.new_node();
        self.locals.get_mut(&key).unwrap().insert(off, n);
        n
    }

    pub fn global(&mut self, off: u32) -> Id {
        if let Some(&g) = self.globals.get(&off) { return self.find(g) }
        let n = self.new_node();
        self.globals.insert(off, n);
        n
    }

    fn fparam(&mut self, i: u32) -> Id {
        let f = self.func(self.func);
        self.param(f, i as usize)
    }

    /// The place an address expression means.
    pub fn place(&mut self, e: &Ex) -> Id {
        match self.value(e) {
            V::Addr(p) => p,
            V::Content(n) => { let p = self.pointee(n); self.find(p) }
            V::None => self.new_node(),
        }
    }

    pub fn values<'a>(&mut self, v: impl IntoIterator<Item = &'a Ex>) { for e in v { self.value(e); } }

    pub fn value(&mut self, e: &Ex) -> V {
        if let Some(k) = called(e) { self.valued.insert(k); }
        match e {
            Ex::Const(..) => V::None,
            Ex::Target => match self.target.last() { Some(&t) => V::Addr(self.find(t)), None => V::None },
            Ex::Addr(b, o, _) => match b & 15 {
                base::CODE => V::Addr(self.func(*o as u32)),
                base::DATA => V::Addr(self.global(*o as u32)),
                base::TEXT => {
                    let n = self.new_node();
                    self.n(n).kinds.insert(kind::S1, 1);
                    V::Addr(n)
                }
                base::ARGS if *o == -8 || *o == 0 && *b >> 4 == 0 => {
                    let n = self.new_node();
                    if *o < 0 { self.n(n).kinds.insert(kind::U4, 1); }
                    V::Addr(n)
                }
                base::ARGS | base::FRAME if b & 15 == base::ARGS || *o >= self.d.args() => {
                    let p = self.fparam(if b & 15 == base::ARGS { *o as u32 / 8 } else { ((*o - self.d.args()) / self.d.cell()) as u32 });
                    if b >> 4 != 0 && !self.flow { *self.n(p).kinds.entry(b >> 4).or_default() += 1 }
                    V::Addr(p)
                }
                _ => V::Addr(self.local(-o)),
            },
            Ex::Load(k, a) => {
                let p = self.access(a, *k);
                if self.event(a) {
                    let kind = self.spans.get(&self.func).and_then(|s| s.iter().rev().find(|s| s.0 <= self.at && self.at < s.1)).map(|s| s.2);
                    let n = self.new_node();
                    if let Some(&e) = kind.and_then(|k| self.event_nodes.get(&k)) { self.n(n).ptr = Some(e) }
                    return V::Content(n);
                }
                V::Content(p)
            }
            Ex::Un(_, k, a) => { self.operand(a, *k); V::None }
            Ex::Cast(from, _, a) => { self.operand(a, from & 3); V::None }
            // 1.02: p + i
            Ex::Bin { op: calc::ADD, kl: 0, kr: 0, l, r, ord: Order::LateLeft } if self.d.v1 => {
                let v = self.value(l);
                let known = match v { V::Addr(_) => true, V::Content(n) => self.nodes[self.find(n)].ptr.is_some(), V::None => false };
                match &**r {
                    Ex::Const(..) if known => v,
                    Ex::Bin { op: calc::MUL, .. } if known => self.add(v, 1, l, r, Order::Normal),
                    r => { self.value(r); V::None }
                }
            }
            Ex::Bin { op, kl, kr, l, r, ord } => {
                if *op == calc::ADD && *kr == 0 && (*kl == 1 || *kl == 0 && !matches!(ord, Order::Swap | Order::LateLeft)) {
                    let v = self.value(l);
                    return self.add(v, *kl, l, r, *ord);
                }
                for (k, e) in [(kl, l), (kr, r)] { self.operand(e, *k); }
                V::None
            }
            Ex::Assign { op, kd, kv, dst, val, .. } => {
                let p = self.access(dst, *kd);
                let v = self.operand(val, *kv);
                if *op == calc::SET { if !self.command(v, p) { self.store(v, p) } }
                V::Content(p)
            }
            Ex::Init { kd, kv, dst, val, .. } => {
                let v = self.operand(val, *kv);
                let p = self.access(dst, *kd);
                self.store(v, p);
                V::Content(p)
            }
            Ex::Host(f, args) => {
                let vals: Vec<V> = args.iter().map(|a| self.value(a)).collect();
                match &**f {
                    f if *f == THREAD => {
                        if let Some(V::Addr(f)) = vals.first() { for (i, v) in vals.iter().enumerate().skip(4) { let p = self.param(*f, i - 4); self.store(*v, p) } }
                        V::None
                    }
                    Ex::Const(id, _) => {
                        let id = (*id & 0xffff) as u32;
                        if match vals.first() { Some(V::Addr(_)) => true, Some(V::Content(n)) => self.nodes[self.find(*n)].ptr.is_some(), _ => false } { self.addressed.insert(id); }
                        for (when, k, n) in self.taken.get(&id).cloned().unwrap_or_default() {
                            if when.is_some() && !matches!(args.get(1), Some(Ex::Const(c, _)) if Some(*c) == when) { continue }
                            let text = n.is_none();
                            let n = n.unwrap_or_else(|| { let n = self.new_node(); self.scalar(n, &Ty::Int(1, true)); n });
                            match vals.get(k) {
                                Some(V::Addr(a)) => { let (n, a) = (self.decay(n), self.decay(*a)); self.union(n, a); }
                                // what it is must be known before values are followed
                                Some(V::Content(a)) if text => if self.main_kind(*a).is_none_or(|k| k == kind::S4) { let p = self.pointee(*a); let p = self.decay(p); self.union(p, n); }
                                Some(V::Content(a)) => self.store(V::Addr(n), *a),
                                _ => {}
                            }
                        }
                        let h = match self.hosts.get(&id) { Some(&h) => h, None => { let h = self.new_node(); self.hosts.insert(id, h); h } };
                        V::Content(self.sig(h, true).ret)
                    }
                    f => {
                        let p = self.place(f);
                        V::Content(self.sig(p, true).ret)
                    }
                }
            }
            Ex::Call(f, args) => {
                let f = self.place(f);
                self.sig(f, false);
                for (i, a) in args.iter().enumerate() {
                    let v = self.value(a);
                    let p = self.param(f, i);
                    self.store(v, p);
                }
                V::Content(self.sig(f, false).ret)
            }
            Ex::Fill(a, v, n, _) => {
                let p = self.place(a);
                self.value(v);
                if let Ex::Const(n, _) = &**n { let q = self.n(p); q.size = q.size.max(*n as u32) }
                V::Addr(p)
            }
            Ex::Copy { dst, src, n, kv, .. } => {
                if *kv == 0 {
                    match &**src {
                        Ex::Call(f, _) if let Ex::Addr(base::CODE, k, _) = **f => { self.by_value.insert((false, k as u32)); }
                        Ex::Host(f, _) if let Ex::Const(k, _) = **f => { self.by_value.insert((true, k as u32 & 0xffff)); }
                        _ => {}
                    }
                }
                let (s, d) = (self.place(src), self.place(dst));
                if let Ex::Const(n, _) = &**n && !matches!(**src, Ex::Addr(base::TEXT, ..)) {
                    for x in [s, d] { let q = self.n(x); q.size = q.size.max(*n as u32) }
                    if self.flow { self.union(d, s); }
                }
                V::Addr(d)
            }
            Ex::Cond(c, a, b) => {
                self.values(c);
                let (a, b) = (self.value(a), self.value(b));
                match (a, b) { (V::None, v) | (v, V::None) => v, (a, _) => a }
            }
            Ex::Sized(a, n) => { let p = self.place(a); self.stated.push((p, *n as u32)); V::None }
            Ex::And(v) | Ex::Or(v) | Ex::Seq(v) => { self.values(v); V::None }
        }
    }

    fn operand(&mut self, e: &Ex, k: u8) -> V {
        if k >= 4 { return V::Content(self.access(e, k)) }
        let v = self.value(e);
        // the class of a result shows its type
        if !self.flow && matches!(e, Ex::Call(..) | Ex::Host(..)) && let V::Content(n) = v { *self.n(n).kinds.entry(12 + k).or_default() += 1 }
        v
    }

    fn access(&mut self, a: &Ex, k: u8) -> Id {
        let p = self.place(a);
        if !self.flow {
            // parameters show their type
            let param = matches!(a, Ex::Addr(b, o, _) if b & 15 == base::ARGS && *o >= 0 || b & 15 == base::FRAME && *o >= self.d.args());
            *self.n(p).kinds.entry(k).or_default() += if param { 1000 } else { 1 };
        }
        p
    }

    fn add(&mut self, v: V, kl: u8, l: &Ex, r: &Ex, ord: Order) -> V {
        let num = match r { Ex::Const(c, _) if !(self.d.v1 && kl == 1) => Some(*c), _ => None };
        // index: a value times the element size, or a byte array
        let (idx, size) = match r {
            Ex::Bin { op: calc::MUL, kl: a, kr: b, l: i, r: n, ord: Order::Normal } if (*a, *b) == (1 - kl, 0) || (*a, *b) == (0, 1) =>
                if let Ex::Const(n, _) = **n { (Some(&**i), n as u32) } else { (None, 1) },
            r => (Some(r), 1),
        };
        if num.is_none() && let Some(i) = idx { self.value(i); } else if num.is_none() { self.value(r); }
        if kl == 0 {
            // &a[i]
            if num.is_none() || ord == Order::LateLoad {
                return match v {
                    V::Addr(p) => V::Addr(self.elem(p, size)),
                    V::Content(n) if size > 1 || matches!(l, Ex::Load(..)) => { let p = self.pointee(n); if size > 1 { self.sized(p, size) } V::Addr(p) }
                    _ => V::None,
                };
            }
            let c = num.unwrap();
            return match v {
                V::Addr(p) => V::Addr(self.member(p, c as u32)),
                V::Content(n) if self.pointer_like(l) || self.nodes[self.find(n)].ptr.is_some() => { let p = self.pointee(n); V::Addr(self.member(p, c as u32)) }
                _ => V::None,
            };
        }
        if let Some(c) = num {
            return match v {
                V::Addr(p) => {
                    let e = self.elem(p, 0);
                    let g = self.n(p); g.gcd = gcd(g.gcd, c.unsigned_abs() as u32);
                    V::Addr(e)
                }
                V::Content(n) if matches!(l, Ex::Load(kind::S4, _)) || self.nodes[self.find(n)].ptr.is_some() => { let p = self.pointee(n); let g = self.n(p); g.gcd = gcd(g.gcd, c.unsigned_abs() as u32); V::Addr(p) }
                _ => V::None,
            };
        }
        match v {
            V::Addr(p) => V::Addr(self.elem(p, size)),
            V::Content(n) if ord == Order::LateLoad => { let p = self.pointee(n); self.sized(p, size); V::Addr(p) }
            V::Content(n) if matches!(l, Ex::Load(kind::S4, _)) => { let p = self.pointee(n); V::Addr(self.elem(p, size)) }
            V::Content(n) if self.nodes[self.find(n)].ptr.is_some() => { let p = self.pointee(n); self.sized(p, size); V::Addr(p) }
            _ => V::None,
        }
    }

    fn sized(&mut self, p: Id, size: u32) {
        let n = self.n(p);
        if n.size == 0 && n.members.keys().next_back().is_none_or(|&m| m < size) { n.size = size }
    }

    /// Member access through this value: a variable read in a separate step.
    fn pointer_like(&self, l: &Ex) -> bool { matches!(l, Ex::Load(kind::S4, _)) }

    pub fn walk(&mut self, v: &[N], mut depth: i32) {
        let mark = self.chunks.len();
        for n in v { self.stmt(n.at, &n.ct, &mut depth) }
        self.chunks.truncate(mark);
    }

    /// Body of a statement: without braces it is no block in 2.01.
    fn part(&mut self, v: &[N], depth: &mut i32) {
        if !self.d.v2 { return self.walk(v, *depth) }
        for n in v { self.stmt(n.at, &n.ct, depth) }
    }

    /// Does an interrupt function read its second argument here?
    fn event(&self, a: &Ex) -> bool { self.handlers.get(&self.func).is_some_and(|&p| argument(a, self.d.args(), self.d.cell()) == Some((p, 4))) }

    /// The data of a command is set.
    fn command(&mut self, v: V, to: Id) -> bool {
        let (true, V::Addr(a), Some(&(c, k))) = (self.flow, v, self.command.get(&self.func)) else { return false };
        let (s, at) = (self.commands[c].shape, self.commands[c].data);
        let n = self.build(s);
        let n = self.member(n, at);
        if self.find(n) != self.find(to) { return false }
        let (n, a) = (self.build(k), self.decay(a));
        self.union(n, a)
    }

    /// Finds the parts of an interrupt function for one kind of interrupt.
    fn split(&self, v: &[N], end: u32, p: u32, out: &mut Spans) {
        let kind = |e: &Ex| matches!(e, Ex::Load(_, a) if argument(a, self.d.args(), self.d.cell()) == Some((p, 0)));
        for (i, n) in v.iter().enumerate() {
            let end = v.get(i + 1).map(|n| n.at).unwrap_or(end);
            match &n.ct {
                Ct::Switch { val, body, cases, default } => {
                    if kind(val) {
                        let mut at: Vec<(u32, Option<i64>)> = cases.iter().map(|c| (c.2, if let (Ex::Const(k, _), None) = (&c.0, &c.1) { Some(*k) } else { None })).collect();
                        at.extend(default.iter().map(|d| (*d, None)));
                        at.sort();
                        for (j, &(from, k)) in at.iter().enumerate() {
                            let to = at.get(j + 1).map(|x| x.0).unwrap_or(end);
                            // several kinds for one part
                            let k = if j > 0 && at[j - 1].0 == from || to == from { None } else { k };
                            out.push((from, to, k.unwrap_or(-1)));
                        }
                    }
                    self.split(body, end, p, out)
                }
                Ct::If(arms, els) => {
                    let starts: Vec<u32> = arms.iter().map(|a| &a.1).chain(els).map(|b| b.first().map(|n| n.at).unwrap_or(end)).collect();
                    for (j, (c, b)) in arms.iter().enumerate() {
                        let to = starts.get(j + 1).copied().unwrap_or(end);
                        if let [Ex::Bin { op: 17, l, r, .. }] = &c[..] {
                            for (x, y) in [(l, r), (r, l)] { if let (true, Ex::Const(k, _)) = (kind(x), &**y) { out.push((starts[j], to, *k)) } }
                        }
                        self.split(b, to, p, out)
                    }
                    if let Some(b) = els { self.split(b, end, p, out) }
                }
                Ct::Block(b) | Ct::Forever(b) | Ct::While(_, b) | Ct::DoWhile(_, b) | Ct::For { body: b, .. } | Ct::OldFor { body: b, .. } => self.split(b, end, p, out),
                _ => {}
            }
        }
    }

    fn stmt(&mut self, at: u32, s: &Ct, depth: &mut i32) {
        self.at = at;
        match s {
            Ct::Decl { size, init } => {
                self.rooms.insert(at, (*depth, *depth + size));
                self.chunks.push(Chunk { at, lo: *depth, hi: *depth + size });
                *depth += size;
                let n = self.local(*depth);
                // 1.02: every variable has its own place
                if self.d.v1 {
                    let n = self.n(n);
                    if !n.members.is_empty() || n.elem.is_some() { n.size = n.size.max(*size as u32) }
                }
                if let Some(i) = init { self.stmt(at, i, depth) }
            }
            Ct::LateDecl { size, init } => {
                self.chunks.push(Chunk { at, lo: *depth, hi: *depth + size });
                *depth += size;
                self.value(init);
            }
            Ct::OpenDecl { size, items } => {
                self.chunks.push(Chunk { at, lo: *depth, hi: *depth + size });
                *depth += size;
                self.values(items);
            }
            Ct::Block(b) => self.walk(b, *depth),
            Ct::Forever(b) => self.part(b, depth),
            Ct::Expr(e) | Ct::Pop(e) => {
                let key = called(e);
                let known = key.is_some_and(|k| self.valued.contains(&k));
                self.value(e);
                if let Some(k) = key && !known && !self.d.v2 { self.valued.remove(&k); }
            }
            // the value is thrown away in a step of its own: there is one
            Ct::Void(e) => { let k = called(e); let known = k.is_some_and(|k| self.valued.contains(&k)); self.value(e); if let Some(k) = k && !known { self.valued.remove(&k); } }
            Ct::Comma(v) => self.values(v),
            Ct::Return(Some(e)) => {
                *self.raw.entry(self.func).or_default() |= match e {
                    Ex::Cast(4.., ..) => 4,
                    Ex::Load(k, _) => if *k == kind::F4 { 2 } else { 1 },
                    Ex::Bin { op: ..17, kl, kr, .. } => if kl & 3 == 2 || kr & 3 == 2 { 2 } else { 1 },
                    Ex::Const(v, 5) if *v as i16 as i64 == *v => 2,
                    Ex::Const(_, ..5) => 1,
                    _ => 8,
                };
                let v = self.value(e);
                let f = self.func(self.func);
                let r = self.sig(f, false).ret;
                // conversion to the type of the result
                let k = match e { Ex::Cast(from, to, _) if *from >= 4 => Some(*to), Ex::Load(k, _) => Some(*k), _ => None };
                if let Some(k) = k && !self.flow { *self.n(r).kinds.entry(k).or_default() += 1000 }
                self.store(v, r);
            }
            Ct::If(a, e) => {
                for (c, b) in a { self.values(c); self.part(b, depth) }
                if let Some(b) = e { self.part(b, depth) }
            }
            Ct::While(c, b) | Ct::DoWhile(c, b) => { self.values(c); self.part(b, depth) }
            Ct::For { cond, body, inc } | Ct::OldFor { cond, inc, body } => {
                self.values(cond);
                if let Some(i) = inc { self.stmt(at, i, depth) }
                self.part(body, depth);
            }
            Ct::Switch { val, body, .. } => { self.value(val); self.part(body, depth) }
            Ct::Aggr(_, d, items) => {
                let p = self.place(d);
                self.target.push(p);
                self.values(items);
                self.target.pop();
            }
            Ct::Temp(n, items, s) => {
                self.chunks.push(Chunk { at: at | 0x8000_0000, lo: *depth, hi: *depth + n });
                self.values(items);
                self.stmt(at, s, depth);
                self.chunks.pop();
            }
            Ct::Return(None) | Ct::Break | Ct::Continue | Ct::Goto(_) | Ct::Label => {}
        }
    }

    /// Everything about one script. `map`: positions of pointers in the data and what they point to.
    /// Types known beforehand: of what a host function returns or of its first argument.
    pub fn known(&mut self, types: Types, returned: &[(u32, usize)], taken: &[(u32, Option<i64>, usize, usize)]) {
        self.structs = types;
        for &(h, when, i, k) in taken {
            let n = (k != TEXT).then(|| self.build(k));
            self.taken.entry(h).or_default().push((when, i, n));
        }
        for &(h, k) in returned {
            let f = self.new_node();
            self.hosts.insert(h, f);
            let r = self.sig(f, true).ret;
            let n = self.build(k);
            self.n(r).ptr = Some(n);
        }
        for (e, k) in self.events.clone() {
            let n = if e == 2 && self.either { self.new_node() } else { self.build(k) };
            self.event_nodes.insert(e, n);
        }
    }

    /// The place of a structure of the game with all its members.
    fn build(&mut self, k: usize) -> Id {
        if let Some(&n) = self.known.get(&k) { return n }
        let n = self.new_node();
        self.known.insert(k, n);
        let d = self.structs.structs[k].clone();
        self.nodes[n].given = Some(k);
        self.nodes[n].size = d.size;
        fn number(t: &Ty) -> bool { match t { Ty::Array(t, _) => number(t), t => *t == Ty::Float } }
        // small ones are used for what is not known to be one
        self.nodes[n].fixed = d.fields.iter().all(|f| f.ty == Ty::Float) || d.fields.len() == 1 && number(&d.fields[0].ty);
        if self.nodes[n].fixed { self.nodes[n].kinds.insert(kind::F4, 1); }
        let fixed = self.nodes[n].fixed;
        for f in &d.fields {
            if fixed { if f.off > 0 { let m = self.member(n, f.off); self.n(m).kinds.insert(kind::F4, 1); } continue }
            if f.off == 0 { if f.ty.scalar() { self.scalar(n, &f.ty) } continue }
            let m = self.shape(&f.ty);
            self.nodes[n].members.insert(f.off, m);
        }
        n
    }
    fn scalar(&mut self, n: Id, t: &Ty) {
        if let Ty::Ptr(t) = t { let p = self.shape(t); self.n(n).ptr = Some(p); }
        self.n(n).kinds.insert(match t.clone() { Ty::Ptr(_) | INT => kind::S4, Ty::Float => kind::F4, UINT => kind::U4, t => t.kind() }, 1000);
    }
    fn shape(&mut self, t: &Ty) -> Id {
        match t {
            Ty::Struct(k) => self.build(*k),
            Ty::Array(e, c) => {
                let n = self.new_node();
                let s = self.structs.size(e);
                let e = self.shape(e);
                self.nodes[n].elem = Some((s, e));
                self.nodes[n].size = s * c;
                n
            }
            t => { let n = self.new_node(); if t.scalar() { self.scalar(n, t) } n }
        }
    }

    /// The flags of a battle event show the game: 34 to 3c in Xillia, 38 to 41 in Xillia 2.
    fn battle(&mut self) {
        if !self.either { return }
        let n = self.find(self.event_nodes[&2]);
        let flags: Vec<u32> = self.nodes[n].members.range(0x34..).map(|m| *m.0).collect();
        let second = !flags.iter().any(|&o| o < 0x38 || o == 0x3b) && !flags.is_empty();
        let g = self.build(self.events[&if second { crate::hosts::BATTLE2 } else { 2 }]);
        self.union(g, n);
        self.event_nodes.insert(2, g);
    }

    /// What a script keeps in the memory of its gadget: the only structure all accesses fit.
    fn buffer(&mut self) {
        let Some(&h) = self.hosts.get(&self.buffers.0) else { return };
        let r = self.sig(h, true).ret;
        let Some(p) = self.n(r).ptr else { return };
        let p = self.find(p);
        if self.nodes[p].given.is_some() || self.nodes[p].members.len() < 2 { return }
        let fit: Vec<usize> = self.buffers.1.iter().copied().filter(|&k| {
            let d = &self.structs.structs[k];
            let x = &self.nodes[p];
            x.size <= d.size && x.elem.is_none() && x.members.iter().all(|(&o, &m)| d.fields.iter().any(|f| {
                let t = match &f.ty { Ty::Array(t, _) => &**t, t => t };
                let s = self.structs.size(t);
                let part = matches!(t, Ty::Struct(_));
                o >= f.off && o < f.off + self.structs.size(&f.ty) && (part || (o - f.off).is_multiple_of(s) && self.main_kind(m).is_none_or(|k| self.structs.size(&Ty::of_kind(k)) == s && (Ty::of_kind(k) == Ty::Float) == (*t == Ty::Float)))
            }))
        }).collect();
        if let [k] = fit[..] { let n = self.build(k); self.union(n, p); }
    }

    pub fn run(&mut self, funcs: &[(u32, Vec<N>)], data_size: u32, pointers: &[(u32, Target)]) {
        if let Some(data) = self.event_data {
            // they may hand it on to others
            let mut new: Vec<u32> = self.handlers.keys().copied().collect();
            while let Some(k) = new.pop() {
                let Some((_, f)) = funcs.iter().find(|f| f.0 == k) else { continue };
                let (p, n) = (self.func(k), self.build(data));
                let p = self.param(p, 0);
                self.n(p).ptr = Some(n);
                each(f, &mut |e| if let Ex::Call(g, a) = e && let Ex::Addr(base::CODE, g, _) = &**g && let [a] = &a[..] && argument(a, self.d.args(), self.d.cell()) == Some((0, 0)) && self.handlers.insert(*g as u32, 0).is_none() { new.push(*g as u32) });
            }
        }
        for (n, Command { host, kind, kinds, .. }) in self.commands.iter().enumerate() {
            for (k, f) in funcs {
                let (mut given, mut set) = (vec![], HashMap::new());
                each(f, &mut |e| match e {
                    Ex::Host(_, a) if called(e) == Some((true, *host)) => given.push(if let Some(Ex::Addr(b, o, _)) = a.first() { Some((*b, *o + kind)) } else { None }),
                    Ex::Assign { op: calc::SET, dst, val, .. } if let (Ex::Addr(b, o, _), Ex::Const(c, _)) = (&**dst, &**val) => { set.insert((*b, *o), *c); }
                    _ => {}
                });
                if let [Some(at)] = given[..] && let Some(&(_, s)) = kinds.iter().find(|x| set.get(&at) == Some(&x.0)) { self.command.insert(*k, (n, s)); }
            }
        }
        for (i, (k, f)) in funcs.iter().enumerate() {
            let Some(&p) = self.handlers.get(k) else { continue };
            let mut v = vec![];
            self.split(f, funcs.get(i + 1).map(|f| f.0).unwrap_or(u32::MAX), p, &mut v);
            self.spans.insert(*k, v);
        }
        for (i, flow) in [false, true, true].into_iter().enumerate() {
            self.flow = flow;
            if i == 2 { self.buffer(); self.battle() }
            for (k, f) in funcs {
                self.func = *k;
                self.chunks.clear();
                self.walk(f, 0);
            }
            self.settle();
            self.regions(data_size, funcs);
            for &(o, t) in pointers { self.data_pointer(o, t) }
            self.settle();
        }
        self.regions(data_size, funcs);
        if !self.d.v1 && !self.d.v2 { self.grow() }
        for n in 0..self.nodes.len() { if self.up[n] == n && let Some(k) = self.nodes[n].given { self.types.insert(n, Ty::Struct(k)); } }
    }

    /// A structure on the stack goes on until the next variable, also where the script does not use the rest.
    fn grow(&mut self) {
        let mut most: HashMap<Id, u32> = HashMap::new();
        for (&(_, at), m) in &self.locals {
            let Some(&(lo, hi)) = self.rooms.get(&at) else { continue };
            let mut next = hi;
            let mut v: Vec<(i32, Id)> = m.iter().map(|(&o, &n)| (o, self.find(n))).filter(|x| x.0 > lo && x.0 <= hi).collect();
            v.sort_by_key(|x| -x.0);
            // from the lowest address; what lies inside of the one before is part of it
            let mut i = 0;
            while i < v.len() {
                let (o, n) = v[i];
                let size = self.extent(n) as i32;
                i += 1;
                while i < v.len() && v[i].0 > o - size { i += 1 }
                next = v.get(i).map(|x| x.0).unwrap_or(lo);
                let room = (o - next) as u32;
                most.entry(n).and_modify(|r| *r = room.min(*r)).or_insert(room);
            }
            let _ = next;
        }
        // not where it has less room elsewhere
        for (i, x) in self.nodes.iter().enumerate() {
            if self.up[i] != i { continue }
            if let Some((s, e)) = x.elem { most.remove(&self.find(e)); let _ = s; }
            let mut end = x.size;
            for (&o, &m) in x.members.iter().rev() {
                let m = self.find(m);
                if end <= o { most.remove(&m); } else if let Some(r) = most.get_mut(&m) { *r = (end - o).min(*r) }
                end = o;
            }
        }
        for (&o, &g) in &self.globals {
            let g = self.find(g);
            if let Some(r) = most.get_mut(&g) && let Some((&n, _)) = self.globals.range(o + 1..).find(|x| *x.0 >= o + self.extent(g)) { *r = (n - o).min(*r) }
        }
        for (n, room) in most {
            let have = self.extent(n);
            let x = &self.nodes[n];
            if x.fixed || x.size > 0 || x.elem.is_some() || x.members.is_empty() || have.next_multiple_of(8) >= room { continue }
            // x and y or x and z: a vector
            let vector = have <= 12 && room == 16 && [Some(&n), x.members.get(&4), x.members.get(&8)].iter().flatten().all(|&&m| self.main_kind(m) == Some(kind::F4));
            self.nodes[n].size = if vector { 12 } else { room };
            if vector { for o in [4, 8] { let m = self.member(n, o); self.n(m).kinds.entry(kind::F4).or_insert(1); } }
        }
    }

    /// The size the code gives for it with sizeof.
    pub fn stated(&self, a: Id) -> Option<u32> { self.stated.iter().find(|x| self.find(x.0) == self.find(a)).map(|x| x.1) }

    /// Nothing shows its type.
    pub fn unseen(&self, a: Id) -> bool {
        let a = self.find(a);
        let n = &self.nodes[a];
        n.kinds.is_empty() && n.ptr.is_none() && n.elem.is_none() && n.members.is_empty() && !self.types.contains_key(&a)
    }

    /// 2.01: a variable goes on until the next one the code uses.
    pub fn fill(&mut self, a: Id, room: u32) {
        let a = self.find(a);
        let n = &mut self.nodes[a];
        if !n.members.is_empty() && n.elem.is_none() && !self.types.contains_key(&a) { n.size = room }
    }

    fn data_pointer(&mut self, off: u32, t: Target) {
        let Some((&start, &g)) = self.globals.range(..=off).next_back() else { self.global(off); return self.data_pointer(off, t) };
        // into the structure or array that covers the position
        let mut p = self.find(g);
        let mut rest = off - start;
        if rest > 0 && self.extent(p) <= rest && self.nodes[p].elem.is_none() {
            p = self.global(off);
            rest = 0;
        }
        for _ in 0..8 {
            if let Some((s, e)) = self.nodes[p].elem && s > 0 && (self.nodes[p].members.is_empty() || rest < *self.nodes[p].members.keys().next().unwrap()) {
                rest %= s;
                p = self.find(e);
                continue;
            }
            if rest == 0 { break }
            let (o, m) = match self.nodes[p].members.range(..=rest).next_back() { Some((&o, &m)) => (o, self.find(m)), None => (0, p) };
            if o > 0 && (rest == o || self.extent(m) > rest - o) { p = m; rest -= o; continue }
            p = self.member(p, rest);
            rest = 0;
        }
        if rest != 0 || self.main_kind(p).is_some_and(|k| k != kind::S4) { return }
        let v = match t { Target::Data(d) => V::Addr(self.global(d)), Target::Code(c) => V::Addr(self.func(c)), Target::Text(_) => {
            let n = self.new_node();
            self.n(n).kinds.insert(kind::S1, 1);
            V::Addr(n)
        } };
        let f = std::mem::replace(&mut self.flow, true);
        self.store(v, p);
        self.flow = f;
    }

    /// Settles what offset 0 of structures and arrays of unknown element size mean.
    fn settle(&mut self) {
        for _ in 0..4 {
            let mut changed = false;
            for i in 0..self.nodes.len() {
                if self.up[i] != i { continue }
                if let Some((0, e)) = self.nodes[i].elem {
                    let g = self.nodes[i].gcd;
                    let e = self.find(e);
                    let s = match self.nodes[e].size { 0 => self.extent(e), s => s };
                    let s = if s > 0 && g % s == 0 { s } else { g };
                    if s > 0 { self.nodes[i].elem = Some((s, e)); changed = true }
                }
                // members of the first element
                if let Some((s, e)) = self.nodes[i].elem && s > 0 && !self.nodes[i].members.is_empty() {
                    let m: Vec<_> = self.nodes[i].members.iter().filter(|(o, _)| **o < s).map(|(o, m)| (*o, *m)).collect();
                    if m.len() == self.nodes[i].members.len() {
                        self.nodes[i].members.clear();
                        for (o, m) in m { let n = self.member(e, o); self.union(n, m); }
                        changed = true;
                    }
                }
            }
            if !changed { break }
        }
    }

    /// Smallest size that holds everything known about a place.
    fn extent(&self, a: Id) -> u32 { self.extent_in(a, &mut HashMap::new()) }
    fn extent_in(&self, a: Id, known: &mut HashMap<Id, u32>) -> u32 {
        let a = self.find(a);
        if let Some(&s) = known.get(&a) { return s }
        known.insert(a, 0);
        let n = &self.nodes[a];
        let mut s = n.kinds.keys().map(|&k| kind::size(k)).max().unwrap_or(0);
        if n.ptr.is_some() || n.sig.is_some() { s = s.max(4) }
        if let Some((e, x)) = n.elem { s = s.max(e).max(self.extent_in(x, known)) }
        for (&o, &m) in &n.members { s = s.max(o + self.extent_in(m, known)) }
        let s = s.max(n.size);
        known.insert(a, s);
        s
    }

    /// Variables referenced inside others become their members.
    fn regions(&mut self, data_size: u32, _: &[(u32, Vec<N>)]) {
        let _ = data_size;
        // in 2.01 members are never part of an address: every address is a variable
        if self.d.v2 { return }
        for _ in 0..6 {
            let mut changed = false;
            let mut join: Vec<(Id, u32, Id)> = vec![];
            let mut cur: Option<(u32, u32, Id)> = None;
            for (&o, &g) in &self.globals {
                let g = self.find(g);
                if let Some((start, end, p)) = cur && o < end && p != g { join.push((p, o - start, g)); continue }
                cur = Some((o, o + self.extent(g), g));
            }
            for m in self.locals.values() {
                let mut cur: Option<(i32, i32, Id)> = None;
                for (&o, &g) in m.iter().rev() {
                    let g = self.find(g);
                    // lower offsets are higher addresses
                    if let Some((start, end, p)) = cur && (-o < end || o % 8 != 0) && p != g { join.push((p, (start - o) as u32, g)); continue }
                    cur = Some((o, -o + self.extent(g) as i32, g));
                }
            }
            for (p, off, g) in join {
                let p = self.find(p);
                if let Some((s, _)) = self.nodes[p].elem && s > 0 && self.nodes[p].members.is_empty() && off >= s { continue }
                if self.nodes[p].members.get(&off).is_some_and(|&m| self.find(m) == self.find(g)) { continue }
                let m = self.member(p, off);
                changed |= self.union(m, g);
            }
            if !changed { break }
        }
    }

    // ---- results

    pub fn ty(&mut self, a: Id) -> Ty {
        let t = self.ty_in(a);
        while let Some((&k, _)) = self.pending.iter().next() { self.finish(k) }
        t
    }

    /// Type of a place that is part of another one: its size must be known.
    fn ty_in(&mut self, a: Id) -> Ty {
        let a = self.find(a);
        if let Some(t) = self.types.get(&a) {
            let t = t.clone();
            if let Ty::Struct(k) = t {
                if self.open.contains(&k) { return INT }
                self.finish(k);
            }
            return t;
        }
        if !self.nodes[a].members.is_empty() && self.nodes[a].sig.is_none() {
            let t = self.reserve(a, self.nodes[a].clone());
            let Ty::Struct(k) = t else { unreachable!() };
            self.finish(k);
            return t;
        }
        let n = self.nodes[a].clone();
        let t = if let Some(s) = &n.sig {
            self.types.insert(a, if s.host { Ty::Host(INT.into()) } else { Ty::Func(INT.into()) });
            let r = self.value_in(s.ret);
            if s.host { Ty::Host(r.into()) } else { Ty::Func(r.into()) }
        } else {
            // may point back here; an array of itself has no type
            self.types.insert(a, if n.ptr.is_some() && n.elem.is_none() { Ty::Void.ptr() } else { INT });
            self.plain(a, &n)
        };
        self.types.insert(a, t.clone());
        t
    }

    fn reserve(&mut self, a: Id, n: Node) -> Ty {
        let k = self.structs.structs.len();
        self.structs.structs.push(StructDef { name: format!("S{k}").into(), fields: vec![], size: n.size.max(4), align: 4 });
        self.types.insert(a, Ty::Struct(k));
        self.pending.insert(k, (a, n));
        Ty::Struct(k)
    }

    fn finish(&mut self, k: usize) {
        if let Some((a, n)) = self.pending.remove(&k) {
            self.open.insert(k);
            self.structure(k, a, &n);
            self.open.remove(&k);
        }
    }

    fn plain(&mut self, a: Id, n: &Node) -> Ty {
        // an array of itself is just one of its elements
        if let Some((s, e)) = n.elem && s > 0 && self.find(e) != self.find(a) {
            let t = self.sized_ty(e, s);
            let count = if n.size > 0 { (n.size / s).max(1) } else { 1 };
            return Ty::Array(t.into(), count);
        }
        if let Some(p) = n.ptr {
            let q = self.find(p);
            let mut t = match self.types.get(&q) {
                Some(t) => t.clone(),
                None if !self.nodes[q].members.is_empty() && self.nodes[q].sig.is_none() => self.reserve(q, self.nodes[q].clone()),
                None => self.ty_in(q),
            };
            if let Ty::Array(e, _) = &t { t = (**e).clone() }
            let q = self.nodes[self.find(p)].clone();
            if q.kinds.is_empty() && q.ptr.is_none() && q.sig.is_none() && q.members.is_empty() && q.elem.is_none() { t = if q.size > 4 { self.opaque(p, q.size) } else { Ty::Void } }
            return t.ptr();
        }
        match self.main_kind(a) {
            Some(k) => Ty::of_kind(k),
            None if n.size > 4 => self.opaque(a, n.size),
            None => INT,
        }
    }

    /// Type of a function result or parameter.
    pub fn value_ty(&mut self, a: Id) -> Ty {
        let t = self.value_in(a);
        while let Some((&k, _)) = self.pending.iter().next() { self.finish(k) }
        t
    }
    fn value_in(&mut self, a: Id) -> Ty {
        let q = self.find(a);
        if !self.nodes[q].members.is_empty() && !self.types.contains_key(&q) { return self.reserve(q, self.nodes[q].clone()).ptr() }
        match self.types.get(&q).cloned().unwrap_or_else(|| self.ty_in(q)) { t if t.scalar() => t, Ty::Array(e, _) => Ty::Ptr(e), t @ Ty::Struct(_) => t.ptr(), _ => INT }
    }

    /// Type for array elements of exactly `size` bytes.
    fn sized_ty(&mut self, e: Id, size: u32) -> Ty {
        let t = self.ty_in(e);
        if self.structs.size(&t) == size { return t }
        if let Ty::Array(x, _) = &t && size.is_multiple_of(self.structs.size(x)) { return Ty::Array(x.clone(), size / self.structs.size(x)) }
        if t == INT && self.main_kind(e).is_none() && size < 4 { return Ty::Int(size as u8, false) }
        if let Ty::Struct(s) = t && self.structs.structs[s].size > size { return self.opaque(usize::MAX, size) }
        if t.scalar() && self.structs.size(&t) > size { return Ty::Int(size.min(4) as u8, false) }
        // more than what was seen of it
        let e = self.find(e);
        if let Some(t) = self.sized.get(&(e, size)) { return t.clone() }
        let mut n = self.nodes[e].clone();
        n.size = size;
        let old = self.types.get(&e).cloned();
        let t = self.reserve(e, n);
        self.sized.insert((e, size), t.clone());
        let Ty::Struct(k) = t else { unreachable!() };
        self.finish(k);
        // a structure that was seen on its own keeps its type
        if let Some(o @ Ty::Struct(_)) = old { self.types.insert(e, o); }
        t
    }

    fn opaque(&mut self, a: Id, size: u32) -> Ty {
        let k = self.structs.structs.len();
        let (t, align) = if size.is_multiple_of(4) { (Ty::Array(INT.into(), size / 4), 4) } else { (Ty::Array(Ty::Int(1, false).into(), size), 1) };
        self.structs.structs.push(StructDef { name: format!("S{k}").into(), fields: vec![Field { name: "raw".into(), ty: t, off: 0 }], size, align });
        if a != usize::MAX { self.types.insert(self.find(a), Ty::Struct(k)); }
        Ty::Struct(k)
    }

    fn structure(&mut self, k: usize, a: Id, n: &Node) {
        let mut parts: Vec<(u32, Ty)> = vec![];
        let mut first = n.clone();
        first.members.clear();
        first.size = 0;
        if !(first.kinds.is_empty() && first.ptr.is_none() && first.elem.is_none()) {
            // offset 0 is not visible in the code
            let t = self.plain(a, &first);
            parts.push((0, t));
        }
        for (&o, &m) in &n.members { let t = self.ty_in(m); parts.push((o, t)) }
        let mut fields: Vec<Field> = vec![];
        let mut end = 0;
        let mut align = 1;
        let total = self.extent(a).max(n.size);
        let next: Vec<u32> = parts.iter().skip(1).map(|p| p.0).chain([total]).collect();
        for ((o, t), next) in parts.into_iter().zip(next) {
            if o < end { continue }
            let room = next.max(o + 1) - o;
            let mut t = t;
            if matches!(t, Ty::Void | Ty::Func(_) | Ty::Host(_)) { t = INT }
            if let Ty::Array(e, _) = &t {
                let s = self.structs.size(e).max(1);
                t = Ty::Array(e.clone(), (room / s).max(1));
            }
            if self.structs.size(&t) > room || !o.is_multiple_of(self.structs.align(&t)) {
                // does not fit: only its beginning is known
                t = match &t { t if t.scalar() && o.is_multiple_of(self.structs.align(t)) => t.clone(), _ => Ty::Array(Ty::Int(1, false).into(), room) };
            }
            if o < end { continue }
            let a = self.structs.align(&t);
            pad(&mut fields, &mut end, o, a);
            end = o + self.structs.size(&t);
            align = align.max(a);
            fields.push(Field { name: format!("m{o:x}").into(), ty: t, off: o });
        }
        // 1.02: also of the parts no code uses
        if self.d.v1 && n.size == 0 { align = fields.iter().map(|f| self.structs.align(&f.ty)).max().unwrap_or(1) }
        let size = n.size.max(end);
        pad(&mut fields, &mut end, size, if self.d.v2 { 1 } else { align });
        let d = &mut self.structs.structs[k];
        d.fields = fields;
        d.align = align;
        d.size = size.next_multiple_of(align);
    }

    /// Variables of a declaration: (frame offset, type), highest address first.
    pub fn slots(&mut self, func: u32, at: u32, lo: i32, hi: i32) -> Vec<Slot> {
        let Some(m) = self.locals.get(&(func, at)).cloned() else { return vec![Slot { off: hi, size: hi - lo, node: usize::MAX }] };
        if self.d.v1 { let node = m.get(&hi).map(|&g| self.find(g)).unwrap_or(usize::MAX); return vec![Slot { off: hi, size: hi - lo, node }] }
        // starts from the lowest address
        let mut starts: Vec<(i32, Id)> = vec![];
        for (&o, &g) in m.iter().rev() {
            let g = self.find(g);
            if o % self.d.cell() != 0 || o > hi || o <= lo { continue }
            if let Some(&(s, p)) = starts.last().filter(|_| !self.d.v2) {
                let t = self.ty(p);
                let size = if matches!(t, Ty::Array(..)) { 1 } else { self.structs.size(&t) as i32 };
                if self.nodes[p].members.contains_key(&((s - o) as u32)) && size > s - o { continue }
            }
            starts.push((o, g));
        }
        if starts.first().is_none_or(|s| s.0 != hi) { starts.insert(0, (hi, usize::MAX)) }
        let mut out = vec![];
        for (i, &(o, node)) in starts.iter().enumerate() {
            let end = starts.get(i + 1).map(|s| s.0).unwrap_or(lo);
            out.push(Slot { off: o, size: o - end, node });
        }
        out.reverse();
        out
    }

    /// Starts of the variables in the data section.
    pub fn global_starts(&mut self) -> Vec<(u32, Id)> {
        let g: Vec<_> = self.globals.iter().map(|(&o, &n)| (o, n)).collect();
        let mut out: Vec<(u32, Id)> = vec![];
        for (o, n) in g {
            let n = self.find(n);
            if let Some(&(s, p)) = out.last().filter(|_| !self.d.v2) {
                let t = self.ty(p);
                if self.nodes[p].members.contains_key(&(o - s)) && !matches!(t, Ty::Array(..)) && self.structs.size(&t) > o - s { continue }
            }
            out.push((o, n));
        }
        out
    }

    pub fn param_types(&mut self, f: u32) -> Vec<Ty> {
        let f = self.func(f);
        let s = self.sig(f, false);
        s.params.iter().map(|&p| self.value_ty(p)).collect()
    }
    pub fn ret_type(&mut self, f: u32) -> Ty {
        // nothing returned, or values of different types as they are
        match self.raw.get(&f) { None if !self.valued.contains(&(false, f)) => return Ty::Void, Some(&r) if r & 3 == 3 => return Ty::Void, Some(&r) if r & 3 == 2 => return Ty::Float, _ => {} }
        let f = self.func(f);
        let r = self.sig(f, false).ret;
        self.value_ty(r)
    }
    /// Structure type of a function that returns one.
    pub fn struct_result(&mut self, host: bool, k: u32) -> Option<Ty> {
        if !self.by_value.contains(&(host, k)) { return None }
        let f = if host { *self.hosts.get(&k)? } else { self.func(k) };
        let r = self.sig(f, host).ret;
        let p = self.pointee(r);
        let t = self.ty(p);
        matches!(t, Ty::Struct(_)).then_some(t)
    }
    pub fn host_ret(&mut self, k: u32) -> Ty {
        if !self.valued.contains(&(true, k)) { return Ty::Void }
        let Some(&h) = self.hosts.get(&k) else { return INT };
        let r = self.sig(h, true).ret;
        self.value_ty(r)
    }
    pub fn host_ids(&self) -> Vec<u32> { self.hosts.keys().copied().collect() }
    pub fn current(&self) -> u32 { self.func }
    pub fn opaque_ty(&mut self, size: u32) -> Ty {
        if let Some(k) = self.structs.structs.iter().position(|s| s.size == size && s.fields.len() == 1 && &*s.fields[0].name == "raw") { return Ty::Struct(k) }
        self.opaque(usize::MAX, size)
    }
    pub fn add_struct(&mut self, f: Vec<(Name, Ty)>) -> Ty {
        let k = self.structs.structs.len();
        let d = self.structs.layout(format!("S{k}").into(), f);
        if let Some(k) = self.structs.structs.iter().position(|s| s.fields == d.fields && s.size == d.size) { return Ty::Struct(k) }
        self.structs.structs.push(d);
        Ty::Struct(k)
    }
    pub fn set_func(&mut self, f: u32) { self.func = f; self.chunks.clear(); self.target.clear() }
    pub fn push_chunk(&mut self, at: u32, lo: i32, hi: i32) { self.chunks.push(Chunk { at, lo, hi }) }
    pub fn chunk_count(&self) -> usize { self.chunks.len() }
    pub fn pop_chunks(&mut self, n: usize) { self.chunks.truncate(n) }
    pub fn push_target(&mut self, t: Id) { self.target.push(t) }
    pub fn pop_target(&mut self) { self.target.pop(); }
    /// Is it, or what it begins with, an array the code goes through?
    pub fn indexed(&self, a: Id) -> bool {
        let n = &self.nodes[self.find(a)];
        n.elem.is_some_and(|(s, e)| s == 0 || s <= 4 || self.nodes[self.find(e)].elem.is_some())
    }
    /// Position of the member of such a structure.
    pub fn is_single(&self, k: usize) -> Option<u32> {
        let (f, rest) = self.structs.structs[k].fields.split_last()?;
        (rest.iter().all(|f| f.name.starts_with('u')) && &*f.name == format!("m{:x}", f.off)).then_some(f.off)
    }
    /// A structure with one member, for accesses nothing else is known about.
    pub fn single(&mut self, off: u32, ty: Ty) -> Ty {
        let ty = if off.is_multiple_of(self.structs.align(&ty)) { ty } else { Ty::Int(1, false) };
        let (mut fields, mut end) = (vec![], 0);
        let align = self.structs.align(&ty);
        pad(&mut fields, &mut end, off, align);
        fields.push(Field { name: format!("m{off:x}").into(), ty: ty.clone(), off });
        let size = (off + self.structs.size(&ty)).next_multiple_of(align);
        if let Some(k) = self.structs.structs.iter().position(|s| s.fields == fields && s.size == size) { return Ty::Struct(k) }
        let k = self.structs.structs.len();
        self.structs.structs.push(StructDef { name: format!("S{k}").into(), fields, size, align });
        Ty::Struct(k)
    }
}

/// What a pointer in the data points to.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target { Data(u32), Code(u32), Text(u32) }

/// Unknown bytes between members (`align`: of what follows).
pub fn pad(fields: &mut Vec<Field>, end: &mut u32, to: u32, align: u32) {
    if end.next_multiple_of(align) >= to { return }
    let (t, n) = if end.is_multiple_of(4) && to.is_multiple_of(4) { (INT, (to - *end) / 4) } else { (Ty::Int(1, false), to - *end) };
    let t = if n == 1 { t } else { Ty::Array(t.into(), n) };
    fields.push(Field { name: format!("u{end:x}").into(), ty: t, off: *end });
    *end = to;
}

fn gcd(a: u32, b: u32) -> u32 { if b == 0 { a } else { gcd(b, a % b) } }


/// Parameter and offset if this is `parameter[position]`.
fn argument(e: &Ex, args: i32, cell: i32) -> Option<(u32, i64)> {
    let (l, i) = match e { Ex::Bin { op: calc::ADD, kl: 0 | 1, l, r, .. } if let Ex::Const(c, _) = **r => (&**l, c), e => (e, 0) };
    let Ex::Load(_, a) = l else { return None };
    match &**a {
        Ex::Addr(b, o, _) if b & 15 == base::ARGS && *o >= 0 => Some((*o as u32 / 8, i)),
        Ex::Addr(b, o, _) if b & 15 == base::FRAME && *o >= args => Some((((o - args) / cell) as u32, i)),
        _ => None,
    }
}

/// The function a call is for: host or not, number.
fn called(e: &Ex) -> Option<(bool, u32)> {
    match e {
        Ex::Call(f, _) if let Ex::Addr(base::CODE, k, _) = **f => Some((false, k as u32)),
        Ex::Host(f, _) if let Ex::Const(k, _) = **f => Some((true, k as u32 & 0xffff)),
        _ => None,
    }
}
