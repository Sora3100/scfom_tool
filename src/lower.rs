//! C functions to the block structure of `tree`: chooses operand kinds, constant sizes and evaluation order the way
//! the original compilers did.

use crate::ast::*;
use crate::format::Res;
use crate::isa::{addr_size, base, calc};
use crate::low::{Ex, Order, THREAD};
use crate::tree::{Ct, N};
use std::collections::HashMap;
use std::rc::Rc;

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

/// Generations of the compiler.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Dialect {
    /// 3.01 order of evaluation, no folding of loads into operations
    pub v301: bool,
    /// 3.01 as used for Vesperia: PUSHR POPR pairs stay, unused results are dropped in a separate step
    pub old: bool,
    /// 2.01 (Rebirth): 4 byte stack cells, numbers of host functions inside of the instruction, arguments removed by the
    /// caller, blocks end with a stack adjustment even if it is 0. Otherwise like `old`.
    pub v2: bool,
    /// 1.02 (Destiny 2), in addition to `v2`: every variable has a stack adjustment of its own, blocks leave no other traces,
    /// indices are never computed by the compiler.
    pub v1: bool,
    /// Nothing follows a `return` at the end of a function.
    pub last_ret: bool,
}

impl Dialect {
    /// 2.01 only: braces and lists leave traces of their own.
    pub fn v201(&self) -> bool { self.v2 && !self.v1 }
    /// Bytes of a value on the stack.
    pub fn cell(&self) -> i32 { if self.v2 { 4 } else { 8 } }
    /// First argument, seen from the frame.
    pub fn args(&self) -> i32 { if self.v2 { 8 } else { 24 } }
}

/// Outside of a function: strings and function addresses.
pub trait Outer {
    fn string(&mut self, s: &Rc<[u8]>) -> u32;
    /// a string without a use
    fn unused(&mut self, s: &[u8]);
    /// address and instruction size
    fn function(&mut self, key: u32) -> (i32, u8);
}

#[derive(Clone)]
enum Local { Var { off: i32, ty: Ty, register: bool }, Param { n: i32, ty: Ty } }

pub struct Lower<'a> {
    pub d: Dialect,
    pub types: &'a Types,
    pub syms: &'a Syms,
    pub out: &'a mut dyn Outer,
    pub ret: Ty,
    scopes: Vec<HashMap<Name, Local>>,
    depth: i32,
    next: u32,
    labels: HashMap<Name, u32>,
    /// Compound literals of the current statement: size, member assignments.
    temp: (i32, Vec<Ex>),
}

/// A place in memory; `direct`: a variable itself, members are part of its address.
struct Place { ex: Ex, ty: Ty, direct: bool }

fn min(v: i64) -> u8 {
    if v as i8 as i64 == v { 2 } else if v as i16 as i64 == v { 3 } else if v as i32 as i64 == v { 5 } else { 9 }
}
fn num(v: i64) -> Ex { Ex::Const(v, min(v)) }

/// Results of calls are whole words, small unsigned ones stay unsigned.
pub fn returned(t: &Ty) -> Ty {
    if let Ty::Int(..4, false) = t { Ty::Int(4, false) } else { t.clone() }
}
/// Type of `c ? a : b`.
pub fn choice(d: Dialect, a: &Ty, b: &Ty) -> Ty {
    if d.v301 || a.class() == 2 || b.class() == 2 { result_class(d, a, b) } else { b.clone() }
}
pub fn result_class(d: Dialect, a: &Ty, b: &Ty) -> Ty {
    if a.class() == 2 || b.class() == 2 { return Ty::Float }
    let long = matches!(a, Ty::Int(8, _)) || matches!(b, Ty::Int(8, _));
    // small types become int; in 3.01 everything does
    if long && !d.v301 { return Ty::Int(8, !(matches!(a, Ty::Int(8, false)) || matches!(b, Ty::Int(8, false)))) }
    let word = |t: &Ty| !d.v301 && matches!(t, Ty::Int(4.., false));
    Ty::Int(if long { 8 } else { 4 }, !(word(a) || word(b)))
}

/// Type of an operation: a shift keeps the type of its left side.
pub fn result(d: Dialect, op: u8, a: &Ty, b: &Ty) -> Ty {
    if (17..=22).contains(&op) { INT } else if (8..=11).contains(&op) && !d.v301 { if a.class() == 1 { a.clone() } else if b.class() == 1 { b.clone() } else { result_class(d, a, b) } } else { result_class(d, a, b) }
}

/// Class of the constant in `++` and `--`.
pub fn step_class(d: Dialect, post: bool, t: &Ty) -> u8 {
    if d.v2 { (*t == Ty::Float) as u8 * 2 } else if d.old { post as u8 } else if d.v301 && matches!(t, Ty::Ptr(_)) { 1 } else { t.class() }
}

/// Type of a value after it was loaded.
fn promote(t: Ty) -> Ty {
    match t { Ty::Int(n, s) if n < 4 => Ty::Int(4, s), t => t }
}

impl<'a> Lower<'a> {
    pub fn new(d: Dialect, types: &'a Types, syms: &'a Syms, out: &'a mut dyn Outer) -> Self {
        Lower { d, types, syms, out, ret: Ty::Void, scopes: vec![], depth: 0, next: 0, labels: HashMap::new(), temp: (0, vec![]) }
    }

    pub fn function(&mut self, ret: &Ty, params: &[(Name, Ty)], body: &[Stmt]) -> Res<Vec<N>> {
        self.ret = ret.clone();
        self.scopes = vec![params.iter().enumerate().map(|(n, (name, ty))| (name.clone(), Local::Param { n: n as i32, ty: ty.clone() })).collect()];
        self.depth = 0;
        self.next = 0;
        self.labels.clear();
        self.block(body)
    }

    fn block(&mut self, v: &[Stmt]) -> Res<Vec<N>> {
        self.scopes.push(HashMap::new());
        let before = self.depth;
        let r = self.stmts(v);
        self.depth = before;
        self.scopes.pop();
        r
    }

    /// Body of a statement: without braces it is no block in 2.01.
    fn part(&mut self, v: &[Stmt]) -> Res<Vec<N>> { if self.d.v201() { self.stmts(v) } else { self.block(v) } }

    fn at(&mut self) -> u32 { self.next += 1; self.next }
    fn label(&mut self, n: &Name) -> u32 {
        if let Some(&l) = self.labels.get(n) { return l }
        let l = 0x8000_0000 + self.labels.len() as u32;
        self.labels.insert(n.clone(), l);
        l
    }

    fn stmts(&mut self, v: &[Stmt]) -> Res<Vec<N>> {
        let mut out = vec![];
        for s in v {
            let at = self.at();
            let before = out.len();
            self.stmt(s, &mut out)?;
            if let Some(n) = out.get_mut(before) && n.at == 0 { n.at = at }
        }
        Ok(out)
    }

    fn stmt(&mut self, s: &Stmt, out: &mut Vec<N>) -> Res<()> {
        let n = |ct| N { at: 0, ct };
        let ct = match s {
            Stmt::Decl(v) => return self.decl(v, out),
            Stmt::Text(v) => { for s in v { self.out.unused(s) } return Ok(()) }
            Stmt::Block(b) => Ct::Block(self.block(b)?),
            Stmt::Expr(e) => self.expr_stmt(e)?,
            Stmt::Return(None) => Ct::Return(None),
            Stmt::Return(Some(e)) => {
                let (x, t) = self.rv(e)?;
                let r = self.ret.clone();
                // the only implicit conversion
                let x = if r != Ty::Void && (t.class() == 2) != (r.class() == 2) {
                    Ex::Cast(if let E::Int(..) = e { 0x10 } else { t.kind() }, r.kind(), x.into())
                } else { x };
                self.temps(Ct::Return(Some(x)))
            }
            Stmt::If(arms, els) => {
                let mut v = vec![];
                for (c, b) in arms { let c = vec![self.rv(c)?.0]; v.push((c, self.part(b)?)) }
                Ct::If(v, els.as_ref().map(|b| self.part(b)).transpose()?)
            }
            Stmt::While(c, b) => { let c = vec![self.rv(c)?.0]; Ct::While(c, self.part(b)?) }
            Stmt::DoWhile(b, c) => { let b = self.part(b)?; Ct::DoWhile(vec![self.rv(c)?.0], b) }
            Stmt::For { init, cond, inc, body } => {
                if let Some(i) = init { let mut v = self.stmts(std::slice::from_ref(i))?; out.append(&mut v) }
                let old = self.d.old;
                let cond = match cond { None => vec![], Some(c) => self.conds(c)? };
                let inc = inc.as_ref().map(|e| self.expr_stmt(e)).transpose()?.map(Box::new);
                let body = self.part(body)?;
                if old { Ct::OldFor { cond, inc, body } } else { Ct::For { cond, inc, body } }
            }
            Stmt::Switch(e, b) => {
                let val = self.rv(e)?.0;
                return self.switch(val, b).map(|c| out.push(n(c)));
            }
            Stmt::Case(..) | Stmt::Default => bail!("case outside of a switch"),
            Stmt::Break => Ct::Break,
            Stmt::Continue => Ct::Continue,
            Stmt::Goto(l) => Ct::Goto(self.label(l)),
            Stmt::Label(l) => { let at = self.label(l); out.push(N { at, ct: Ct::Label }); return Ok(()) }
        };
        out.push(n(ct));
        Ok(())
    }

    fn switch(&mut self, val: Ex, b: &[Stmt]) -> Res<Ct> {
        self.scopes.push(HashMap::new());
        let before = self.depth;
        let (mut body, mut cases, mut default) = (vec![], vec![], None);
        let mut waiting: Vec<Option<(Ex, Option<Ex>)>> = vec![];
        for s in b {
            match s {
                Stmt::Case(lo, hi) => {
                    let lo = self.rv(lo)?.0;
                    let hi = hi.as_ref().map(|h| self.rv(h)).transpose()?.map(|x| x.0);
                    waiting.push(Some((lo, hi)));
                }
                Stmt::Default => waiting.push(None),
                Stmt::Text(_) => self.stmt(s, &mut body)?,
                s => {
                    let at = self.at();
                    let k = body.len();
                    self.stmt(s, &mut body)?;
                    if let Some(n) = body.get_mut(k) && n.at == 0 { n.at = at }
                    let at = body.get(k).map(|n| n.at).unwrap_or(at);
                    for w in waiting.drain(..) { match w { Some((a, b)) => cases.push((a, b, at)), None => default = Some(at) } }
                }
            }
        }
        // labels at the end: nothing follows them
        let at = 0xffff_0000 + self.at();
        for w in waiting { match w { Some((a, b)) => cases.push((a, b, at)), None => default = Some(at) } }
        self.depth = before;
        self.scopes.pop();
        if self.d.v201() { body = vec![N { at: self.at(), ct: Ct::Block(body) }] }
        Ok(Ct::Switch { val, body, cases, default })
    }

    /// The parts of `&&` in a `for` are tested one by one.
    fn conds(&mut self, e: &E) -> Res<Vec<Ex>> {
        match e {
            E::And(v) if v.len() > 1 => v.iter().map(|e| Ok(self.rv(e)?.0)).collect(),
            E::And(v) => Ok(vec![self.rv(&v[0])?.0]),
            e => Ok(vec![self.rv(e)?.0]),
        }
    }

    /// Wraps a statement whose expressions used compound literals.
    fn temps(&mut self, ct: Ct) -> Ct {
        let (n, items) = std::mem::take(&mut self.temp);
        if n == 0 { ct } else { Ct::Temp(n, items, ct.into()) }
    }

    fn expr_stmt(&mut self, e: &E) -> Res<Ct> {
        let ct = match e {
            E::AssignList(d, items) if self.d.v201() => {
                let p = self.place(d)?;
                let mut v = vec![];
                self.items(&Ex::Target, 0, &p.ty, items, true, &mut v)?;
                Ct::Aggr(true, p.ex, v)
            }
            E::Assign(calc::COPY, d, v) if self.d.v201() => {
                let p = self.place(d)?;
                if p.ty.scalar() { bail!(":= on this type") }
                Ct::Aggr(true, p.ex, vec![self.copy(member(Ex::Target, 0), &p.ty, v, true, true, false)?])
            }
            E::Comma(v) if self.d.v2 => Ct::Expr(Ex::Seq(v.iter().map(|e| Ok(self.value(e, false)?.0)).collect::<Res<_>>()?)),
            // 2.01 has functions without a result, others leave it on the stack
            E::Cast(Ty::Void, e) if self.d.v2 && matches!(**e, E::Call(..)) => Ct::Void(self.value(e, false)?.0),
            E::Call(..) if self.d.v2 => { let (x, t) = self.value(e, false)?; if t == Ty::Void { Ct::Void(x) } else { Ct::Expr(x) } }
            E::Comma(v) => Ct::Comma(v.iter().map(|e| Ok(self.value(e, false)?.0)).collect::<Res<_>>()?),
            E::AssignList(d, items) => {
                let p = self.place(d)?;
                let mut v = vec![];
                self.items(&Ex::Target, 0, &p.ty, items, true, &mut v)?;
                Ct::Aggr(false, p.ex, v)
            }
            e => Ct::Expr(self.value(e, !self.d.old)?.0),
        };
        Ok(self.temps(ct))
    }

    fn slot(&self, t: &Ty) -> i32 { { let n = self.d.cell() as u32; self.types.size(t).next_multiple_of(n).max(n) as i32 } }

    fn decl(&mut self, v: &Var, out: &mut Vec<N>) -> Res<()> {
        let n = |ct| N { at: 0, ct };
        let Some(ty) = &v.ty else {
            // auto: the size is only known after the value
            let Some(Init::Expr(e)) = &v.init else { bail!("auto without a value") };
            let (val, ty) = self.rv(e)?;
            let size = self.slot(&ty);
            self.depth += size;
            self.scopes.last_mut().unwrap().insert(v.name.clone(), Local::Var { off: self.depth, ty: ty.clone(), register: v.register });
            let init = Ex::Init { kd: ty.kind(), kv: ty.class(), dst: self.frame(self.depth, false).into(), val: val.into(), drop: !self.d.old };
            out.push(n(Ct::LateDecl { size, init }));
            return Ok(());
        };
        let open = matches!(ty, Ty::Array(_, 0));
        let mut ty = ty.clone();
        if let (Ty::Array(e, 0), Some(Init::List(l))) = (&ty, &v.init) { ty = Ty::Array(e.clone(), l.len() as u32) }
        let size = self.slot(&ty);
        self.depth += size;
        self.scopes.last_mut().unwrap().insert(v.name.clone(), Local::Var { off: self.depth, ty: ty.clone(), register: v.register });
        let dst = self.frame(self.depth, open);
        let mut rest = vec![];
        let init = match &v.init {
            None => None,
            Some(Init::Skip) => None,
            Some(Init::Expr(e)) if self.d.v1 => {
                let x = if ty.scalar() {
                    let (v, t) = self.rv(e)?;
                    let kv = if self.array(e)? { 1 } else { t.class() };
                    Ex::Assign { op: calc::SET, kd: ty.kind(), kv, dst: dst.into(), val: v.into(), drop: false }
                } else { self.copy(dst, &ty, e, false, false, false)? };
                Some(Box::new(Ct::Expr(x)))
            }
            Some(_) if self.d.v1 => bail!("lists are not possible for variables of functions in 1.02"),
            Some(i) if self.d.old && open => {
                let mut items = vec![];
                self.item(&Ex::Target, 0, &ty, i, true, &mut items)?;
                out.push(n(Ct::OpenDecl { size, items: vec![] }));
                out.push(n(Ct::Aggr(true, dst, items)));
                return Ok(());
            }
            Some(i) if self.d.old => {
                let mut items = vec![];
                self.item(&Ex::Target, 0, &ty, i, true, &mut items)?;
                Some(Box::new(Ct::Aggr(true, dst, items)))
            }
            Some(i) => {
                self.item(&dst, 0, &ty, i, false, &mut rest)?;
                if open {
                    out.push(n(Ct::OpenDecl { size, items: rest }));
                    return Ok(());
                }
                (!rest.is_empty()).then(|| Box::new(Ct::Expr(rest.remove(0))))
            }
        };
        let init = init.map(|c| self.temps(*c).into());
        out.push(n(Ct::Decl { size, init }));
        out.extend(rest.into_iter().map(|e| n(Ct::Expr(e))));
        Ok(())
    }

    fn items(&mut self, base: &Ex, off: u32, ty: &Ty, v: &[Init], late: bool, out: &mut Vec<Ex>) -> Res<()> {
        if let Some(Init::Named(..)) = v.first() {
            for i in v {
                let Init::Named(n, i) = i else { bail!("names for only some members") };
                let Some(f) = self.types.field(ty, n).cloned() else { bail!("no member {n}") };
                self.item(base, off + f.off, &f.ty, i, late, out)?;
            }
            return Ok(());
        }
        match ty {
            Ty::Array(e, _) => {
                let size = self.types.size(e);
                for (i, x) in v.iter().enumerate() {
                    self.item(base, off + i as u32 * size, e, x, late, out)?;
                }
            }
            Ty::Struct(s) => {
                let f = self.types.structs[*s].fields.clone();
                if v.len() > f.len() { bail!("too many values for struct {}", self.types.structs[*s].name) }
                for (f, x) in f.iter().zip(v) { self.item(base, off + f.off, &f.ty, x, late, out)? }
            }
            t => {
                let [x] = v else { bail!("several values for one variable") };
                self.item(base, off, t, x, late, out)?;
            }
        }
        Ok(())
    }

    fn item(&mut self, base: &Ex, off: u32, ty: &Ty, i: &Init, late: bool, out: &mut Vec<Ex>) -> Res<()> {
        let e = match i {
            Init::Skip => return Ok(()),
            Init::Named(..) => bail!("name in a list for something else than a structure"),
            Init::List(v) => return self.items(base, off, ty, v, late, out),
            Init::Expr(e) => e,
        };
        let dst = if off == 0 && !(self.d.v2 && *base == Ex::Target) { base.clone() } else { member(base.clone(), off) };
        let drop = !self.d.old;
        if !ty.scalar() {
            let x = self.copy(dst, ty, e, late || off > 0, true, drop)?;
            out.push(x);
            return Ok(());
        }
        let (val, t) = self.rv(e)?;
        let (kd, kv) = (ty.kind(), if self.array(e)? || self.d.old && ty.class() == 1 && unsigned(&val) { 1 } else { t.class() });
        out.push(if !late && off == 0 && fixed(&val) {
            Ex::Assign { op: calc::SET, kd, kv, dst: dst.into(), val: val.into(), drop }
        } else {
            Ex::Init { kd, kv, dst: dst.into(), val: val.into(), drop }
        });
        Ok(())
    }

    /// Structure or string to a place of type `ty`.
    fn copy(&mut self, dst: Ex, ty: &Ty, e: &E, late: bool, first: bool, drop: bool) -> Res<Ex> {
        let size = self.types.size(ty);
        let (src, size, kv) = match e {
            E::Str(s) => (Ex::Addr(base::TEXT, self.out.string(s) as i32, 0), s.len() as u32 + 1, 1),
            E::Call(..) => (self.value(e, false)?.0, size, 0),
            E::Cast(Ty::Struct(_), e) => (self.place(e)?.ex, size, 0),
            e => (self.place(e)?.ex, size, 1),
        };
        let kv = if self.d.v1 { 0 } else { kv };
        let late = late || first && !fixed(&src);
        let src = match src { Ex::Addr(b, o, 0) => Ex::Addr(b, o, addr_size(o)), s => s };
        Ok(Ex::Copy { kd: !self.d.v1 as u8, kv, dst: dst.into(), src: src.into(), n: num(size as i64).into(), late, drop })
    }

    fn frame(&self, off: i32, temp: bool) -> Ex { Ex::Addr(base::FRAME, -off, if temp { 6 } else { addr_size(-off) }) }

    fn access(&self, x: Ex, t: &Ty) -> Ex { if self.d.v2 { x } else { access(x, t) } }

    fn lookup(&self, n: &Name) -> Option<&Local> { self.scopes.iter().rev().find_map(|s| s.get(n)) }

    fn place(&mut self, e: &E) -> Res<Place> {
        Ok(match e {
            E::Name(n) => {
                if let Some(l) = self.lookup(n) {
                    match l.clone() {
                        Local::Var { off, ty, .. } => Place { ex: self.frame(off, false), ty, direct: true },
                        Local::Param { n, ty } => {
                            let (b, o) = if self.d.v301 { (base::FRAME, self.d.args() + self.d.cell() * n) } else { (base::ARGS, 8 * n) };
                            Place { ex: self.access(Ex::Addr(b, o, addr_size(o)), &ty), ty, direct: true }
                        }
                    }
                } else if &**n == SECTION {
                    Place { ex: Ex::Addr(base::SECTION, 0, 3), ty: va_args(), direct: true }
                } else if &**n == VA_ARGS {
                    Place { ex: Ex::Addr(base::ARGS, 0, 3), ty: va_args(), direct: true }
                } else {
                    match self.syms.get(n) {
                        Some(Sym::Global(o, ty)) => Place { ex: Ex::Addr(base::DATA, *o as i32, addr_size(*o as i32)), ty: ty.clone(), direct: true },
                        Some(Sym::Func(k, ty)) => {
                            let (o, size) = self.out.function(*k);
                            Place { ex: Ex::Addr(base::CODE, o, size), ty: Ty::Func(ty.clone().into()), direct: false }
                        }
                        Some(Sym::Host(id, ty)) => Place { ex: Ex::Const((*id | 0x1000_0000) as i64, 5), ty: Ty::Host(ty.clone().into()), direct: false },
                        None => bail!("{n} is not declared"),
                    }
                }
            }
            E::Deref(p) => {
                let (ex, t) = self.rv(p)?;
                let direct = matches!(ex, Ex::Addr(b, ..) if !matches!(b, base::CODE | base::TEXT));
                let Ty::Ptr(t) = t else { bail!("* of something that is not a pointer") };
                Place { ex, ty: (*t).clone(), direct }
            }
            E::Member(a, f) => {
                let p = self.place(a)?;
                let Some(f) = self.types.field(&p.ty, f) else { bail!("no member {f}") };
                let ex = match p.ex {
                    Ex::Addr(b, o, s) if p.direct && !self.d.v2 => {
                        let o = o + f.off as i32;
                        Ex::Addr(b & 15, o, if s == 6 { 6 } else { addr_size(o) })
                    }
                    x if f.off == 0 => x,
                    x => member(x, f.off),
                };
                Place { ex, ty: f.ty.clone(), direct: p.direct }
            }
            E::Arrow(a, f) => {
                let (x, t) = self.rv(a)?;
                let Ty::Ptr(t) = t else { bail!("-> {f} on something that is not a pointer") };
                let Some(f) = self.types.field(&t, f) else { bail!("no member {f}") };
                Place { ex: if f.off == 0 { x } else { member(x, f.off) }, ty: f.ty.clone(), direct: false }
            }
            E::Index(a, i) => {
                let (ex, ty) = self.index(a, i, 0)?;
                Place { ex, ty, direct: false }
            }
            E::Resource(v) => {
                let (s, before) = v.split_last().unwrap();
                for s in before { self.out.unused(s) }
                return self.place(&E::Str(s.clone()));
            }
            E::Str(s) => {
                let o = self.out.string(s) as i32;
                Place { ex: Ex::Addr(base::TEXT, o, addr_size(o)), ty: Ty::Array(Ty::Int(1, true).into(), s.len() as u32 + 1), direct: false }
            }
            E::Call(..) => {
                let (ex, ty) = self.rv(e)?;
                if !matches!(ty, Ty::Struct(_)) { bail!("a function result is not a variable") }
                Place { ex, ty, direct: false }
            }
            E::Compound(ty, v) => {
                let size = self.slot(ty);
                self.temp.0 += size;
                let off = self.depth + self.temp.0;
                let mut items = vec![];
                let dst = self.frame(off, true);
                self.items(&dst, 0, ty, v, false, &mut items)?;
                self.temp.1.append(&mut items);
                Place { ex: self.frame(off, false), ty: ty.clone(), direct: false }
            }
            _ => bail!("not a variable: {e:?}"),
        })
    }

    /// Address of `a[i]` (`addr`: the instruction form of `&a[i]`) and the element type.
    fn index(&mut self, a: &E, i: &E, addr: u8) -> Res<(Ex, Ty)> {
        // elements of an array place, or through a pointer variable
        let list = matches!(a, E::Name(n) if &**n == VA_ARGS);
        let (b, t, array) = if Self::is_place(a) {
            let p = self.place(a)?;
            let array = matches!(p.ty, Ty::Array(..));
            let (x, t) = self.load(p);
            (x, t, array)
        } else { let (x, t) = self.rv(a)?; (x, t, addr != 0) };
        let Ty::Ptr(t) = t else { bail!("[] on something that is not a pointer or array") };
        let t = (*t).clone();
        if self.d.v201() && array && addr == 0 && matches!(i, E::Int(0, ..)) { return Ok((b, t)) }
        let size = self.types.size(&t) as i64;
        let loaded = !array && matches!(b, Ex::Load(..));
        let (kl, km) = if self.d.v2 { if addr != 0 { (0, (1, 0)) } else { (1, (0, 1)) } } else if addr != 0 { (0, (1, 0)) } else { (1, (0, (loaded || list || matches!(&b, Ex::Bin { op: calc::ADD, kl: 0, r, .. } if matches!(**r, Ex::Load(..)))) as u8)) };
        if self.d.v1 {
            let mut r = self.rv(i)?.0;
            if size != 1 { r = Ex::Bin { op: calc::MUL, kl: 0, kr: 1, l: r.into(), r: num(size).into(), ord: Order::Normal } }
            return Ok((Ex::Bin { op: calc::ADD, kl: 1, kr: 0, l: b.into(), r: r.into(), ord: if loaded { Order::LateLoad } else { Order::Normal } }, t));
        }
        let ord = if loaded { Order::LateLoad } else { Order::Normal };
        let (r, ord) = match i {
            E::Int(v, ..) if addr == 0 => (num(v * size), if loaded { Order::Normal } else { ord }),
            i => {
                let x = self.rv(i)?.0;
                (if size == 1 { x } else { Ex::Bin { op: calc::MUL, kl: km.0, kr: km.1, l: x.into(), r: num(size).into(), ord: Order::Normal } }, ord)
            }
        };
        Ok((Ex::Bin { op: calc::ADD, kl, kr: 0, l: b.into(), r: r.into(), ord }, t))
    }

    fn load(&self, p: Place) -> (Ex, Ty) {
        match p.ty {
            Ty::Array(e, _) => (p.ex, Ty::Ptr(e)),
            t if t.scalar() => {
                let ex = self.access(p.ex, &t);
                (Ex::Load(t.kind(), ex.into()), t)
            }
            t => (p.ex, t.ptr()),
        }
    }

    /// Type of an assignment as a value.
    fn stored(&self, t: Ty) -> Ty { if self.d.v301 && matches!(t, Ty::Int(..)) { INT } else { promote(t) } }

    /// The address of an array (or string) as a value: unsigned, unlike other addresses.
    fn array(&mut self, e: &E) -> Res<bool> {
        // 1.02: all addresses are signed
        if self.d.v1 { return Ok(false) }
        Ok(match e {
            E::Str(_) | E::Resource(_) => true,
            E::Cond(_, a, b) => self.array(a)? || self.array(b)?,
            E::Compound(..) => false,
            e if Self::is_place(e) => {
                let save = self.temp.clone();
                let p = self.place(e)?;
                self.temp = save;
                matches!(p.ty, Ty::Array(..))
            }
            _ => false,
        })
    }

    fn is_place(e: &E) -> bool {
        !matches!(e, E::Name(n) if &**n == VA_COUNT) && matches!(e, E::Name(_) | E::Deref(_) | E::Member(..) | E::Arrow(..) | E::Index(..) | E::Compound(..) | E::Str(_) | E::Resource(_))
    }

    /// Value on the stack.
    pub fn rv(&mut self, e: &E) -> Res<(Ex, Ty)> { self.value(e, false) }

    fn value(&mut self, e: &E, drop: bool) -> Res<(Ex, Ty)> {
        Ok(match e {
            E::Int(v, u, l) => (num(*v), Ty::Int(if *l { 8 } else { 4 }, !u)),
            E::Float(0) if self.d.v2 => (Ex::Const(0, 2), Ty::Float),
            E::Float(b) => (Ex::Const(*b as i32 as i64, 5), Ty::Float),
            E::Un(op, a) => {
                let (x, k, t) = self.operand(a)?;
                (Ex::Un(*op, k, x.into()), if *op == calc::NOT || self.d.v301 && t != Ty::Float { INT } else { promote(t) })
            }
            E::Addr(a) => match &**a {
                E::Index(a, i) => { let (x, t) = self.index(a, i, 1)?; (x, t.ptr()) }
                a => { let p = self.place(a)?; (p.ex, p.ty.ptr()) }
            },
            E::Name(n) if &**n == VA_COUNT => (Ex::Load(crate::isa::kind::U4, Ex::Addr(base::ARGS | 0xc0, -8, 3).into()), INT),
            E::IncDec(post, dec, a) => {
                // `++(u32)i`: class of the step
                let (a, class) = match &**a { E::Cast(t, a) => (a, Some(t.class())), _ => (a, None) };
                let p = self.place(a)?;
                let float = p.ty == Ty::Float;
                let step = match &p.ty { Ty::Ptr(t) => self.types.size(t) as i64, _ => 1 };
                let k = p.ty.kind();
                let dst = self.access(p.ex, &p.ty);
                (Ex::Assign { op: if *post { calc::POSTINC } else { calc::PREINC }, kd: k, kv: class.unwrap_or_else(|| step_class(self.d, *post, &p.ty)), dst: dst.into(),
                    val: if float { Ex::Const(if *dec { -1f32 } else { 1f32 }.to_bits() as i32 as i64, 5) } else { num(if *dec { -step } else { step }) }.into(), drop }, self.stored(p.ty))
            }
            E::Bin(op, a, b) if !(self.d.v1 && *op == 3 && matches!(**a, E::SizeOf(_))) => return self.binary(*op, a, b),
            E::And(v) | E::Or(v) if self.d.v1 => {
                let op = if let E::And(_) = e { calc::BOTH } else { calc::EITHER };
                let mut x = self.rv(&v[0])?.0;
                for e in &v[1..] { x = Ex::Bin { op, kl: 0, kr: 0, l: x.into(), r: self.rv(e)?.0.into(), ord: Order::Normal } }
                (x, INT)
            }
            E::And(v) => (Ex::And(v.iter().map(|e| Ok(self.rv(e)?.0)).collect::<Res<_>>()?), INT),
            E::Or(v) => (Ex::Or(v.iter().map(|e| Ok(self.rv(e)?.0)).collect::<Res<_>>()?), INT),
            E::Assign(op, d, v) => {
                let val = v;
                let p = self.place(d)?;
                // `:=` copies a whole array or structure
                if (*op == calc::COPY) == p.ty.scalar() { bail!("{} on this type", calc::NAMES[*op as usize]) }
                if !p.ty.scalar() { return Ok((self.copy(p.ex, &p.ty, v, false, false, drop)?, p.ty.ptr())) }
                let (v, kv, vt) = if self.d.old { let (v, t) = self.rv(v)?; let c = t.class(); (v, c, t) } else { self.operand(v)? };
                let kv = if self.array(val)? { 1 } else { kv };
                let mut v = v;
                if matches!(*op, 25 | 26) && let Ty::Ptr(t) = &p.ty && vt.class() < 2 {
                    let n = self.types.size(t) as i64;
                    v = match v { Ex::Const(c, _) => num(c * n), v if n == 1 => v, v => Ex::Bin { op: calc::MUL, kl: 0, kr: 0, l: v.into(), r: num(n).into(), ord: Order::Normal } };
                }
                let dst = self.access(p.ex, &p.ty);
                (Ex::Assign { op: *op, kd: p.ty.kind(), kv, dst: dst.into(), val: v.into(), drop }, self.stored(p.ty))
            }
            E::AssignList(..) => bail!("= {{...}} inside an expression"),
            E::Cond(c, a, b) => {
                let c = self.conds(c)?;
                let (a, ta) = self.rv(a)?;
                let (b, tb) = self.rv(b)?;
                let t = if ta == tb || matches!(ta, Ty::Ptr(_)) { ta } else if matches!(tb, Ty::Ptr(_)) { tb } else { choice(self.d, &ta, &tb) };
                (Ex::Cond(c, a.into(), b.into()), t)
            }
            E::SizeOf(a) if self.d.v1 => { let p = self.place(a)?; (Ex::Sized(p.ex.into(), self.types.size(&p.ty) as i64), INT) }
            E::SizeOf(_) => bail!("sizeof takes a type"),
            // computed by the compiler
            E::Bin(3, a, b) if let (true, E::SizeOf(x), E::Int(n @ 1.., ..)) = (self.d.v1, &**a, &**b) => { let p = self.place(x)?; (Ex::Sized(p.ex.into(), self.types.size(&p.ty) as i64 / n), INT) }
            E::Comma(_) => bail!("comma inside an expression"),
            E::Call(f, args) if matches!(&**f, E::Name(n) if &**n == "__memset") => {
                let [a, v, n] = &args[..] else { bail!("memset takes three values") };
                let (a, t) = self.rv(a)?;
                (Ex::Fill(a.into(), self.rv(v)?.0.into(), self.rv(n)?.0.into(), drop), t)
            }
            E::Call(f, args) if matches!(&**f, E::Name(n) if &**n == "thread") => (Ex::Host(THREAD.into(), args.iter().map(|a| Ok(self.rv(a)?.0)).collect::<Res<_>>()?), INT),
            E::Call(f, args) => {
                let (f, t) = match &**f {
                    f if Self::is_place(f) => {
                        let p = self.place(f)?;
                        match p.ty { t @ (Ty::Func(_) | Ty::Host(_)) => (p.ex, t), _ => self.load(p) }
                    }
                    f => self.rv(f)?,
                };
                let t = match t { Ty::Ptr(t) => (*t).clone(), t => t };
                let args = args.iter().map(|a| Ok(self.rv(a)?.0)).collect::<Res<_>>()?;
                match t {
                    Ty::Func(r) => (Ex::Call(f.into(), args), returned(&r)),
                    Ty::Host(r) => (Ex::Host(f.into(), args), (*r).clone()),
                    _ => bail!("call of something that is not a function"),
                }
            }
            E::Cast(ty, a) => {
                let (x, t) = self.rv(a)?;
                if matches!(ty, Ty::Ptr(_)) { return Ok((x, ty.clone())) }
                let from = if self.d.v1 { 0 } else if matches!(t, Ty::Int(8, _)) && matches!(**a, E::Int(..)) { t.kind() } else if self.array(a)? || self.d.old && matches!(x, Ex::Bin { op: calc::ADD, kl: 1, kr: 1, .. }) { 1 } else { t.class() };
                (Ex::Cast(from, ty.kind(), x.into()), promote(ty.clone()))
            }
            e => { let p = self.place(e)?; self.load(p) }
        })
    }

    /// Operand of an operation: 3.16 reads variables as part of the operation.
    fn operand(&mut self, e: &E) -> Res<(Ex, u8, Ty)> {
        let register = matches!(e, E::Name(n) if matches!(self.lookup(n), Some(Local::Var { register: true, .. })));
        if (!self.d.old || register) && Self::is_place(e) {
            let p = self.place(e)?;
            if p.ty.scalar() {
                let k = p.ty.kind();
                let ex = self.access(p.ex, &p.ty);
                return Ok((ex, k, p.ty));
            }
            let k = matches!(p.ty, Ty::Array(..)) as u8;
            let (x, t) = self.load(p);
            return Ok((x, k, if k == 1 { Ty::Int(4, false) } else { t }));
        }
        let (x, t) = self.rv(e)?;
        let c = if self.array(e)? { 1 } else { t.class() };
        Ok((x, c, t))
    }

    fn binary(&mut self, op: u8, a: &E, b: &E) -> Res<(Ex, Ty)> {
        if op <= 1 {
            // pointer arithmetic
            let save = self.temp.clone();
            let (x, t) = self.rv(a)?;
            if let Ty::Ptr(_) = &t && op == calc::ADD {
                self.temp = save;
                if self.d.v1 {
                    let size = match &t { Ty::Ptr(t) => self.types.size(t) as i64, _ => 1 };
                    let r = match self.rv(b)?.0 { Ex::Const(v, _) => num(v * size), r if size == 1 => r, r => Ex::Bin { op: calc::MUL, kl: 0, kr: 0, l: r.into(), r: num(size).into(), ord: Order::Normal } };
                    return Ok((Ex::Bin { op: calc::ADD, kl: 0, kr: 0, l: x.into(), r: r.into(), ord: Order::LateLeft }, t));
                }
                let (x, _) = self.index(a, b, 0)?;
                return Ok((x, t));
            }
            drop(x);
            self.temp = save;
        }
        let (l, kl, tl) = self.operand(a)?;
        let (r, kr, tr) = self.operand(b)?;
        let constant = |e: &Ex| matches!(e, Ex::Const(..));
        let ord = if self.d.v1 {
            if constant(&l) && !constant(&r) { Order::Swap } else if (op, kl, kr) == (calc::ADD, 0, 0) { Order::LateLeft } else { Order::Normal }
        } else if self.d.old {
            if constant(&l) { Order::Swap } else if matches!(l, Ex::Load(..)) { if op == calc::SUB && matches!(tl, Ty::Ptr(_)) { Order::LateLoad } else { Order::LateLeft } } else { Order::Normal }
        } else if constant(&l) && !constant(&r) && !matches!(r, Ex::Addr(..)) { Order::Swap } else { Order::Normal };
        let t = result(self.d, op, &tl, &tr);
        Ok((Ex::Bin { op, kl, kr, l: l.into(), r: r.into(), ord }, t))
    }
}

fn member(x: Ex, off: u32) -> Ex {
    Ex::Bin { op: calc::ADD, kl: 0, kr: 0, l: x.into(), r: num(off as i64).into(), ord: Order::Normal }
}

/// Something with an unsigned left side.
fn unsigned(e: &Ex) -> bool { matches!(e, Ex::Bin { op: ..17, kl, l, .. } if *kl == 1 || unsigned(l)) }

/// A value known before the program runs: its declaration stores it like an assignment.
pub fn fixed(e: &Ex) -> bool { match e { Ex::Const(..) => true, Ex::Addr(b, ..) => matches!(b & 15, base::TEXT | base::CODE | base::DATA), _ => false } }

/// Number of arguments a function was called with, and the arguments as 8 byte values.
pub const VA_COUNT: &str = "va_count";
/// 1.02: start of the variables and strings.
pub const SECTION: &str = "__section";
pub const VA_ARGS: &str = "va_args";
pub fn va_args() -> Ty { Ty::Array(Ty::Int(8, true).into(), 0) }

/// Parameters have the size of their type in the instruction (they are stored in 8 bytes).
fn access(x: Ex, t: &Ty) -> Ex {
    if !t.scalar() { return x }
    match x {
        Ex::Addr(b, o, n) if b == base::ARGS && o >= 0 || b == base::FRAME && o >= 24 => Ex::Addr(b | (t.kind() & 0xc) << 4, o, n),
        x => x,
    }
}
