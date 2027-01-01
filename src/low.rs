//! Statement tree close to the machine: every operand kind and constant width is explicit, control flow is structured.
//! `decode` builds it from code, `gen` (codegen.rs) turns it back.

use crate::format::Res;
use crate::isa::{Ins, Op, base, calc};
use crate::lower::Dialect;
use std::collections::{HashMap, HashSet};

pub type B = Box<Ex>;

#[derive(Clone, PartialEq, Debug)]
pub enum Ex {
    /// value, instruction size
    Const(i64, u8),
    /// base byte (base | flags), offset, instruction size
    Addr(u8, i32, u8),
    Load(u8, B),
    Bin { op: u8, kl: u8, kr: u8, l: B, r: B, ord: Order },
    Un(u8, u8, B),
    /// destination kind, source kind
    Cast(u8, u8, B),
    /// op, kinds, destination address, value, result unused
    Assign { op: u8, kd: u8, kv: u8, dst: B, val: B, drop: bool },
    /// Declaration with a computed initial value: the value is computed before the address.
    Init { kd: u8, kv: u8, dst: B, val: B, drop: bool },
    Host(B, Vec<Ex>),
    Call(B, Vec<Ex>),
    /// memset: address, value, size
    Fill(B, B, B, bool),
    /// 2.01: assignments of `a := {...}`, the last one is the value
    Seq(Vec<Ex>),
    /// Structure copy: destination address, source address, size; source computed first
    Copy { kd: u8, kv: u8, dst: B, src: B, n: B, late: bool, drop: bool },
    /// 1.02: address of something whose size was asked for, the size
    Sized(B, i64),
    /// Address of the aggregate being initialised
    Target,
    /// condition terms (all must hold), values
    Cond(Vec<Ex>, B, B),
    And(Vec<Ex>),
    Or(Vec<Ex>),
}

impl Ex {
    pub fn assigns(&self) -> bool { matches!(self, Ex::Assign { .. } | Ex::Init { .. } | Ex::Copy { .. } | Ex::Fill(..)) }
    /// An assignment that leaves its value.
    pub fn leaves(&self) -> bool {
        matches!(self, Ex::Assign { drop: false, .. } | Ex::Init { drop: false, .. } | Ex::Copy { drop: false, .. } | Ex::Fill(.., false))
    }
}

/// Evaluation order of a binary operation.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    Normal,
    /// Right side first, kept in r2.
    Swap,
    /// Pointer variable: its address, the index, then the pointer is loaded.
    LateLoad,
    /// 3.01: left variable loaded after the right side was computed (r2).
    LateLeft,
}

#[derive(Clone, PartialEq, Debug)]
pub enum St {
    Sp(i32),
    /// Variable without initial value after a call: not merged with the call's clean-up.
    Decl(i32),
    /// Initialised variable whose space is made after its value was computed.
    LateInit(i32, Ex),
    /// Space for a compound literal.
    Temp(i32),
    /// a = 1, b = 2
    Comma(Vec<Ex>),
    Expr(Ex),
    /// 2.01: call of a function without result
    Void(Ex),
    /// 2.01: { }
    Braces(Vec<S>),
    /// Value computed and thrown away.
    Pop(Ex),
    Return(Option<Ex>, i32),
    /// if / else if arms, else
    If(Vec<(Vec<Ex>, Vec<S>)>, Option<Vec<S>>),
    /// Aggregate initialiser: address, member assignments; true: declaration (3.01), false: compound assignment
    Aggr(bool, Ex, Vec<S>),
    While(Vec<Ex>, Vec<S>),
    /// condition, body, position of the condition
    For(Vec<Ex>, Vec<S>, u32),
    DoWhile(Vec<Ex>, Vec<S>, u32),
    /// body, position of the jump back
    Forever(Vec<S>, u32),
    /// 3.01 for loop: condition, jump to the body, increment, jump to the condition, body, jump to the increment
    OldFor { cond: Vec<Ex>, inc: Option<Box<S>>, body: Vec<S>, cont: u32 },
    Switch { val: Ex, body: Vec<S>, cases: Vec<(Ex, Option<Ex>, u32)>, default: Option<u32> },
    Goto(u32),
}

/// Statement with the code offset it was found at.
#[derive(Clone, PartialEq, Debug)]
pub struct S { pub at: u32, pub st: St, pub end: u32 }

/// Host function id that starts a thread; its first argument is computed before the id.
pub const THREAD: Ex = Ex::Const(0x1000ffff, 5);

enum End { Cond(Ex), St(St), Two(St, St), Switch(Ex), Aggr(bool, Ex) }

pub struct Dec<'a> {
    ins: &'a [Ins],
    at: HashMap<u32, usize>,
    /// Backward conditional jumps by target.
    back: HashMap<usize, Vec<usize>>,
    used_back: Vec<usize>,
    used_top: Vec<usize>,
    old: bool,
    v2: bool,
    v1: bool,
    cell: i32,
    labels: HashSet<u32>,
    /// Targets of unconditional backward jumps: loop starts, never the middle of a condition.
    tops: HashSet<u32>,
}

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

fn is_unary(op: u8) -> bool { matches!(op, 12..=14) }

impl<'a> Dec<'a> {
    pub fn new(ins: &'a [Ins], d: Dialect) -> Self {
        let at: HashMap<u32, usize> = ins.iter().enumerate().map(|(i, x)| (x.off, i)).collect();
        let mut back: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, x) in ins.iter().enumerate() {
            if x.op == Op::JumpIf && x.a == 1 && x.val as u32 <= x.off {
                if let Some(&t) = at.get(&(x.val as u32)) { back.entry(t).or_default().push(i) }
            }
        }
        let labels = ins.iter().filter(|x| matches!(x.op, Op::Jump | Op::JumpIf)).map(|x| x.val as u32).collect();
        Dec { ins, at, back, used_back: vec![], used_top: vec![], old: d.old, v2: d.v2, v1: d.v1, cell: d.cell(), labels,
            tops: ins.iter().filter(|x| x.op == Op::Jump && x.val as u32 <= x.off).map(|x| x.val as u32).collect() }
    }

    fn off(&self, i: usize) -> u32 {
        self.ins.get(i).map(|x| x.off).unwrap_or_else(|| self.ins.last().map(|x| x.off + x.size as u32).unwrap_or(0))
    }

    fn target(&self, i: usize) -> Res<usize> {
        let t = self.ins[i].val as u32;
        self.at.get(&t).copied().or_else(|| (t == self.off(self.ins.len())).then_some(self.ins.len()))
            .ok_or_else(|| format!("{:x}: jump into an instruction", self.ins[i].off))
    }

    pub fn function(&mut self, start: usize, end: usize) -> Res<Vec<S>> {
        self.stmts(start, end)
    }

    /// Statement or block that belongs to an `if` or a loop: 2.01 shows if it had braces.
    fn part(&mut self, i: usize, end: usize) -> Res<Vec<S>> {
        let v = self.stmts(i, end)?;
        if !self.v2 || self.v1 { return Ok(v) }
        let one = v.len() == 1 || matches!(&v[..], [S { st: St::Expr(_) | St::Comma(_), .. }, S { st: St::OldFor { .. }, .. }]) || matches!(&v[..], [S { st: St::Sp(1..), .. }, S { st: St::Goto(_) | St::Return(None, _), .. }]);
        let simple = v.last().is_some_and(|s| !matches!(s.st, St::If(..) | St::While(..) | St::For(..) | St::OldFor { .. } | St::Forever(..) | St::DoWhile(..) | St::Switch { .. }));
        // without braces a variable belongs to the block around it
        let open = net(&v) < 0;
        if !open && (simple && self.ins[end - 1].op == Op::Sp || !one) { return Ok(vec![S { at: self.off(i), st: St::Braces(v), end: self.off(end) }]) }
        Ok(v)
    }

    fn stmts(&mut self, mut i: usize, end: usize) -> Res<Vec<S>> {
        let mut out: Vec<S> = vec![];
        while i < end {
            let at = self.off(i);
            let first = out.len();
            let mut push = |st| out.push(S { at, st, end: 0 });
            let x = self.ins[i];
            // do-while: a later conditional jump comes back here
            let last = self.back.get(&i).and_then(|v| v.iter().rev().find(|j| !self.used_back.contains(j)).copied());
            if let Some(j) = last {
                if j >= end { bail!("{at:x}: loop leaves its block") }
                self.used_back.push(j);
                let (body, cond, cond_at) = self.body_cond(i, j)?;
                let at = self.off(cond_at);
                push(St::DoWhile(cond, body, at));
                i = j + 1;
                out[first].end = self.off(i);
                continue;
            }
            // for (;;) of 3.16: a jump back without a condition (a goto would clean up in a way of its own)
            if !self.old && self.tops.contains(&at) && !self.used_top.contains(&i) {
                let j = (i..end).rev().find(|&p| self.ins[p].op == Op::Jump && self.ins[p].val as u32 == at).unwrap_or(i);
                let is_while = matches!(self.eval(i, end), Ok((End::Cond(_), n)) if self.target(n).ok() == Some(j + 1));
                if j > i && !is_while && !(self.ins[j - 1].op == Op::Sp && self.ins[j - 1].size == 5) {
                    self.used_top.push(i);
                    let body = self.stmts(i, j)?;
                    push(St::Forever(body, self.off(j)));
                    i = j + 1;
                    out[first].end = self.off(i);
                    continue;
                }
            }
            match x.op {
                Op::Sp => {
                    let mut v = x.val as i32;
                    if self.v1 {
                        // one for each variable: the block they belong to ends as a whole
                        while v > 0 && i + 1 < end && self.ins[i + 1].op == Op::Sp && self.ins[i + 1].val > 0 && !self.labels.contains(&self.off(i + 1)) { i += 1; v += self.ins[i].val as i32 }
                        push(St::Sp(v));
                        i += 1;
                        continue;
                    }
                    let after_sp = i > 0 && self.ins[i - 1].op == Op::Sp && !self.labels.contains(&at);
                    push(if x.size == 5 { St::Temp(v) } else if after_sp { St::Decl(v) } else { St::Sp(v) });
                    i += 1;
                    continue;
                }
                Op::Jump => {
                    let t = self.target(i)?;
                    let j = self.back.get(&(i + 1)).and_then(|v| v.iter().rev()
                        .find(|&&j| j >= t && !self.used_back.contains(&j)).copied());
                    if let (true, Some(j)) = (t > i, j) {
                        if j >= end { bail!("{at:x}: loop leaves its block") }
                        self.used_back.push(j);
                        let body = self.stmts(i + 1, t)?;
                        let cond = self.cond_to(t, j)?;
                        push(St::For(cond, body, self.off(t)));
                        i = j + 1;
                        out[first].end = self.off(i);
                    } else if !self.old && t > i && t < end && self.ins[t].op == Op::Jump && self.ins[t].val as u32 == self.off(i + 1)
                        && !self.used_top.contains(&(i + 1)) {
                        // for without a condition
                        self.used_top.push(i + 1);
                        let body = self.stmts(i + 1, t)?;
                        push(St::For(vec![], body, self.off(t)));
                        i = t + 1;
                        out[first].end = self.off(i);
                    } else {
                        // for (;;) of 3.01: jump to the body, increment, jump here, body, jump to the increment
                        let back = (t > i + 1 && t < end && self.ins[t - 1].op == Op::Jump && self.ins[t - 1].val as u32 == at)
                            .then(|| (t..end).rev().find(|&p| self.ins[p].op == Op::Jump && self.ins[p].val as u32 == self.off(i + 1))).flatten();
                        if let Some(j) = back && let Some((inc, body, cont)) = self.old_for(i, i, j + 1, end)? {
                            push(St::OldFor { cond: vec![], inc, body, cont });
                            i = j + 1;
                            out[first].end = self.off(i);
                            continue;
                        }
                        push(St::Goto(x.val as u32));
                        i += 1;
                    }
                    continue;
                }
                Op::Ret => { push(St::Return(None, 0)); i += 1; continue }
                _ => {}
            }
            let (e, n) = self.eval(i, end)?;
            match e {
                End::St(st) => { push(st); i = n }
                End::Two(a, b) => { push(a); out.push(S { at: u32::MAX, st: b, end: 0 }); i = n }
                End::Switch(val) => { let (st, n) = self.switch(val, n, end)?; push(st); i = n }
                End::Aggr(decl, dst) => {
                    let mut n = n;
                    let mut items = vec![];
                    if self.v2 {
                        let mut rest = None;
                        while n < end && rest.is_none() && let Ok((e, m)) = self.eval(n, end) {
                            let (st, sp) = match e { End::St(s) => (s, None), End::Two(s, p) => (s, Some(p)), _ => break };
                            if !matches!(&st, St::Expr(Ex::Init { dst, .. } | Ex::Copy { dst, .. }) if on_target(dst)) { break }
                            items.push(S { at: self.off(n), st, end: 0 });
                            (n, rest) = (m, sp);
                        }
                        push(St::Aggr(true, dst, items));
                        if let Some(st) = rest { out.push(S { at: u32::MAX, st, end: 0 }) }
                        i = n;
                        out[first].end = self.off(i);
                        continue;
                    }
                    while !(self.ins[n].op == Op::PopR && self.ins[n].a == 6) {
                        match self.eval(n, end)? {
                            (End::St(st), m) => { items.push(S { at: self.off(n), st, end: 0 }); n = m }
                            (End::Two(st, sp), m) => {
                                items.extend([S { at: self.off(n), st, end: 0 }, S { at: u32::MAX, st: sp, end: 0 }]);
                                n = m;
                            }
                            _ => bail!("{:x}: aggregate initialiser", self.off(n)),
                        }
                    }
                    push(St::Aggr(decl, dst, items));
                    i = n + 1;
                }
                End::Cond(c) => {
                    let (mut conds, mut n, mut t) = self.chain(c, n, end)?;
                    let mut arms = vec![];
                    loop {
                        if t <= n { bail!("{at:x}: conditional jump back") }
                        if arms.is_empty() && let Some((inc, body, cont)) = self.old_for(i, n + 1, t, end)? {
                            push(St::OldFor { cond: conds, inc, body, cont });
                            i = t;
                            break;
                        }
                        let jmp = t - 1 > n && self.ins[t - 1].op == Op::Jump;
                        let e = if jmp { self.target(t - 1)? } else { 0 };
                        if jmp && e == i && arms.is_empty() {
                            if t > end { bail!("{at:x}: while leaves its block") }
                            let body = self.part(n + 1, t - 1)?;
                            push(St::While(conds, body));
                            i = t;
                            break;
                        }
                        // else if: the jump over the rest goes to the next arm's jump
                        if jmp && conds.len() == 1 && e > t && self.ins.get(e).is_some_and(|x| x.op == Op::Jump)
                            && let Ok((End::Cond(c), m)) = self.eval(t, end)
                            && let Ok((c2, n2, t2)) = self.chain(c, m, end) && t2 == e + 1 {
                            let body = self.part(n + 1, t - 1)?;
                            arms.push((conds, body));
                            (conds, n, t) = (c2, n2, t2);
                            continue;
                        }
                        if t > end { bail!("{at:x}: if leaves its block") }
                        let mark = self.used_back.len();
                        if jmp && conds.len() == 1 && e > t && e <= end {
                            // fails if an inner if ends at the same place: then the jump is a continue or break in there
                            if let Ok(body) = self.part(n + 1, t - 1) && net(&body) == 0 && !crate::tree::jumps_to(&body, self.off(t)) {
                                let els = self.part(t, e)?;
                                arms.push((conds, body));
                                push(St::If(arms, Some(els)));
                                i = e;
                                break;
                            }
                        }
                        self.used_back.truncate(mark);
                        let mut body = self.part(n + 1, t)?;
                        // nobody inside owns the jump to the next instruction: empty else
                        let empty = jmp && e == t && body.last().is_some_and(|s| s.at == self.off(t - 1) && matches!(s.st, St::Goto(_)));
                        if empty { body.pop(); }
                        arms.push((conds, body));
                        push(St::If(arms, empty.then(Vec::new)));
                        i = t;
                        break;
                    }
                }
            }
            if out.len() > first { out[first].end = self.off(i) }
        }
        if i != end { bail!("{:x}: block runs over its end", self.off(end)) }
        Ok(out)
    }

    /// `top`: start of the condition, `jmp`: the jump to the body, `t`: the end.
    #[allow(clippy::type_complexity)]
    fn old_for(&mut self, top: usize, jmp: usize, t: usize, end: usize) -> Res<Option<(Option<Box<S>>, Vec<S>, u32)>> {
        if self.ins[jmp].op != Op::Jump || self.ins[t - 1].op != Op::Jump || t > end { return Ok(None) }
        let (body, inc) = (self.target(jmp)?, self.target(t - 1)?);
        if inc != jmp + 1 || body < jmp + 2 || body >= t || self.ins[body - 1].op != Op::Jump || self.target(body - 1)? != top { return Ok(None) }
        let step = if body - 1 > inc {
            let mut s = self.stmts(inc, body - 1)?;
            // several joined by commas
            if s.len() > 1 && s.iter().all(|s| matches!(s.st, St::Expr(_) | St::Sp(_))) && net(&s) == 0 {
                let at = s[0].at;
                let v = s.into_iter().filter_map(|s| if let St::Expr(e) = s.st { Some(e) } else { None }).collect();
                s = vec![S { at, st: St::Comma(v), end: 0 }];
            }
            if s.len() != 1 { bail!("{:x}: increment of {} statements", self.off(inc), s.len()) }
            s.pop().map(Box::new)
        } else { None };
        Ok(Some((step, self.part(body, t - 1)?, self.off(inc))))
    }

    /// More terms of a condition whose first one ends in the jump at `n`: (terms, last jump, target if false).
    fn chain(&mut self, c: Ex, mut n: usize, end: usize) -> Res<(Vec<Ex>, usize, usize)> {
        let t = self.target(n)?;
        if self.ins[n].a != 0 { bail!("{:x}: statement with a jump if true", self.off(n)) }
        let mut conds = vec![c];
        while !self.tops.contains(&self.off(n + 1)) && let Ok((End::Cond(c), m)) = self.eval(n + 1, end) {
            if self.ins[m].a != 0 || self.target(m)? != t { break }
            conds.push(c);
            n = m;
        }
        Ok((conds, n, t))
    }

    /// Condition terms from `i` up to the conditional jump `j` (jump if true).
    fn cond_to(&mut self, i: usize, j: usize) -> Res<Vec<Ex>> {
        match self.eval(i, j + 1)? {
            (End::Cond(c), n) if n == j => Ok(vec![c]),
            _ => bail!("{:x}: loop condition", self.off(i)),
        }
    }

    /// Do-while body and condition, `j`: the jump back. The condition is the shortest end piece nothing jumps into.
    fn body_cond(&mut self, i: usize, j: usize) -> Res<(Vec<S>, Vec<Ex>, usize)> {
        for s in (i..j).rev() {
            let jumped_into = (i..s).any(|p| matches!(self.ins[p].op, Op::Jump | Op::JumpIf)
                && self.target(p).is_ok_and(|t| t > s && t <= j));
            if jumped_into { continue }
            if let Ok((End::Cond(c), n)) = self.eval(s, j + 1) && n == j { return Ok((self.part(i, s)?, vec![c], s)) }
        }
        bail!("{:x}: do-while condition", self.off(i))
    }

    fn switch(&mut self, val: Ex, jmp: usize, end: usize) -> Res<(St, usize)> {
        let mut t = self.target(jmp)?;
        let table = t;
        let mut cases = vec![];
        while self.ins.get(t).is_some_and(|x| x.op == Op::PushR && x.size == 2 && x.a == 7) {
            // case low ... high:
            if self.ins.get(t + 2).is_some_and(|x| x.op == Op::Calc && x.a == calc::GE) {
                let [_, lo, _, _, hi, q, r, j] = self.ins[t..t + 8] else { bail!("switch table") };
                if (q.a, r.a, r.b, r.c, j.a) != (calc::LE, calc::AND, 1, 1, 1) || j.op != Op::JumpIf || lo.op != Op::Push || hi.op != Op::Push {
                    bail!("{:x}: switch range", self.off(t))
                }
                cases.push((Ex::Const(lo.val, lo.size), Some(Ex::Const(hi.val, hi.size)), j.val as u32));
                t += 8;
                continue;
            }
            let [_, c, q, j] = self.ins[t..t + 4] else { bail!("switch table") };
            if c.op != Op::Push || q.op != Op::Calc || (q.a, q.b, q.c) != (calc::EQ, 1, 1) || j.op != Op::JumpIf || j.a != 1 {
                bail!("{:x}: switch table", self.off(t))
            }
            cases.push((Ex::Const(c.val, c.size), None, j.val as u32));
            t += 4;
        }
        let mut default = None;
        if self.ins.get(t).is_some_and(|x| x.op == Op::Jump) && self.ins[t].val as u32 > self.off(jmp)
            && (self.ins[t].val as u32) < self.off(table) {
            default = Some(self.ins[t].val as u32);
            t += 1;
        }
        if t > end || table <= jmp { bail!("{:x}: switch leaves its block", self.off(jmp)) }
        for (_, _, c) in &cases {
            self.used_back.extend(self.back.get(&self.at[c]).into_iter().flatten().filter(|&&j| j >= table && j < t));
        }
        let body = if self.v2 && !self.v1 {
            let mut b = self.part(jmp + 1, table - 1)?;
            b.extend(self.stmts(table - 1, table)?);
            b
        } else { self.stmts(jmp + 1, table)? };
        Ok((St::Switch { val, body, cases, default }, t))
    }

    /// `p`: POPR, PUSHR 6, PUSHR, POPR 6 starts an aggregate initialiser.
    fn aggregate(&self, p: usize) -> bool {
        let r = |p: usize, op, a| self.ins.get(p).is_some_and(|x| x.op == op && x.a == a && (x.size == 2) == (a != 0));
        r(p, Op::PopR, 0) && r(p + 1, Op::PushR, 6) && r(p + 2, Op::PushR, 0) && r(p + 3, Op::PopR, 6)
    }

    /// The one value on the stack before `p` is used by an operation (not just cleaned up).
    fn consumed(&self, p: usize, end: usize) -> bool {
        let mut d = 1i32;
        let mut args = 0;
        for (p, x) in self.ins[..end].iter().enumerate().skip(p) {
            if self.v2 && x.op == Op::PopR && x.size == 1 && self.sequence(p).is_some_and(|n| n as i32 >= d - 1) { return true }
            let (pops, pushes) = match x.op {
                Op::Host | Op::Call if self.v2 && x.a > 0 => { args = x.a as i32; continue }
                Op::Host | Op::Call if self.v2 => continue,
                Op::Sp if args > 0 => { if x.val != args as i64 * 4 { return false } (std::mem::take(&mut args), 0) }
                Op::Push | Op::Lea | Op::PushR => (0, 1),
                Op::Load | Op::Cast => (1, 1),
                Op::PopR => (1, 0),
                Op::JumpIf => return d == 1,
                Op::Host | Op::Call | Op::Ret | Op::Jump => return false,
                Op::Sp => return false,
                Op::Calc => {
                    let k = x.a & 0x3f;
                    (if is_unary(k) { 1 } else if k == calc::FILL || k == calc::COPY { 3 } else { 2 }, 1 - (x.a >> 7) as i32)
                }
            };
            if d - pops < 1 { return true }
            d += pushes - pops;
        }
        false
    }

    /// POPR, clean-up, PUSHR: number of values under the last one that are removed.
    fn sequence(&self, p: usize) -> Option<usize> {
        let push = |p: usize| self.ins.get(p).is_some_and(|x| x.op == Op::PushR && x.size == 1);
        match self.ins.get(p + 1)? { x if x.op == Op::Sp && x.val > 0 && push(p + 2) => Some(x.val as usize / 4), _ => push(p + 1).then_some(0) }
    }

    /// The value just moved to r0 comes back after an address was computed.
    fn comes_back(&self, mut p: usize) -> bool {
        let s = p;
        while let Some(x) = self.ins.get(p) {
            match x.op {
                Op::Lea | Op::Push | Op::Load => {}
                Op::PushR if x.size == 2 && x.a == 6 => {}
                Op::Calc if matches!(x.a, calc::ADD | calc::MUL) => {}
                Op::PushR if x.size == 1 => return p > s,
                _ => return false,
            }
            p += 1;
        }
        false
    }

    /// Stack effect of the straight code between two positions, following inner jumps. None: not an expression.
    fn effect(&self, i: usize, end: usize) -> Option<i32> {
        let mut lab: HashMap<usize, i32> = HashMap::new();
        let mut d = Some(0);
        let mut args = None;
        for p in i..end {
            if let Some(&l) = lab.get(&p) { d = Some(l) }
            let c = d?;
            let x = &self.ins[p];
            if args.is_some() && x.op != Op::Sp { return None }
            d = Some(c + match x.op {
                Op::Host | Op::Call => { if !self.v2 || x.a > 0 { args = Some(()) } 0 }
                Op::Sp => { args = None; -(x.val as i32 / self.cell) }
                Op::Load | Op::Cast => 0,
                Op::Push | Op::Lea | Op::PushR => 1,
                Op::PopR => -1,
                Op::Calc => {
                    let k = x.a & 0x3f;
                    let r = if is_unary(k) { 0 } else if k == calc::FILL || k == calc::COPY { -2 } else { -1 };
                    r - (x.a >> 7) as i32
                }
                Op::JumpIf => { let t = self.target(p).ok()?; if t <= p { return None } lab.insert(t, c - 1); -1 }
                Op::Jump => { let t = self.target(p).ok()?; if t <= p { return None } lab.insert(t, c); d = None; continue }
                Op::Ret => return None,
            });
        }
        if let Some(&l) = lab.get(&end) { d = Some(l) }
        d
    }

    /// The jump at `n` belongs to an expression: both ways leave one value at the join.
    fn value_jump(&self, n: usize) -> Option<(usize, usize)> {
        let t = self.target(n).ok()?;
        if t <= n + 1 || t >= self.ins.len() { return None }
        let j = &self.ins[t - 1];
        if j.op != Op::Jump { return None }
        let e = self.target(t - 1).ok()?;
        (e > t && self.effect(t, e) == Some(1)).then_some((t, e))
    }

    fn value(&mut self, i: usize, end: usize) -> Res<Ex> {
        let (mut st, n) = self.run(i, end)?;
        if n != end || st.len() != 1 { bail!("{:x}: not a single value", self.off(i)) }
        Ok(st.pop().unwrap())
    }

    /// Expression pieces between short-circuit jumps to `t`.
    fn terms(&mut self, mut i: usize, end: usize, t: usize, flag: u8, out: &mut Vec<Ex>) -> Res<usize> {
        loop {
            let Ok((mut st, n)) = self.run(i, end) else { return Ok(i) };
            if n < end && self.ins[n].op == Op::JumpIf && self.ins[n].a == flag && self.target(n)? == t && st.len() == 1 {
                out.push(st.pop().unwrap());
                i = n + 1;
            } else {
                return Ok(i);
            }
        }
    }

    /// Runs from an empty stack until `end`, a statement-level jump, or something that is not part of an expression.
    fn run(&mut self, i: usize, end: usize) -> Res<(Vec<Ex>, usize)> {
        match self.exec(i, end, false)? {
            (Some(_), _, _) => bail!("{:x}: statement inside an expression", self.off(i)),
            (None, st, n) => Ok((st, n)),
        }
    }

    fn eval(&mut self, i: usize, end: usize) -> Res<(End, usize)> {
        match self.exec(i, end, true)? {
            (Some(e), _, n) => Ok((e, n)),
            _ => bail!("{:x}: unfinished expression", self.off(i)),
        }
    }

    fn exec(&mut self, mut i: usize, end: usize, stmt: bool) -> Res<(Option<End>, Vec<Ex>, usize)> {
        let mut st: Vec<Ex> = vec![];
        // r0: value and stack height when it was set; r2
        let mut r0: Option<(Ex, usize)> = None;
        let mut r2: Option<Ex> = None;
        // stack positions pushed from r0 after something else was pushed, / from r2
        let mut late: Vec<usize> = vec![];
        let mut ptr_index = usize::MAX;
        let mut late_decl = 0;
        // last position with exactly one value on the stack
        let mut single = 0;
        let mut late_left: Vec<usize> = vec![];
        let mut swapped = usize::MAX;
        macro_rules! pop { () => { st.pop().ok_or_else(|| format!("{:x}: empty stack", self.off(i)))? } }
        macro_rules! done { ($e:expr, $n:expr) => {{
            if stmt && st.is_empty() { return Ok((Some(End::St(St::Expr($e))), st, $n)) }
            // an earlier expression statement whose clean-up was cancelled out by a new variable
            if stmt && st.len() == 1 { return Ok((Some(End::Two(St::Expr(st.pop().unwrap()), St::Sp(-self.cell))), st, single)) }
            bail!("{:x}: result dropped inside an expression", self.off(i))
        }} }
        if stmt && self.ins[i].op == Op::PushR && self.ins[i].a == 6 {
            let dst = self.run(i + 1, end)?;
            return match dst {
                (mut v, n) if v.len() == 1 && self.ins[n].op == Op::PopR && self.ins[n].a == 6 =>
                    Ok((Some(End::Aggr(true, v.pop().unwrap())), st, n + 1)),
                _ => bail!("{:x}: aggregate address", self.off(i)),
            };
        }
        while i < end {
            if st.len() == 1 { single = i }
            let x = self.ins[i];
            let at = x.off;
            match x.op {
                Op::Push => st.push(Ex::Const(x.val, x.size)),
                Op::Lea => st.push(Ex::Addr(x.a, x.val as i32, x.size)),
                Op::Load if r0.is_some() && !st.is_empty() && self.ins.get(i + 1).is_some_and(|x| x.op == Op::PushR && x.size == 1) => {
                    // the index was a call
                    let a = pop!();
                    st.push(Ex::Load(x.a, a.into()));
                    ptr_index = st.len();
                    st.push(r0.take().unwrap().0);
                    i += 1;
                }
                Op::Load => { let a = pop!(); st.push(Ex::Load(x.a, a.into())) }
                Op::Cast => { let a = pop!(); st.push(Ex::Cast(x.a, x.b, a.into())) }
                Op::PushR if x.size == 1 => {
                    let Some((e, h)) = r0.take() else { bail!("{at:x}: r0 pushed without a value") };
                    if st.len() > h { late.push(st.len()) }
                    if self.v2 && !self.v1 && stmt && st.is_empty() && matches!(e, Ex::Host(..) | Ex::Call(..)) && self.ins.get(i + 1).is_some_and(|x| x.op != Op::Sp) && !self.consumed(i + 1, end) {
                        return Ok((Some(End::Two(St::Expr(e), St::Sp(-self.cell))), st, i + 1));
                    }
                    st.push(e);
                }
                Op::PushR if x.a == 2 => {
                    let Some(e) = r2.take() else { bail!("{at:x}: r2 pushed without a value") };
                    swapped = st.len();
                    st.push(e);
                }
                Op::PopR if self.v2 && x.a == 6 && stmt && st.len() == 1 => return Ok((Some(End::Aggr(true, pop!())), st, i + 1)),
                // the result before it was dropped, but a new variable took its place
                Op::PopR if self.v2 && x.a == 6 && stmt && st.len() == 2 => { pop!(); return Ok((Some(End::Two(St::Expr(pop!()), St::Sp(-self.cell))), st, single)) }
                Op::PopR if x.size == 2 && x.a == 6 && !stmt => return Ok((None, st, i)),
                Op::PopR if x.size == 2 && x.a == 2 && self.ins.get(i + 1).is_some_and(|x| x.op == Op::Load)
                    && self.ins.get(i + 2).is_some_and(|x| x.op == Op::PushR && x.a == 2) => {
                    let (r, a) = (pop!(), pop!());
                    st.push(Ex::Load(self.ins[i + 1].a, a.into()));
                    late_left.push(st.len());
                    st.push(r);
                    i += 2;
                }
                Op::PopR if x.size == 2 && x.a == 2 => { r2 = Some(pop!()) }
                Op::PopR if x.size == 2 && x.a == 7 => {
                    let v = pop!();
                    if stmt && st.is_empty() && self.ins.get(i + 1).is_some_and(|x| x.op == Op::Jump) {
                        return Ok((Some(End::Switch(v)), st, i + 1));
                    }
                    bail!("{at:x}: r7 outside a switch")
                }
                Op::PopR if self.v2 && x.size == 1 && let Some(n) = self.sequence(i) && st.len() > n => {
                    let v = st.split_off(st.len() - n - 1);
                    st.push(Ex::Seq(v));
                    i += if n > 0 { 2 } else { 1 };
                }
                Op::PopR if x.size == 1 => {
                    let v = pop!();
                    if stmt && st.is_empty() && self.aggregate(i) { return Ok((Some(End::Aggr(false, v)), st, i + 4)) }
                    // pointer variable with an index: address, index; POPR; load; PUSHR
                    if let (Some(l), Some(p)) = (self.ins.get(i + 1), self.ins.get(i + 2)) && l.op == Op::Load
                        && p.op == Op::PushR && p.size == 1 && !st.is_empty() {
                        let a = pop!();
                        st.push(Ex::Load(l.a, a.into()));
                        ptr_index = st.len();
                        st.push(v);
                        i += 3;
                        continue;
                    }
                    if stmt && st.is_empty() && self.ins.get(i + 1).is_some_and(|x| x.op == Op::Sp && x.val < 0) && self.comes_back(i + 2) {
                        late_decl = self.ins[i + 1].val as i32;
                        r0 = Some((v, 0));
                        i += 2;
                        continue;
                    }
                    if stmt && st.is_empty() && !self.comes_back(i + 1) {
                        let n = self.ins.get(i + 1).copied();
                        let n2 = self.ins.get(i + 2).copied();
                        match (n, n2) {
                            (Some(a), _) if a.op == Op::Ret => return Ok((Some(End::St(St::Return(Some(v), 0))), st, i + 2)),
                            (Some(a), Some(b)) if a.op == Op::Sp && b.op == Op::Ret =>
                                return Ok((Some(End::St(St::Return(Some(v), a.val as i32))), st, i + 3)),
                            _ => return Ok((Some(End::St(St::Pop(v))), st, i + 1)),
                        }
                    }
                    r0 = Some((v, st.len()));
                }
                Op::PushR if x.a == 6 => st.push(Ex::Target),
                Op::PushR | Op::PopR => bail!("{at:x}: register {}", x.a),
                Op::Host | Op::Call => {
                    let n = x.a as usize;
                    if st.len() < n + !self.v2 as usize { bail!("{at:x}: call without arguments") }
                    let args = st.split_off(st.len() - n);
                    let f = match x.op {
                        _ if !self.v2 => pop!(),
                        Op::Host => Ex::Const(x.val | 0x1000_0000, 5),
                        _ => Ex::Addr(base::CODE, x.val as i32, 6),
                    };
                    while let Some(&l) = late.last() && l >= st.len() {
                        if l != st.len() + 1 || f != THREAD { bail!("{at:x}: late argument") }
                        late.pop();
                    }
                    let e = if x.op == Op::Host {
                        Ex::Host(f.into(), args)
                    } else {
                        Ex::Call(f.into(), args)
                    };
                    let pops = self.cell * (n + !self.v2 as usize) as i32;
                    let sp = self.ins.get(i + 1).filter(|x| x.op == Op::Sp && pops > 0).map(|x| x.val as i32);
                    if sp.is_some() { i += 1 }
                    let delta = sp.unwrap_or(0) - pops;
                    let next = self.ins.get(i + 1);
                    let used = next.is_some_and(|x| x.op == Op::PushR && x.size == 1) || self.comes_back(i + 1);
                    if used && delta < 0 && stmt && st.is_empty() {
                        late_decl = delta;
                    } else if delta != 0 || !used {
                        if !(stmt && st.is_empty()) { bail!("{at:x}: call result dropped inside an expression") }
                        let e = if self.v2 { St::Void(e) } else { St::Expr(e) };
                        let e = if delta != 0 { End::Two(e, St::Sp(delta)) } else { End::St(e) };
                        return Ok((Some(e), st, i + 1));
                    }
                    r0 = Some((e, st.len()));
                }
                Op::Calc => {
                    let (op, drop) = (x.a & 0x3f, x.a & 0x80 != 0);
                    // 1.02: members are the only sums with an unsigned number, others get a mark
                    let mut x = x;
                    let sum = self.v1 && op == calc::ADD && (x.b, x.c) == (0, 0);
                    if self.v1 && op == calc::ADD && (x.b, x.c) == (0, 1) && matches!(st.last(), Some(Ex::Const(..))) { x.c = 0 }
                    if is_unary(op) {
                        let v = pop!();
                        st.push(Ex::Un(op, x.b, v.into()));
                        if x.c != 0 || drop { bail!("{at:x}: unary operands") }
                    } else if op == calc::FILL || op == calc::COPY {
                        let (n, v, a) = (pop!(), pop!(), pop!());
                        let was_late = late.last() == Some(&(st.len() + 1));
                        if was_late { late.pop(); }
                        let (a, v, n) = (a.into(), v.into(), n.into());
                        let e = if op == calc::COPY {
                            Ex::Copy { kd: x.b, kv: x.c, dst: a, src: v, n, late: was_late, drop }
                        } else {
                            if (x.b, x.c) != (0, 0) || was_late { bail!("{at:x}: fill operands") }
                            Ex::Fill(a, v, n, drop)
                        };
                        if drop { done!(e, i + 1) }
                        if !self.v1 && stmt && st.is_empty() && self.ins.get(i + 1).is_some_and(|x| x.op != Op::Sp) && !self.consumed(i + 1, end) {
                            return Ok((Some(End::Two(St::Expr(e), St::Sp(-self.cell))), st, i + 1));
                        }
                        st.push(e);
                    } else {
                        let r = pop!();
                        let l = pop!();
                        let (was_late, was_swap) = (late.last() == Some(&(st.len() + 1)), swapped == st.len() + 1);
                        if was_late { late.pop(); }
                        let was_left = late_left.last() == Some(&(st.len() + 1));
                        if was_left { late_left.pop(); }
                        let was_ptr = ptr_index == st.len() + 1;
                        if was_ptr { ptr_index = usize::MAX }
                        if was_swap { swapped = usize::MAX }
                        let (kl, kr, l, r) = (x.b, x.c, l.into(), r.into());
                        let e = if matches!(op, 15 | 16 | 23 | 25..=36) {
                            if was_late {
                                if op != calc::SET { bail!("{at:x}: late value") }
                                Ex::Init { kd: kl, kv: kr, dst: l, val: r, drop }
                            } else {
                                if was_swap { bail!("{at:x}: swapped assignment") }
                                Ex::Assign { op, kd: kl, kv: kr, dst: l, val: r, drop }
                            }
                        } else {
                            if was_late || drop { bail!("{at:x}: late operand") }
                            Ex::Bin { op, kl, kr, l, r, ord: if was_left || sum && !was_swap { Order::LateLeft } else if was_ptr { Order::LateLoad } else if was_swap { Order::Swap } else { Order::Normal } }
                        };
                        if late_decl != 0 {
                            if !st.is_empty() { bail!("{at:x}: declaration") }
                            if !drop {
                                let sp = self.ins.get(i + 1).filter(|x| x.op == Op::Sp).map(|x| x.val as i32);
                                let rest = sp.unwrap_or(0) - self.cell;
                                let st1 = St::LateInit(late_decl, e);
                                return Ok((Some(if rest != 0 { End::Two(st1, St::Sp(rest)) } else { End::St(st1) }), st, i + 1 + sp.is_some() as usize));
                            }
                            return Ok((Some(End::St(St::LateInit(late_decl, e))), st, i + 1));
                        }
                        if drop { done!(e, i + 1) }
                        // the clean-up of the unused result was cancelled out by a new variable
                        if self.old && !self.v1 && stmt && st.is_empty() && e.assigns()
                            && self.ins.get(i + 1).is_some_and(|x| x.op != Op::Sp) && !self.consumed(i + 1, end) {
                            return Ok((Some(End::Two(St::Expr(e), St::Sp(-self.cell))), st, i + 1));
                        }
                        st.push(e);
                    }
                }
                Op::JumpIf => {
                    if let Some((t, e)) = self.value_jump(i) && e <= end {
                        let c = pop!();
                        let flag = x.a;
                        let mut terms = vec![c];
                        let m = self.terms(i + 1, t - 1, t, flag, &mut terms)?;
                        let (p, q) = (&self.ins[t - 2], &self.ins[t]);
                        let (one, zero) = if flag == 0 { (1, 0) } else { (0, 1) };
                        let lit = m == t - 2 && e == t + 1 && p.op == Op::Push && q.op == Op::Push && p.size == 2 && q.size == 2
                            && p.val == one && q.val == zero;
                        if lit && flag == 1 {
                            st.push(Ex::Or(terms));
                        } else if lit && terms.len() > 1 {
                            st.push(Ex::And(terms));
                        } else if flag == 0 {
                            let a = self.value(m, t - 1)?;
                            let b = self.value(t, e)?;
                            st.push(Ex::Cond(terms, a.into(), b.into()));
                        } else {
                            bail!("{at:x}: conditional value with a jump if true")
                        }
                        i = e;
                        continue;
                    }
                    if stmt && st.len() == 1 { return Ok((Some(End::Cond(st.pop().unwrap())), st, i)) }
                    return Ok((None, st, i));
                }
                // sizeof(x)
                Op::Sp if self.v1 && x.val == 4 && matches!(st.last(), Some(Ex::Addr(..) | Ex::Bin { op: calc::ADD, .. })) && self.ins.get(i + 1).is_some_and(|x| x.op == Op::Push) => {
                    let a = pop!();
                    i += 1;
                    st.push(Ex::Sized(a.into(), self.ins[i].val));
                }
                Op::Sp | Op::Ret | Op::Jump => {
                    let n = st.len();
                    if stmt && x.op == Op::Sp && n > 0 && (n == 1 && (st[0].assigns() || self.v2 && matches!(st[0], Ex::Seq(_) | Ex::Host(..) | Ex::Call(..))) || x.val >= self.cell as i64 * n as i64) {
                        let v = std::mem::take(&mut st);
                        let (e, d) = (if n == 1 { St::Expr(v.into_iter().next().unwrap()) } else { St::Comma(v) }, x.val as i32 - self.cell * n as i32);
                        return Ok((Some(if d != 0 { End::Two(e, St::Sp(d)) } else { End::St(e) }), st, i + 1));
                    }
                    if stmt { bail!("{at:x}: {:?} inside an expression", x.op) }
                    return Ok((None, st, i));
                }
            }
            i += 1;
        }
        Ok((None, st, i))
    }
}

/// Member of the list being initialised.
fn on_target(e: &Ex) -> bool { match e { Ex::Target => true, Ex::Bin { op: calc::ADD, l, .. } => on_target(l), _ => false } }

/// Net stack change of a statement list. Clean-up in front of a jump out only concerns that jump.
fn net(v: &[S]) -> i32 {
    v.iter().enumerate().map(|(i, s)| match s.st {
        St::Sp(n) if n < 0 || !matches!(v.get(i + 1), Some(S { st: St::Goto(_) | St::Return(None, _), .. })) => n,
        // space of a list, released with the block
        St::Temp(n) if n < 0 => n,
        _ => 0,
    }).sum()
}

/// The operands of an expression.
pub fn kids(e: &Ex) -> Vec<&Ex> {
    match e {
        Ex::Const(..) | Ex::Addr(..) | Ex::Target => vec![],
        Ex::Load(_, a) | Ex::Un(_, _, a) | Ex::Cast(_, _, a) | Ex::Sized(a, _) => vec![a],
        Ex::Bin { l, r, .. } => vec![l, r],
        Ex::Assign { dst, val, .. } | Ex::Init { dst, val, .. } => vec![dst, val],
        Ex::Host(f, a) | Ex::Call(f, a) => std::iter::once(&**f).chain(a).collect(),
        Ex::Fill(a, b, c, _) => vec![a, b, c],
        Ex::Copy { dst, src, n, .. } => vec![dst, src, n],
        Ex::Cond(c, a, b) => c.iter().chain([&**a, &**b]).collect(),
        Ex::And(c) | Ex::Or(c) | Ex::Seq(c) => c.iter().collect(),
    }
}
