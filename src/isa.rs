//! Instruction encoding of the SCFOM virtual machine.

use crate::format::{Endian, Res};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Op { Host, Call, Jump, JumpIf, Ret, Load, Push, Lea, PushR, PopR, Sp, Calc, Cast }

use Op::*;
const OPS: [Op; 13] = [Host, Call, Jump, JumpIf, Ret, Load, Push, Lea, PushR, PopR, Sp, Calc, Cast];

/// Operand kinds of CALC / CAST / Load: 0-2 are values on the stack, the others are read from memory.
#[allow(dead_code)]
pub mod kind {
    pub const S: u8 = 0;
    pub const U: u8 = 1;
    pub const F: u8 = 2;
    pub const S1: u8 = 4;
    pub const U1: u8 = 5;
    pub const S2: u8 = 8;
    pub const U2: u8 = 9;
    pub const S4: u8 = 0xc;
    pub const U4: u8 = 0xd;
    pub const F4: u8 = 0xe;
    pub const S8: u8 = 0x10;
    pub const U8: u8 = 0x11;
    pub fn class(k: u8) -> u8 { k & 3 }
    pub fn size(k: u8) -> u32 {
        match k >> 2 { 1 => 1, 2 => 2, 3 => 4, _ => 8 }
    }
}

#[allow(dead_code)]
pub mod calc {
    pub const ADD: u8 = 0;
    pub const SUB: u8 = 1;
    pub const MUL: u8 = 2;
    pub const NEG: u8 = 12;
    pub const NOT: u8 = 14;
    pub const PREINC: u8 = 15;
    pub const POSTINC: u8 = 16;
    pub const EQ: u8 = 17;
    pub const GE: u8 = 19;
    pub const LE: u8 = 20;
    pub const AND: u8 = 5;
    pub const OR: u8 = 6;
    pub const SET: u8 = 23;
    pub const COPY: u8 = 24;
    pub const ADDSET: u8 = 25;
    pub const FILL: u8 = 37;
    /// 1.02: `&&` and `||` compute both sides.
    pub const BOTH: u8 = 38;
    pub const EITHER: u8 = 39;
    pub const NAMES: [&str; 40] = ["+", "-", "*", "/", "%", "&", "|", "^", ">>>", "<<<", ">>", "<<", "-", "~", "!", "++",
        "++", "==", "!=", ">=", "<=", ">", "<", "=", ":=", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", ">>>=",
        "<<<=", ">>=", "<<=", "fill", "&&", "||"];
}

/// Base of an address.
#[allow(dead_code)]
pub mod base {
    pub const CODE: u8 = 0;
    pub const DATA: u8 = 1;
    pub const TEXT: u8 = 2;
    /// 1.02: start of the section with strings and variables
    pub const SECTION: u8 = 3;
    pub const FRAME: u8 = 4;
    pub const ARGS: u8 = 8;
}

/// `a`, `b`, `c` are the bytes after the opcode, `val` the immediate (jump targets: offset in the code section).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ins { pub off: u32, pub size: u8, pub op: Op, pub a: u8, pub b: u8, pub c: u8, pub val: i64 }

impl Ins {
    pub fn new(op: Op, size: u8, a: u8, val: i64) -> Ins {
        Ins { off: 0, size, op, a, b: 0, c: 0, val }
    }
    /// (position, size) of the immediate.
    fn imm(&self) -> (usize, usize) {
        match self.op {
            Jump | JumpIf => (2, 4),
            Host | Call if self.size > 2 => (2, self.size as usize - 2),
            Push | Sp => (1, self.size as usize - 1),
            Lea => (2, self.size as usize - 2),
            _ => (0, 0),
        }
    }
    pub fn encode(&self, e: Endian, o: &mut Vec<u8>) {
        o.push(self.size << 4 | self.op as u8);
        match (self.op, self.size) {
            (Calc, 3) => return o.extend([self.a, self.b | self.c << 4]),
            (Cast, 2) => return o.push(self.b << 4 | self.a),
            _ => {}
        }
        let (_, n) = self.imm();
        if matches!(self.op, Jump | JumpIf | Lea | Host | Call) || n == 0 && self.size > 1 { o.push(self.a) }
        if n > 0 {
            e.put(o, self.val as u64, n);
        } else {
            if self.size > 2 { o.push(self.b) }
            if self.size > 3 { o.push(self.c) }
        }
    }
}

/// `v2`: the shorter forms of 2.01.
pub fn decode(code: &[u8], e: Endian, v2: bool) -> Res<Vec<Ins>> {
    let mut v = Vec::with_capacity(code.len() / 3);
    let mut p = 0;
    while p < code.len() {
        let (size, op) = (code[p] >> 4, OPS.get(code[p] as usize & 15).copied());
        let r = code.get(p..p + size as usize).unwrap_or(&[]);
        let bad = || format!("unknown instruction {:02x} at {p:#x}", code[p]);
        let op = op.ok_or_else(bad)?;
        let at = |i: usize| r.get(i).copied().unwrap_or(0);
        let mut i = Ins { off: p as u32, size, op, a: at(1), b: at(2), c: at(3), val: 0 };
        let ok = match op {
            Host => size == if v2 { 4 } else { 2 },
            Call => size == if v2 { 6 } else { 2 },
            Load => size == 2,
            Jump | JumpIf => size == 6,
            Ret => size == 1,
            Push | Sp => matches!(size, 2 | 3 | 5 | 9),
            Lea => matches!(size, 3 | 4 | 6),
            PushR | PopR => matches!(size, 1 | 2),
            Calc => size == if v2 { 3 } else { 4 },
            Cast => size == if v2 { 2 } else { 3 },
        };
        if !ok || r.is_empty() { return Err(bad()) }
        if v2 && op == Calc { (i.b, i.c) = (i.b & 15, i.b >> 4) }
        if v2 && op == Cast { (i.a, i.b) = (i.a & 15, i.a >> 4) }
        let (ip, n) = i.imm();
        i.val = match n {
            1 => r[ip] as i8 as i64,
            2 if op == Host => e.u16(r, ip) as i64,
            2 => e.u16(r, ip) as i16 as i64,
            4 => e.u32(r, ip) as i32 as i64,
            8 => e.u64(r, ip) as i64,
            _ => 0,
        };
        if n > 0 {
            if !matches!(op, Jump | JumpIf | Lea | Host | Call) { i.a = 0 }
            i.b = 0;
            i.c = 0;
        }
        p += size as usize;
        v.push(i);
    }
    Ok(v)
}

pub fn encode(ins: &[Ins], e: Endian) -> Vec<u8> {
    let mut o = vec![];
    ins.iter().for_each(|i| i.encode(e, &mut o));
    o
}

/// Size of an instruction with this address offset.
pub fn addr_size(v: i32) -> u8 { if v as i8 as i32 == v { 3 } else if v as i16 as i32 == v { 4 } else { 6 } }
