//! The SCFOMBIN container: header, sections, function table and pointer map.

use crate::{isa, wide};
use std::collections::BTreeMap;

pub type Res<T> = Result<T, String>;
pub const MAGIC: &[u8; 8] = b"SCFOMBIN";
/// Compiler generations: 3.01 (Vesperia, a few Xillia menus) and 3.16 (Xillia, Xillia 2).
/// 2.01: Rebirth, a container of its own.
pub const V201: u32 = 20100;
/// 1.02: Destiny 2, strings and variables are in one section. `code` is kept in the form of 2.01, `text` and `data` are
/// both the whole section.
pub const V102: u32 = 1020;
pub const V301: u32 = 30100;
pub const V316: u32 = 31600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Endian(pub bool);

impl Endian {
    pub fn u16(self, b: &[u8], p: usize) -> u16 {
        let a = [b[p], b[p + 1]];
        if self.0 { u16::from_be_bytes(a) } else { u16::from_le_bytes(a) }
    }
    pub fn u32(self, b: &[u8], p: usize) -> u32 {
        let a = b[p..p + 4].try_into().unwrap();
        if self.0 { u32::from_be_bytes(a) } else { u32::from_le_bytes(a) }
    }
    pub fn u64(self, b: &[u8], p: usize) -> u64 {
        let a = b[p..p + 8].try_into().unwrap();
        if self.0 { u64::from_be_bytes(a) } else { u64::from_le_bytes(a) }
    }
    /// The low `n` bytes of `v` in this byte order.
    pub fn put(self, out: &mut Vec<u8>, v: u64, n: usize) {
        let le = v.to_le_bytes();
        if self.0 { out.extend(le[..n].iter().rev()) } else { out.extend(&le[..n]) }
    }
}

/// One node of the pointer map: `repeat` elements of `size` bytes at `offset`, of struct `list` (0 = plain pointer).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MapNode {
    pub offset: u32,
    pub list: u32,
    pub size: u32,
    pub members: u32,
    pub repeat: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FuncEntry {
    pub id: u16,
    /// Uninitialised compiler memory in the original files.
    pub junk: u16,
    pub offset: u32,
    /// Upper half of the offset field in little-endian files (also uninitialised, the game reads 16 bits).
    pub junk_hi: u16,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Script {
    pub version: u32,
    pub endian: Endian,
    /// 16, or 0 in scripts of the oldest compiler. 2.01: alignment of the data section.
    pub align: u16,
    pub code: Vec<u8>,
    pub text: Vec<u8>,
    pub data: Vec<u8>,
    pub entry: u32,
    pub funcs: Vec<FuncEntry>,
    pub map: Vec<MapNode>,
    /// Vesperia PC: the pointer map kept its big-endian numbers.
    pub map_big: bool,
    /// The PC build of the 3.16 compiler also stores the (empty) last section's position.
    pub em_offset: bool,
    /// Second map (all pointer variables, also uninitialised ones), written big-endian even in little-endian files.
    pub ext_map: Vec<MapNode>,
    /// Oldest compiler: pointer values count from the start of the data section, not from the start of the file.
    pub data_relative: bool,
    pub file_align: u32,
    /// Vesperia PC effect scripts: the original big-endian code, data and text follow the converted ones.
    pub be_copy: bool,
    /// Vesperia PC effect scripts: the unused table positions in the header point at the code.
    pub converted: bool,
    /// Vesperia PS3 effect scripts: the tables come before the code.
    pub tables_first: bool,
    /// Text a translation patch added behind the end of the file.
    pub tail: Vec<u8>,
    /// Only for the odd file whose size does not follow from its contents.
    pub file_size: Option<u32>,
    /// 1.02: what lies between the code and the data, and leftovers in the code (see `wide`).
    pub gap: Vec<u8>,
    pub leftover: BTreeMap<u32, u8>,
    /// 1.02: code of the compiler for the PSP.
    pub psp: bool,
}

impl FuncEntry {
    /// The field is 32 bits wide, but some little-endian files leave junk in its upper half.
    pub fn position(&self, s: &Script) -> u32 {
        let full = self.offset | (self.junk_hi as u32) << 16;
        if (full as usize) < s.code.len() { full } else { self.offset }
    }
}

fn up(v: usize, a: usize) -> usize {
    v.div_ceil(a) * a
}

pub fn is_scfom(b: &[u8]) -> bool {
    b.len() >= 0x80 && &b[..8] == MAGIC || b.len() >= 0x40 && (b[..4] == *b"SFM2") || b.len() >= 0x20 && b[..4] == *b"SFM_"
}

impl Script {
    /// Subtract this from a pointer value stored in the data section to get a file position.
    pub fn ptr_base(&self) -> u32 {
        if self.data_relative { 0x400u32.wrapping_sub(self.data_offset()) } else { 0x400 }
    }

    fn tables(&self) -> usize { self.funcs.len() * 8 + self.map.len() * 20 }

    pub fn code_offset(&self) -> usize { if self.version <= V201 { 0x40 + self.funcs.len() * 8 } else if self.tables_first { 0x80 + self.tables() } else { 0x80 } }

    pub fn data_offset(&self) -> u32 {
        if self.version <= V201 { return up(self.code_offset() + self.code.len(), self.align as usize) as u32 }
        // the big-endian originals of the converted scripts had their tables before the code
        let tables = if self.converted || self.tables_first { self.tables() } else { 0 };
        (up(0x80 + self.code.len() + tables, 16) - if self.converted { tables } else { 0 }) as u32
    }

    pub fn text_offset(&self) -> u32 {
        self.data_offset() + self.data.len() as u32
    }

    pub fn parse(b: &[u8]) -> Res<Script> {
        if !is_scfom(b) {
            return Err("not an SCFOM script".into());
        }
        if b[..4] == *b"SFM2" { return Script::parse_v2(b) }
        if b[..4] == *b"SFM_" { return Script::parse_v1(b) }
        let e = Endian(b[0x2c] == 1);
        let h = |p: usize| e.u32(b, p) as usize;
        let (codesize, textsize, datasize) = (h(0x10), h(0x14), h(0x18));
        let (codeoff, textoff, dataoff) = (h(0x1c), h(0x20), h(0x24));
        let (fsize, foff, pmsize, pmoff, pmbase, emsize, emoff) =
            (h(0x40), h(0x44), h(0x48), h(0x4c), h(0x50), h(0x54), h(0x58));
        let sec = |o: usize, n: usize, what: &str| -> Res<Vec<u8>> {
            b.get(o..o + n).map(|s| s.to_vec()).ok_or(format!("{what} section lies outside the file"))
        };
        let ft = sec(foff, fsize, "function table")?;
        let funcs = ft.chunks_exact(8).map(|r| {
            let (offset, junk_hi) = if e.0 { (e.u32(r, 4), 0) } else { (e.u16(r, 4) as u32, e.u16(r, 6)) };
            FuncEntry { id: e.u16(r, 0), junk: e.u16(r, 2), offset, junk_hi }
        }).collect();
        let nodes = |e: Endian, b: &[u8]| b.chunks_exact(20).map(|r| MapNode {
            offset: e.u32(r, 0), list: e.u32(r, 4), size: e.u32(r, 8), members: e.u32(r, 12), repeat: e.u32(r, 16),
        }).collect::<Vec<_>>();
        let pm = sec(pmoff, pmsize, "pointer map")?;
        // the number of variables shows the byte order
        let map_big = !e.0 && pm.len() >= 20 && e.u32(&pm, 12) as usize > pm.len();
        let map = nodes(Endian(e.0 || map_big), &pm);
        let ext_map = nodes(Endian(true), &sec(emoff, emsize, "extra map")?);
        let end = [textoff + textsize, foff + fsize, pmoff + pmsize, emoff + emsize].into_iter().max().unwrap_or(0);
        let used = up(end, 16);
        let extra = b.len() > end && b[end..].iter().any(|&x| x != 0);
        let be_copy = extra && b.len() >= used + codesize + textsize + datasize;
        let tail = if extra && !be_copy { b[end..].to_vec() } else { vec![] };
        let mut s = Script {
            version: e.u32(b, 8), endian: e, align: e.u16(b, 0x2e),
            code: sec(codeoff, codesize, "code")?, text: sec(textoff, textsize, "text")?,
            data: sec(dataoff, datasize, "data")?, entry: e.u32(b, 0x28),
            funcs, map, map_big, em_offset: emoff != 0, ext_map, data_relative: pmbase == 0x400,
            file_align: if b.len() == used { 16 } else { 128 }, be_copy,
            tail, tables_first: codeoff != 0x80,
            converted: codeoff == 0x80 && (fsize == 0 && foff == 0x80 || pmsize == 0 && pmoff == 0x80 + fsize), file_size: None, gap: vec![], leftover: BTreeMap::new(), psp: false,
        };
        if s.size() != b.len() { s.file_size = Some(b.len() as u32) }
        Ok(s)
    }

    pub fn size(&self) -> usize {
        if self.version <= V201 { return self.write().len() }
        let text_end = self.text_offset() as usize + self.text.len();
        let maps_end = text_end + if self.tables_first { 0 } else { self.tables() } + self.ext_map.len() * 20;
        match self.file_size {
            Some(n) => n as usize,
            None if self.be_copy => text_end + up(maps_end, 128) - 0x80,
            None => up(maps_end, self.file_align as usize),
        }
    }

    pub fn write(&self) -> Vec<u8> {
        if self.version == V102 { return self.write_v1() }
        if self.version == V201 { return self.write_v2() }
        let e = self.endian;
        let (doff, toff) = (self.data_offset() as usize, self.text_offset() as usize);
        let coff = self.code_offset();
        let foff = if self.tables_first { 0x80 } else { toff + self.text.len() };
        let pmoff = foff + self.funcs.len() * 8;
        let emoff = if self.tables_first { toff + self.text.len() } else { pmoff + self.map.len() * 20 };
        let maps_end = emoff + self.ext_map.len() * 20;
        let total = self.size();
        let mut o = Vec::with_capacity(total);
        o.extend(MAGIC);
        for v in [self.version as usize, total, self.code.len(), self.text.len(), self.data.len(), coff, toff, doff,
                  self.entry as usize] {
            e.put(&mut o, v as u64, 4);
        }
        o.extend([e.0 as u8, 0]);
        e.put(&mut o, self.align as u64, 2);
        o.resize(0x40, 0);
        let pmbase = if self.map.is_empty() { 0 } else { (self.data_offset().wrapping_add(self.ptr_base())) as usize };
        // empty tables keep the position they had in the original
        let foff = if self.converted && self.funcs.is_empty() { 0x80 } else { foff };
        let pmoff = if self.converted && self.map.is_empty() { 0x80 + self.funcs.len() * 8 } else { pmoff };
        for v in [self.funcs.len() * 8, foff, self.map.len() * 20, pmoff, pmbase, self.ext_map.len() * 20,
                  if self.em_offset { emoff } else { 0 }] {
            e.put(&mut o, v as u64, 4);
        }
        o.resize(0x80, 0);
        if self.tables_first { self.put_tables(&mut o) }
        o.extend(&self.code);
        o.resize(doff, 0);
        o.extend(&self.data);
        o.extend(&self.text);
        if !self.tables_first { self.put_tables(&mut o) }
        put_map(&mut o, Endian(true), &self.ext_map);
        o.extend(&self.tail);
        if self.be_copy {
            let code = isa::decode(&self.code, e, false).expect("code was built or decoded before");
            o.extend(isa::encode(&code, Endian(true)));
            o.resize(maps_end + doff - 0x80, 0);
            o.extend(&self.data);
            o.extend(&self.text);
        }
        o.resize(total, 0);
        o
    }

    fn parse_v2(b: &[u8]) -> Res<Script> {
        let e = Endian(false);
        let h = |p: usize| e.u32(b, p) as usize;
        if h(4) as u32 != V201 { return Err(format!("unknown SFM2 version {}", h(4))) }
        let sec = |o: usize, n: usize, what: &str| -> Res<Vec<u8>> {
            b.get(o..o + n).map(|s| s.to_vec()).ok_or(format!("{what} section lies outside the file"))
        };
        let (code, text, data) = (sec(h(0x18), h(0xc), "code")?, sec(h(0x1c), h(0x10), "text")?, sec(h(0x20), h(0x14), "data")?);
        let funcs = sec(h(0x2c), h(0x28), "function table")?.chunks_exact(8)
            .map(|r| FuncEntry { id: e.u16(r, 0), junk: e.u16(r, 2), offset: e.u32(r, 4), junk_hi: 0 }).collect();
        let mut s = Script {
            version: V201, endian: e, align: 4, code, text, data, entry: h(0x24) as u32, funcs, map: vec![], map_big: false, em_offset: false,
            ext_map: vec![], data_relative: false, file_align: 4, be_copy: false, converted: false, tables_first: true, tail: vec![], file_size: None, gap: vec![], leftover: BTreeMap::new(), psp: false,
        };
        // the largest alignment a variable asked for
        while s.align < 256 && s.write_v2() != b { s.align *= 2 }
        if s.align == 256 && s.write_v2() != b { s.align = 4 }
        Ok(s)
    }

    fn parse_v1(b: &[u8]) -> Res<Script> {
        let e = Endian(false);
        let h = |p: usize| e.u32(b, p) as usize;
        if h(4) as u32 != V102 { return Err(format!("unknown SFM_ version {}", h(4))) }
        let (n, size, coff, doff) = (h(0xc), h(0x10), h(0x14), h(0x18));
        if coff != 0x20 || coff + n > doff || doff + size != b.len() { return Err("a section lies outside the file".into()) }
        let psp = wide::is_psp(&b[coff..coff + n]);
        let code = wide::read(&b[coff..coff + n])?;
        let data = b[doff..].to_vec();
        let leftover = wide::leftovers(&b[coff..coff + n], &wide::write(&code, &BTreeMap::new(), psp))?;
        let mut gap = b[coff + n..doff].to_vec();
        let align = [256u16, 128, 64, 32, 16, 8, 4, 2].into_iter().find(|&a| up(coff + n, a as usize) == doff).ok_or("the data is at an unknown position")?;
        while gap.last() == Some(&0) { gap.pop(); }
        Ok(Script {
            version: V102, endian: e, align, code: isa::encode(&code.ins, e), text: data.clone(), data, entry: code.entry,
            funcs: code.funcs.iter().enumerate().map(|(i, &offset)| FuncEntry { id: i as u16, junk: 0, offset, junk_hi: 0 }).collect(),
            map: vec![], map_big: false, em_offset: false, ext_map: vec![], data_relative: false, file_align: 0, be_copy: false, converted: false,
            tables_first: false, tail: vec![], file_size: None, gap, leftover, psp,
        })
    }

    fn write_v1(&self) -> Vec<u8> {
        let e = self.endian;
        let code = wide::Code { ins: isa::decode(&self.code, e, true).expect("code was built or decoded before"), funcs: self.funcs.iter().map(|f| f.offset).collect(), entry: self.entry };
        let code = wide::write(&code, &self.leftover, self.psp);
        let doff = up(0x20 + code.len(), self.align as usize);
        let mut o = b"SFM_".to_vec();
        for v in [V102 as usize, doff + self.data.len(), code.len(), self.data.len(), 0x20, doff, 0] { e.put(&mut o, v as u64, 4) }
        o.extend(code);
        o.extend(&self.gap);
        o.resize(doff, 0);
        o.extend(&self.data);
        o
    }

    fn write_v2(&self) -> Vec<u8> {
        let e = self.endian;
        let coff = 0x40 + self.funcs.len() * 8;
        let doff = up(coff + self.code.len(), self.align as usize);
        let toff = doff + self.data.len();
        let total = up(if self.text.is_empty() { toff } else { toff + self.text.len() }, 4);
        let mut o = b"SFM2".to_vec();
        for v in [V201 as usize, total, self.code.len(), self.text.len(), self.data.len(), coff, if self.text.is_empty() { 0 } else { toff },
                  if self.data.is_empty() { 0 } else { doff }, self.entry as usize, self.funcs.len() * 8, 0x40, 0, 0, 0, 0] {
            e.put(&mut o, v as u64, 4);
        }
        for f in &self.funcs {
            e.put(&mut o, f.id as u64, 2);
            e.put(&mut o, f.junk as u64, 2);
            e.put(&mut o, f.offset as u64, 4);
        }
        o.extend(&self.code);
        o.resize(if self.data.is_empty() && self.text.is_empty() { total } else { doff }, 0);
        o.extend(&self.data);
        o.extend(&self.text);
        o.resize(total, 0);
        o
    }

    fn put_tables(&self, mut o: &mut Vec<u8>) {
        let e = self.endian;
        for f in &self.funcs {
            e.put(&mut o, f.id as u64, 2);
            e.put(&mut o, f.junk as u64, 2);
            if e.0 {
                e.put(&mut o, f.offset as u64, 4);
            } else {
                e.put(&mut o, f.offset as u64, 2);
                e.put(&mut o, f.junk_hi as u64, 2);
            }
        }
        put_map(&mut o, Endian(e.0 || self.map_big), &self.map);
    }
}

fn put_map(o: &mut Vec<u8>, e: Endian, map: &[MapNode]) {
    for m in map {
        for v in [m.offset, m.list, m.size, m.members, m.repeat] { e.put(o, v as u64, 4) }
    }
}
