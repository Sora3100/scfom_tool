//! Block structure to C: every machine expression becomes the C expression that compiles back to it.

use crate::ast::*;
use crate::format::Res;
use crate::infer::{Infer, V};
use crate::isa::{base, calc, kind};
use crate::low::{Ex, Order, THREAD};
use crate::lower::{Dialect, VA_ARGS, VA_COUNT, va_args};
use crate::tree::{self, Ct, N};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

struct Var { off: i32, size: i32, name: Name, ty: Ty }
struct Temp { off: i32, size: i32, e: E, ty: Ty }

pub struct Build<'a> {
    pub inf: &'a mut Infer,
    pub d: Dialect,
    pub text: crate::script::Text<'a>,
    gaps: &'a Gaps,
    first_text: u32,
    /// those of the current statement
    skipped: BTreeMap<u32, Vec<Rc<[u8]>>>,
    pub funcs: &'a HashMap<u32, Name>,
    /// position, name, type
    pub globals: &'a BTreeMap<u32, (Name, Ty)>,
    pub hosts: &'a dyn Fn(u32) -> Name,
    /// Results of functions and host functions.
    pub rets: &'a HashMap<u32, Ty>,
    pub host_rets: &'a HashMap<u32, Ty>,
    pub params: Vec<(Name, Ty)>,
    ret: Ty,
    vars: Vec<Var>,
    temps: Vec<Temp>,
    target: Vec<(E, Ty)>,
    depth: i32,
    labels: HashSet<u32>,
    /// Variables operators read directly in an old script.
    direct: HashSet<i32>,
    at: u32,
}

fn addr_form(e: &Ex) -> bool { matches!(e, Ex::Addr(..) | Ex::Target | Ex::Bin { .. }) }

/// Marks the size of a copied list item.
const COPY: u32 = 0x100;

pub fn min(v: i64) -> u8 {
    if v as i8 as i64 == v { 2 } else if v as i16 as i64 == v { 3 } else if v as i32 as i64 == v { 5 } else { 9 }
}

/// A 4 byte constant without a type: more likely a float?
fn looks_float(v: i64) -> bool {
    if min(v) < 5 { return true }
    let b = v as u32;
    let f = f32::from_bits(b).abs();
    (1e-4..1e6).contains(&f) || (1e-5..1e8).contains(&f) && (b & 0xff == 0 || format!("{f}").len() <= 8)
}

fn texts(e: &Ex, first: &mut u32) {
    if let Ex::Addr(base::TEXT, o, _) = e { *first = (*first).min(*o as u32) }
    crate::low::kids(e).into_iter().for_each(|k| texts(k, first));
}

/// `*p.name` is spelled `p->name`.
fn dot(e: E, name: Name) -> E { match e { E::Deref(p) => E::Arrow(p, name), e => E::Member(e.into(), name) } }

/// 2.01: strings without a use before a used one, by its position.
pub type Gaps = HashMap<u32, Vec<Rc<[u8]>>>;

impl<'a> Build<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(inf: &'a mut Infer, d: Dialect, text: crate::script::Text<'a>, funcs: &'a HashMap<u32, Name>, globals: &'a BTreeMap<u32, (Name, Ty)>,
        hosts: &'a dyn Fn(u32) -> Name, rets: &'a HashMap<u32, Ty>, host_rets: &'a HashMap<u32, Ty>, gaps: &'a Gaps) -> Self {
        Build { inf, d, text, funcs, globals, hosts, rets, host_rets, params: vec![], ret: Ty::Void, vars: vec![], temps: vec![], target: vec![],
            depth: 0, labels: HashSet::new(), direct: HashSet::new(), at: 0, gaps, first_text: 0, skipped: BTreeMap::new() }
    }

    pub fn function(&mut self, k: u32, v: &[N]) -> Res<Func> {
        self.inf.set_func(k);
        self.labels.clear();
        self.direct.clear();
        if self.d.old { tree::each(v, &mut |e| direct(e, &mut self.direct)) }
        tree::gotos(v, &mut self.labels);
        self.depth = 0;
        self.ret = self.rets[&k].clone();
        self.params = self.inf.param_types(k).into_iter().enumerate().map(|(i, t)| (format!("a{i}").into(), t)).collect();
        let body = self.block(v, &[], None).map_err(|e| format!("{:x}: {e}", self.at))?;
        Ok(Func { name: self.funcs[&k].clone(), ret: self.ret.clone(), params: self.params.clone(), body })
    }

    // ---- places

    fn size(&self, t: &Ty) -> u32 { self.inf.structs.size(t) }

    /// Path to the member at exactly `off`; members on the way are first ones.
    fn path(&self, t: &Ty, off: u32) -> Option<Vec<Name>> {
        let mut t = t.clone();
        let mut path = vec![];
        for _ in 0..8 {
            let Ty::Struct(s) = t else { return None };
            let d = &self.inf.structs.structs[s];
            if let Some(f) = d.fields.iter().find(|f| f.off == off) { path.push(f.name.clone()); return Some(path) }
            let f = d.fields.first()?;
            path.push(f.name.clone());
            t = f.ty.clone();
        }
        None
    }

    fn field_ty(&self, t: &Ty, path: &[Name]) -> Ty {
        path.iter().fold(t.clone(), |t, n| self.inf.structs.field(&t, n).map(|f| f.ty.clone()).unwrap_or(INT))
    }

    /// Type the accesses suggest for the place an address means.
    fn ideal(&mut self, a: &Ex) -> Ty {
        let p = self.inf.place(a);
        self.inf.ty(p)
    }

    /// `delta` bytes into a variable, all of it part of the variable's address.
    fn inside(&mut self, mut e: E, mut t: Ty, mut delta: u32) -> (E, Ty) {
        let start = (e.clone(), t.clone(), delta);
        while delta > 0 {
            let f = match &t {
                Ty::Struct(s) => self.inf.structs.structs[*s].fields.iter().rev().find(|f| f.off <= delta).cloned(),
                _ => None,
            };
            match f {
                Some(f) if delta - f.off < self.size(&f.ty).max(1) => {
                    e = E::Member(e.into(), f.name.clone());
                    delta -= f.off;
                    t = f.ty;
                }
                _ => {
                    let (e, _, delta) = start;
                    let s = self.inf.single(delta, INT);
                    let name: Name = format!("m{delta:x}").into();
                    let t = self.field_ty(&s, std::slice::from_ref(&name));
                    return (E::Member(E::Deref(E::Cast(s.ptr(), E::Addr(e.into()).into()).into()).into(), name), t);
                }
            }
        }
        (e, t)
    }

    /// The place at an address: expression and type.
    fn place(&mut self, a: &Ex) -> Res<(E, Ty)> {
        match a {
            Ex::Target => match self.target.last() { Some(t) => Ok(t.clone()), None => bail!("target outside of a list") },
            Ex::Addr(b, o, _) => match b & 15 {
                base::CODE => {
                    let k = *o as u32;
                    let Some(n) = self.funcs.get(&k) else { bail!("no function at {k:x}") };
                    Ok((E::Name(n.clone()), Ty::Func(self.rets[&k].clone().into())))
                }
                base::DATA => {
                    let o = *o as u32;
                    let Some((&s, (n, t))) = self.globals.range(..=o).next_back() else { bail!("no variable at DP+{o}") };
                    let (n, t) = (n.clone(), t.clone());
                    Ok(self.inside(E::Name(n), t, o - s))
                }
                base::SECTION => Ok((E::Name(crate::lower::SECTION.into()), crate::lower::va_args())),
                base::TEXT => {
                    let s = crate::script::text_at(self.text, *o as usize);
                    if let Some(v) = self.gaps.get(&(*o as u32)) {
                        if *o as u32 != self.first_text {
                            let v = v.iter().cloned().chain([s.into()]).collect();
                            return Ok((E::Resource(v), Ty::Array(Ty::Int(1, true).into(), s.len() as u32 + 1)));
                        }
                        self.skipped.insert(*o as u32, v.clone());
                    }
                    Ok((E::Str(s.into()), Ty::Array(Ty::Int(1, true).into(), s.len() as u32 + 1)))
                }
                // arguments as a list: no type in the instruction
                base::ARGS if *o == 0 && *b >> 4 == 0 => Ok((E::Name(VA_ARGS.into()), va_args())),
                base::ARGS => self.param(*o as u32 / 8, *o as u32 % 8),
                _ if *o >= self.d.args() => { let (p, n) = ((*o - self.d.args()) as u32, self.d.cell() as u32); self.param(p / n, p % n) }
                _ => {
                    let o = -o;
                    if let Some(t) = self.temps.iter().find(|t| o <= t.off && o > t.off - t.size) {
                        let (e, t, d) = (t.e.clone(), t.ty.clone(), (t.off - o) as u32);
                        return Ok(self.inside(e, t, d));
                    }
                    let Some(v) = self.vars.iter().rev().find(|v| o <= v.off && o > v.off - v.size) else { bail!("no variable at BP-{o}") };
                    let (e, t, d) = (E::Name(v.name.clone()), v.ty.clone(), (v.off - o) as u32);
                    Ok(self.inside(e, t, d))
                }
            },
            Ex::Bin { op: calc::ADD, kl, kr: 0, l, r, ord } if self.is_step(a) => {
                let (idx, size) = match &**r {
                    Ex::Bin { op: calc::MUL, l: i, r: n, .. } if *kl == 0 || self.d.v1 || !matches!(**i, Ex::Const(..)) => match **n { Ex::Const(n, _) => (&**i, n as u32), _ => (&**r, 1) },
                    r => (r, 1),
                };
                if *kl == 1 { return self.index(a, l, idx, size) }
                match &**r {
                    Ex::Const(0, _) if *ord == Order::Normal => {
                        let (e, t) = self.base(l)?;
                        let (e, t) = match t { Ty::Ptr(x) if self.size(&x) == 1 => (e, (*x).clone()), _ => (E::Cast(Ty::Int(1, false).ptr(), e.into()), Ty::Int(1, false)) };
                        Ok((E::Deref(E::Addr(E::Index(e.into(), E::Int(0, false, false).into()).into()).into()), t))
                    }
                    Ex::Const(c, _) if *ord == Order::Normal => self.member(l, *c as u32),
                    // &a[i]
                    _ => {
                        let (mut e, t) = self.index(a, l, idx, size)?;
                        // p is loaded last: the cast must be part of the variable
                        if *ord == Order::LateLoad && let E::Index(b, i) = e {
                            let b = match *b { E::Cast(p, v) => E::Deref(E::Cast(p.clone().ptr(), self.addr_of(*v, p).0.into()).into()), b => b };
                            e = E::Index(b.into(), i);
                        }
                        if *ord == Order::Normal && matches!(**l, Ex::Load(..)) && let E::Index(b, i) = e {
                            e = E::Index(if matches!(*b, E::Cast(..)) { b } else { E::Cast(t.clone().ptr(), b).into() }, i);
                        }
                        Ok((E::Deref(E::Addr(e.into()).into()), t))
                    }
                }
            }
            a => {
                let (e, t) = self.rv(a)?;
                match t {
                    Ty::Ptr(t) if *t != Ty::Void => Ok((E::Deref(e.into()), (*t).clone())),
                    Ty::Struct(_) if matches!(e, E::Call(..)) => Ok((e, t)),
                    _ => {
                        let t = match self.ideal(a) { Ty::Array(e, _) => (*e).clone(), t => t };
                        Ok((E::Deref(E::Cast(t.clone().ptr(), e.into()).into()), t))
                    }
                }
            }
        }
    }

    /// Is this sum a member or element, not just a number?
    /// First element of an array.
    fn first(&self, e: E) -> E { if self.d.v201() { E::Index(e.into(), E::Int(0, false, false).into()) } else { E::Deref(e.into()) } }

    fn is_step(&mut self, x: &Ex) -> bool {
        let Ex::Bin { op: calc::ADD, kl: kl @ ..2, kr: 0, l, ord, .. } = x else { return false };
        if self.d.v1 && *ord == Order::LateLeft { return false }
        if *kl == 1 && addr_form(l) { return true }
        // a number added to a result
        if *kl == 0 && matches!(**l, Ex::Host(..) | Ex::Call(..)) && !matches!(self.rv(l), Ok((_, Ty::Ptr(t))) if matches!(*t, Ty::Struct(_))) { return false }
        matches!(self.inf.value(x), V::Addr(_))
    }

    fn param(&mut self, i: u32, off: u32) -> Res<(E, Ty)> {
        let Some((n, t)) = self.params.get(i as usize) else { bail!("no parameter {i}") };
        if off != 0 { bail!("inside a parameter") }
        Ok((E::Name(n.clone()), t.clone()))
    }

    /// Pointer value of a place, without changing its code.
    fn addr_of(&self, e: E, t: Ty) -> (E, Ty) {
        if let Ty::Array(x, _) = t { return (e, Ty::Ptr(x)) }
        let p = t.clone().ptr();
        (match e {
            E::Deref(p) => *p,
            E::Index(a, i) if self.d.v201() && matches!(*i, E::Int(0, ..)) => *a,
            // 1.02: `p + i` is another calculation
            E::Index(a, i) if !self.d.v1 => E::Bin(calc::ADD, a, i),
            E::Name(n) if matches!(t, Ty::Func(_)) => E::Name(n),
            e => E::Addr(e.into()),
        }, p)
    }

    /// Pointer expression for the base of a member or index step, and whether it is a place (address computed in code).
    fn base(&mut self, l: &Ex) -> Res<(E, Ty)> {
        if addr_form(l) { let (e, t) = self.place(l)?; return Ok(self.addr_of(e, t)) }
        let (e, t) = self.rv(l)?;
        Ok(match t { Ty::Struct(_) => (e, t), t => (e, t) })
    }

    /// The first part of something, which has the same address.
    fn descend(&self, e: E, t: &Ty) -> Option<(E, Ty)> {
        match t {
            Ty::Struct(s) => self.inf.structs.structs[*s].fields.first().filter(|f| f.off == 0).map(|f| (dot(e, f.name.clone()), f.ty.clone())),
            Ty::Array(x, _) => Some((self.first(e), (**x).clone())),
            _ => None,
        }
    }

    /// 2.01: every member is a step of its own, except at offset 0.
    fn member2(&mut self, l: &Ex, off: u32) -> Res<(E, Ty)> {
        let ideal = self.ideal(l);
        let (base, start) = if addr_form(l) { let (e, t) = self.place(l)?; (self.addr_of(e.clone(), t.clone()).0, Some((e, t))) } else {
            let (e, t) = self.rv(l)?;
            (e.clone(), match t { Ty::Ptr(t) => Some((E::Deref(e.into()), (*t).clone())), t @ Ty::Struct(_) => Some((e, t)), _ => None })
        };
        let mut at = start;
        while let Some((e, t)) = at {
            if let Ty::Struct(s) = t && let Some(f) = self.inf.structs.structs[s].fields.iter().find(|f| f.off == off) { return Ok((dot(e, f.name.clone()), f.ty.clone())) }
            at = self.descend(e, &t);
        }
        self.arrow_cast(base, ideal, off)
    }

    /// 2.01: the array inside of a place that an index belongs to, as a pointer.
    fn array_at(&self, mut e: E, mut t: Ty, byte: Option<i64>, size: u32) -> Option<(E, Ty)> {
        let mut best = None;
        loop {
            if let Ty::Array(x, n) = &t {
                let s = self.size(x);
                if match byte { Some(c) => c % s as i64 == 0 && c < (*n * s) as i64, None => s == size && best.is_none() } { best = Some((e.clone(), Ty::Ptr(x.clone()))) }
            }
            match self.descend(e, &t) { Some(d) => (e, t) = d, None => return best }
        }
    }

    /// 2.01: the smallest part at this place that holds `size` bytes.
    fn least(&self, mut e: E, mut t: Ty, size: u32) -> (E, Ty) {
        while let Some((a, b)) = self.descend(e.clone(), &t) {
            if b.scalar() || self.size(&b) < size { break }
            (e, t) = (a, b);
        }
        (e, t)
    }

    fn member(&mut self, l: &Ex, off: u32) -> Res<(E, Ty)> {
        if self.d.v2 { return self.member2(l, off) }
        let folds = matches!(l, Ex::Addr(..));
        let ideal = self.ideal(l);
        if addr_form(l) {
            let (mut e, mut t) = self.place(l)?;
            if let Ty::Array(x, _) = &t && !folds { t = (**x).clone(); e = self.first(e) }
            if let Some(p) = self.path(&t, off) {
                let ft = self.field_ty(&t, &p);
                if !folds || p.len() == 1 {
                    let mut it = p.into_iter();
                    if folds { e = E::Arrow(self.addr_of(e, t).0.into(), it.next().unwrap()) }
                    return Ok((it.fold(e, |e, n| E::Member(e.into(), n)), ft));
                }
            }
            let (e, _) = self.addr_of(e, t);
            return self.arrow_cast(e, ideal, off);
        }
        let (e, t) = self.rv(l)?;
        let pt = match &t { Ty::Ptr(t) => (**t).clone(), Ty::Struct(_) => t.clone(), _ => Ty::Void };
        if let Some(p) = self.path(&pt, off) {
            let ft = self.field_ty(&pt, &p);
            let mut it = p.into_iter();
            let first = it.next().unwrap();
            let e = if matches!(t, Ty::Struct(_)) { E::Member(e.into(), first) } else { E::Arrow(e.into(), first) };
            return Ok((it.fold(e, |e, n| E::Member(e.into(), n)), ft));
        }
        if matches!(t, Ty::Struct(_)) { bail!("member of a returned structure") }
        self.arrow_cast(e, ideal, off)
    }

    fn arrow_cast(&mut self, e: E, ideal: Ty, off: u32) -> Res<(E, Ty)> {
        let ideal = match ideal { Ty::Array(e, _) => (*e).clone(), t => t };
        let (s, p) = match self.path(&ideal, off) {
            Some(p) if !self.d.v2 || p.len() == 1 => (ideal, p),
            _ => { let s = self.inf.single(off, INT); let p = self.path(&s, off).unwrap(); (s, p) }
        };
        let ft = self.field_ty(&s, &p);
        let mut it = p.into_iter();
        let e = E::Arrow(E::Cast(s.ptr(), e.into()).into(), it.next().unwrap());
        Ok((it.fold(e, |e, n| E::Member(e.into(), n)), ft))
    }

    /// `a`: the whole address, `size`: element size or 1 for a constant byte offset.
    fn index(&mut self, a: &Ex, l: &Ex, idx: &Ex, size: u32) -> Res<(E, Ty)> {
        let (mut e, mut t) = self.base(l)?;
        let byte = if let (1, Ex::Const(c, _), false) = (size, idx, self.d.v1) { Some(*c) } else { None };
        // a pointer to an array: the address is a loaded value, but the element size is a plain factor
        let array_ptr = byte.is_none() && matches!(l, Ex::Load(..)) && matches!(a, Ex::Bin { kl: 1, ord: Order::Normal, .. });
        // `p + 4` without a multiplication: only bytes are spelled that way
        let sum = matches!(a, Ex::Bin { kl: 0, .. });
        let fits = |t: &Ty, s: &Self| match t {
            Ty::Ptr(x) if **x != Ty::Void => { let n = s.size(x) as i64; match byte { Some(c) => c % n == 0 && (n == 1 || !sum), None => n == size as i64 } }
            _ => false,
        };
        if array_ptr {
            let ok = matches!(&t, Ty::Ptr(x) if matches!(&**x, Ty::Array(y, _) if self.size(y) == size));
            let et = if ok { let Ty::Ptr(x) = &t else { unreachable!() }; let Ty::Array(y, _) = &**x else { unreachable!() }; (**y).clone() } else {
                let et = self.elem_ty(a, size);
                e = E::Cast(Ty::Array(et.clone().into(), 1).ptr(), e.into());
                et
            };
            let i = self.rv(idx)?.0;
            return Ok((E::Index(E::Deref(e.into()).into(), i.into()), et));
        }
        if self.d.v2 && addr_form(l) {
            let (a, ta) = self.place(l)?;
            if let Some((a, ta)) = self.array_at(a, ta, byte, size) {
                let Ty::Ptr(x) = ta else { unreachable!() };
                let i = match byte { Some(c) => E::Int(c / self.size(&x) as i64, false, false), None => self.rv(idx)?.0 };
                return Ok((E::Index(a.into(), i.into()), (*x).clone()));
            }
        }
        // the element may be the first member of what the pointer points to
        if !fits(&t, self) && let Ty::Ptr(x) = &t && addr_form(l) && !matches!(l, Ex::Addr(..)) {
            let mut x = (**x).clone();
            let mut p = E::Deref(e.clone().into());
            for _ in 0..4 {
                let Ty::Struct(s) = &x else { break };
                let Some(f) = self.inf.structs.structs[*s].fields.first().cloned() else { break };
                p = E::Member(p.into(), f.name);
                x = f.ty;
                let (q, qt) = self.addr_of(p.clone(), x.clone());
                if fits(&qt, self) { (e, t) = (q, qt); break }
            }
        }
        if !fits(&t, self) {
            let et = match byte {
                Some(c) => { let et = self.ideal(a); if !sum && c % self.size(&et).max(1) as i64 == 0 { et } else { Ty::Int(1, false) } }
                None => self.elem_ty(a, size),
            };
            e = E::Cast(et.clone().ptr(), e.into());
            t = et.ptr();
        }
        let Ty::Ptr(t) = t else { unreachable!() };
        let t = (*t).clone();
        let i = match byte { Some(c) => E::Int(c / self.size(&t) as i64, false, false), None => self.rv(idx)?.0 };
        Ok((E::Index(e.into(), i.into()), t))
    }

    fn elem_ty(&mut self, a: &Ex, size: u32) -> Ty {
        let t = self.ideal(a);
        if self.size(&t) == size { return t }
        match size { 1 | 2 | 4 => Ty::Int(size as u8, size == 4), n => self.inf.opaque_ty(n) }
    }

    /// A variable of kind `k` at an address.
    fn access(&mut self, a: &Ex, k: u8) -> Res<(E, Ty)> {
        let (e, t) = self.place(a)?;
        self.scalar(e, t, k)
    }

    fn scalar(&mut self, mut e: E, mut t: Ty, k: u8) -> Res<(E, Ty)> {
        let start = (e.clone(), t.clone());
        for _ in 0..8 {
            match &t {
                Ty::Struct(s) => match self.inf.structs.structs[*s].fields.first().cloned() {
                    Some(f) if f.off == 0 => { e = if self.d.v2 { dot(e, f.name) } else { E::Member(e.into(), f.name) }; t = f.ty }
                    _ => break,
                },
                Ty::Array(x, _) => { let x = (**x).clone(); e = self.first(e); t = x }
                _ => break,
            }
        }
        if t.scalar() && t.kind() == k { return Ok((e, t)) }
        let want = Ty::of_kind(k);
        // a structure made up for this access: with the right type
        if let E::Arrow(p, _) = &start.0 && let E::Cast(Ty::Ptr(s), v) = &**p && let Ty::Struct(s) = **s && let Some(off) = self.inf.is_single(s) && self.size(&want) == 4 && off % 4 == 0 {
            let s = self.inf.single(off, want.clone());
            let name = self.path(&s, off).unwrap().remove(0);
            return Ok((E::Arrow(E::Cast(s.ptr(), v.clone()).into(), name), want));
        }
        if let E::Member(d, _) = &start.0 && let E::Deref(p) = &**d && let E::Cast(Ty::Ptr(s), v) = &**p && let Ty::Struct(s) = **s && let Some(off) = self.inf.is_single(s) && self.size(&want) == 4 && off % 4 == 0 {
            let s = self.inf.single(off, want.clone());
            let name = self.path(&s, off).unwrap().remove(0);
            return Ok((E::Member(E::Deref(E::Cast(s.ptr(), v.clone()).into()).into(), name), want));
        }
        let (p, _) = self.addr_of(start.0, start.1);
        let p = match p { E::Cast(Ty::Ptr(_), v) => *v, p => p };
        Ok((E::Deref(E::Cast(want.clone().ptr(), p.into()).into()), want))
    }

    /// A place of exactly `size` bytes for a copy.
    fn whole(&mut self, a: &Ex, size: u32) -> Res<(E, Ty)> {
        let (mut e, mut t) = self.place(a)?;
        let start = (e.clone(), t.clone());
        for _ in 0..8 {
            if !t.scalar() && self.size(&t) == size && (self.d.v2 || !matches!(t, Ty::Array(..))) { return Ok((e, t)) }
            match &t {
                Ty::Struct(s) => match self.inf.structs.structs[*s].fields.first().cloned() {
                    Some(f) if f.off == 0 => { e = if self.d.v2 { dot(e, f.name) } else { E::Member(e.into(), f.name) }; t = f.ty }
                    _ => break,
                },
                Ty::Array(x, _) => { let x = (**x).clone(); e = self.first(e); t = x }
                _ => break,
            }
        }
        let want = match self.ideal(a) { t @ Ty::Struct(_) if self.size(&t) == size => t, _ => self.inf.opaque_ty(size) };
        let (p, _) = self.addr_of(start.0, start.1);
        Ok((E::Deref(E::Cast(want.clone().ptr(), p.into()).into()), want))
    }

    // ---- values

    fn constant(&self, v: i64, n: u8, class: Option<u8>) -> (E, Ty) {
        let float = match class { Some(c) => c == 2 && (n == 5 || v == 0 && self.d.v2), None => n == 5 && looks_float(v) };
        if float { return (E::Float(v as u32), Ty::Float) }
        let u = class == Some(1);
        let long = n == 9;
        (E::Int(v, u, long), Ty::Int(if long { 8 } else { 4 }, !u))
    }

    fn rv(&mut self, e: &Ex) -> Res<(E, Ty)> { self.val(e, None) }

    /// Operand of an operator that would count in elements if it was a pointer.
    fn number(&mut self, e: &Ex, k: u8) -> Res<(E, Ty)> {
        let (x, t) = self.operand(e, k)?;
        // a pointer result used as a number
        if let (Ty::Ptr(_), E::Call(f, v)) = (&t, &x) && !matches!(**f, E::Cast(..)) {
            let f = E::Cast(if matches!(e, Ex::Host(..)) { Ty::Host(INT.into()) } else { Ty::Func(INT.into()) }.ptr(), f.clone());
            return Ok((E::Call(f.into(), v.clone()), INT));
        }
        if !matches!(t, Ty::Ptr(_)) || !matches!(x, E::Name(_) | E::Deref(_) | E::Member(..) | E::Arrow(..) | E::Index(..)) { return Ok((x, t)) }
        Ok((E::Deref(E::Cast(INT.ptr(), self.addr_of(x, t).0.into()).into()), INT))
    }

    fn vals(&mut self, v: &[Ex]) -> Res<Vec<E>> { v.iter().map(|e| Ok(self.rv(e)?.0)).collect() }

    fn conds(&mut self, v: &[Ex]) -> Res<E> {
        // the value of `&&`, not a chain of tests
        if let [c @ Ex::And(_)] = v { return Ok(E::And(vec![self.rv(c)?.0])) }
        let mut v = self.vals(v)?;
        Ok(if v.len() == 1 { v.pop().unwrap() } else { E::And(v) })
    }

    /// Operand: from memory or a value of a class.
    fn operand(&mut self, e: &Ex, k: u8) -> Res<(E, Ty)> {
        if k >= 4 { return self.access(e, k) }
        let (x, t) = self.val(e, Some(k))?;
        // a variable that was loaded first: a cast between pointers has no code of its own
        if !self.d.old && matches!(e, Ex::Load(kind::S4, _)) && matches!(x, E::Name(_) | E::Deref(_) | E::Member(..) | E::Arrow(..) | E::Index(..)) && &x != &E::Name(VA_COUNT.into()) {
            let p = if let Ty::Ptr(_) = t { t.clone() } else { Ty::Void.ptr() };
            return Ok((E::Cast(p, x.into()), t));
        }
        Ok((x, t))
    }

    /// Value whose type has the class the code uses it with.
    fn val(&mut self, x: &Ex, class: Option<u8>) -> Res<(E, Ty)> {
        // an unsigned number, not an element of an array
        if class == Some(1) && !self.d.v301 && let Ex::Bin { op: calc::ADD, kl: 1, kr: 0, l, r, .. } = x && matches!(**l, Ex::Host(..) | Ex::Call(..)) {
            let (a, b) = (self.val(l, Some(1))?.0, self.val(r, Some(0))?.0);
            return Ok((E::Bin(calc::ADD, a.into(), b.into()), Ty::Int(4, false)));
        }
        let (e, t) = self.val_any(x, class)?;
        let Some(c) = class else { return Ok((e, t)) };
        if addr_form(x) && let Ty::Ptr(p) = &t {
            // the address of an array is unsigned, other addresses are not
            let array = !self.d.v1 && matches!(e, E::Name(_) | E::Deref(_) | E::Member(..) | E::Arrow(..) | E::Index(..) | E::Str(_) | E::Resource(_)) && !matches!(**p, Ty::Func(_));
            let e = match (c, array) {
                (1, false) => E::Deref(E::Cast(Ty::Array(p.clone(), 1).ptr(), e.into()).into()),
                (0, true) => E::Cast(t.clone(), e.into()),
                _ => e,
            };
            return Ok((e, t));
        }
        if t.class() == c && t != Ty::Void || matches!(t, Ty::Struct(_)) { return Ok((e, t)) }
        let want = match c { 0 => INT, 1 => Ty::Int(4, false), _ => Ty::Float };
        Ok(match (x, e) {
            // result of another type than usual
            (Ex::Host(..), E::Call(f, v)) if !matches!(*f, E::Cast(..)) => (E::Call(E::Cast(Ty::Host(want.clone().into()).ptr(), f).into(), v), want),
            (Ex::Call(..), E::Call(f, v)) if !matches!(*f, E::Cast(..)) => (E::Call(E::Cast(Ty::Func(want.clone().into()).ptr(), f).into(), v), want),
            // a 64-bit constant makes the result signed
            (Ex::Bin { .. }, E::Bin(op, a, b)) if c == 0 && !self.d.v301 && let Some(b) = longer(&b) => (E::Bin(op, a, b.into()), Ty::Int(8, true)),
            (_, e) => (e, t),
        })
    }

    fn val_any(&mut self, x: &Ex, class: Option<u8>) -> Res<(E, Ty)> {
        Ok(match x {
            Ex::Const(v, n) => self.constant(*v, *n, class),
            Ex::Addr(..) | Ex::Target => { let (e, t) = self.place(x)?; self.addr_of(e, t) }
            Ex::Load(_, a) if matches!(**a, Ex::Addr(b, -8, _) if b & 15 == base::ARGS) => (E::Name(VA_COUNT.into()), INT),
            Ex::Load(k, a) => { let (e, t) = self.access(a, *k)?; (e, t) }
            Ex::Un(op, k, a) => {
                let (e, t) = self.operand(a, *k)?;
                (E::Un(*op, e.into()), if *op == calc::NOT { INT } else { t })
            }
            Ex::Cast(from, to, a) => {
                let (e, _) = self.val(a, Some(from & 3))?;
                (E::Cast(Ty::of_kind(*to), e.into()), Ty::of_kind(*to))
            }
            Ex::Bin { op, kl, kr, l, r, ord } => {
                if self.is_step(x) {
                    let (e, t) = self.place(x)?;
                    if let E::Deref(p) = e { return Ok((*p, t.ptr())) }
                    return Ok(self.addr_of(e, t));
                }
                if self.d.v1 && *op == calc::ADD && *ord == Order::LateLeft {
                    // p + i
                    let (a, ta) = self.rv(l)?;
                    if let Ty::Ptr(x) = &ta {
                        let n = self.size(x) as i64;
                        let i = match &**r {
                            Ex::Const(c, _) if c % n == 0 => Some(Ex::Const(c / n, min(c / n))),
                            Ex::Bin { op: calc::MUL, kl: 0, kr: 0, l, r, .. } if matches!(**r, Ex::Const(c, _) if c == n) => Some((**l).clone()),
                            r if n == 1 => Some(r.clone()),
                            _ => None,
                        };
                        if let Some(i) = i { return Ok((E::Bin(calc::ADD, a.into(), self.val(&i, Some(0))?.0.into()), ta)) }
                    }
                }
                let (a, ta) = if *op <= 1 && !(*op == calc::SUB && *ord == Order::LateLoad) { self.number(l, *kl)? } else { self.operand(l, *kl)? };
                let (b, tb) = self.operand(r, *kr)?;
                // 1.02: `&&` and `||`
                if *op == calc::BOTH { return Ok((E::And(vec![a, b]), INT)) }
                if *op == calc::EITHER { return Ok((E::Or(vec![a, b]), INT)) }
                let whole = |k: u8, t: Ty| if k == 1 && matches!(t, Ty::Ptr(_)) { Ty::Int(4, false) } else { t };
                let t = crate::lower::result(self.d, *op, &whole(*kl, ta), &whole(*kr, tb));
                (E::Bin(*op, a.into(), b.into()), t)
            }
            Ex::Assign { op, kd, kv, dst, val, .. } if matches!(*op, calc::PREINC | calc::POSTINC) => {
                let (mut e, mut t) = self.access(dst, *kd)?;
                                let Ex::Const(c, _) = **val else { bail!("step of ++") };
                let c = if t == Ty::Float && f32::from_bits(c as u32).abs() == 1.0 { f32::from_bits(c as u32) as i64 } else if t == Ty::Float { bail!("step of a float") } else { c };
                let n = c.unsigned_abs() as u32;
                let step = match &t { Ty::Ptr(t) => self.size(t), _ => 1 };
                if step != n {
                    if *kd != kind::S4 { bail!("step of {n}") }
                    let to = match n { 1 => Ty::Int(1, false), 2 => Ty::Int(2, false), 4 => INT, n => self.inf.opaque_ty(n) }.ptr();
                    e = E::Deref(E::Cast(to.clone().ptr(), self.addr_of(e, t).0.into()).into());
                    t = to;
                }
                let post = *op == calc::POSTINC;
                if crate::lower::step_class(self.d, post, &t) != *kv { e = E::Cast(match kv { 0 => INT, 1 => Ty::Int(4, false), _ => Ty::Float }, e.into()) }
                if self.d.v301 && matches!(t, Ty::Int(..)) { t = INT }
                (E::IncDec(post, c < 0, e.into()), t)
            }
            Ex::Assign { op, kd, kv, dst, val, .. } => {
                let (mut e, mut t) = self.access(dst, *kd)?;
                let mut val = &**val;
                let num;
                if matches!(*op, 25 | 26) && let Ty::Ptr(x) = &t {
                    let n = self.size(x) as i64;
                    match val {
                        Ex::Const(c, _) if c % n == 0 => { num = Ex::Const(c / n, min(c / n)); val = &num }
                        Ex::Bin { op: calc::MUL, kl: 0, kr: 0, l, r, .. } if **r == Ex::Const(n, min(n)) => val = l,
                        _ if n == 1 => {}
                        _ => { e = E::Deref(E::Cast(INT.ptr(), self.addr_of(e, t).0.into()).into()); t = INT }
                    }
                }
                let v = self.operand(val, *kv)?.0;
                (E::Assign(*op, e.into(), v.into()), t)
            }
            Ex::Copy { dst, src, n, kv, .. } => {
                let Ex::Const(n, _) = **n else { bail!("copy of unknown size") };
                let (d, t) = self.whole(dst, n as u32)?;
                let s = self.copied(src, n as u32, *kv)?;
                (E::Assign(calc::COPY, d.into(), s.into()), t.ptr())
            }
            Ex::Fill(a, v, n, _) => {
                let (a, t) = self.rv(a)?;
                let (v, n) = (self.val(v, Some(0))?.0, self.val(n, Some(0))?.0);
                (E::Call(E::Name("__memset".into()).into(), vec![a, v, n]), t)
            }
            Ex::Host(f, args) => {
                let (f, t) = match &**f {
                    f if *f == THREAD => (E::Name("thread".into()), INT),
                    Ex::Const(id, _) if *id >> 16 == 0x1000 => {
                        let id = (*id & 0xffff) as u32;
                        (E::Name((self.hosts)(id)), self.host_rets.get(&id).cloned().unwrap_or(INT))
                    }
                    f => {
                        let (e, t) = self.rv(f)?;
                        match &t {
                            Ty::Ptr(x) if let Ty::Host(r) = &**x => { let r = (**r).clone(); (e, r) }
                            _ => (E::Cast(Ty::Host(INT.into()).ptr(), e.into()), INT),
                        }
                    }
                };
                (E::Call(f.into(), self.vals(args)?), t)
            }
            Ex::Call(f, args) => {
                let (f, t) = if let Ex::Addr(base::CODE, ..) = **f { self.place(f)? } else {
                    let (e, t) = self.rv(f)?;
                    match t { Ty::Ptr(x) if matches!(*x, Ty::Func(_)) => (e, (*x).clone()), _ => { let t = Ty::Func(INT.into()); (E::Cast(t.clone().ptr(), e.into()), t) } }
                };
                let Ty::Func(r) = t else { bail!("call") };
                (E::Call(f.into(), self.vals(args)?), crate::lower::returned(&r))
            }
            Ex::Cond(c, a, b) => {
                let c = self.conds(c)?;
                let (a, ta) = self.val(a, class)?;
                let (b, tb) = self.val(b, class)?;
                let t = if ta == tb || matches!(ta, Ty::Ptr(_)) { ta } else if matches!(tb, Ty::Ptr(_)) { tb } else { crate::lower::choice(self.d, &ta, &tb) };
                (E::Cond(c.into(), a.into(), b.into()), t)
            }
            Ex::And(v) => (E::And(self.vals(v)?), INT),
            Ex::Or(v) => (E::Or(self.vals(v)?), INT),
            Ex::Sized(a, n) => {
                let (e, t) = self.place(a)?;
                let size = self.size(&t) as i64;
                if *n < 1 || size % n != 0 { bail!("sizeof is {n} for {size} bytes") }
                (if size == *n { E::SizeOf(e.into()) } else { E::Bin(3, E::SizeOf(e.into()).into(), E::Int(size / n, false, false).into()) }, INT)
            }
            Ex::Init { .. } => bail!("initial value without a declaration"),
            Ex::Seq(_) => bail!("list inside of an expression"),
        })
    }

    /// Source of a copy.
    fn copied(&mut self, src: &Ex, n: u32, kv: u8) -> Res<E> {
        Ok(match src {
            Ex::Addr(base::TEXT, ..) => self.place(src)?.0,
            Ex::Call(..) | Ex::Host(..) => {
                let (e, t) = self.rv(src)?;
                let t = match t { t @ Ty::Struct(_) => t, Ty::Ptr(t) if matches!(*t, Ty::Struct(_)) => (*t).clone(), _ => Ty::Void };
                let t = if self.size(&t) == n && !matches!(t, Ty::Void) { t } else { self.inf.opaque_ty(n) };
                // a structure as the result, or a pointer to one
                let ret = if kv == 0 { t.clone() } else { t.clone().ptr() };
                let E::Call(f, v) = e else { bail!("copy of a call") };
                let (host, now) = match src {
                    Ex::Host(k, _) => (true, if let Ex::Const(k, _) = **k { self.host_rets.get(&(k as u32 & 0xffff)).cloned() } else { None }),
                    Ex::Call(k, _) => (false, if let Ex::Addr(base::CODE, k, _) = **k { self.rets.get(&(k as u32)).cloned() } else { None }),
                    _ => unreachable!(),
                };
                let f = if now.as_ref() == Some(&ret) { f } else {
                    let f = match *f { E::Cast(_, f) => f, f => f.into() };
                    E::Cast(if host { Ty::Host(ret.into()) } else { Ty::Func(ret.into()) }.ptr(), f).into()
                };
                let e = E::Call(f, v);
                if kv == 0 { e } else { E::Deref(e.into()) }
            }
            _ => { let (e, t) = self.whole(src, n)?; if kv == 0 && !self.d.v1 { E::Cast(t, e.into()) } else { e } }
        })
    }

    // ---- statements

    fn block(&mut self, v: &[N], cases: &[(E, Option<E>, u32)], default: Option<u32>) -> Res<Vec<Stmt>> {
        let (vars, chunks, depth) = (self.vars.len(), self.inf.chunk_count(), self.depth);
        let out = self.stmts(v, cases, default)?;
        self.vars.truncate(vars);
        self.inf.pop_chunks(chunks);
        self.depth = depth;
        Ok(out)
    }

    /// Strings without a use: before the statement, or with the literal if another one comes first.
    fn first_text(n: &N) -> u32 {
        let mut o = u32::MAX;
        tree::each(std::slice::from_ref(n), &mut |e| { texts(e, &mut o) });
        o
    }

    fn stmts(&mut self, v: &[N], cases: &[(E, Option<E>, u32)], default: Option<u32>) -> Res<Vec<Stmt>> {
        let mut out = vec![];
        let mut seen = HashSet::new();
        let mut i = 0;
        while i < v.len() {
            let n = &v[i];
            self.at = n.at;
            self.inf.at = n.at;
            i += 1;
            for (lo, hi, at) in cases { if *at == n.at && seen.insert((*at, format!("{lo:?}"))) { out.push(Stmt::Case(lo.clone(), hi.clone())) } }
            if default == Some(n.at) && seen.insert((n.at, String::new())) { out.push(Stmt::Default) }
            if self.labels.remove(&n.at) { out.push(Stmt::Label(format!("l{:x}", n.at).into())) }
            let (outer, before) = (std::mem::take(&mut self.skipped), out.len());
            let first = std::mem::replace(&mut self.first_text, if self.d.v2 { Self::first_text(n) } else { 0 });
            match &n.ct {
                Ct::Decl { size, init } => i += self.decl(n.at, *size, init.as_deref(), &v[i..], &mut out)?,
                Ct::OpenDecl { size, items } => {
                    let node = self.open(n.at, *size);
                    let mut items: Vec<&Ex> = items.iter().collect();
                    let mut start = Ex::Addr(base::FRAME, -self.depth, 6);
                    if let Some(N { ct: Ct::Aggr(_, _, l), .. }) = v.get(i) && items.is_empty() {
                        items = l.iter().collect();
                        start = Ex::Target;
                        i += 1;
                    }
                    let mut t = self.inf.ty(node);
                    let plain = if self.inf.indexed(node) { uniform(items.iter().copied(), &start) } else { None };
                    if let Some(a) = plain { t = a } else if !matches!(t, Ty::Array(..)) { t = Ty::Array(t.clone().into(), (*size as u32 / self.size(&t).max(1)).max(1)) }
                    let Ty::Array(e, _) = &t else { unreachable!() };
                    let mut e = e.clone();
                    let mut list = self.list(&items, &t);
                    let cell = self.d.cell() as u32;
                    let fits = |s: &Self, l: &Init, e: &Ty| matches!(l, Init::List(l) if (l.len() as u32 * s.size(e)).next_multiple_of(cell) == *size as u32);
                    if !matches!(&list, Ok(l) if fits(self, l, &e)) {
                        let g = self.guess(&items, &start, *size as u32);
                        list = self.list(&items, &Ty::Array(g.clone().into(), 1));
                        e = g.into();
                    }
                    let list = list?;
                    let Init::List(l) = &list else { bail!("array list") };
                    let full = Ty::Array(e.clone(), l.len() as u32);
                    let name = self.var(self.depth, *size, full, "v");
                    out.push(Stmt::Decl(crate::ast::Var { ty: Some(Ty::Array(e, 0)), name, init: Some(list), register: false }));
                }
                Ct::LateDecl { size, init } => {
                    let node = self.open(n.at, *size);
                    let Ex::Init { val, .. } = init else { bail!("late declaration") };
                    let (e, t) = self.rv(val)?;
                    let (e, t) = if t == Ty::Void { self.val(val, Some(0))? } else { (e, t) };
                    let _ = node;
                    let name = self.var(self.depth, *size, t, "v");
                    out.push(Stmt::Decl(crate::ast::Var { ty: None, name, init: Some(Init::Expr(e)), register: self.direct.contains(&self.depth) }));
                }
                Ct::Label => out.push(Stmt::Label(format!("u{:x}", n.at).into())),
                ct => { let s = self.stmt(n.at, ct)?; out.push(s) }
            }
            let texts = std::mem::replace(&mut self.skipped, outer);
            self.first_text = first;
            if !texts.is_empty() { out.insert(before, Stmt::Text(texts.into_values().flatten().collect())) }
        }
        for (lo, hi, at) in cases { if !v.iter().any(|n| n.at == *at) { out.push(Stmt::Case(lo.clone(), hi.clone())) } }
        if default.is_some_and(|d| !v.iter().any(|n| n.at == d)) { out.push(Stmt::Default) }
        Ok(out)
    }

    /// Makes room for variables; the node of the last one.
    fn open(&mut self, at: u32, size: i32) -> crate::infer::Id {
        self.inf.push_chunk(at, self.depth, self.depth + size);
        self.depth += size;
        self.inf.place(&Ex::Addr(base::FRAME, -self.depth, 2))
    }

    fn var(&mut self, off: i32, size: i32, ty: Ty, prefix: &str) -> Name {
        let name: Name = format!("{prefix}{off:x}").into();
        self.vars.push(Var { off, size, name: name.clone(), ty });
        name
    }

    fn decl(&mut self, at: u32, size: i32, init: Option<&Ct>, next: &[N], out: &mut Vec<Stmt>) -> Res<usize> {
        let (func, lo) = (self.inf.current(), self.depth);
        self.open(at, size);
        let mut slots = self.inf.slots(func, at, lo, self.depth);
        if let Some(Ct::Expr(Ex::Copy { n, .. })) = init && let Ex::Const(n, _) = **n {
            while slots.len() > 1 && (slots.last().unwrap().size as i64) < n { let i = slots.len() - 2; let s = slots.remove(i); slots[i].size += s.size; }
        }
        let mut last = None;
        for s in slots {
            let room = s.size;
            let mut t = if s.node == usize::MAX { INT } else { self.inf.ty(s.node) };
            if matches!(t, Ty::Void | Ty::Func(_) | Ty::Host(_)) { t = INT }
            let cell = self.d.cell();
            let slot = |n: u32| n.next_multiple_of(cell as u32).max(cell as u32) as i32;
            if let Ty::Array(e, _) = &t {
                let n = self.size(e).max(1);
                t = Ty::Array(e.clone(), (room as u32 / n).max(1));
            }
            if let Some(Ct::Expr(Ex::Copy { src, .. })) = init && matches!(**src, Ex::Addr(base::TEXT, ..)) && s.off == self.depth { t = Ty::Array(Ty::Int(1, true).into(), room as u32) }
            if let Some(Ct::Expr(Ex::Copy { n, src, .. })) = init && let Ex::Const(n, _) = **n && s.off == self.depth && self.size(&t) != n as u32 && !matches!(**src, Ex::Addr(base::TEXT, ..)) { t = self.inf.opaque_ty(n as u32) }
            if let Some(Ct::Aggr(true, _, items)) = init && s.off == self.depth && s.node != usize::MAX && self.inf.indexed(s.node) && let Some(a) = uniform(items.iter(), &Ex::Target) && self.size(&a) <= room as u32 && slot(self.size(&a)) == room { t = a }
            let mut have = slot(self.size(&t));
            if have < room && !t.scalar() && !matches!(t, Ty::Array(..)) {
                let n = room as u32 / self.size(&t);
                if n > 1 && slot(n * self.size(&t)) == room { t = Ty::Array(t.into(), n); have = room }
            }
            if have > room || s.node == usize::MAX && room > cell { t = Ty::Array(INT.into(), room as u32 / 4); have = room }
            if self.d.v1 && have < room {
                let (one, n) = (self.size(&t), room as u32);
                t = if n.is_multiple_of(one) { Ty::Array(t.into(), n / one) } else { self.inf.opaque_ty(n) };
                have = room;
            }
            if have < room {
                let left = room - have;
                let ut = if left == cell { INT } else { Ty::Array(INT.into(), left as u32 / 4) };
                let name = self.var(s.off - have, left, ut.clone(), "unused");
                out.push(Stmt::Decl(crate::ast::Var { ty: Some(ut), name, init: None, register: false }));
            }
            let name = self.var(s.off, have, t.clone(), if s.node == usize::MAX { "unused" } else { "v" });
            let register = self.direct.contains(&s.off);
            out.push(Stmt::Decl(crate::ast::Var { ty: Some(t.clone()), name: name.clone(), init: None, register }));
            last = Some((name, t));
        }
        let Some(init) = init else { return Ok(0) };
        if let Ct::Expr(e) = init && match e { Ex::Assign { val, kv, .. } => self.d.old || *kv >= 4 || !crate::lower::fixed(val), Ex::Copy { src, late: false, .. } => self.d.old || !crate::lower::fixed(src), _ => false } {
            let e = self.rv(e)?.0;
            out.push(Stmt::Expr(e));
            return Ok(0);
        }
        let (name, t) = last.unwrap();
        let mut used = 0;
        let one = |s: &mut Self, items: &[&Ex]| -> Res<Init> { s.list(items, &t) };
        let list = match init {
            Ct::Aggr(true, _, items) => {
                self.target.push((E::Name(name.clone()), t.clone()));
                let node = self.inf.place(&Ex::Addr(base::FRAME, -self.depth, 2));
                self.inf.push_target(node);
                let v: Vec<&Ex> = items.iter().collect();
                let mut r = one(self, &v);
                self.target.pop();
                if r.is_err() {
                    let room = self.vars.last().unwrap().size as u32;
                    let g = self.guess(&v, &Ex::Target, room);
                    self.target.push((E::Name(name), g.clone()));
                    r = self.list(&v, &g);
                    self.target.pop();
                    self.vars.last_mut().unwrap().ty = g.clone();
                    let Some(Stmt::Decl(d)) = out.last_mut() else { unreachable!() };
                    d.ty = Some(g);
                }
                self.inf.pop_target();
                r?
            }
            Ct::Expr(e @ Ex::Fill(..)) => { let e = self.rv(e)?.0; out.push(Stmt::Expr(e)); return Ok(0) }
            Ct::Expr(e) => {
                let me = Ex::Addr(base::FRAME, -self.depth, crate::isa::addr_size(-self.depth));
                // an element is not part of a list: the statement after the declaration
                if let Ex::Init { dst, .. } | Ex::Copy { dst, .. } | Ex::Assign { dst, .. } = e && item_offset(dst, &me).is_none() {
                    let e = self.rv(e)?.0;
                    out.push(Stmt::Expr(e));
                    return Ok(0);
                }
                let mut v = vec![e];
                for n in next {
                    let Ct::Expr(e @ (Ex::Init { dst, .. } | Ex::Copy { dst, late: true, .. })) = &n.ct else { break };
                    if item_offset(dst, &me).is_none_or(|o| o == 0) || self.labels.contains(&n.at) { break }
                    v.push(e);
                    used += 1;
                }
                match one(self, &v) {
                    Ok(l) => l,
                    Err(_) => {
                        let room = self.vars.last().unwrap().size as u32;
                        let g = self.guess(&v, &me, room);
                        let l = self.list(&v, &g)?;
                        self.vars.last_mut().unwrap().ty = g.clone();
                        let Some(Stmt::Decl(d)) = out.last_mut() else { unreachable!() };
                        d.ty = Some(g);
                        l
                    }
                }
            }
            Ct::Temp(..) => bail!("declaration with a compound literal"),
            _ => bail!("declaration value"),
        };
        let Some(Stmt::Decl(v)) = out.last_mut() else { unreachable!() };
        v.init = Some(list);
        Ok(used)
    }

    /// Member assignments of a list back to braces.
    fn list(&mut self, items: &[&Ex], t: &Ty) -> Res<Init> {
        let mut v = vec![];
        for e in items {
            let kind = match e {
                Ex::Init { kd, .. } | Ex::Assign { kd, .. } => *kd as u32,
                Ex::Copy { n, .. } if let Ex::Const(n, _) = **n => COPY + n as u32,
                _ => 0,
            };
            let (dst, val, kv) = match e {
                Ex::Init { dst, val, kv, .. } | Ex::Assign { op: calc::SET, dst, val, kv, .. } => (dst, val, Some(*kv)),
                Ex::Copy { dst, src, .. } => (dst, src, None),
                _ => bail!("list item"),
            };
            let mut b = &**dst;
            while let Ex::Bin { l, .. } = b { b = l }
            let Some(o) = item_offset(dst, b) else { bail!("list position") };
            let e = match (kv, e) {
                (Some(k), _) => if k < 4 { self.val(val, Some(k))?.0 } else { self.operand(val, k)?.0 },
                (None, Ex::Copy { n, kv, .. }) => { let Ex::Const(n, _) = **n else { bail!("list copy") }; self.copied(val, n as u32, *kv)? }
                _ => unreachable!(),
            };
            v.push((o, kind, e));
        }
        if t.scalar() && v[0].1 != t.kind() as u32 { bail!("list of another kind") }
        let out_of_order = v.windows(2).any(|w| w[0].0 > w[1].0);
        let mut it = v.into_iter().peekable();
        if out_of_order && let Ty::Struct(s) = t {
            let f = &self.inf.structs.structs[*s].fields;
            return it.map(|(o, k, e)| match f.iter().find(|f| f.off == o && (k >= COPY || f.ty.kind() as u32 == k)) { Some(f) if k < COPY || matches!((&f.ty, &e), (Ty::Array(x, n), E::Str(_)) if **x == Ty::Int(1, true) && *n >= k - COPY) || matches!(f.ty, Ty::Struct(_)) && self.size(&f.ty) == k - COPY => Ok(Init::Named(f.name.clone(), Init::Expr(e).into())), _ => Err("list order".into()) }).collect::<Res<_>>().map(Init::List);
        }
        let r = if t.scalar() { Init::Expr(it.next().unwrap().2) } else { self.fill(t, 0, &mut it)? };
        if let Some((o, ..)) = it.next() { bail!("list item at {o} has no place") }
        Ok(r)
    }

    fn fill(&mut self, t: &Ty, off: u32, it: &mut std::iter::Peekable<std::vec::IntoIter<(u32, u32, E)>>) -> Res<Init> {
        let end = off + self.size(t);
        let Some(&(o, k, _)) = it.peek() else { return Ok(Init::Skip) };
        if o >= end { return Ok(Init::Skip) }
        if t.scalar() { if o != off || k != t.kind() as u32 { bail!("list position {o}") } return Ok(Init::Expr(it.next().unwrap().2)) }
        if o == off && k >= COPY && (matches!(t, Ty::Struct(_)) && self.size(t) == k - COPY || matches!((t, it.peek()), (Ty::Array(x, n), Some((_, _, E::Str(_)))) if **x == Ty::Int(1, true) && *n >= k - COPY)) { return Ok(Init::Expr(it.next().unwrap().2)) }
        let mut v = vec![];
        match t {
            Ty::Array(e, n) => for i in 0..*n { v.push(self.fill(e, off + i * self.size(e), it)?) },
            Ty::Struct(s) => for f in self.inf.structs.structs[*s].fields.clone() { v.push(self.fill(&f.ty, off + f.off, it)?) },
            _ => bail!("list for a variable without parts"),
        }
        while matches!(v.last(), Some(Init::Skip)) { v.pop(); }
        Ok(Init::List(v))
    }

    fn body(&mut self, v: &[N]) -> Res<Vec<Stmt>> { self.block(v, &[], None) }
    /// Body of a statement: without braces it is no block in 2.01.
    fn part(&mut self, v: &[N]) -> Res<Vec<Stmt>> { if self.d.v2 { self.stmts(v, &[], None) } else { self.body(v) } }

    fn stmt(&mut self, at: u32, s: &Ct) -> Res<Stmt> {
        Ok(match s {
            Ct::Block(b) => Stmt::Block(self.body(b)?),
            Ct::Void(e) => {
                let (e, t) = self.rv(e)?;
                Stmt::Expr(if t == Ty::Void { e } else { E::Cast(Ty::Void, e.into()) })
            }
            Ct::Expr(Ex::Seq(v)) => Stmt::Expr(E::Comma(self.vals(v)?)),
            Ct::Expr(e) if self.d.v2 && matches!(e, Ex::Call(..) | Ex::Host(..)) => {
                let (x, t) = self.rv(e)?;
                Stmt::Expr(if t == Ty::Void { self.val(e, Some(0))?.0 } else { x })
            }
            Ct::Expr(e) => Stmt::Expr(self.rv(e)?.0),
            Ct::Comma(v) => Stmt::Expr(E::Comma(self.vals(v)?)),
            Ct::Pop(_) => bail!("unused value"),
            Ct::Return(None) => Stmt::Return(None),
            Ct::Return(Some(e)) => {
                let c = self.ret.class();
                Stmt::Return(Some(match e {
                    Ex::Cast(0x10, to, a) if *to == self.ret.kind() && matches!(**a, Ex::Const(..)) => self.val(a, Some(0))?.0,
                    Ex::Cast(from, to, a) if *from >= 4 && *to == self.ret.kind() => self.val(a, Some(crate::isa::kind::class(*from)))?.0,
                    e if self.ret == Ty::Void => self.rv(e)?.0,

                    e => self.val(e, Some(c))?.0,
                }))
            }
            Ct::If(arms, els) => {
                let mut v = vec![];
                for (c, b) in arms {
                    let mut body = self.part(b)?;
                    let mut inner = None;
                    // tests one after another: `if` in `if`
                    // an empty `else` belongs to the innermost one
                    if c.len() > 1 && els.as_ref().is_some_and(|e| e.is_empty()) && arms.len() == 1 { inner = Some(vec![]) }
                    else if c.len() > 1 && (arms.len() > 1 || els.is_some()) { bail!("nested if with else") }
                    let empty = inner.is_some();
                    for c in c[1..].iter().rev() { body = vec![Stmt::If(vec![(self.rv(c)?.0, body)], inner.take())] }
                    if empty { return Ok(Stmt::If(vec![(self.rv(&c[0])?.0, body)], None)) }
                    v.push((self.rv(&c[0])?.0, body))
                }
                Stmt::If(v, els.as_ref().map(|b| self.part(b)).transpose()?)
            }
            Ct::While(c, b) => { let [c] = &c[..] else { bail!("chain in while") }; let c = self.rv(c)?.0; Stmt::While(c, self.part(b)?) }
            Ct::DoWhile(c, b) => { let [c] = &c[..] else { bail!("chain in while") }; let c = self.rv(c)?.0; Stmt::DoWhile(self.part(b)?, c) }
            Ct::Forever(_) => bail!("loop without a condition"),
            Ct::For { cond, body, inc } | Ct::OldFor { cond, inc, body } => {
                let cond = if cond.is_empty() { None } else { Some(self.conds(cond)?) };
                let inc = match inc.as_deref() {
                    None => None,
                    Some(i) => match self.stmt(at, i)? { Stmt::Expr(e) => Some(e), _ => bail!("increment") },
                };
                Stmt::For { init: None, cond, inc, body: self.part(body)? }
            }
            Ct::Switch { val, body, cases, default } => {
                let val = self.rv(val)?.0;
                let mut c = vec![];
                for (lo, hi, at) in cases {
                    let hi = match hi { Some(h) => Some(self.val(h, Some(0))?.0), None => None };
                    c.push((self.val(lo, Some(0))?.0, hi, *at));
                }
                let body = match &body[..] { [N { ct: Ct::Block(b), .. }] if self.d.v2 => b, b => b };
                Stmt::Switch(val, self.block(body, &c, *default)?)
            }
            Ct::Aggr(true, d, items) if let [Ex::Copy { dst, src, n, kv, .. }] = &items[..] && self.d.v2 && item_offset(dst, &Ex::Target) == Some(0) => {
                let Ex::Const(n, _) = **n else { bail!("copy of unknown size") };
                let (d, _) = self.whole(d, n as u32)?;
                Stmt::Expr(E::Assign(calc::COPY, d.into(), self.copied(src, n as u32, *kv)?.into()))
            }
            Ct::Aggr(_, d, items) => {
                let (mut e, mut t) = self.place(d)?;
                if self.d.v2 && !t.scalar() {
                    let end = items.iter().filter_map(|i| match i {
                        Ex::Init { kd, dst, .. } => Some(item_offset(dst, &Ex::Target)? as u32 + kind::size(*kd)),
                        Ex::Copy { dst, n, .. } if let Ex::Const(n, _) = **n => Some(item_offset(dst, &Ex::Target)? as u32 + n as u32),
                        _ => None,
                    }).max().unwrap_or(0);
                    (e, t) = self.least(e, t, end);
                }
                let node = self.inf.place(d);
                let ideal = self.inf.ty(node);
                let last = items.iter().filter_map(|e| match e { Ex::Init { dst, .. } | Ex::Copy { dst, .. } => item_offset(dst, &Ex::Target).map(|o| o + if let Ex::Copy { n, .. } = e && let Ex::Const(n, _) = **n { (n as u32).saturating_sub(4) } else { 0 }), _ => None }).max().unwrap_or(0);
                let (e, t) = if !t.scalar() && self.size(&t) > last { (e, t) } else {
                    let t = if self.size(&ideal) > last && !ideal.scalar() { ideal } else { bail!("list for an unknown structure") };
                    (E::Deref(E::Cast(t.clone().ptr(), self.addr_of(e, t.clone()).0.into()).into()), t)
                };
                self.target.push((e.clone(), t.clone()));
                self.inf.push_target(node);
                let v: Vec<&Ex> = items.iter().collect();
                let mut r = self.list(&v, &t);
                self.target.pop();
                let mut e = e;
                if r.is_err() {
                    let g = self.guess(&v, &Ex::Target, last + 4);
                    e = E::Deref(E::Cast(g.clone().ptr(), self.addr_of(e, t).0.into()).into());
                    self.target.push((e.clone(), g.clone()));
                    r = self.list(&v, &g);
                    self.target.pop();
                }
                self.inf.pop_target();
                let l = match r? { Init::List(l) => l, i => vec![i] };
                Stmt::Expr(E::AssignList(e.into(), l))
            }
            Ct::Temp(size, items, s) => {
                self.inf.push_chunk(at | 0x8000_0000, self.depth, self.depth + size);
                let (lo, hi) = (self.depth, self.depth + size);
                let mut starts = vec![];
                let mut seen = |e: &Ex| literals(e, lo, hi, &mut starts);
                match &**s { Ct::Expr(e) | Ct::Pop(e) | Ct::Return(Some(e)) => seen(e), Ct::Comma(v) => v.iter().for_each(seen), Ct::Aggr(_, d, v) => { seen(d); v.iter().for_each(seen) } _ => {} }
                starts.sort();
                starts.dedup();
                let mark = self.temps.len();
                let mut done = lo;
                for o in starts {
                    let me = Ex::Addr(base::FRAME, -o, 6);
                    let node = self.inf.place(&me);
                    let mine: Vec<&Ex> = items.iter().filter(|e| item_base(e) == Some(o)).collect();
                    let mut t = self.inf.ty(node);
                    let room = (o - done) as u32;
                    if self.size(&t).next_multiple_of(8) != room || t.scalar() { t = self.guess(&mine, &me, room) }
                    if let Ty::Array(e, _) = &t { t = Ty::Array(e.clone(), (room / self.size(e)).max(1)) }
                    let l = match self.list(&mine, &t) {
                        Ok(l) => l,
                        Err(_) => { t = self.guess(&mine, &me, room); self.list(&mine, &t)? }
                    };
                    let l = match l { Init::List(l) => l, i => vec![i] };
                    self.temps.push(Temp { off: o, size: o - done, e: E::Compound(t.clone(), l), ty: t });
                    done = o;
                }
                let r = self.stmt(at, s);
                self.temps.truncate(mark);
                self.inf.pop_chunks(self.inf.chunk_count() - 1);
                r?
            }
            Ct::Break => Stmt::Break,
            Ct::Continue => Stmt::Continue,
            Ct::Goto(o) => Stmt::Goto(format!("l{o:x}").into()),
            Ct::Decl { .. } | Ct::LateDecl { .. } | Ct::OpenDecl { .. } | Ct::Label => unreachable!(),
        })
    }

    /// Structure for a literal nothing else is known about.
    fn guess(&mut self, items: &[&Ex], me: &Ex, room: u32) -> Ty {
        let mut f: Vec<(Name, Ty)> = vec![];
        let mut end = 0;
        let mut items = items.to_vec();
        items.sort_by_key(|e| match e { Ex::Init { dst, .. } | Ex::Assign { dst, .. } | Ex::Copy { dst, .. } => item_offset(dst, me), _ => None });
        for e in items {
            let (dst, kd, copy) = match e { Ex::Init { dst, kd, .. } | Ex::Assign { dst, kd, .. } => (dst, *kd, 0), Ex::Copy { dst, n, .. } => (dst, 0, if let Ex::Const(n, _) = **n { n as u32 } else { 0 }), _ => continue };
            if let Some(o) = item_offset(dst, me) && o >= end {
                let align = if copy > 0 { 1 } else { kind::size(kd) };
                while end.next_multiple_of(align) < o || copy > 0 && end < o {
                    let word = end % 4 == 0 && end + 4 <= o;
                    f.push((format!("u{end:x}").into(), if word { INT } else { Ty::Int(1, false) }));
                    end += if word { 4 } else { 1 };
                }
                let t = if let Ex::Copy { src, .. } = e && matches!(**src, Ex::Addr(base::TEXT, ..)) { Ty::Array(Ty::Int(1, true).into(), copy) } else if copy > 0 { self.inf.opaque_ty(copy) } else { Ty::of_kind(kd) };
                end = o + if copy > 0 { copy } else { kind::size(kd) };
                f.push((format!("m{o:x}").into(), t));
            }
        }
        while end + 4 <= room && room - end >= 8 { f.push((format!("u{end:x}").into(), INT)); end += 4 }
        self.inf.add_struct(f)
    }
}

/// `{1, 2, 3}`: the array these items make.
fn uniform<'a>(items: impl Iterator<Item = &'a Ex>, start: &Ex) -> Option<Ty> {
    let mut first = None;
    let mut n = 0;
    let mut text = true;
    for (i, e) in items.enumerate() {
        n = i as u32 + 1;
        let (Ex::Init { dst, kd, val, .. } | Ex::Assign { dst, kd, val, .. }) = e else { return None };
        text &= matches!(**val, Ex::Addr(base::TEXT, ..));
        if *first.get_or_insert(*kd) != *kd || item_offset(dst, start)? != i as u32 * kind::size(*kd) { return None }
    }
    (n > 1).then(|| Ty::Array(if text { Ty::Int(1, true).ptr() } else { Ty::of_kind(first.unwrap()) }.into(), n))
}

fn item_base(e: &Ex) -> Option<i32> {
    let (Ex::Init { dst, .. } | Ex::Assign { dst, .. } | Ex::Copy { dst, .. }) = e else { return None };
    let mut b = &**dst;
    while let Ex::Bin { l, .. } = b { b = l }
    match b { Ex::Addr(base::FRAME, o, _) => Some(-o), _ => None }
}

/// Frame offsets of compound literals used in an expression.
fn literals(e: &Ex, lo: i32, hi: i32, out: &mut Vec<i32>) {
    if let Ex::Addr(base::FRAME, o, _) = e && -o > lo && -o <= hi { out.push(-o) }
    crate::low::kids(e).into_iter().for_each(|k| literals(k, lo, hi, out));
}

/// Position of a list item from the start of the list.
fn item_offset(e: &Ex, start: &Ex) -> Option<u32> {
    if e == start { return Some(0) }
    if let (Ex::Addr(b, o, _), Ex::Addr(c, p, _)) = (e, start) && b == c && o == p { return Some(0) }
    match e {
        Ex::Bin { op: calc::ADD, kl: 0, kr: 0, l, r, .. } => {
            let o = match &**r {
                Ex::Const(c, _) => *c as u32,
                Ex::Bin { op: calc::MUL, l, r, .. } => match (&**l, &**r) { (Ex::Const(a, _), Ex::Const(b, _)) => (a * b) as u32, _ => return None },
                _ => return None,
            };
            Some(item_offset(l, start)? + o)
        }
        _ => None,
    }
}

fn direct(e: &Ex, out: &mut HashSet<i32>) {
    if let Ex::Bin { kl, kr, l, r, .. } = e {
        for (k, e) in [(kl, l), (kr, r)] { if *k >= 4 && let Ex::Addr(base::FRAME, o @ ..0, _) = **e { out.insert(-o); } }
    }
    crate::low::kids(e).into_iter().for_each(|k| direct(k, out));
}

/// `e` with the constant that decides its type as a 64-bit one.
fn longer(e: &E) -> Option<E> {
    match e {
        E::Int(v, false, _) => Some(E::Int(*v, false, true)),
        E::Bin(op @ 8..=11, a, b) => Some(E::Bin(*op, longer(a)?.into(), b.clone())),
        _ => None,
    }
}
