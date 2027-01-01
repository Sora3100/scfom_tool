//! A whole script: container to C and back.

use crate::ast::*;
use crate::format::{Res, Script, V102, V201, V301};
use crate::infer::{Infer, Target};
use crate::isa::{Ins, Op, base};
use crate::lower::Dialect;
use crate::{low, tree};
use std::collections::{BTreeSet, HashMap, HashSet};

pub fn dialect(s: &Script, ins: &[Ins]) -> Dialect {
    let v2 = s.version <= V201;
    let v301 = s.version == V301 || v2;
    let old = v301 && !ins.iter().any(|x| x.op == Op::Calc && x.a & 0x80 != 0);
    Dialect { v301, old, v2, v1: s.version == V102, last_ret: !v2 && (old || v301 && !ins.windows(2).any(|w| w[0].op == Op::Ret && w[1].op == Op::Ret)) }
}

/// Function starts: entry, function table, code addresses.
pub fn starts(s: &Script, ins: &[Ins], old: bool) -> BTreeSet<u32> {
    let mut v: BTreeSet<u32> = s.funcs.iter().map(|f| f.position(s)).collect();
    v.insert(s.entry);
    // the code itself marks them
    if s.version == V102 { return v }
    if !ins.is_empty() { v.insert(0); }
    for i in ins { if i.op == Op::Lea && i.a & 15 == base::CODE || i.op == Op::Call && i.size > 2 { v.insert(i.val as u32); } }
    // functions nobody refers to: code after a return that nothing jumps to
    let labels: HashSet<u32> = ins.iter().filter(|x| matches!(x.op, Op::Jump | Op::JumpIf)).map(|x| x.val as u32).collect();
    let mut unsure = vec![];
    for w in ins.windows(2) {
        if s.version == V201 && w[0].op == Op::Ret && !v.contains(&w[1].off) { unsure.push(w[1].off) }
        if w[0].op == Op::Ret && !labels.contains(&w[1].off)
            // 3.01 never emits a return right after another one: that is an empty function
            && !(!old && w[1].op == Op::Ret) && !matches!(w[1], Ins { op: Op::Jump, .. } | Ins { op: Op::Sp, val: 1.., .. })
            && !(s.version == V201 && w[1].op == Op::Ret) { v.insert(w[1].off); }
    }
    // in 2.01 it may be code that follows a `return`: then it does not work as a function
    unsure.retain(|o| v.contains(o));
    if !unsure.is_empty() {
        let d = dialect(s, ins);
        let mut dec = low::Dec::new(ins, d);
        for o in unsure {
            let i = ins.partition_point(|x| x.off < o);
            let e = v.range(o + 1..).next().map(|&b| ins.partition_point(|x| x.off < b)).unwrap_or(ins.len());
            if dec.function(i, e).and_then(|f| tree::Conv::new(d).function(&f)).is_err() { v.remove(&o); }
        }
    }
    v
}

/// Names of files in packs are written as one string with a zero in it.
const PACK: &[u8] = b"\0$PACK\0";

/// The bytes strings are in.
#[derive(Clone, Copy)]
pub struct Text<'a> { pub bytes: &'a [u8], /// 1.02: control codes followed by a number, which contains zeros
    pub codes: bool }

/// The string literal at a position.
pub fn text_at(t: Text<'_>, o: usize) -> &[u8] {
    let (codes, t) = (t.codes, t.bytes.get(o..).unwrap_or(&[]));
    if codes {
        let mut n = 0;
        while n < t.len() && t[n] != 0 { n += match t[n] { 3 | 5 | 7 | 9 | 11 => 5, 0x80..0xa0 | 0xe0.. => 2, _ => 1 } }
        return &t[..n.min(t.len())];
    }
    let n = t.iter().position(|&c| c == 0).unwrap_or(t.len());
    &t[..if n > 0 && t[n..].starts_with(PACK) { n + PACK.len() - 1 } else { n }]
}

/// The functions of a script and what is known about their types.
pub struct Functions { pub funcs: Vec<(u32, Vec<tree::N>)>, pub inf: Infer }

impl Script { pub fn texts(&self) -> Text<'_> { Text { bytes: &self.text, codes: self.version == V102 } } }

impl Functions {
    pub fn new(_: &Script, ins: &[Ins], d: Dialect, starts: &BTreeSet<u32>) -> Res<Functions> {
        let at: Vec<u32> = starts.iter().copied().collect();
        let mut dec = low::Dec::new(ins, d);
        let mut funcs = vec![];
        for (k, &a) in at.iter().enumerate() {
            let i = ins.partition_point(|x| x.off < a);
            let e = at.get(k + 1).map(|&b| ins.partition_point(|x| x.off < b)).unwrap_or(ins.len());
            funcs.push((a, tree::Conv::new(d).function(&dec.function(i, e)?)?));
        }
        Ok(Functions { funcs, inf: Infer::new(d) })
    }

    /// Result types of functions and host functions.
    pub fn results(&mut self) -> (HashMap<u32, Ty>, HashMap<u32, Ty>) {
        let inf = &mut self.inf;
        let own = self.funcs.iter().map(|&(a, _)| (a, match inf.struct_result(false, a) { Some(t) => t, None => inf.ret_type(a) })).collect();
        let host = inf.host_ids().into_iter().map(|a| (a, match inf.struct_result(true, a) { Some(t) => t, None => inf.host_ret(a) })).collect();
        (own, host)
    }
}

/// What a pointer value in the data means.
pub fn target(s: &Script, p: u32) -> Option<Target> {
    if p == 0 { return None }
    let p = p.wrapping_sub(s.ptr_base());
    let (d, t, c) = (s.data_offset(), s.text_offset(), s.code_offset() as u32);
    if p >= t && p < t + s.text.len() as u32 { Some(Target::Text(p - t)) }
    else if p >= d && p < t { Some(Target::Data(p - d)) }
    else if p >= c && p < c + s.code.len() as u32 { Some(Target::Code(p - c)) }
    else { None }
}
