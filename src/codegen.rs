//! Statement tree to code.

use crate::isa::{Ins, Op, calc};
use crate::low::*;
use crate::lower::Dialect;
use crate::tree::{self, Ct, N};
use std::collections::HashMap;

#[derive(Default)]
pub struct Gen {
    pub ins: Vec<Ins>,
    pos: u32,
    /// 3.01: no PUSHR/POPR elision
    old: bool,
    v2: bool,
    v1: bool,
    cell: i32,
    /// Position after which nothing may be merged (a label is there).
    barrier: usize,
    /// Last position something jumps to.
    hit: Option<usize>,
    /// Label positions; jumps hold the label number until `finish`.
    labels: Vec<u32>,
    /// Jump targets given as original offsets (goto, case).
    named: HashMap<u32, usize>,
}

impl Gen {
    pub fn new(pos: u32, d: Dialect) -> Gen { Gen { pos, old: d.old, v2: d.v2, v1: d.v1, cell: d.cell(), ..Default::default() } }

    fn put(&mut self, mut i: Ins) {
        i.off = self.pos;
        self.pos += i.size as u32;
        self.ins.push(i);
    }
    fn op(&mut self, op: Op, size: u8, a: u8, val: i64) { self.put(Ins::new(op, size, a, val)) }
    fn calc(&mut self, op: u8, b: u8, c: u8) {
        self.put(Ins { off: 0, size: if self.v2 { 3 } else { 4 }, op: Op::Calc, a: op, b, c, val: 0 })
    }
    fn label(&mut self) -> usize { self.labels.push(u32::MAX); self.labels.len() - 1 }
    fn place(&mut self, l: usize) {
        self.labels[l] = self.pos;
        self.barrier = self.ins.len();
        if self.v2 && (self.named.values().any(|&n| n == l) || self.ins.iter().any(|x| matches!(x.op, Op::Jump | Op::JumpIf) && x.val == l as i64)) { self.hit = Some(self.barrier) }
    }
    fn jump(&mut self, l: usize) { self.op(Op::Jump, 6, 0, l as i64) }
    fn jump_if(&mut self, flag: u8, l: usize) { self.op(Op::JumpIf, 6, flag, l as i64) }
    fn named(&mut self, off: u32) -> usize {
        if let Some(&l) = self.named.get(&off) { return l }
        let l = self.label();
        self.named.insert(off, l);
        l
    }

    /// End of a block. In 2.01 an adjustment by 0 stays where something jumps to and in empty blocks.
    fn end(&mut self, n: i32, empty: bool) {
        if self.v2 && !self.v1 && n == 0 && (empty || self.hit == Some(self.ins.len())) { self.op(Op::Sp, 2, 0, 0) } else { self.sp(n) }
    }

    pub fn sp(&mut self, n: i32) {
        if n == 0 { return }
        if !self.v1 && self.ins.len() > self.barrier && self.ins.last().is_some_and(|x| x.op == Op::Sp && x.size != 5) {
            let last = self.ins.pop().unwrap();
            self.pos -= last.size as u32;
            return self.sp(n + last.val as i32);
        }
        let size = if n as i8 as i32 == n { 2 } else if n as i16 as i32 == n { 3 } else { 5 };
        self.op(Op::Sp, size, 0, n as i64);
    }

    fn push_r(&mut self) { self.op(Op::PushR, 1, 0, 0) }
    fn pop_r(&mut self) {
        if !self.old && self.ins.len() > self.barrier && self.ins.last().is_some_and(|x| x.op == Op::PushR && x.size == 1) {
            let last = self.ins.pop().unwrap();
            self.pos -= last.size as u32;
        } else {
            self.op(Op::PopR, 1, 0, 0);
        }
    }

    /// Everything done: jump labels become offsets.
    pub fn finish(mut self) -> Vec<Ins> {
        for x in &mut self.ins {
            if matches!(x.op, Op::Jump | Op::JumpIf) { x.val = self.labels[x.val as usize] as i64 }
        }
        self.ins
    }

    pub fn expr(&mut self, e: &Ex) {
        match e {
            Ex::Const(v, n) => self.op(Op::Push, *n, 0, *v),
            Ex::Addr(b, o, n) => self.op(Op::Lea, *n, *b, *o as i64),
            Ex::Load(k, a) => { self.expr(a); self.op(Op::Load, 2, *k, 0) }
            Ex::Cast(d, s, a) => {
                self.expr(a);
                self.put(Ins { off: 0, size: if self.v2 { 2 } else { 3 }, op: Op::Cast, a: *d, b: *s, c: 0, val: 0 })
            }
            Ex::Un(op, k, a) => { self.expr(a); self.calc(*op, *k, 0) }
            Ex::Sized(a, n) => { self.expr(a); self.sp(4); self.op(Op::Push, if *n as i8 as i64 == *n { 2 } else if *n as i16 as i64 == *n { 3 } else { 5 }, 0, *n) }
            Ex::Bin { op: calc::ADD, kl: 0, kr: 0, l, r, ord: ord @ (Order::Normal | Order::LateLeft) } if self.v1 => {
                self.expr(l);
                self.expr(r);
                self.calc(calc::ADD, 0, (*ord == Order::Normal) as u8);
            }
            Ex::Bin { op, kl, kr, l, r, ord } => {
                if *ord == Order::LateLoad && let Ex::Load(k, a) = &**l {
                    self.expr(a);
                    self.expr(r);
                    self.pop_r();
                    self.op(Op::Load, 2, *k, 0);
                    self.push_r();
                } else if *ord == Order::LateLeft && let Ex::Load(k, a) = &**l {
                    self.expr(a);
                    self.expr(r);
                    self.op(Op::PopR, 2, 2, 0);
                    self.op(Op::Load, 2, *k, 0);
                    self.op(Op::PushR, 2, 2, 0);
                } else if *ord == Order::Swap {
                    self.expr(r);
                    self.op(Op::PopR, 2, 2, 0);
                    self.expr(l);
                    self.op(Op::PushR, 2, 2, 0);
                } else {
                    self.expr(l);
                    self.expr(r);
                }
                self.calc(*op, *kl, *kr);
            }
            Ex::Assign { op, kd, kv, dst, val, drop } => {
                self.expr(dst);
                self.expr(val);
                self.calc(*op | (*drop as u8) << 7, *kd, *kv);
            }
            Ex::Init { kd, kv, dst, val, drop } => {
                self.expr(val);
                self.pop_r();
                self.expr(dst);
                self.push_r();
                self.calc(calc::SET | (*drop as u8) << 7, *kd, *kv);
            }
            Ex::Host(..) | Ex::Call(..) => { self.call(e); self.push_r() }
            Ex::Fill(a, v, n, drop) => {
                self.expr(a);
                self.expr(v);
                self.expr(n);
                self.calc(calc::FILL | (*drop as u8) << 7, 0, 0);
            }
            Ex::Copy { kd, kv, dst, src, n, late, drop } => {
                if *late {
                    self.expr(src);
                    self.pop_r();
                    self.expr(dst);
                    self.push_r();
                } else {
                    self.expr(dst);
                    self.expr(src);
                }
                self.expr(n);
                self.calc(calc::COPY | (*drop as u8) << 7, *kd, *kv);
            }
            Ex::Seq(v) => {
                v.iter().for_each(|e| self.expr(e));
                self.op(Op::PopR, 1, 0, 0);
                self.sp(self.cell * (v.len() as i32 - 1));
                self.op(Op::PushR, 1, 0, 0);
            }
            Ex::Target => self.op(Op::PushR, 2, 6, 0),
            Ex::Cond(c, a, b) => {
                let (l1, l2) = (self.label(), self.label());
                self.conds(c, 0, l1);
                self.expr(a);
                self.jump(l2);
                self.place(l1);
                self.expr(b);
                self.place(l2);
            }
            Ex::And(c) | Ex::Or(c) => {
                let flag = matches!(e, Ex::Or(_)) as u8;
                let (l1, l2) = (self.label(), self.label());
                self.conds(c, flag, l1);
                self.op(Op::Push, 2, 0, 1 - flag as i64);
                self.jump(l2);
                self.place(l1);
                self.op(Op::Push, 2, 0, flag as i64);
                self.place(l2);
            }
        }
    }

    /// One entry of a switch table.
    fn case(&mut self, c: &Ex, hi: Option<&Ex>, l: usize) {
        self.op(Op::PushR, 2, 7, 0);
        self.expr(c);
        if let Some(hi) = hi {
            self.calc(calc::GE, 1, 1);
            self.op(Op::PushR, 2, 7, 0);
            self.expr(hi);
            self.calc(calc::LE, 1, 1);
            self.calc(calc::AND, 1, 1);
        } else {
            self.calc(calc::EQ, 1, 1);
        }
        self.jump_if(1, l);
    }

    fn conds(&mut self, c: &[Ex], flag: u8, l: usize) {
        for c in c {
            self.expr(c);
            self.jump_if(flag, l);
        }
    }

    fn call(&mut self, e: &Ex) {
        if self.v2 {
            let (Ex::Host(f, args) | Ex::Call(f, args)) = e else { unreachable!() };
            args.iter().for_each(|a| self.expr(a));
            match **f {
                Ex::Const(id, _) => self.op(Op::Host, 4, args.len() as u8, id & 0xffff),
                Ex::Addr(_, at, _) => self.op(Op::Call, 6, args.len() as u8, at as i64),
                _ => unreachable!("2.01 cannot call through a pointer"),
            }
            return self.sp(self.cell * args.len() as i32);
        }
        let (args, op) = match e {
            Ex::Host(id, args) if **id == THREAD => {
                self.expr(&args[0]);
                self.pop_r();
                self.expr(id);
                self.push_r();
                args[1..].iter().for_each(|a| self.expr(a));
                self.op(Op::Host, 2, args.len() as u8, 0);
                return self.sp(8 * (args.len() as i32 + 1));
            }
            Ex::Host(f, args) => { self.expr(f); (args, Op::Host) }
            Ex::Call(f, args) => { self.expr(f); (args, Op::Call) }
            _ => unreachable!(),
        };
        args.iter().for_each(|a| self.expr(a));
        self.op(op, 2, args.len() as u8, 0);
        self.sp(8 * (args.len() as i32 + 1));
    }

    fn stmts(&mut self, v: &[S]) {
        for s in v {
            if let Some(&l) = self.named.get(&s.at) { if self.labels[l] == u32::MAX { self.place(l) } }
            self.stmt(&s.st);
        }
    }

    fn stmt(&mut self, s: &St) {
        match s {
            St::Sp(n) => self.sp(*n),
            St::Decl(n) => { self.barrier = self.ins.len(); self.sp(*n) }
            St::LateInit(n, e) => {
                let Ex::Init { kd, kv, dst, val, drop } = e else { unreachable!() };
                self.expr(val);
                self.pop_r();
                self.sp(*n);
                self.expr(dst);
                self.push_r();
                self.calc(calc::SET | (*drop as u8) << 7, *kd, *kv);
                if !*drop { self.sp(self.cell) }
            }
            St::Temp(n) => self.op(Op::Sp, 5, 0, *n as i64),
            St::Comma(v) => { v.iter().for_each(|e| self.expr(e)); self.sp(self.cell * v.len() as i32) }
            St::Void(e) => self.call(e),
            St::Expr(e @ (Ex::Host(..) | Ex::Call(..))) if !self.v2 => self.call(e),
            St::Expr(e) => {
                self.expr(e);
                if e.leaves() || !e.assigns() { self.sp(self.cell) }
            }
            St::Pop(e) => { self.expr(e); self.pop_r() }
            St::Return(e, n) => {
                if let Some(e) = e { self.expr(e); self.pop_r() }
                self.sp(*n);
                self.op(Op::Ret, 1, 0, 0);
            }
            St::Aggr(true, dst, items) if self.v2 => {
                self.expr(dst);
                self.op(Op::PopR, 2, 6, 0);
                self.stmts(items);
            }
            St::Aggr(true, dst, items) => {
                self.op(Op::PushR, 2, 6, 0);
                self.expr(dst);
                self.op(Op::PopR, 2, 6, 0);
                self.stmts(items);
                self.op(Op::PopR, 2, 6, 0);
            }
            St::Aggr(false, dst, items) => {
                self.expr(dst);
                self.op(Op::PopR, 1, 0, 0);
                self.op(Op::PushR, 2, 6, 0);
                self.op(Op::PushR, 1, 0, 0);
                self.op(Op::PopR, 2, 6, 0);
                self.stmts(items);
                self.op(Op::PopR, 2, 6, 0);
            }
            _ => unreachable!("control flow is generated from the tree"),
        }
    }

    /// Goto targets that were never reached as statement starts keep their original position.
    pub fn resolve(&mut self) {
        for (&o, &l) in &self.named { if self.labels[l] == u32::MAX { self.labels[l] = o } }
    }
}

/// Code from the block structure: scopes make and free their space themselves.
#[derive(Default)]
pub struct Tree { pub g: Gen, label_depth: HashMap<u32, i32>, depth: i32, /// 1.02: the variables in reach
    sizes: Vec<i32>, loops: Vec<(usize, Option<usize>, i32)> }

impl Tree {
    /// `release`: numbers of the variables in the order the function frees them, if it is another one than usual (1.02).
    pub fn function(pos: u32, d: Dialect, v: &[N], release: &[usize]) -> Vec<Ins> {
        let mut t = Tree { g: Gen::new(pos, d), ..Default::default() };
        let mut labels = Default::default();
        tree::gotos(v, &mut labels);
        labels.iter().for_each(|&o| { t.g.named(o); });
        tree::depths(v, 0, &labels, &mut t.label_depth);
        t.list(v);
        // 3.01 emits nothing more after a last return
        if !(d.last_ret && t.g.ins.len() > t.g.barrier && matches!(v.last(), Some(N { ct: Ct::Return(Some(_)), .. }))) {
            if release.len() == t.sizes.len() { t.sizes = release.iter().map(|&i| t.sizes[i]).collect() }
            if d.v1 { t.free(0) } else { t.g.end(t.depth, t.g.ins.is_empty()) }
            t.g.op(Op::Ret, 1, 0, 0)
        }
        t.g.resolve();
        t.g.finish()
    }

    /// 1.02 frees every variable by itself.
    fn free(&mut self, keep: usize) { for n in self.sizes.split_off(keep) { self.g.sp(n) } }

    fn scope(&mut self, v: &[N]) {
        let (before, vars) = (self.depth, self.sizes.len());
        self.list(v);
        if self.g.v1 { self.depth = before; return self.free(vars) }
        // without braces there is no scope in 2.01
        if self.g.v2 { return }
        self.g.sp(self.depth - before);
        self.depth = before;
    }

    fn list(&mut self, v: &[N]) {
        for n in v {
            if let Some(&l) = self.g.named.get(&n.at) && self.g.labels[l] == u32::MAX { self.g.place(l) }
            self.stmt(&n.ct);
        }
    }

    fn leave(&mut self, to: i32) { self.g.sp(self.depth - to) }

    fn stmt(&mut self, s: &Ct) {
        match s {
            Ct::Decl { size, init } => {
                self.depth += size;
                self.sizes.push(*size);
                self.g.sp(-size);
                if let Some(i) = init { self.stmt(i) }
            }
            Ct::LateDecl { size, init } => {
                self.depth += size;
                self.g.stmt(&St::LateInit(-size, init.clone()))
            }
            Ct::OpenDecl { size, items } => {
                self.depth += size;
                self.g.op(Op::Sp, 5, 0, -*size as i64);
                items.iter().for_each(|e| self.g.stmt(&St::Expr(e.clone())));
            }
            Ct::Label => self.g.barrier = self.g.ins.len(),
            Ct::Block(b) if self.g.v2 && !self.g.v1 => {
                let (before, start) = (self.depth, self.g.ins.len());
                self.list(b);
                self.g.end(self.depth - before, start == self.g.ins.len() || matches!(b.last(), Some(N { ct: Ct::Break, .. })));
                self.depth = before;
            }
            Ct::Block(b) => self.scope(b),
            Ct::Void(e) => self.g.stmt(&St::Void(e.clone())),
            Ct::Expr(e) => self.g.stmt(&St::Expr(e.clone())),
            Ct::Pop(e) => self.g.stmt(&St::Pop(e.clone())),
            Ct::Comma(v) => self.g.stmt(&St::Comma(v.clone())),
            Ct::Aggr(d, a, v) => self.g.stmt(&St::Aggr(*d, a.clone(), v.iter().map(|e| S { at: u32::MAX, st: St::Expr(e.clone()), end: 0 }).collect())),
            Ct::Return(e) => {
                if let Some(e) = e { self.g.expr(e); self.g.pop_r() }
                self.leave(0);
                self.g.op(Op::Ret, 1, 0, 0);
            }
            Ct::Temp(n, items, s) => {
                self.g.op(Op::Sp, 5, 0, -*n as i64);
                items.iter().for_each(|e| self.g.stmt(&St::Expr(e.clone())));
                self.stmt(s);
                self.g.sp(*n);
            }
            Ct::If(arms, els) => {
                let mut over = None;
                for (k, (c, body)) in arms.iter().enumerate() {
                    let next = self.g.label();
                    self.g.conds(c, 0, next);
                    self.scope(body);
                    if k + 1 < arms.len() || els.is_some() {
                        if let Some(l) = over { self.g.place(l) }
                        let l = self.g.label();
                        over = Some(l);
                        self.g.jump(l);
                    }
                    self.g.place(next);
                }
                if let Some(b) = els { self.scope(b) }
                if let Some(l) = over { self.g.place(l) }
            }
            Ct::While(c, b) => {
                let (top, end) = (self.g.label(), self.g.label());
                self.g.place(top);
                self.g.conds(c, 0, end);
                self.body(b, end, Some(top));
                self.g.jump(top);
                self.g.place(end);
            }
            Ct::For { cond, body, inc } => {
                let (top, test, next, end) = (self.g.label(), self.g.label(), self.g.label(), self.g.label());
                self.g.jump(test);
                self.g.place(top);
                self.body(body, end, Some(next));
                if inc.is_some() && has_continue(body) || inc.is_none() { self.g.place(next) }
                if let Some(i) = inc { self.stmt(i) }
                self.g.place(test);
                self.g.conds(cond, 1, top);
                if cond.is_empty() { self.g.jump(top) }
                self.g.place(end);
            }
            Ct::Forever(b) => {
                let (top, next, end) = (self.g.label(), self.g.label(), self.g.label());
                self.g.place(top);
                self.body(b, end, Some(next));
                self.g.place(next);
                self.g.jump(top);
                self.g.place(end);
            }
            Ct::OldFor { cond, inc, body } => {
                let (top, start, next, end) = (self.g.label(), self.g.label(), self.g.label(), self.g.label());
                self.g.place(top);
                self.g.conds(cond, 0, end);
                self.g.jump(start);
                self.g.place(next);
                if let Some(i) = inc { self.stmt(i) }
                self.g.jump(top);
                self.g.place(start);
                self.body(body, end, Some(next));
                self.g.jump(next);
                self.g.place(end);
            }
            Ct::DoWhile(c, b) => {
                let (top, next, end) = (self.g.label(), self.g.label(), self.g.label());
                self.g.place(top);
                self.body(b, end, Some(next));
                self.g.place(next);
                self.g.conds(c, 1, top);
                self.g.place(end);
            }
            Ct::Switch { val, body, cases, default } => {
                self.g.expr(val);
                self.g.op(Op::PopR, 2, 7, 0);
                let (table, end) = (self.g.label(), self.g.label());
                self.g.jump(table);
                let t: Vec<_> = cases.iter().map(|(_, _, o)| self.g.named(*o)).collect();
                let d = default.map(|o| self.g.named(o));
                self.body(body, end, None);
                for l in t.iter().chain(&d) { if self.g.labels[*l] == u32::MAX { self.g.place(*l) } }
                self.g.jump(end);
                self.g.place(table);
                for ((c, hi, _), l) in cases.iter().zip(&t) { self.g.case(c, hi.as_ref(), *l) }
                if let Some(d) = d { self.g.jump(d) }
                self.g.place(end);
            }
            Ct::Break => {
                let &(l, _, d) = self.loops.last().unwrap();
                self.leave(d);
                self.g.jump(l);
            }
            Ct::Continue => {
                let &(_, l, d) = self.loops.iter().rev().find(|l| l.1.is_some()).unwrap();
                // 2.01 forgets the variables of the blocks it leaves
                if !self.g.v2 || self.g.v1 { self.leave(d) }
                self.g.jump(l.unwrap());
            }
            Ct::Goto(o) => {
                let n = self.depth - self.label_depth.get(o).copied().unwrap_or(self.depth);
                if self.g.old { self.g.sp(n) } else { self.g.op(Op::Sp, 5, 0, n as i64) }
                let l = self.g.named(*o);
                self.g.jump(l)
            }
        }
    }

    fn body(&mut self, b: &[N], brk: usize, cont: Option<usize>) {
        self.loops.push((brk, cont, self.depth));
        self.scope(b);
        self.loops.pop();
    }
}

fn has_continue(v: &[N]) -> bool {
    v.iter().any(|n| match &n.ct {
        Ct::Continue => true,
        Ct::Block(b) | Ct::Switch { body: b, .. } => has_continue(b),
        Ct::If(a, e) => a.iter().any(|(_, b)| has_continue(b)) || e.as_ref().is_some_and(|b| has_continue(b)),
        _ => false,
    })
}
