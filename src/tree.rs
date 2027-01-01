//! Block structure: scopes, declarations, break / continue and labels on top of the raw statements of `low`.

use crate::format::Res;
use crate::isa::base;
use crate::low::*;
use std::collections::HashSet;

#[derive(Clone, PartialEq, Debug)]
pub enum Ct {
    /// Variables of `size` bytes in total; the last one may have an initial value.
    Decl { size: i32, init: Option<Box<Ct>> },
    /// The value is computed before the space is made.
    LateDecl { size: i32, init: Ex },
    /// `T x[] = {...}`: size only known after the list; member assignments.
    OpenDecl { size: i32, items: Vec<Ex> },
    Block(Vec<N>),
    Expr(Ex),
    /// 2.01: call of a function without result
    Void(Ex),
    Pop(Ex),
    Comma(Vec<Ex>),
    Return(Option<Ex>),
    If(Vec<(Vec<Ex>, Vec<N>)>, Option<Vec<N>>),
    While(Vec<Ex>, Vec<N>),
    For { cond: Vec<Ex>, body: Vec<N>, inc: Option<Box<Ct>> },
    /// for (;;) of 3.16
    Forever(Vec<N>),
    /// 3.01: the condition is tested at the top; condition empty: for (;;)
    OldFor { cond: Vec<Ex>, inc: Option<Box<Ct>>, body: Vec<N> },
    DoWhile(Vec<Ex>, Vec<N>),
    Switch { val: Ex, body: Vec<N>, cases: Vec<(Ex, Option<Ex>, u32)>, default: Option<u32> },
    Aggr(bool, Ex, Vec<Ex>),
    /// Statement with compound literals: their size and member assignments.
    Temp(i32, Vec<Ex>, Box<Ct>),
    Break,
    Continue,
    Goto(u32),
    /// Label nothing jumps to (it still separates stack adjustments).
    Label,
}

/// Statement and its position in the original code (also names labels).
#[derive(Clone, PartialEq, Debug)]
pub struct N { pub at: u32, pub ct: Ct }

struct Loop { depth: i32, brk: u32, cont: Option<u32>, is_switch: bool }

#[derive(Default)]
pub struct Conv { loops: Vec<Loop>, last_ret: bool, v2: bool,
    /// 2.01: bytes of variables declared by the body just read, which had no braces.
    left: i32 }

impl Conv { pub fn new(d: crate::lower::Dialect) -> Conv { Conv { loops: vec![], last_ret: d.last_ret, v2: d.v201(), left: 0 } } }

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

/// Frame offset (positive) a declaration writes to: where its variable starts.
fn slot(e: &Ex) -> Option<i32> {
    match e {
        Ex::Addr(b, o, _) if b & 15 == base::FRAME && *o < 0 => Some(-o),
        _ => None,
    }
}

/// Member of a variable: BP-n or BP-n + constant.
fn slot_member(e: &Ex) -> Option<(i32, i32)> {
    if let Some(s) = slot(e) { return Some((s, 0)) }
    match e {
        Ex::Bin { op: 0, l, r, .. } => match (&**l, &**r) {
            (l, Ex::Const(c, _)) => slot_member(l).map(|(s, o)| (s, o + *c as i32)),
            _ => None,
        },
        _ => None,
    }
}

/// Variables of a list: position in the output and depth before.
struct Chunk { out: usize, before: i32 }

impl Conv {
    pub fn function(&mut self, v: &[S]) -> Res<Vec<N>> {
        match v.split_last() {
            Some((S { st: St::Return(None, _), .. }, v)) => self.list(v, 0),
            // 3.01 leaves the last return out after another one
            Some((S { st: St::Return(Some(_), _), .. }, _)) if self.last_ret => self.list(v, 0),
            _ => bail!("{:x}: no return at the end", v.last().map(|s| s.at).unwrap_or(0)),
        }
    }

    /// Some clean-ups can be read in two ways: if one does not work out, the other is tried at each place in turn.
    fn list(&mut self, v: &[S], base: i32) -> Res<Vec<N>> {
        let mut sites = vec![];
        let first = self.list_with(v, base, (u32::MAX, 0), &mut sites);
        if first.is_ok() { return first }
        for flip in sites {
            if let Ok(r) = self.list_with(v, base, flip, &mut vec![]) { return Ok(r) }
        }
        first
    }

    fn list_with(&mut self, v: &[S], base: i32, flip: (u32, i32), sites: &mut Vec<(u32, i32)>) -> Res<Vec<N>> {
        let mut v = v.to_vec();
        let mut out: Vec<N> = vec![];
        let mut chunks: Vec<Chunk> = vec![];
        let mut depth = base;
        let mut i = 0;
        // bytes freed for the jump that follows
        let mut leave = 0;
        let mut leave_at = None;
        // a `goto` cleans up in its own way, even when there is nothing to do
        let mut real = false;
        // closes scopes until `to` is reached (or the next lower variable boundary, which is returned)
        fn close(out: &mut Vec<N>, chunks: &mut Vec<Chunk>, depth: &mut i32, to: i32) {
            while *depth > to {
                let Some(c) = chunks.pop() else { return };
                *depth = c.before;
                if *depth <= to {
                    let inner = out.split_off(c.out);
                    out.push(N { at: inner[0].at, ct: Ct::Block(inner) });
                }
            }
        }
        while i < v.len() {
            let S { at, st, .. } = v[i].clone();
            let at = leave_at.take().unwrap_or(at);
            let st = &st;
            let next = v.get(i + 1).map(|s| &s.st);
            // clean-up that only belongs to the jump: the block goes on, or ends with its own clean-up
            // clean-up before a jump: the first `ends` bytes really end scopes, the rest is only for the jump
            let jump = matches!(next, Some(St::Goto(_) | St::Return(None, _)));
            if let St::Sp(0) = st {
                // 2.01: end of a block without variables; its start is unknown if it is not the body of something
                if i + 1 < v.len() && let Some(n) = out.pop() { out.push(N { at: n.at, ct: Ct::Block(vec![n]) }) }
                i += 1;
                continue;
            }
            let mut ends = None;
            if let (true, St::Sp(n @ 1..)) = (jump, st) {
                let goes_on = matches!(v.get(i + 2), Some(S { st: St::Sp(1..), .. })) || depth - n < base;
                ends = Some(if flip.0 == v[i + 1].at { flip.1 } else if goes_on { 0 } else { *n });
                sites.extend(chunks.iter().map(|c| depth - c.before).chain([0]).filter(|&x| x <= *n && Some(x) != ends).map(|x| (v[i + 1].at, x)));
            }
            let mut size = 0;
            match st {
                St::Sp(n) if *n > 0 => {
                    let to = depth - ends.unwrap_or(*n);
                    if ends.is_some() { leave = n - (depth - to) }
                    if to == depth { leave_at = Some(at); i += 1; continue }
                    if to < base { bail!("{at:x}: more clean-up than variables") }
                    if i + 1 == v.len() && to == base { depth = base; break }
                    close(&mut out, &mut chunks, &mut depth, to);
                    size = to - depth;
                }
                St::Temp(n) if *n > 0 || *n == 0 && matches!(next, Some(St::Goto(_))) => {
                    if matches!(next, Some(St::Goto(_))) { real = true; leave_at = Some(at); i += 1; continue }
                    bail!("{at:x}: clean-up of a compound literal")
                }
                St::Sp(n) => size = -n,
                St::Decl(n) => { size = -n; out.push(N { at, ct: Ct::Label }) }
                _ => {}
            }
            if matches!(st, St::Sp(_) | St::Decl(_)) { i += 1 }
            // the statement that may be the initial value
            let init = size > 0;
            let stmt = v.get(i).cloned();
            let stmt = stmt.as_ref();
            let mut target = None;
            let mut must = false;
            if let Some(s) = stmt {
                match &s.st {
                    St::Expr(Ex::Init { dst, .. }) => { target = slot_member(dst); must = target.is_some_and(|t| t.1 == 0) }
                    St::Aggr(true, dst, _) => { target = slot_member(dst); must = !self.v2 }
                    St::Expr(Ex::Assign { op: crate::isa::calc::SET, dst, .. }) => {
                        target = slot_member(dst);
                        // the rest of a list follows
                        must = target.is_some_and(|t| t.1 == 0 && matches!(v.get(i + 1).map(|s| &s.st), Some(St::Expr(Ex::Init { dst, .. })) if slot_member(dst).is_some_and(|n| n.0 == t.0 && n.1 != 0)));
                    }
                    St::Expr(Ex::Fill(dst, ..) | Ex::Copy { dst, .. }) => target = slot_member(dst),
                    _ => {}
                }
            }
            if size == 0 && must {
                // a new variable in place of ones whose scope must have ended here
                let (s, _) = target.unwrap();
                if s != depth { bail!("{at:x}: declaration of {s} at depth {depth}") }
                let c = chunks.last().map(|c| c.before).unwrap_or(base);
                if chunks.is_empty() { bail!("{at:x}: declaration without space") }
                close(&mut out, &mut chunks, &mut depth, c);
                size = s - depth;
            }
            if size > 0 && must && let Some((s, 0)) = target && s == depth + size {
                // space of ended scopes was used again for part of the list
                let last = v[i + 1..].iter().map_while(|n| match &n.st { St::Expr(Ex::Init { dst, .. } | Ex::Copy { dst, late: true, .. }) => slot_member(dst).filter(|t| t.0 == s && t.1 != 0), _ => None }).map(|t| t.1).max().unwrap_or(0);
                while size <= last {
                    let Some(c) = chunks.last().map(|c| c.before) else { break };
                    close(&mut out, &mut chunks, &mut depth, c);
                    size = s - depth;
                }
            }
            if size > 0 {
                let new = depth + size;
                chunks.push(Chunk { out: out.len(), before: depth });
                depth = new;
                let is_init = init || must;
                let mut ct = Ct::Decl { size, init: None };
                if is_init && target.is_some_and(|t| t == (depth, 0)) {
                    let s = stmt.unwrap();
                    ct = Ct::Decl { size, init: Some(Box::new(self.simple(s)?)) };
                    i += 1;
                }
                out.push(N { at, ct });
                continue;
            }
            if matches!(st, St::Sp(_) | St::Decl(_)) { continue }
            let cur_end = v[i].end;
            i += 1;
            let ct = match st {
                St::Sp(_) | St::Decl(_) => unreachable!(),
                St::Expr(_) | St::Void(_) | St::Pop(_) | St::Comma(_) | St::Aggr(..) => self.simple(&v[i - 1])?,
                St::Braces(b) => Ct::Block(self.list(b, depth)?),
                St::LateInit(n, e) => {
                    chunks.push(Chunk { out: out.len(), before: depth });
                    depth -= n;
                    Ct::LateDecl { size: -n, init: e.clone() }
                }
                St::Temp(n) => {
                    // members of the literal, then the statement itself; its clean-up is merged with the call's
                    let mut items = vec![];
                    while let Some(S { st: St::Expr(e @ (Ex::Assign { dst, .. } | Ex::Init { dst, .. } | Ex::Fill(dst, ..) | Ex::Copy { dst, .. })), .. }) = v.get(i)
                        && slot_member(dst).is_some_and(|(s, _)| s > depth && s <= depth - n) {
                        items.push(e.clone());
                        i += 1;
                    }
                    // used up in the next statement, or a variable `T x[] = {...}`
                    let cleaned = match (v.get(i).map(|s| &s.st), v.get(i + 1).map(|s| &s.st)) {
                        (Some(St::Expr(_) | St::Pop(_) | St::Aggr(..) | St::Return(..) | St::Comma(_)), Some(St::Sp(m))) => *m >= -n,
                        _ => false,
                    };
                    if !cleaned {
                        chunks.push(Chunk { out: out.len(), before: depth });
                        depth -= n;
                        let list = items.is_empty() && matches!(v.get(i).map(|s| &s.st), Some(St::Aggr(_, d, _)) if slot_member(d) == Some((depth, 0)));
                        out.push(N { at, ct: Ct::OpenDecl { size: -n, items } });
                        if list { out.push(N { at: v[i].at, ct: self.simple(&v[i])? }); i += 1 }
                        continue;
                    }
                    let inner = self.simple(&v[i].clone())?;
                    i += 1;
                    // its clean-up may be merged with what follows
                    match &mut v[i].st {
                        St::Sp(m) if *m == -n => i += 1,
                        St::Sp(m) => *m += n,
                        _ => unreachable!(),
                    }
                    Ct::Temp(-n, items, inner.into())
                }
                St::Return(e, n) => {
                    let n = if e.is_some() { *n } else { std::mem::take(&mut leave) };
                    if n != depth { bail!("{at:x}: return cleans up {n} of {depth}") }
                    Ct::Return(e.clone())
                }
                St::If(arms, els) => Ct::If(
                    arms.iter().map(|(c, b)| Ok((c.clone(), self.list(b, depth)?))).collect::<Res<_>>()?,
                    els.as_ref().map(|b| self.list(b, depth)).transpose()?),
                St::While(c, b) => Ct::While(c.clone(), self.body(b, depth, cur_end, at)?),
                St::DoWhile(c, b, cond) => Ct::DoWhile(c.clone(), self.body(b, depth, cur_end, *cond)?),
                St::Forever(b, cont) => Ct::Forever(self.body(b, depth, cur_end, *cont)?),
                St::OldFor { cond, inc, body, cont } => Ct::OldFor {
                    cond: cond.clone(), inc: inc.as_ref().map(|s| self.simple(s)).transpose()?.map(Box::new),
                    body: self.body(body, depth, cur_end, *cont)?,
                },
                St::For(c, b, cond) => {
                    let mut inc = None;
                    let mut b = &b[..];
                    let mut cont = *cond;
                    if let Some((l, r)) = b.split_last() && matches!(l.st, St::Expr(_) | St::Comma(_)) && !jumps_to(r, *cond) {
                        inc = Some(Box::new(self.simple(l)?));
                        b = r;
                        cont = l.at;
                    }
                    Ct::For { cond: c.clone(), body: self.body(b, depth, cur_end, cont)?, inc }
                }
                St::Switch { val, body, cases, default } => {
                    let Some((S { st: St::Goto(e), .. }, b)) = body.split_last() else { bail!("{at:x}: switch without its last jump") };
                    if *e != cur_end { bail!("{at:x}: switch end") }
                    self.loops.push(Loop { depth, brk: *e, cont: None, is_switch: true });
                    let b = self.list(b, depth);
                    self.loops.pop();
                    Ct::Switch { val: val.clone(), body: b?, cases: cases.clone(), default: *default }
                }
                St::Goto(o) => {
                    let l = self.loops.last().filter(|l| l.brk == *o);
                    let c = self.loops.iter().rev().find(|l| !l.is_switch).filter(|l| l.cont == Some(*o));
                    let leave = std::mem::take(&mut leave);
                    if let Some(x) = l.or(c) && x.depth != depth - leave && !(self.v2 && l.is_none() && leave == 0) { bail!("{at:x}: jump out cleans up {leave} of {}", depth - x.depth) }
                    if std::mem::take(&mut real) { Ct::Goto(*o) } else if l.is_some() { Ct::Break } else if c.is_some() { Ct::Continue } else { Ct::Goto(*o) }
                }
            };
            out.push(N { at, ct });
            let left = std::mem::take(&mut self.left);
            if left > 0 {
                chunks.push(Chunk { out: out.len() - 1, before: depth });
                depth += left;
            }
        }
        if self.v2 && depth != base && matches!(&v[..], [S { st: St::Sp(..0), .. }, _]) {
            self.left += depth - base;
            return Ok(out);
        }
        if depth != base && !(self.last_ret && self.loops.is_empty() && base == 0 && matches!(out.last(), Some(N { ct: Ct::Return(Some(_)), .. }))) { bail!("{:x}: {} bytes of variables left", v.last().map(|s| s.at).unwrap_or(0), depth - base) }
        Ok(out)
    }

    fn body(&mut self, b: &[S], depth: i32, brk: u32, cont: u32) -> Res<Vec<N>> {
        self.loops.push(Loop { depth, brk, cont: Some(cont), is_switch: false });
        let r = self.list(b, depth);
        self.loops.pop();
        r
    }

    fn simple(&mut self, s: &S) -> Res<Ct> {
        Ok(match &s.st {
            St::Expr(e) => Ct::Expr(e.clone()),
            St::Pop(e) => Ct::Pop(e.clone()),
            St::Void(e) => Ct::Void(e.clone()),
            St::Comma(e) => Ct::Comma(e.clone()),
            St::Return(e, _) => Ct::Return(e.clone()),
            St::Aggr(d, e, items) => Ct::Aggr(*d, e.clone(), items.iter().map(|s| match &s.st {
                St::Expr(e) => Ok(e.clone()),
                _ => Err(format!("{:x}: aggregate item", s.at)),
            }).collect::<Res<_>>()?),
            _ => bail!("{:x}: not a simple statement", s.at),
        })
    }
}

/// Does a jump in here (not in inner loops' own way) go to `t`?
pub fn jumps_to(v: &[S], t: u32) -> bool {
    v.iter().any(|s| match &s.st {
        St::Goto(o) => *o == t,
        St::If(a, e) => a.iter().any(|(_, b)| jumps_to(b, t)) || e.as_ref().is_some_and(|b| jumps_to(b, t)),
        St::Forever(b, _) | St::While(_, b) | St::For(_, b, _) | St::OldFor { body: b, .. } | St::DoWhile(_, b, _) | St::Switch { body: b, .. } | St::Braces(b) => jumps_to(b, t),
        _ => false,
    })
}

/// Targets of the remaining gotos.
pub fn gotos(v: &[N], out: &mut HashSet<u32>) {
    for n in v {
        match &n.ct {
            Ct::Goto(o) => { out.insert(*o); }
            Ct::Block(b) | Ct::Forever(b) | Ct::While(_, b) | Ct::DoWhile(_, b) | Ct::For { body: b, .. } | Ct::OldFor { body: b, .. } | Ct::Switch { body: b, .. } => gotos(b, out),
            Ct::If(a, e) => { a.iter().for_each(|(_, b)| gotos(b, out)); if let Some(b) = e { gotos(b, out) } }
            _ => {}
        }
    }
}

/// Stack depth at each of the wanted labels.
/// All expressions of a function.
pub fn each(v: &[N], f: &mut dyn FnMut(&Ex)) {
    fn one(c: &Ct, f: &mut dyn FnMut(&Ex)) {
        match c {
            Ct::Decl { init: Some(i), .. } => one(i, f),
            Ct::LateDecl { init: e, .. } | Ct::Expr(e) | Ct::Void(e) | Ct::Pop(e) | Ct::Return(Some(e)) => f(e),
            Ct::OpenDecl { items, .. } | Ct::Comma(items) => items.iter().for_each(f),
            Ct::Block(b) | Ct::Forever(b) => each(b, f),
            Ct::If(a, e) => { for (c, b) in a { c.iter().for_each(&mut *f); each(b, f) } if let Some(b) = e { each(b, f) } }
            Ct::While(c, b) | Ct::DoWhile(c, b) => { c.iter().for_each(&mut *f); each(b, f) }
            Ct::For { cond, body, inc } | Ct::OldFor { cond, inc, body } => { cond.iter().for_each(&mut *f); if let Some(i) = inc { one(i, f) } each(body, f) }
            Ct::Switch { val, body, .. } => { f(val); each(body, f) }
            Ct::Aggr(_, d, v) => { f(d); v.iter().for_each(f) }
            Ct::Temp(_, v, s) => { v.iter().for_each(&mut *f); one(s, f) }
            _ => {}
        }
    }
    for n in v { one(&n.ct, f) }
}

pub fn depths(v: &[N], mut depth: i32, want: &HashSet<u32>, out: &mut std::collections::HashMap<u32, i32>) {
    for n in v {
        if want.contains(&n.at) { out.entry(n.at).or_insert(depth); }
        match &n.ct {
            Ct::Decl { size, .. } | Ct::LateDecl { size, .. } | Ct::OpenDecl { size, .. } => depth += size,
            Ct::Block(b) | Ct::Forever(b) | Ct::While(_, b) | Ct::DoWhile(_, b) | Ct::For { body: b, .. } | Ct::OldFor { body: b, .. } | Ct::Switch { body: b, .. } => depths(b, depth, want, out),
            Ct::If(a, e) => { a.iter().for_each(|(_, b)| depths(b, depth, want, out)); if let Some(b) = e { depths(b, depth, want, out) } }
            _ => {}
        }
    }
}
