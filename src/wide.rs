//! Instructions of Destiny 2 (version 1.02): the same machine as 2.01 in a wider form. They are read into the instructions
//! of 2.01, the rest of the program only knows those.
//!
//! The second byte of many instructions holds what was left in the compiler's memory. Most of it follows from the
//! context; the rest is kept as a list of exceptions. The compiler for the PSP was a later one, some of these are one higher there.

use crate::format::{Endian, Res};
use crate::isa::{Ins, Op, base, calc};
use std::collections::{BTreeMap, HashMap, HashSet};

const E: Endian = Endian(false);
/// First bytes of the instructions.
mod code {
    pub const EXIT: u8 = 0;
    pub const HOST: u8 = 1;
    pub const LOAD: u8 = 2;
    pub const PUSH: u8 = 3;
    pub const SP: u8 = 4;
    pub const CALL: u8 = 5;
    pub const RET: u8 = 6;
    pub const CALC: u8 = 7;
    pub const ENTER: u8 = 8;
    pub const LEAVE: u8 = 9;
    pub const JUMP_IF: u8 = 10;
    pub const JUMP: u8 = 11;
    pub const FRAME: u8 = 12;
    pub const SP_LONG: u8 = 13;
    pub const PUSHR: u8 = 14;
    pub const POPR: u8 = 15;
    pub const BASE: u8 = 16;
    pub const CAST: u8 = 17;
}
use code::*;

fn size(op: u8) -> Option<usize> {
    Some(match op { PUSH | CALL | JUMP_IF | JUMP | SP_LONG => 6, HOST | CALC => 4, ..=CAST => 2, _ => return None })
}

/// Numbers of the operations, by the numbers of 2.01.
const CALCS: [u8; 40] = [1, 2, 3, 4, 5, 6, 7, 8, 13, 14, 9, 10, 16, 17, 18, 19, 21, 24, 25, 26, 27, 28, 29, 32, 46, 33, 34, 35, 36, 37, 38, 39, 40, 0, 0, 0, 0, 0, 11, 12];

/// Position, first byte, second byte, operand.
#[derive(Clone, Copy, Debug)]
struct Unit { at: u32, op: u8, sub: u8, val: i32 }

fn units(b: &[u8]) -> Res<Vec<Unit>> {
    let (mut v, mut p) = (vec![], 0);
    while p < b.len() {
        let n = size(b[p]).filter(|n| p + n <= b.len()).ok_or_else(|| format!("unknown instruction {:02x} at {p:#x}", b[p]))?;
        v.push(Unit { at: p as u32, op: b[p], sub: b[p + 1], val: match n { 6 => E.u32(b, p + 2) as i32, 4 => E.u16(b, p + 2) as i32, _ => 0 } });
        p += n;
    }
    Ok(v)
}

/// `a[i][j]` on the PSP: both indexes are computed first, `j` waits in register 1. `single` makes it `a[i]`, then `[j]` of
/// that, as the PS2 has it; `double` is the way back.
fn single(u: &mut [Unit]) {
    for p in 0..u.len() {
        if (u[p].op, u[p].sub) != (POPR, 1) { continue }
        let i = if u.get(p + 1).is_some_and(|x| x.op == PUSH) { p + 2 } else { p + 1 };
        let Some(first) = step(u, i) else { continue };
        let k = first + u.get(first).is_some_and(|x| x.op == LOAD) as usize;
        let (Some(j), true) = (value(u, p), u.get(k).is_some_and(|x| (x.op, x.sub) == (PUSHR, 1))) else { continue };
        // i, [i] and load, then j; the two transfers of register 1 become those of register 0
        let mut v = u[p + 1..k].to_vec();
        v.extend_from_slice(&u[j..p]);
        v.extend([Unit { sub: 0, ..u[p] }, Unit { sub: 0, ..u[k] }]);
        u[j..=k].copy_from_slice(&v);
    }
}

/// `at`: places of instructions in `u`, which move along.
fn double(u: &mut Vec<Unit>, at: &mut HashMap<u32, usize>) {
    let mut order: Vec<usize> = (0..u.len()).collect();
    for i in 1..u.len() {
        let Some(first) = step(u, i) else { continue };
        let j = first + u.get(first).is_some_and(|x| x.op == LOAD) as usize;
        // the end of the second index
        let (mut depth, mut e) = (0, j);
        while let Some(x) = u.get(e) {
            if depth == 1 && step(u, e).is_some() { break }
            let Some(d) = effect(x) else { break };
            depth += d;
            e += 1;
            if depth < 1 { break }
        }
        if depth != 1 || step(u, e).is_none() { continue }
        let constant = u[i - 1].op == PUSH && u[i].op == POPR;
        let from = if constant { i - 1 } else { i };
        let mut v: Vec<usize> = (j..=e).collect();
        v.extend(from..j);
        v.push(e + 1);
        let (new, places): (Vec<_>, Vec<_>) = v.iter().map(|&k| (u[k], order[k])).unzip();
        u[from..=e + 1].copy_from_slice(&new);
        order[from..=e + 1].copy_from_slice(&places);
        let p = from + e - j;
        u[p].sub = 1;
        u[e + 1].sub = 1;
        for k in [p + 1, e + 2] { if u[k].op == PUSH { u[k].sub = 1 } }
    }
    let mut to = vec![0; order.len()];
    for (k, &o) in order.iter().enumerate() { to[o] = k }
    for v in at.values_mut() { *v = to[*v] }
}

/// `[i]` of an index on the stack, from its way through register 0 on: where it ends.
fn step(u: &[Unit], i: usize) -> Option<usize> {
    let is = |k: usize, op, sub, val| u.get(k).is_some_and(|x| (x.op, x.sub, x.val) == (op, sub, val));
    if !is(i, POPR, 0, 0) || !is(i + 1, PUSHR, 0, 0) { return None }
    let k = if u.get(i + 2).is_some_and(|x| x.op == PUSH) && is(i + 3, CALC, CALCS[calc::MUL as usize], 0x10) { i + 4 } else { i + 2 };
    is(k, CALC, CALCS[calc::ADD as usize], 1).then_some(k + 1)
}

/// How many values more are on the stack after an instruction; none for one that does not belong to a plain calculation.
fn effect(x: &Unit) -> Option<i32> {
    Some(match x.op {
        PUSH | PUSHR => 1,
        POPR => -1,
        LOAD | BASE | CAST | HOST | CALL => 0,
        SP => -(x.sub as i8 as i32) / 4,
        CALC if CALCS[calc::NEG as usize..=calc::NOT as usize].contains(&x.sub) => 0,
        CALC => -1,
        _ => return None,
    })
}

/// Start of the calculation of the value on top of the stack before `end`.
fn value(u: &[Unit], end: usize) -> Option<usize> {
    let (mut depth, mut k) = (0, end);
    while k > 0 {
        k -= 1;
        depth += effect(&u[k])?;
        // what a register brings back was computed before it
        if depth == 1 && u[k].op != PUSHR && !(u[k].op == SP || u[k].op == HOST && u[k].sub > 0) { return Some(k) }
    }
    None
}

/// What a script consists of: code in the form of 2.01, positions of the functions, the first one to run.
pub struct Code { pub ins: Vec<Ins>, pub funcs: Vec<u32>, pub entry: u32 }

/// Host function that turns the positions of strings in a table into addresses; it needs the start of the section.
const RELOCATE: i32 = 40;

fn min(v: i32) -> u8 { if v as i8 as i32 == v { 2 } else if v as i16 as i32 == v { 3 } else { 5 } }

const MUL_SIZE: (u8, u8, u8) = (calc::MUL, 0, 1);
const INDEX: (u8, u8, u8) = (calc::ADD, 1, 0);
fn is_calc(i: &Ins, c: (u8, u8, u8)) -> bool { i.op == Op::Calc && (i.a, i.b, i.c) == c }

pub fn read(b: &[u8]) -> Res<Code> {
    let mut u = units(b)?;
    if is_psp(b) { single(&mut u) }
    let [Unit { op: CALL, val: entry, .. }, Unit { op: EXIT, .. }, u @ ..] = &u[..] else { return Err("the first instructions are not a call and the end".into()) };
    let mut v: Vec<(u32, Ins)> = vec![];
    let mut funcs = vec![];
    let is = |i: usize, op: u8, sub: Option<u8>| u.get(i).is_some_and(|x| x.op == op && sub.is_none_or(|s| s == x.sub));
    let mut i = 0;
    while i < u.len() {
        let Unit { at, op, sub, val } = u[i];
        let bad = || format!("{at:x}: unknown use of instruction {op:x}");
        let mut one = |i: Ins| v.push((at, i));
        let calc = |x: &Unit| -> Res<Ins> {
            let a = CALCS.iter().position(|&c| c == x.sub && c != 0).ok_or_else(|| format!("{:x}: unknown operation {:x}", x.at, x.sub))? as u8;
            // a list of bytes has the operand in the upper half
            if x.val >> 8 != (a == calc::COPY) as i32 { return Err(bad()) }
            Ok(Ins { off: 0, size: 3, op: Op::Calc, a, b: x.val as u8 & 15, c: x.val as u8 >> 4, val: 0 })
        };
        let mut n = 1;
        match op {
            HOST => one(Ins::new(Op::Host, 4, sub, val as i64)),
            CALL => one(Ins::new(Op::Call, 6, sub, val as i64)),
            LOAD => one(Ins::new(Op::Load, 2, sub, 0)),
            PUSH if is(i + 1, BASE, None) => {
                // strings and variables are in one section, only the leftover byte tells them apart
                let b = match (u[i + 1].sub, sub) { (4, _) => base::FRAME, (2, 0xff) if val == 0 && is(i + 2, HOST, None) && u[i + 2].val == RELOCATE => base::SECTION, (2, 0 | 0xff) => base::TEXT, (2, _) => base::DATA, _ => return Err(bad()) };
                one(Ins::new(Op::Lea, crate::isa::addr_size(val), b, val as i64));
                n = 2;
            }
            PUSH => one(Ins::new(Op::Push, min(val), 0, val as i64)),
            SP => one(Ins::new(Op::Sp, 2, 0, sub as i8 as i64)),
            SP_LONG => one(Ins::new(Op::Sp, min(val).max(3), 0, val as i64)),
            // the end of do … while: back if the condition is true
            CALC if sub == CALCS[calc::NOT as usize] && val == 1 && is(i + 1, JUMP_IF, None) && u[i + 1].val as u32 <= at => { one(Ins::new(Op::JumpIf, 6, 1, u[i + 1].val as i64)); n = 2 }
            CALC => one(calc(&u[i])?),
            ENTER if is(i + 1, FRAME, None) => { funcs.push(at); n = 2 }
            LEAVE if is(i + 1, RET, None) => { one(Ins::new(Op::Ret, 1, 0, 0)); n = 2 }
            POPR if sub == 0 && is(i + 1, JUMP, None) => one(Ins::new(Op::PopR, 2, 7, 0)),
            PUSHR if sub == 0 && is(i + 1, PUSH, None) && is(i + 2, CALC, Some(CALCS[calc::EQ as usize + 1])) && u[i + 2].val == 0x11 && is(i + 3, JUMP_IF, None) => {
                one(Ins::new(Op::PushR, 2, 7, 0));
                one(Ins::new(Op::Push, min(u[i + 1].val), 0, u[i + 1].val as i64));
                one(Ins { a: calc::EQ, b: 1, c: 1, ..Ins::new(Op::Calc, 3, 0, 0) });
                one(Ins::new(Op::JumpIf, 6, 1, u[i + 3].val as i64));
                n = 4;
            }
            POPR if sub == 0 => {
                // the index of a[i] is multiplied after it went through the register
                let load = is(i + 1, LOAD, None) as usize;
                let k = i + 1 + load;
                let scaled = is(k, PUSHR, Some(0)) && is(k + 1, PUSH, None) && is(k + 2, CALC, Some(CALCS[calc::MUL as usize])) && u[k + 2].val == 0x10;
                let add = if scaled { k + 3 } else { k + 1 };
                if is(k, PUSHR, Some(0)) && is(add, CALC, Some(CALCS[calc::ADD as usize])) && u[add].val == 1 {
                    if scaled { one(Ins::new(Op::Push, min(u[k + 1].val), 0, u[k + 1].val as i64)); one(calc(&u[k + 2])?) }
                    if load > 0 { one(Ins::new(Op::PopR, 1, 0, 0)); one(Ins::new(Op::Load, 2, u[i + 1].sub, 0)); one(Ins::new(Op::PushR, 1, 0, 0)) }
                    one(calc(&u[add])?);
                    n = add + 1 - i;
                } else { one(Ins::new(Op::PopR, 1, 0, 0)) }
            }
            POPR | PUSHR => {
                let o = if op == POPR { Op::PopR } else { Op::PushR };
                one(if sub == 0 { Ins::new(o, 1, 0, 0) } else { Ins::new(o, 2, sub, 0) })
            }
            JUMP => one(Ins::new(Op::Jump, 6, 0, val as i64)),
            JUMP_IF => one(Ins::new(Op::JumpIf, 6, 0, val as i64)),
            CAST if sub == 0x88 => one(Ins { b: 8, ..Ins::new(Op::Cast, 2, 0, 0) }),
            _ => return Err(bad()),
        }
        i += n;
    }
    // positions in the new form
    let mut at: HashMap<u32, u32> = HashMap::new();
    let mut p = 0;
    for (o, i) in &mut v { at.entry(*o).or_insert(p); i.off = p; p += i.size as u32 }
    let mut starts = vec![];
    for f in funcs { starts.push(*at.get(&(f + 4)).ok_or("empty function")?); at.insert(f, *starts.last().unwrap()); }
    for (o, i) in &mut v {
        if matches!(i.op, Op::Jump | Op::JumpIf | Op::Call) { i.val = *at.get(&(i.val as u32)).ok_or_else(|| format!("{o:x}: jump into an instruction"))? as i64 }
    }
    let entry = *at.get(&(*entry as u32)).ok_or("the start is not a function")?;
    Ok(Code { ins: v.into_iter().map(|x| x.1).collect(), funcs: starts, entry })
}

const EXITED: u8 = 0x6f;
/// Is this code from the compiler for the PSP?
pub fn is_psp(b: &[u8]) -> bool { b.get(6..8) == Some(&[EXIT, EXITED + 1]) }

/// The bytes of a script. `odd`: leftovers that do not follow from the context, by the number of the instruction.
pub fn write(c: &Code, odd: &BTreeMap<u32, u8>, psp: bool) -> Vec<u8> {
    let s = |v: u8| v + psp as u8;
    let x = &c.ins;
    let funcs: HashSet<u32> = c.funcs.iter().copied().collect();
    let u = |op, sub, val: i64| Unit { at: 0, op, sub, val: val as i32 };
    let mut out = vec![u(CALL, 0, c.entry as i64), u(EXIT, s(EXITED), 0)];
    let mut at: HashMap<u32, usize> = HashMap::new();
    let mut strings = HashSet::new();
    let statement = |v: u8| if matches!(v, 0x8f | 0xbc) { s(v) } else { v };
    let calc = |i: &Ins| u(CALC, CALCS[i.a as usize], (i.b | i.c << 4) as i64 | ((i.a == calc::COPY) as i64) << 8);
    let reg = |i: usize, op| x.get(i).is_some_and(|x| x.op == op && x.size == 1);
    for i in 0..x.len() {
        let n = &x[i];
        if funcs.contains(&n.off) { at.insert(n.off, out.len()); out.extend([u(ENTER, s(0x82), 0), u(FRAME, s(0x82), 0)]); }
        else { at.insert(n.off, out.len()); }
        // a[i]
        let index = if n.op == Op::Push && x.get(i + 1).is_some_and(|x| is_calc(x, MUL_SIZE)) { i + 2 } else { i };
        let load = reg(index, Op::PopR) && x.get(index + 1).is_some_and(|x| x.op == Op::Load) && reg(index + 2, Op::PushR);
        let plain = x.get(index).is_some_and(|x| is_calc(x, INDEX));
        if index > i && (plain || load && x.get(index + 3).is_some_and(|x| is_calc(x, INDEX))) || index == i && plain && !(i >= 2 && is_calc(&x[i - 1], MUL_SIZE) && x[i - 2].op == Op::Push) && !(i >= 3 && reg(i - 1, Op::PushR) && x[i - 2].op == Op::Load && reg(i - 3, Op::PopR)) {
            out.push(u(POPR, 0, 0));
            if load { out.push(u(LOAD, x[index + 1].a, 0)) }
            out.push(u(PUSHR, 0, 0));
        }
        let scaled = i >= 2 && is_calc(&x[i - 1], MUL_SIZE) && x[i - 2].op == Op::Push;
        match n.op {
            // already written in front of the multiplication
            Op::PopR if n.size == 1 && scaled && x.get(i + 1).is_some_and(|x| x.op == Op::Load) && reg(i + 2, Op::PushR) && x.get(i + 3).is_some_and(|x| is_calc(x, INDEX)) => {}
            Op::Load if i >= 3 && reg(i - 1, Op::PopR) && is_calc(&x[i - 2], MUL_SIZE) && x[i - 3].op == Op::Push && reg(i + 1, Op::PushR) && x.get(i + 2).is_some_and(|x| is_calc(x, INDEX)) => {}
            Op::PushR if n.size == 1 && i >= 4 && x[i - 1].op == Op::Load && reg(i - 2, Op::PopR) && is_calc(&x[i - 3], MUL_SIZE) && x[i - 4].op == Op::Push && x.get(i + 1).is_some_and(|x| is_calc(x, INDEX)) => {}
            Op::Host => out.push(u(HOST, n.a, n.val)),
            Op::Call => out.push(u(CALL, n.a, n.val)),
            Op::Load => out.push(u(LOAD, n.a, 0)),
            Op::Lea => {
                let sub = if n.a == base::SECTION { 0xff } else if n.a != base::TEXT { s(0x81) } else if strings.insert(n.val) { 0 } else { 0xff };
                out.extend([u(PUSH, sub, n.val), u(BASE, if n.a & 15 == base::FRAME { 4 } else { 2 }, 0)]);
            }
            Op::Push => out.push(u(PUSH, constant(x, i), n.val)),
            Op::Sp if n.val as i8 as i64 == n.val => out.push(u(SP, n.val as u8, 0)),
            Op::Sp => out.push(u(SP_LONG, if n.val < 0 { s(0x8a) } else { 0xc4 }, n.val)),
            Op::Calc if is_calc(n, (calc::EQ, 1, 1)) && x.get(i + 1).is_some_and(|x| x.op == Op::JumpIf && x.a == 1) => out.push(u(CALC, CALCS[calc::EQ as usize + 1], 0x11)),
            Op::Calc => out.push(calc(n)),
            Op::Cast => out.push(u(CAST, n.b << 4 | n.b, 0)),
            Op::Ret => {
                let last = x.get(i + 1).is_none_or(|x| funcs.contains(&x.off));
                let s = if last { s(0x6e) } else { 0x82 };
                out.extend([u(LEAVE, s, 0), u(RET, s, 0)]);
            }
            Op::PopR => out.push(u(POPR, if n.a == 7 { 0 } else { n.a }, 0)),
            Op::PushR => out.push(u(PUSHR, if n.a == 7 { 0 } else { n.a }, 0)),
            Op::Jump => out.push(u(JUMP, statement(jump(x, i)), n.val)),
            Op::JumpIf if n.a == 1 && !(i > 0 && is_calc(&x[i - 1], (calc::EQ, 1, 1))) => out.extend([u(CALC, CALCS[calc::NOT as usize], 1), u(JUMP_IF, 0, n.val)]),
            Op::JumpIf => out.push(u(JUMP_IF, statement(jump_if(x, i)), n.val)),
        }
    }
    if psp { double(&mut out, &mut at) }
    let mut p = 0;
    for x in &mut out { x.at = p; p += size(x.op).unwrap() as u32 }
    let mut o = Vec::with_capacity(p as usize);
    for (k, x) in out.iter().enumerate() {
        let val = if matches!(x.op, CALL | JUMP | JUMP_IF) { at.get(&(x.val as u32)).map(|&i| out[i].at).unwrap_or(p) as i32 } else { x.val };
        o.extend([x.op, odd.get(&(k as u32)).copied().filter(|_| free(x.op)).unwrap_or(x.sub)]);
        match size(x.op).unwrap() { 6 => E.put(&mut o, val as u32 as u64, 4), 4 => E.put(&mut o, val as u64, 2), _ => {} }
    }
    o
}

/// Instructions the game does not read the second byte of.
fn free(op: u8) -> bool { matches!(op, PUSH | JUMP | JUMP_IF | SP_LONG | EXIT) }

/// Differences in the leftover bytes only; none if the code differs in anything else.
pub fn leftovers(original: &[u8], ours: &[u8]) -> Res<BTreeMap<u32, u8>> {
    let (a, b) = (units(original)?, units(ours)?);
    if let Some((a, b)) = a.iter().zip(&b).find(|(a, b)| (a.op, a.val) != (b.op, b.val) || a.sub != b.sub && !free(a.op)) { return Err(format!("{:x}: this code has an unknown form ({a:x?} {b:x?})", a.at)) }
    if a.len() != b.len() { return Err("code of an unknown form at the end".into()) }
    Ok(a.iter().zip(&b).enumerate().filter(|(_, (a, b))| a.sub != b.sub).map(|(i, (a, _))| (i as u32, a.sub)).collect())
}

/// Leftover byte of a constant: 0 if it is the operand of an operation, ff for an index.
fn constant(x: &[Ins], i: usize) -> u8 {
    let Some(n) = x.get(i + 1) else { return 0xc4 };
    match n.op {
        Op::Calc if is_calc(n, INDEX) => 0xff,
        Op::Calc if is_calc(n, (calc::EQ, 1, 1)) => 0xc4,
        Op::Calc => 0,
        Op::PushR if n.a == 2 => 0,
        Op::PopR if n.size == 1 && x.get(i + 2).is_some_and(|x| x.op == Op::Load) => 0xff,
        Op::Push if x.get(i + 2).is_some_and(|x| is_calc(x, MUL_SIZE)) => 0xff,
        _ => 0xc4,
    }
}

/// Leftover byte of a jump, which shows the statement it is for.
fn jump(x: &[Ins], i: usize) -> u8 {
    let is = |k: Option<usize>, op| k.and_then(|k| x.get(k)).is_some_and(|x| x.op == op);
    // condition of a `for`: out of the loop, or over the last part to the body
    if is(i.checked_sub(1), Op::JumpIf) && x[i - 1].a != 1 && x[i].val > x[i].off as i64 { return 0xbc }
    if x[i].val as u32 <= x[i].off {
        // the last part goes back to the condition, the body to the last part
        let body = x.get(i + 1).map(|x| x.off as i64);
        return if (1..i).any(|k| x[k].op == Op::Jump && Some(x[k].val) == body && x[k - 1].op == Op::JumpIf) { 0xc8 } else { 0 };
    }
    if i > 0 && x[i - 1].op == Op::PopR && x[i - 1].a == 7 { return 0 }
    // between the two values of `a ? b : c`
    if is(i.checked_sub(1), Op::Load) { 0x8f } else { 0xc4 }
}

fn jump_if(x: &[Ins], i: usize) -> u8 {
    if x[i].a == 1 { return 0xc5 }
    if x.get(i + 1).is_some_and(|x| x.op == Op::Jump) { return if x[i + 1].val > x[i].off as i64 { 0xbc } else { 0xc4 } }
    let to = x.partition_point(|n| (n.off as i64) < x[i].val);
    let choice = to > i + 2 && x[to - 1].op == Op::Jump && x[to - 1].val > x[i].val && !matches!(x[to - 2].op, Op::Sp | Op::Jump);
    match x.get(i.wrapping_sub(1)) {
        Some(n) if is_calc(n, (calc::NOT, 0, 0)) => 0,
        Some(n) if choice && n.op == Op::Load => 0x8f,
        _ => 0xc4,
    }
}
