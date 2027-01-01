//! A whole script as one C text: which variables, structures, strings and tables a file has, and back.

pub use crate::pre::Source;
use crate::ast::*;
use crate::charset::Charset;
use crate::hosts::{Game, Hosts};
use crate::format::{Endian, FuncEntry, MapNode, Res, Script, V102, V201, V301, V316};
use crate::infer::{Infer, Target};
use crate::isa::{self, Ins, Op, base, calc};
use crate::lower::{Dialect, Lower, Outer};
use crate::script::Text;
use crate::parse::{Item, Parser};
use crate::print::Printer;
use crate::{codegen, script};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

/// Where a script runs: decides about byte order and the layout of the file.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Platform { Ps2, Psp, Ps3, Pc, VesperiaPc }

impl Platform {
    pub fn word(self) -> &'static str { match self { Platform::Ps2 => "ps2", Platform::Psp => "psp", Platform::Ps3 => "ps3", Platform::Pc => "pc", Platform::VesperiaPc => "vesperia_pc" } }
    pub fn read(w: &str) -> Option<Platform> { [Platform::Ps2, Platform::Psp, Platform::Ps3, Platform::Pc, Platform::VesperiaPc].into_iter().find(|p| p.word() == w) }
    /// The two older games are on these.
    fn older(self) -> bool { matches!(self, Platform::Ps2 | Platform::Psp) }
}

/// Facts about a file that are not part of the program.
#[derive(Clone, PartialEq, Debug)]
pub struct Props {
    pub version: u32,
    pub platform: Platform,
    pub game: Game,
    pub old: bool,
    pub last_ret: bool,
    pub sjis: bool,
    pub options: BTreeMap<&'static str, u32>,
    pub tail: Vec<u8>,
}

const OPTIONS: [&str; 12] = ["align", "extra_map", "extra_position", "data_relative", "both_orders", "converted", "file_align", "tables_first", "file_size", "junk", "junk_high", "own_texts"];

impl Props {
    /// What files of a kind look like, as far as it follows from the options before.
    fn usual(&self, o: &str) -> u32 {
        let vesperia = self.game == Game::Vesperia;
        match o {
            _ if self.version == V201 => (o == "align") as u32 * 4,
            _ if self.version == V102 => (o == "align") as u32 * 256,
            "align" if self.version == V316 => 16,
            "extra_position" => if vesperia { self.options["extra_map"] } else { (self.platform == Platform::Pc) as u32 },
            "data_relative" => vesperia as u32,
            // effect scripts keep a big-endian copy on the PC
            "converted" => self.options["both_orders"],
            "file_align" => if self.options["both_orders"] != 0 { 128 } else { 16 },
            _ => 0,
        }
    }
    fn settle(&mut self, given: &BTreeMap<&'static str, u32>) {
        for o in OPTIONS { let v = given.get(o).copied().unwrap_or_else(|| self.usual(o)); self.options.insert(o, v); }
    }
    pub fn new(version: u32, platform: Platform, game: Game) -> Props {
        Props { version, platform, game, old: false, last_ret: false, sjis: false, options: BTreeMap::new(), tail: vec![] }
    }
    pub fn dialect(&self) -> Dialect { Dialect { v301: self.version != V316, v2: self.version <= V201, v1: self.version == V102, old: self.old, last_ret: self.last_ret } }

    fn of(s: &Script, ins: &[Ins]) -> Res<Props> {
        let d = script::dialect(s, ins);
        let first = s.data.get(..4).map(|b| (Endian(true).u32(b, 0), Endian(false).u32(b, 0)));
        let platform = if s.psp { Platform::Psp } else if d.v2 { Platform::Ps2 } else if s.endian.0 { Platform::Ps3 } else if s.version == V301 && (s.data_relative || s.converted || s.be_copy || s.map_big || first.is_some_and(|(b, l)| b < l)) { Platform::VesperiaPc } else { Platform::Pc };
        let game = if d.v1 { Game::Destiny2 } else if d.v2 { Game::Rebirth } else if d.old { Game::Vesperia } else { Game::Xillia };
        let mut p = Props::new(s.version, platform, game);
        (p.old, p.last_ret) = (d.old, d.last_ret);
        p.sjis = d.v2 || s.version == V301 && std::str::from_utf8(&s.text).is_ok_and(|t| t.is_ascii()) || std::str::from_utf8(&s.text).is_err();
        p.tail = s.tail.clone();
        if d.v2 {
            p.settle(&BTreeMap::from([("align", s.align as u32), ("junk", s.funcs.first().map(|f| f.junk).unwrap_or(0) as u32)]));
            return Ok(p);
        }
        let junk = s.funcs.first().map(|f| (f.junk, f.junk_hi)).unwrap_or_default();
        for (k, v) in [("align", s.align as u32), ("extra_position", s.em_offset as u32), ("extra_map", !s.ext_map.is_empty() as u32), ("data_relative", s.data_relative as u32),
            ("file_align", s.file_align), ("both_orders", s.be_copy as u32), ("converted", s.converted as u32), ("tables_first", s.tables_first as u32), ("file_size", s.file_size.unwrap_or(0)),
            ("junk", junk.0 as u32), ("junk_high", if s.funcs.iter().any(|f| f.position(s) != f.offset | (f.junk_hi as u32) << 16) { junk.1 as u32 } else { 0 })] { p.options.insert(k, v); }
        // without pointers it does not matter what they are relative to
        if s.map.is_empty() { let v = p.usual("data_relative"); p.options.insert("data_relative", v); }
        let other = p.usual("file_align");
        if (Script { file_align: other, ..s.clone() }).size() == s.size() { p.options.insert("file_align", other); }
        Ok(p)
    }

    /// Changes to another platform: what is special about the original file does not count there.
    fn retarget(&mut self, p: Platform) -> Res<()> {
        if p == self.platform { return Ok(()) }
        if p.older() != self.platform.older() { bail!("scripts for the PS2 and PSP can only be converted from one of these to the other") }
        if p.older() { self.platform = p; return Ok(()) }
        let was = std::mem::replace(&mut self.platform, p);
        let old = std::mem::take(&mut self.options);
        let mut given = BTreeMap::from([("extra_map", old["extra_map"])]);
        // the tables of effect scripts are first on the PS3, their PC versions carry the original too
        let special = old["tables_first"] | old["both_orders"];
        if special != 0 { given.insert(if p == Platform::Ps3 { "tables_first" } else { "both_orders" }, 1); }
        given.insert("junk", if (was == Platform::Ps3) != (p == Platform::Ps3) { (old["junk"] as u16).swap_bytes() as u32 } else { old["junk"] });
        self.settle(&given);
        self.tail.clear();
        Ok(())
    }

    /// The two older games have codes of their own.
    fn charset(&self) -> Charset { Charset::of(self.game).unwrap_or(if self.sjis { Charset::Sjis } else { Charset::Utf8 }) }

    /// Byte order of the data section.
    fn data_endian(&self) -> Endian { Endian(!matches!(self.platform, Platform::Pc | Platform::Ps2 | Platform::Psp)) }

    fn print(&self, out: &mut Printer) {
        let version = if self.version == V102 { "1.02".into() } else { format!("{}.{:02}", self.version / 10000, self.version / 100 % 100) };
        out.line(&format!("#pragma scfom {version} {} {}{}{}{}", self.game.word(), self.platform.word(), if self.old && self.version > V201 { " old" } else { "" }, if self.last_ret && !self.old { " single_return" } else { "" }, if self.sjis && self.version > V201 { " sjis" } else { "" }));
        let v: Vec<_> = OPTIONS.iter().filter(|o| self.options[*o] != self.usual(o)).map(|o| { let v = self.options[o]; format!(" {o}={}", if v > 999 { format!("0x{v:x}") } else { v.to_string() }) }).collect();
        if !v.is_empty() { out.line(&format!("#pragma file{}", v.concat())) }
        if !self.tail.is_empty() { let l = format!("#pragma tail {}", out.quote(&self.tail)); out.line(&l) }
    }

    /// Reads the line `#pragma scfom …`.
    pub fn read(text: &str) -> Res<Props> {
        let Some(l) = text.lines().find_map(|l| l.trim_start_matches('\u{feff}').trim().strip_prefix("#pragma scfom")) else { bail!("the line \"#pragma scfom <version> <game> <platform>\" is missing") };
        let mut w = l.split_whitespace();
        let version = match w.next() { Some("1.02") => V102, Some("2.01") => V201, Some("3.01") => V301, Some("3.16") => V316, v => bail!("unknown SCFOM version {}", v.unwrap_or("(none)")) };
        let w1 = w.next().unwrap_or("(none)");
        let Some(game) = Game::read(w1) else { bail!("unknown game {w1}") };
        let w2 = w.next().unwrap_or("(none)");
        let Some(platform) = Platform::read(w2) else { bail!("unknown platform {w2}") };
        if (version == V201) != (game == Game::Rebirth) || (version == V102) != (game == Game::Destiny2) || (version <= V201) != platform.older() { bail!("version, game and platform do not fit together") }
        let mut p = Props::new(version, platform, game);
        if version <= V201 { (p.old, p.sjis) = (true, true) }
        for w in w { match w { "old" => { p.old = true; p.last_ret = true } "single_return" => p.last_ret = true, "sjis" => p.sjis = true, w => bail!("unknown word {w} in #pragma scfom") } }
        Ok(p)
    }

    fn option(given: &mut BTreeMap<&'static str, u32>, w: &str) -> Res<()> {
        let Some((k, v)) = w.split_once('=') else { bail!("name=value expected, found {w}") };
        let Some(k) = OPTIONS.iter().find(|o| **o == k) else { bail!("unknown file option {k}") };
        let v = match v.strip_prefix("0x") { Some(h) => u32::from_str_radix(h, 16), None => v.parse() };
        given.insert(k, v.map_err(|_| format!("number expected in {w}"))?);
        Ok(())
    }
}

// ---- pointer map

struct Member { off: u32, size: u32, count: u32, group: usize }
struct Group { size: u32, members: Vec<Member> }

/// Structures of a pointer map; the first one lists the variables.
fn groups(map: &[MapNode]) -> Res<Vec<Group>> {
    let mut at = HashMap::from([(0, 0)]);
    let (mut i, mut starts) = (0, vec![]);
    while i < map.len() {
        at.insert(i as u32, starts.len());
        starts.push(i);
        i += 1 + map[i].members as usize;
    }
    if i != map.len() { bail!("the pointer map is damaged") }
    starts.iter().map(|&i| Ok(Group { size: map[i].size, members: map[i + 1..=i + map[i].members as usize].iter().map(|m| {
        let Some(&group) = at.get(&m.list) else { bail!("the pointer map is damaged") };
        Ok(Member { off: m.offset, size: m.size, count: m.repeat, group })
    }).collect::<Res<_>>()? })).collect()
}

fn offsets(g: &[Group], k: usize, at: u32, out: &mut Vec<u32>) {
    for m in &g[k].members {
        for i in 0..m.count {
            let o = at + m.off + i * m.size;
            if m.group == 0 { out.push(o) } else { offsets(g, m.group, o, out) }
        }
    }
}

/// Element type and number of elements, arrays of arrays taken together.
fn flat(t: &Ty) -> (&Ty, u32) {
    let (mut t, mut n) = (t, 1);
    while let Ty::Array(e, k) = t { n *= k; t = e }
    (t, n)
}

fn has_pointer(types: &Types, t: &Ty) -> bool {
    match flat(t).0 { Ty::Ptr(_) => true, Ty::Struct(s) => types.structs[*s].fields.iter().any(|f| has_pointer(types, &f.ty)), _ => false }
}

/// The PC version of Vesperia has a second table: every word with an initial value, to swap its bytes.
fn has_word(types: &Types, t: &Ty) -> bool {
    match flat(t).0 { Ty::Struct(s) => types.structs[*s].fields.iter().any(|f| has_word(types, &f.ty)), t => t.scalar() && types.size(t) == 4 }
}

/// Members that hold an address in some variable: (structure, position).
fn linked(types: &Types, t: &Ty, off: u32, links: &std::collections::BTreeSet<u32>, out: &mut HashSet<(usize, u32)>) {
    let (Ty::Struct(s), n) = flat(t) else { return };
    let d = &types.structs[*s];
    for i in 0..n {
        for f in &d.fields {
            let o = off + i * d.size + f.off;
            if has_pointer(types, &f.ty) && links.range(o..o + types.size(&f.ty)).next().is_some() { out.insert((*s, f.off)); linked(types, &f.ty, o, links, out) }
        }
    }
}

/// `live`: the pointers to list, all words without it.
fn build_map(types: &Types, roots: &[(u32, Ty)], live: Option<&HashSet<(usize, u32)>>) -> Vec<MapNode> {
    if roots.is_empty() { return vec![] }
    let listed = |s: usize, f: &Field| match live { Some(l) => has_pointer(types, &f.ty) && l.contains(&(s, f.off)), None => has_word(types, &f.ty) };
    fn collect(types: &Types, t: &Ty, listed: &dyn Fn(usize, &Field) -> bool, used: &mut std::collections::BTreeSet<usize>) {
        if let Ty::Struct(s) = flat(t).0 && used.insert(*s) { for f in &types.structs[*s].fields { if listed(*s, f) { collect(types, &f.ty, listed, used) } } }
    }
    let mut used = Default::default();
    for r in roots { collect(types, &r.1, &listed, &mut used) }
    let members: Vec<(usize, Vec<(u32, &Ty)>)> = used.iter().map(|&s| (s, types.structs[s].fields.iter().filter(|f| listed(s, f)).map(|f| (f.off, &f.ty)).collect())).collect();
    let mut at = HashMap::new();
    let mut n = 1 + roots.len();
    for (s, m) in &members { at.insert(*s, n as u32); n += 1 + m.len() }
    let node = |off: u32, t: &Ty| {
        let (e, repeat) = flat(t);
        MapNode { offset: off, list: if let Ty::Struct(s) = e { at[s] } else { 0 }, size: types.size(e), members: 0, repeat }
    };
    let mut v = vec![MapNode { members: roots.len() as u32, repeat: 1, ..Default::default() }];
    v.extend(roots.iter().map(|(o, t)| node(*o, t)));
    for (s, m) in &members {
        v.push(MapNode { size: types.structs[*s].size, members: m.len() as u32, repeat: 1, ..Default::default() });
        v.extend(m.iter().map(|(o, t)| node(*o, t)));
    }
    v
}

/// Makes the types of the variables agree with the pointer map.
struct Conform<'a> { types: &'a mut Types, groups: &'a [Group], of: Vec<Option<usize>>, plain: HashMap<usize, usize>,
    /// The table lists all words. Values of each entry, those with an address: by group and position.
    all: Option<(HashMap<(usize, u32), Vec<u32>>, HashSet<(usize, u32)>, &'a [u8], Endian)> }

/// Where the values of a table's entries are.
fn instances(g: &[Group], k: usize, at: u32, out: &mut HashMap<(usize, u32), Vec<u32>>) {
    for m in &g[k].members { for i in 0..m.count { let o = at + m.off + i * m.size; if m.group == 0 { out.entry((k, m.off)).or_default().push(o) } else { instances(g, m.group, o, out) } } }
}

impl Conform<'_> {
    fn add(&mut self, d: StructDef) -> usize {
        let k = self.types.structs.len();
        self.types.structs.push(StructDef { name: format!("S{k}").into(), ..d });
        k
    }

    /// The same without what the table lists.
    fn strip(&mut self, t: &Ty) -> Ty {
        if !(if self.all.is_some() { has_word(self.types, t) } else { has_pointer(self.types, t) }) { return t.clone() }
        match t {
            t if self.all.is_some() && t.scalar() => Ty::Array(Ty::Int(1, false).into(), 4),
            Ty::Ptr(_) => INT,
            Ty::Array(e, n) => Ty::Array(self.strip(e).into(), *n),
            Ty::Struct(s) => {
                if let Some(&k) = self.plain.get(s) { return Ty::Struct(k) }
                let mut d = self.types.structs[*s].clone();
                for f in &mut d.fields { f.ty = self.strip(&f.ty) }
                let k = self.add(d);
                self.plain.insert(*s, k);
                Ty::Struct(k)
            }
            t => t.clone(),
        }
    }

    /// Type for `count` elements a pointer map entry describes.
    fn entry(&mut self, t: &Ty, m: &Member, group: usize, seen: bool) -> Ty {
        let (e, n) = flat(t);
        let key = (group, m.off);
        let one = if m.group == 0 && let Some((values, live, data, endian)) = self.all.as_ref().filter(|a| !a.1.contains(&key)) {
            let _ = live;
            let number = matches!(e, Ty::Int(4, _) | Ty::Float);
            if number && seen { e.clone() } else { match guess(values.get(&key).into_iter().flatten().map(|&o| &data[o as usize..][..4]), *endian) { Ty::Float => Ty::Float, _ if number || matches!(e, Ty::Ptr(_)) => e.clone(), _ => INT } }
        } else if m.group == 0 { if let Ty::Ptr(_) = e { e.clone() } else { Ty::Void.ptr() } } else { Ty::Struct(self.group(e, m.group)) };
        if n == m.count && *e == one { return t.clone() }
        if m.count == 1 { one } else { Ty::Array(one.into(), m.count) }
    }

    fn group(&mut self, t: &Ty, g: usize) -> usize {
        if let Some(s) = self.of[g] { return s }
        let groups = self.groups;
        let size = groups[g].size;
        let s = match t {
            Ty::Struct(s) if self.types.structs[*s].size == size => if self.of.contains(&Some(*s)) { let d = self.types.structs[*s].clone(); self.add(d) } else { *s },
            _ => self.add(StructDef { size, align: 4, ..Default::default() }),
        };
        self.of[g] = Some(s);
        let old = std::mem::take(&mut self.types.structs[s].fields);
        let mut fields: Vec<Field> = vec![];
        for m in &groups[g].members {
            let same = old.iter().find(|f| f.off == m.off && self.types.size(&f.ty) == m.size * m.count);
            let ty = self.entry(&same.map(|f| f.ty.clone()).unwrap_or(INT), m, g, same.is_some_and(|f| !f.name.starts_with('u')));
            fields.push(Field { name: same.map(|f| f.name.clone()).unwrap_or_else(|| format!("m{:x}", m.off).into()), ty, off: m.off });
        }
        for f in old {
            let end = f.off + self.types.size(&f.ty);
            if fields.iter().any(|m| m.off < end && f.off < m.off + self.types.size(&m.ty)) { continue }
            let ty = self.strip(&f.ty);
            fields.push(Field { ty, ..f });
        }
        fields.sort_by_key(|f| f.off);
        let known: HashSet<u32> = fields.iter().map(|f| f.off).collect();
        let mut d = self.types.filled(self.types.structs[s].name.clone(), fields, size);
        if self.all.is_some() { for f in &mut d.fields { if !known.contains(&f.off) { f.ty = Ty::Array(Ty::Int(1, false).into(), self.types.size(&f.ty)) } } }
        self.types.structs[s] = d;
        s
    }
}

// ---- file to text

/// 1.02: strings and variables share one section, in the order of the program. Strings of tables follow at the end.
#[derive(Default)]
struct Section<'a> {
    strings: BTreeMap<u32, &'a [u8]>,
    /// Strings no code uses, by what follows them.
    others: BTreeMap<u32, Vec<&'a [u8]>>,
    words: BTreeMap<u32, Target>,
    /// Where the strings of the tables so far are, if not at the end, and the first of them without a use there.
    tables: Vec<(u32, Vec<&'a [u8]>)>,
}

impl<'a> Section<'a> {
    fn new(s: &'a Script, ins: &[Ins]) -> Section<'a> {
        let mut r = Section::default();
        let refs = |b: u8| ins.iter().filter(move |i| i.op == Op::Lea && i.a & 15 == b).map(|i| i.val as u32);
        r.strings = refs(base::TEXT).map(|o| (o, script::text_at(s.texts(), o as usize))).collect();
        let marks: std::collections::BTreeSet<u32> = r.strings.keys().copied().chain(refs(base::DATA)).collect();
        let len = s.data.len() as u32;
        for (o, t) in r.strings.clone() {
            let (mut at, next) = (o + t.len() as u32 + 1, marks.range(o + 1..).next().copied().unwrap_or(len));
            // behind the last string of the code everything is text, empty strings too
            while at < next && (s.data[at as usize] != 0 || next == len && s.data[at as usize..].iter().any(|&b| b != 0)) {
                let t = script::text_at(s.texts(), at as usize);
                r.strings.insert(at, t);
                r.others.entry(next).or_default().push(t);
                at += t.len() as u32 + 1;
            }
        }
        let table: HashSet<u32> = r.strings.keys().copied().filter(|o| refs(base::TEXT).all(|x| x != *o)).collect();
        let mut at = 0;
        while at + 4 <= len {
            if let Some((o, t)) = r.strings.range(..at + 4).next_back() && o + t.len() as u32 >= at { at += 4; continue }
            let v = s.endian.u32(&s.data, at as usize);
            if table.contains(&v) { r.words.insert(at, Target::Text(v)); }
            at += 4;
        }
        r
    }
}

/// 1.02: words with the position of a string make a member a pointer; its other values are positions, too.
fn point(types: &mut Types, globals: &mut BTreeMap<u32, (Name, Ty)>, section: &Section, data: &[u8], e: Endian) -> BTreeMap<u32, Target> {
    /// Visits the leaves with a type of their own: position, structure and member.
    fn leaves(types: &Types, t: &Ty, off: u32, at: Option<(usize, usize)>, f: &mut dyn FnMut(u32, Option<(usize, usize)>, &Ty)) {
        match t {
            Ty::Array(x, n) => { let s = types.size(x); for i in 0..*n { leaves(types, x, off + i * s, at, f) } }
            Ty::Struct(k) => for (i, m) in types.structs[*k].fields.iter().enumerate() { leaves(types, &m.ty, off + m.off, Some((*k, i)), f) },
            t => f(off, at, t),
        }
    }
    fn pointers(t: &Ty) -> Ty { if let Ty::Array(x, n) = t { Ty::Array(pointers(x).into(), *n) } else { Ty::Int(1, true).ptr() } }
    let mut found = HashSet::new();
    for (o, (_, t)) in globals.iter() { leaves(types, t, *o, None, &mut |p, at, t| if section.words.contains_key(&p) && matches!(t, Ty::Int(4, _)) { found.insert(at.ok_or(*o)); }) }
    for x in found {
        match x {
            Ok((k, i)) => { let f = &mut types.structs[k].fields[i]; f.ty = pointers(&f.ty) }
            Err(o) => { let t = &mut globals.get_mut(&o).unwrap().1; *t = pointers(t) }
        }
    }
    let mut out = BTreeMap::new();
    for (o, (_, t)) in globals.iter() {
        leaves(types, t, *o, None, &mut |p, _, t| if let (Ty::Ptr(_), Some(b)) = (t, data.get(p as usize..p as usize + 4)) {
            let v = e.u32(b, 0);
            if section.strings.contains_key(&v) { out.insert(p, Target::Text(v)); }
            else if v > 0 && globals.range(..=v).next_back().is_some_and(|(g, (_, t))| v < g + types.size(t)) { out.insert(p, Target::Data(v)); }
        });
    }
    out
}

/// 1.02: a few functions free their variables in another order than that of the declarations.
fn release(ins: &[Ins], start: u32, end: u32, v: &[crate::tree::N], f: &Func) -> Option<String> {
    let sizes: Vec<i64> = v.iter().filter_map(|n| if let crate::tree::Ct::Decl { size, .. } = n.ct { Some(size as i64) } else { None }).collect();
    let names: Vec<&Name> = f.body.iter().filter_map(|s| if let Stmt::Decl(v) = s { Some(&v.name) } else { None }).collect();
    let code = &ins[ins.partition_point(|i| i.off < start)..ins.partition_point(|i| i.off < end)];
    let freed: Vec<i64> = code.get(code.len().checked_sub(sizes.len() + 1)?..code.len() - 1)?.iter().map(|i| if i.op == Op::Sp { i.val } else { 0 }).collect();
    if freed == sizes || names.len() != sizes.len() { return None }
    let mut left: Vec<usize> = (0..sizes.len()).collect();
    let order = freed.iter().map(|&n| Some(names[left.remove(left.iter().position(|&i| sizes[i] == n)?)].to_string())).collect::<Option<Vec<_>>>()?;
    Some(format!("#pragma release {}", order.join(" ")))
}

/// Texts in the initial values of a variable.
fn texts_of(i: &Init, out: &mut Vec<Rc<[u8]>>) {
    fn expr(e: &E, out: &mut Vec<Rc<[u8]>>) { match e { E::Str(s) => out.push(s.clone()), E::Bin(_, a, b) => { expr(a, out); expr(b, out) } E::Cast(_, a) | E::Addr(a) => expr(a, out), _ => {} } }
    match i {
        Init::Skip => {}
        Init::Expr(e) => expr(e, out),
        Init::List(v) => v.iter().for_each(|i| texts_of(i, out)),
        Init::Named(_, i) => texts_of(i, out),
    }
}

/// Strings of the file: position, bytes.
fn entries(t: Text<'_>) -> Vec<(u32, &[u8])> {
    let (mut v, mut o) = (vec![], 0);
    while o < t.bytes.len() { let s = script::text_at(t, o); v.push((o as u32, s)); o += s.len() + 1 }
    v
}

struct Data<'a> {
    types: &'a Types, data: &'a [u8], endian: Endian, pointers: &'a BTreeMap<u32, Target>, text: Text<'a>,
    globals: &'a BTreeMap<u32, (Name, Ty)>, funcs: &'a HashMap<u32, Name>,
    constants: &'a crate::hosts::Constants,
    /// Strings the file has several used copies of.
    copies: HashSet<&'a [u8]>,
    /// Addresses outside of the script's sections.
    unknown: HashSet<u32>,
}

impl Data<'_> {
    fn zero(&self, off: u32, size: u32) -> bool { self.data[off as usize..(off + size) as usize].iter().all(|&b| b == 0) }

    fn init(&self, t: &Ty, off: u32) -> Init {
        let list = |parts: Vec<(u32, &Ty)>| {
            let mut v: Vec<Init> = vec![];
            let used = parts.iter().rposition(|(o, t)| !self.zero(*o, self.types.size(t))).map(|p| p + 1).unwrap_or(0);
            for (o, t) in &parts[..used] { v.push(self.init(t, *o)) }
            Init::List(v)
        };
        match t {
            Ty::Array(e, n) if self.types.size(e) == 1 && let Some(s) = self.string(off, *n) => Init::Expr(E::Str(s)),
            Ty::Array(e, n) => { let s = self.types.size(e); list((0..*n).map(|i| (off + i * s, &**e)).collect()) }
            Ty::Struct(s) => {
                let d = &self.types.structs[*s];
                let mut l = list(d.fields.iter().map(|f| (off + f.off, &f.ty)).collect());
                if let Init::List(v) = &mut l { for (i, f) in v.iter_mut().zip(&d.fields) {
                    if let Init::Expr(e @ E::Int(..)) = i && let E::Int(n, false, false) = *e && let Some(c) = self.constants.of_field(&d.name, &f.name).and_then(|x| self.constants.spell(x, n)) {
                        *e = c.into_iter().map(|c| E::Name(c.into())).reduce(|a, b| E::Bin(calc::OR, a.into(), b.into())).unwrap();
                    }
                } }
                l
            }
            t => Init::Expr(self.scalar(t, off)),
        }
    }

    /// Text in an array of characters.
    fn string(&self, off: u32, n: u32) -> Option<Rc<[u8]>> {
        let b = &self.data[off as usize..(off + n) as usize];
        let e = b.iter().position(|&c| c == 0)?;
        (e > 0 && b[..e].iter().all(|&c| c >= 32 && c != 127) && b[e..].iter().all(|&c| c == 0)).then(|| b[..e].into())
    }

    fn scalar(&self, t: &Ty, off: u32) -> E {
        let (b, e) = (&self.data[off as usize..], self.endian);
        if let Some(t) = self.pointers.get(&off) { return self.pointer(*t) }
        if self.unknown.contains(&off) { return E::Cast(Ty::Void.ptr(), E::Int(e.u32(b, 0) as i32 as i64, false, false).into()) }
        match t {
            Ty::Int(1, s) => E::Int(if *s { b[0] as i8 as i64 } else { b[0] as i64 }, false, false),
            Ty::Int(2, s) => { let v = e.u16(b, 0); E::Int(if *s { v as i16 as i64 } else { v as i64 }, false, false) }
            Ty::Int(8, s) => E::Int(e.u64(b, 0) as i64, !s, true),
            Ty::Float => E::Float(e.u32(b, 0)),
            t => E::Int(e.u32(b, 0) as i32 as i64, *t == UINT, false),
        }
    }

    fn pointer(&self, t: Target) -> E {
        match t {
            Target::Code(c) => match self.funcs.get(&c) { Some(n) => E::Name(n.clone()), None => E::Int(c as i64, false, false) },
            Target::Text(o) => {
                let start = if self.text.codes { o as usize } else { self.text.bytes[..o as usize].iter().rposition(|&c| c == 0).map(|p| p + 1).unwrap_or(0) };
                let b = script::text_at(self.text, start);
                let s = E::Str(b.into());
                let s = if self.copies.contains(b) { E::Call(E::Name("resource".into()).into(), vec![s]) } else { s };
                if start == o as usize { s } else { E::Bin(calc::ADD, s.into(), E::Int(o as i64 - start as i64, false, false).into()) }
            }
            Target::Data(d) => {
                let (&start, (n, t)) = self.globals.range(..=d).next_back().expect("a variable starts at 0");
                self.address(E::Name(n.clone()), t, d - start)
            }
        }
    }

    fn address(&self, name: E, t: &Ty, delta: u32) -> E {
        let (mut e, mut t, mut d) = (name.clone(), t.clone(), delta);
        if d == 0 { return if let Ty::Array(..) = t { e } else { E::Addr(e.into()) } }
        while d > 0 {
            match &t {
                Ty::Array(x, n) if d < self.types.size(x) * n => {
                    let s = self.types.size(x);
                    e = E::Index(e.into(), E::Int((d / s) as i64, false, false).into());
                    d %= s;
                    t = (**x).clone();
                }
                Ty::Struct(s) if let Some(f) = self.types.structs[*s].fields.iter().find(|f| f.off <= d && d < f.off + self.types.size(&f.ty)) => {
                    e = E::Member(e.into(), f.name.clone());
                    d -= f.off;
                    t = f.ty.clone();
                }
                _ => return E::Bin(calc::ADD, E::Cast(Ty::Int(1, false).ptr(), E::Addr(name.into()).into()).into(), E::Int(delta as i64, false, false).into()),
            }
        }
        E::Addr(e.into())
    }
}

/// Settles the variables of the data section: every byte belongs to one.
/// Type of words no code reads, by their values.
fn guess<'a>(words: impl Iterator<Item = &'a [u8]>, e: Endian) -> Ty {
    let (mut float, mut short, mut any) = (true, true, false);
    for b in words {
        let v = e.u32(b, 0);
        if v == 0 { continue }
        any = true;
        let f = f32::from_bits(v).abs();
        float &= (1e-4..1e7).contains(&f);
        let (h, l) = ((v >> 16) as i16, v as i16);
        short &= h > 0 && h < 0x3000 && l >= 0 && (h & 0xff != 0 || l & 0xff != 0);
    }
    if any && float { Ty::Float } else if any && short { Ty::Int(2, true) } else { INT }
}

/// `n` words of type `t`.
fn words(t: Ty, n: u32) -> Ty {
    let n = if t == Ty::Int(2, true) { n * 2 } else { n };
    if n == 1 { t } else { Ty::Array(t.into(), n) }
}

/// Finds types for members no code reads, from all their initial values.
fn guess_members(types: &mut Types, globals: &BTreeMap<u32, (Name, Ty)>, data: &[u8], e: Endian) {
    fn collect(types: &Types, t: &Ty, off: u32, end: u32, out: &mut HashMap<(usize, usize), Vec<u32>>) {
        match t {
            Ty::Array(i, n) if matches!(flat(i).0, Ty::Struct(_)) => { let s = types.size(i); for k in 0..*n { collect(types, i, off + k * s, end, out) } }
            Ty::Struct(k) => for (i, f) in types.structs[*k].fields.iter().enumerate() {
                if f.name.starts_with('u') && *flat(&f.ty).0 == INT { if f.off + off + types.size(&f.ty) <= end { out.entry((*k, i)).or_default().push(off + f.off) } }
                else { collect(types, &f.ty, off + f.off, end, out) }
            },
            _ => {}
        }
    }
    let mut at = HashMap::new();
    for (o, (_, t)) in globals { collect(types, t, *o, data.len() as u32, &mut at) }
    for ((k, i), v) in at {
        let n = types.size(&types.structs[k].fields[i].ty) / 4;
        let t = guess(v.iter().flat_map(|&o| (0..n).map(move |w| &data[(o + w * 4) as usize..][..4])), e);
        let wide = types.structs[k].fields.iter().enumerate().any(|(j, f)| j != i && types.align(&f.ty) >= 4);
        if t == Ty::Float || t != INT && wide { types.structs[k].fields[i].ty = words(t, n) }
    }
}

fn variables<'a>(inf: &mut Infer, s: &'a Script, map: &[Group], extra: bool, pointers: &BTreeMap<u32, Target>, endian: Endian, section: &mut Section<'a>) -> (BTreeMap<u32, (Name, Ty)>, Vec<usize>, BTreeMap<u32, u32>) {
    let len = s.data.len() as u32;
    let places = inf.global_starts();
    let stated: HashMap<u32, u32> = places.iter().filter_map(|&(o, n)| Some((o, inf.stated(n)?))).collect();
    let mut unseen = HashSet::new();
    if s.version > V201 { unseen.extend(places.iter().filter(|p| inf.unseen(p.1)).map(|p| p.0)) } else {
        for (i, &(o, n)) in places.iter().enumerate() {
            let next = places.get(i + 1).map(|p| p.0).unwrap_or(len.max(o));
            inf.fill(n, section.strings.range(o..next).next().map(|p| *p.0).unwrap_or(next) - o);
            if inf.unseen(n) { unseen.insert(o); }
        }
    }
    let mut starts: BTreeMap<u32, (Ty, Option<&Member>)> = places.iter().map(|&(o, n)| (o, (inf.ty(n), None))).collect();
    let roots = map.first().map(|g| &g.members[..]).unwrap_or(&[]);
    for r in roots {
        for o in starts.range(r.off + 1..(r.off + r.size * r.count).max(r.off + 1)).map(|x| *x.0).collect::<Vec<_>>() { starts.remove(&o); }
        let t = starts.get(&r.off).map(|x| x.0.clone()).unwrap_or(INT);
        starts.insert(r.off, (t, Some(r)));
    }
    for (o, t) in &section.strings { starts.insert(*o, (Ty::Array(Ty::Int(1, true).into(), t.len() as u32 + 1), None)); }
    if len > 0 { starts.entry(0).or_insert((INT, None)); }
    let mut c = Conform { types: &mut inf.structs, groups: map, of: vec![None; map.len()], plain: HashMap::new(), all: extra.then(|| {
        let mut v = HashMap::new();
        instances(map, 0, 0, &mut v);
        let live = v.iter().filter(|x| x.1.iter().any(|o| pointers.contains_key(o))).map(|x| *x.0).collect();
        (v, live, &s.data[..], endian)
    }) };
    // the map's structures first: others must not contain pointers where they have a value
    for (o, (t, m)) in starts.iter_mut() { if let Some(m) = m { *t = c.entry(t, m, 0, places.iter().any(|p| p.0 == *o) && !unseen.contains(o)) } }
    let mut out: BTreeMap<u32, (Name, Ty)> = BTreeMap::new();
    let plain = |o: u32, n: u32| words(if pointers.range(o..o + n * 4).next().is_some() { INT } else { guess(s.data[o as usize..(o + n * 4) as usize].chunks(4), endian) }, n);
    let mut end = 0;
    let all: Vec<_> = starts.into_iter().collect();
    for (i, (o, (mut t, m))) in all.iter().cloned().enumerate() {
        let next = all.get(i + 1).map(|x| x.0).unwrap_or(len.max(o));
        let mut put = |o: u32, t: Ty, types: &Types, end: &mut u32| {
            if end.next_multiple_of(types.align(&t)) < o {
                // unused bytes between variables
                out.insert(*end, (format!("g_{end:x}").into(), Ty::Array(Ty::Int(1, false).into(), o - *end)));
            }
            *end = o + types.size(&t);
            out.insert(o, (format!("g_{o:x}").into(), t));
        };
        if o >= len { put(o, if matches!(t, Ty::Void | Ty::Func(_) | Ty::Host(_)) { INT } else { t }, c.types, &mut end); continue }
        let room = next - o;
        let zero = s.data[o as usize..next as usize].iter().all(|&b| b == 0);
        if m.is_none() {
            if section.strings.contains_key(&o) {
                put(o, t, c.types, &mut end);
                if end < next { let (at, n) = (end, next - end); put(at, if at.is_multiple_of(4) && n.is_multiple_of(4) { plain(at, n / 4) } else { Ty::Array(Ty::Int(1, false).into(), n) }, c.types, &mut end) }
                continue;
            }
            if !zero && !extra { t = c.strip(&t) }
            if matches!(t, Ty::Void | Ty::Func(_) | Ty::Host(_)) { t = if room.is_multiple_of(4) && o.is_multiple_of(4) { plain(o, room / 4) } else { INT } }
            if unseen.contains(&o) && !zero && room.is_multiple_of(4) && o.is_multiple_of(4) { t = plain(o, room / 4) }
            let e = match &t { Ty::Array(e, _) => (**e).clone(), t => t.clone() };
            let size = c.types.size(&e);
            if o % c.types.align(&e) != 0 || size > room {
                t = if room.is_multiple_of(4) && o.is_multiple_of(4) { plain(o, room / 4) } else if room == 1 { Ty::Int(1, false) } else { Ty::Array(Ty::Int(1, false).into(), room) };
            } else if let Ty::Array(..) = t { t = Ty::Array(e.into(), stated.get(&o).filter(|&n| *n <= room && n.is_multiple_of(size)).unwrap_or(&room) / size) }
        }
        let used = o + c.types.size(&t);
        put(o, t, c.types, &mut end);
        if used < next {
            let left = &s.data[used as usize..next as usize];
            let align = all.get(i + 1).map(|x| c.types.align(&x.1.0)).unwrap_or(1);
            if left.iter().any(|&b| b != 0) || used.next_multiple_of(align) != next {
                let n = next - used;
                let t = if used.is_multiple_of(4) && n.is_multiple_of(4) { plain(used, n / 4) } else { Ty::Array(Ty::Int(1, false).into(), n) };
                put(used, t, c.types, &mut end);
            }
        }
    }
    let of = c.of.into_iter().flatten().collect();
    let mut aligned = BTreeMap::new();
    for o in section.strings.keys() { out.remove(o); }
    if s.version == V102 {
        // strings no code uses, behind a variable
        for (o, n) in out.iter().filter(|x| places.iter().all(|p| p.0 != *x.0)).map(|(o, t)| (*o, inf.structs.size(&t.1))).collect::<Vec<_>>() {
            let all = &s.data[o as usize..(o + n) as usize];
            // without the space in front of an aligned variable
            let end = o + all.iter().rposition(|&b| b != 0).map(|k| k as u32 + 2).unwrap_or(0);
            if end == o || end > o + n { continue }
            let mut v = vec![];
            let mut at = o;
            while at < end { let t = script::text_at(s.texts(), at as usize); v.push((at, t)); at += t.len() as u32 + 1; }
            if at != end || v.iter().any(|t| t.1.is_empty()) { continue }
            // used by the tables in front of them, the last one first
            let mut order = vec![];
            let mut words = vec![];
            let texts: HashMap<u32, usize> = v.iter().enumerate().map(|(i, t)| (t.0, i)).collect();
            for (g, (_, t)) in out.range(section.tables.last().map(|t| t.0).unwrap_or(0)..o).rev().filter(|x| places.iter().any(|p| p.0 == *x.0)) {
                for w in (g.next_multiple_of(4)..(g + inf.structs.size(t)).min(o).saturating_sub(3)).step_by(4) {
                    if let Some(&k) = texts.get(&s.endian.u32(&s.data, w as usize)) { words.push((w, Target::Text(v[k].0))); if !order.contains(&k) { order.push(k) } }
                }
            }
            if let Some(n) = (0..v.len()).find(|&n| order.iter().copied().filter(|&k| k >= n).eq(n..v.len())) {
                section.words.extend(words);
                section.tables.push((o, v[..n].iter().map(|t| t.1).collect()));
                section.strings.extend(v);
            } else if end == o + n { section.others.entry(o + n).or_default().splice(0..0, v.iter().map(|t| t.1)); } else { continue }
            let (_, t) = out.remove(&o).unwrap();
            if end < o + n { out.insert(end, (format!("g_{end:x}").into(), Ty::Array(Ty::Int(1, false).into(), o + n - end))); }
            drop(t);
        }
        let all: Vec<(u32, u32)> = out.iter().map(|(o, t)| (*o, inf.structs.size(&t.1))).collect();
        for w in all.windows(2) {
            let ((a, n), (b, _)) = (w[0], w[1]);
            if places.iter().any(|p| p.0 == a) || a + n != b || s.data[a as usize..b as usize].iter().any(|&x| x != 0) { continue }
            if let Some(k) = (4..16).map(|k| 1u32 << k).find(|&k| a.next_multiple_of(k) == b) { out.remove(&a); aligned.insert(b, k); }
        }
    }
    if !extra { guess_members(&mut inf.structs, &out, &s.data, endian) }
    (out, of, aligned)
}

/// Name in a message like `Error: <name> ...`.
fn spoken_name(t: &[u8]) -> Option<&str> {
    let t = std::str::from_utf8(t).ok()?;
    let (n, _) = ["Error: <", "Warn: <", "Msg: <"].iter().find_map(|p| t.strip_prefix(p))?.split_once('>')?;
    (n.starts_with(|c: char| c.is_ascii_alphabetic()) && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some(n)
}

/// `xillia`: for scripts of Xillia or Xillia 2 on the PS3, which look alike, whether it is the first.
pub fn decompile(s: &Script, xillia: Option<bool>) -> Res<String> {
    let ins = isa::decode(&s.code, s.endian, s.version <= V201)?;
    let mut props = Props::of(s, &ins)?;
    let extra = !s.ext_map.is_empty();
    let map = groups(if extra { &s.ext_map } else { &s.map })?;
    let mut v = vec![];
    let mut section = if s.version == V102 { Section::new(s, &ins) } else { Section::default() };
    let mut pointers: BTreeMap<u32, Target> = if s.version == V102 { section.words.clone() } else {
        let m = groups(&s.map)?;
        if !m.is_empty() { offsets(&m, 0, 0, &mut v) }
        v.iter().filter_map(|&o| Some((o, script::target(s, props.data_endian().u32(s.data.get(o as usize..o as usize + 4)?, 0))?))).collect()
    };
    let mut list: Vec<(u32, Target)> = pointers.iter().map(|(a, b)| (*a, *b)).collect();
    list.sort_by_key(|x| x.0);

    // names
    let mut at = script::starts(s, &ins, props.old);
    at.extend(pointers.values().filter_map(|t| if let Target::Code(c) = t { Some(*c) } else { None }));
    let ids: HashMap<u32, (u16, u16)> = s.funcs.iter().map(|f| (f.position(s), (f.id, f.junk))).collect();
    let mut hosts = Hosts::new(props.game);
    let mut names: HashMap<u32, Name> = at.iter().map(|&a| (a, if a == s.entry { "main".into() } else { format!("f_{a:x}").into() })).collect();
    let mut st = script::Functions::new(s, &ins, props.dialect(), &at)?;
    let first = props.platform == Platform::Pc || xillia == Some(true);
    let (header, returned, taken) = crate::hosts::known(props.game, first, &hosts);
    if !header.is_empty() {
        let mut p = Parser::new(crate::parse::lex(header, Charset::Sjis)?, Types::default(), Charset::Sjis, true)?;
        p.module()?;
        // a structure only another game has is none here
        let place = |n: &str| p.types.structs.iter().position(|s| &*s.name == n);
        let find = |n: &str| place(n).unwrap();
        let (returned, taken): (Vec<_>, Vec<_>) = (returned.iter().map(|&(h, n)| (h, find(n))).collect(), taken.iter().filter_map(|&(h, c, k, n)| Some((h, c, k, if n == crate::hosts::TEXT { crate::infer::TEXT } else { place(n)? }))).collect());
        if props.game == Game::Xillia {
            // a menu has one function for all of its events, other scripts one for interrupts
            let menu = ids.values().any(|i| i.0 == crate::hosts::MENU_HANDLER);
            st.inf.events = if menu { crate::hosts::MENU_EVENTS } else { crate::hosts::EVENTS }.iter().map(|&(k, n)| (k, find(n))).collect();
            st.inf.handlers = ids.iter().filter(|i| i.1.0 == if menu { crate::hosts::MENU_HANDLER } else { 0xffff }).map(|i| (*i.0, if menu { 0 } else { 1 })).collect();
            st.inf.commands = crate::hosts::COMMANDS.iter().filter_map(|&(n, kind, data, kinds)| {
                let t = taken.iter().find(|t| p.types.structs.get(t.3).is_some_and(|s| *s.name == *n))?;
                Some(crate::infer::Command { host: t.0, shape: t.3, kind, data, kinds: kinds.iter().map(|&(k, n)| (k, find(n))).collect() })
            }).collect();
            st.inf.event_data = menu.then(|| find("SEventData"));
            st.inf.either = !menu && !first && xillia.is_none();
            if !menu && !first && xillia.is_some() { let k = st.inf.events[&crate::hosts::BATTLE2]; st.inf.events.insert(2, k); }
            if first { st.inf.buffers = (crate::hosts::BUFFERS.0, crate::hosts::BUFFERS.1.iter().map(|n| find(n)).collect()) }
        }
        st.inf.known(p.types, &returned, &taken);
    }
    st.inf.run(&st.funcs, s.data.len() as u32, &list);
    // the third function of the normal list takes a number
    let effect = props.game == Game::Rebirth && st.inf.addressed.contains(&3) && st.inf.host_ids().iter().all(|h| (1..=6).contains(h) || *h == 1024);
    if effect { hosts = Hosts::effects() }
    let host = &|k: u32| hosts.name(k);
    let (mut globals, shaped, aligned) = variables(&mut st.inf, s, &map, extra, &pointers, props.data_endian(), &mut section);
    if s.version == V102 { pointers = point(&mut st.inf.structs, &mut globals, &section, &s.data, s.endian); }
    // functions tell their names in messages
    let mut spoken: BTreeMap<&str, HashSet<u32>> = BTreeMap::new();
    for i in ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::TEXT) {
        if let Some(n) = spoken_name(script::text_at(s.texts(), i.val as usize)) { spoken.entry(n).or_default().insert(*at.range(..=i.off).next_back().unwrap()); }
    }
    let mut named = HashSet::new();
    let taken: HashSet<Name> = hosts.all().map(|h| h.1.clone()).collect();
    for (n, f) in spoken {
        if let [k] = f.into_iter().collect::<Vec<_>>()[..] && k != s.entry && !taken.contains(n) && named.insert(k) { names.insert(k, n.into()); }
    }
    let spoken_names = names.clone();
    let (rets, mut host_rets) = st.results();
    // only in the normal list
    if effect { host_rets.remove(&1024); }
    let mut declared = vec![];
    for (&k, t) in &mut host_rets {
        match hosts.ty(k) { Some(h) if *t == Ty::Void || t == h => { *t = h.clone(); if effect { declared.push((k, t.clone())) } } _ => declared.push((k, t.clone())) }
    }
    // 2.01: every use has a string of its own, in the order of the code
    let cut = |a: usize, b: usize| Text { bytes: &s.text[a..b], ..s.texts() };
    let mut gaps = crate::build::Gaps::new();
    let mut end = 0;
    if s.version == V201 {
        for i in ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::TEXT) {
            if i.val < end as i64 { bail!("strings are not in the order of the code") }
            let v: Vec<Rc<[u8]>> = entries(cut(end, i.val as usize)).into_iter().map(|e| e.1.into()).collect();
            if !v.is_empty() { gaps.insert(i.val as u32, v); }
            end = i.val as usize + script::text_at(s.texts(), i.val as usize).len() + 1;
        }
    }
    if s.version == V102 { for (o, v) in &section.others { if section.strings.contains_key(o) { gaps.insert(*o, v.iter().map(|&t| t.into()).collect()); } } }
    let mut funcs = vec![];
    for (k, f) in &st.funcs {
        funcs.push((*k, crate::build::Build::new(&mut st.inf, props.dialect(), s.texts(), &names, &globals, host, &rets, &host_rets, &gaps).function(*k, f).map_err(|e| format!("{}: {e}", names[k]))?));
    }
    let mut types = st.inf.structs.clone();
    crate::names::give(crate::names::Program {
        funcs: &mut funcs, names: &mut names, globals: &mut globals, types: &mut types, hosts: &hosts, game: props.game, constants: crate::hosts::Constants::of(props.game, first),
        fixed: named.iter().map(|k| (*k, crate::names::Known { name: spoken_names[k].clone(), params: vec![] })).collect(),
        exports: ids.iter().map(|(k, i)| (*k, i.0)).collect(), entry: s.entry, interrupts: matches!(props.game, Game::Xillia | Game::Vesperia), loose: props.version == V201,
    });

    // some compilers share the strings the code uses, others give every use one of its own
    let start = |o: u32| s.text.get(..o as usize).and_then(|t| t.iter().rposition(|&c| c == 0)).map(|p| p as u32 + 1).unwrap_or(0);
    let spoken: Vec<(u32, u32)> = ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::TEXT).map(|i| (i.off, start(i.val as u32))).collect();
    let own = props.version > V201 && {
        let data: HashSet<u32> = list.iter().filter_map(|(_, t)| if let Target::Text(o) = t { Some(start(*o)) } else { None }).collect();
        let code: HashSet<u32> = spoken.iter().map(|x| x.1).collect();
        let mut count: HashMap<&[u8], usize> = HashMap::new();
        for o in data.iter().chain(&code) { *count.entry(script::text_at(s.texts(), *o as usize)).or_default() += 1 }
        code.len() == spoken.len() && code.is_disjoint(&data) && code.iter().any(|o| count[script::text_at(s.texts(), *o as usize)] > 1)
    };
    props.options.insert("own_texts", own as u32);

    let mut p = Printer::new(&types);
    (p.charset, p.v2) = (props.charset(), props.version == V201);
    props.print(&mut p);
    declared.sort_by_key(|h| h.0);
    if !declared.is_empty() { p.line("") }
    for (id, t) in &declared { let l = format!("host {} = {id};", p.typed(t, &format!("{}()", host(*id)))); p.line(&l) }

    // the text of variables and functions, the strings in it
    let mut copies: HashMap<&[u8], std::collections::BTreeSet<u32>> = HashMap::new();
    for (_, t) in &list { if let Target::Text(o) = t { copies.entry(script::text_at(s.texts(), *o as usize)).or_default().insert(*o); } }
    copies.retain(|_, v| v.len() > 1);
    let unknown = v.iter().copied().filter(|o| !pointers.contains_key(o) && s.data.get(*o as usize..*o as usize + 4).is_some_and(|b| b != [0; 4])).collect();
    let data = Data { constants: crate::hosts::Constants::of(props.game, first), unknown, copies: copies.keys().copied().collect(), types: &types, data: &s.data, endian: props.data_endian(), pointers: &pointers, text: s.texts(), globals: &globals, funcs: &names };
    let mut vars = vec![];
    let mut inits = vec![];
    for (&o, (n, t)) in &globals {
        let z = types.size(t);
        let init = if o as usize >= s.data.len() || (o + z) as usize > s.data.len() || data.zero(o, z) { None } else { Some(data.init(t, o)) };
        if let (V102, Some(i)) = (s.version, &init) { let mut v = vec![]; texts_of(i, &mut v); inits.splice(0..0, v); }
        vars.push(p.apart(|p| p.global(&Var { ty: Some(t.clone()), name: n.clone(), init, register: false })));
    }
    // addresses were given their size before the compiler removed unused functions
    let mut sizes: HashMap<u32, u8> = HashMap::new();
    for i in ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::CODE && i.val as u32 <= i.off) { sizes.insert(i.val as u32, i.size); }
    let mut skipped = 0;
    let code: Vec<String> = funcs.iter().map(|(k, f)| p.apart(|p| {
        if let Some(&n) = sizes.get(k) && isa::addr_size((k + skipped) as i32) < n {
            let more = if n == 4 { 0x80 } else { 0x8000 } - k - skipped;
            skipped += more;
            p.line(&format!("#pragma unused_code {more}"));
        }
        if s.version != V102 && let Some((id, junk)) = ids.get(k) { p.out.push_str(&if *junk as u32 != props.options["junk"] && props.version == V201 { format!("export({id}, {junk}) ") } else { format!("export({id}) ") }) }
        if s.version == V102 {
            let n = funcs.iter().position(|x| x.0 == *k).unwrap();
            if let Some(l) = release(&ins, *k, funcs.get(n + 1).map(|x| x.0).unwrap_or(u32::MAX), &st.funcs[n].1, f) { p.line(&l) }
        }
        p.function(f)
    })).collect();

    // structures of the pointer map come in its order
    let words: HashSet<&str> = vars.iter().chain(&code).flat_map(|t| t.split(|c: char| !c.is_alphanumeric() && c != '_')).collect();
    // of the long ones only what the script uses
    let mut shown = types.clone();
    for d in shown.structs.iter_mut().filter(|d| crate::hosts::LONG.contains(&&*d.name)) {
        let (mut fields, mut end) = (vec![], 0);
        for f in &d.fields {
            if !words.contains(&*f.name) { continue }
            crate::infer::pad(&mut fields, &mut end, f.off, 1);
            end = f.off + types.size(&f.ty);
            fields.push(f.clone());
        }
        crate::infer::pad(&mut fields, &mut end, d.size, 1);
        for f in &mut fields { if f.name.starts_with('u') && !d.fields.iter().any(|x| x.name == f.name) { f.name = format!("unknown_{:x}", f.off).into() } }
        if fields.iter().map(|f| types.align(&f.ty)).max() == Some(d.align) { d.fields = fields }
    }
    let mut used_structs = HashSet::new();
    for t in declared.iter().map(|d| &d.1).chain(globals.values().map(|g| &g.1)) { mark(&shown, t, &mut used_structs) }
    for (i, d) in shown.structs.iter().enumerate() { if words.contains(&*d.name) { mark(&shown, &Ty::Struct(i), &mut used_structs) } }
    let constants = crate::hosts::Constants::of(props.game, first);
    let mut enums: BTreeMap<&str, Vec<(i64, &str)>> = BTreeMap::new();
    for (e, v, n) in words.iter().filter_map(|w| constants.origin(w)) { enums.entry(e).or_default().push((v, n)); }
    for (e, mut v) in enums {
        v.sort();
        p.line("");
        p.line(&format!("enum {e} {{"));
        for (v, n) in v { p.line(&format!("\t{n} = {},", if v > 100_000 { format!("0x{v:x}") } else { v.to_string() })) }
        p.line("};");
    }
    let mut order = shaped.clone();
    order.extend((0..types.structs.len()).filter(|i| used_structs.contains(i) && !shaped.contains(i)));
    let mut printed = HashSet::new();
    for i in order { if printed.insert(&shown.structs[i].name) { p.line(""); p.structure(&shown.structs[i]) } }

    let roots: Vec<u32> = map.first().map(|g| g.members.iter().map(|m| m.off).collect()).unwrap_or_default();
    // without the line: all with a value or an address, as they come
    let usual = roots.is_sorted() && (!extra || roots.iter().copied().eq(globals.iter().filter(|(o, (_, t))| { let z = types.size(t); (**o + z) as usize <= s.data.len() && !data.zero(**o, z) }).map(|x| *x.0)));
    if !usual {
        let l = format!("#pragma pointers {}", roots.iter().map(|o| globals[o].0.to_string()).collect::<Vec<_>>().join(" "));
        p.line("");
        p.line(&l);
    }

    if s.version == V102 {
        // a variable comes in front of the first function that uses it or a later string
        let at: Vec<u32> = funcs.iter().map(|f| f.0).collect();
        let of = |o: u32| at.partition_point(|&a| a <= o) - 1;
        let places: Vec<u32> = globals.keys().copied().collect();
        let mut before = vec![at.len(); places.len()];
        for i in ins.iter().filter(|i| i.op == Op::Lea) {
            let k = of(i.off);
            match i.a & 15 {
                base::DATA => { let n = places.partition_point(|&p| p <= i.val as u32); for b in &mut before[..n] { *b = k.min(*b) } }
                _ => {}
            }
        }
        let mut first = vec![];
        for i in ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::TEXT) { let k = of(i.off); if first.last().is_none_or(|x: &(usize, i64)| i.val > x.1) { first.push((k, i.val)) } }
        for (n, &p) in places.iter().enumerate() { if let Some(x) = first.iter().find(|x| x.1 > p as i64) { before[n] = before[n].min(x.0) } }
        for n in (1..before.len()).rev() { before[n - 1] = before[n - 1].min(before[n]) }
        let mut v = 0;
        for k in 0..=at.len() {
            let from = v;
            while v < vars.len() && before[v] == k {
                if v == from { p.line("") }
                if let Some(t) = section.others.get(&places[v]) { let l = format!("#string {}", t.iter().map(|t| p.quote(t)).collect::<Vec<_>>().join(" ")); p.line(&l) }
                if let Some(a) = aligned.get(&places[v]) { p.line(&format!("#pragma align {a}")) }
                p.out.push_str(&vars[v]);
                if let Some((_, first)) = section.tables.iter().find(|t| t.0 > places[v] && places.get(v + 1).is_none_or(|&n| n > t.0)) {
                    if !first.is_empty() { let l = format!("#string {}", first.iter().map(|t| p.quote(t)).collect::<Vec<_>>().join(" ")); p.line(&l) }
                    p.line("#pragma strings");
                }
                v += 1;
            }
            if let Some(t) = code.get(k) { p.next(t); }
        }
        // texts of the tables, as far as they are not in the order of the variables
        let last: Vec<&[u8]> = section.others.get(&(s.data.len() as u32)).cloned().unwrap_or_default();
        let known: HashSet<&[u8]> = ins.iter().filter(|i| i.op == Op::Lea && i.a & 15 == base::TEXT).map(|i| section.strings[&(i.val as u32)])
            .chain(section.words.values().filter_map(|t| if let Target::Text(o) = t { Some(*o) } else { None }).filter(|o| section.tables.last().is_some_and(|t| o < places.iter().find(|p| **p > t.0).unwrap_or(&(s.data.len() as u32)))).map(|o| section.strings[&o])).collect();
        let fits = |n: usize| {
            let mut seen: HashSet<&[u8]> = known.iter().chain(&last[..n]).copied().collect();
            inits.iter().filter(|t| seen.insert(t)).map(|t| &**t).eq(last[n..].iter().copied())
        };
        let n = (0..last.len()).find(|&n| fits(n)).unwrap_or(last.len());
        if n > 0 { p.line("") }
        for t in &last[..n] { let l = format!("#string {}", p.quote(t)); p.line(&l) }
        if !s.gap.is_empty() { let l = format!("#pragma gap {}", p.quote(&s.gap)); p.line(""); p.line(&l) }
        if !s.leftover.is_empty() { p.line(&format!("#pragma leftover{}", s.leftover.iter().map(|(k, v)| format!(" {k}={v:x}")).collect::<String>())) }
        return Ok(p.out);
    }

    if s.version == V201 {
        for t in &vars { p.out.push_str(t) }
        for t in &code { p.next(t); }
        for e in entries(cut(end, s.text.len())) { let l = format!("#resource {}", p.quote(e.1)); p.line(&l) }
        return Ok(p.out);
    }

    // strings appear in the order of the text: this places the variables between the functions
    let all = entries(s.texts());
    let index: HashMap<u32, usize> = all.iter().enumerate().map(|(i, e)| (e.0, i)).collect();
    let mut used: HashMap<&[u8], usize> = HashMap::new();
    for o in ins.iter().filter(|i| !own && i.op == Op::Lea && i.a & 15 == base::TEXT).map(|i| i.val as u32).chain(pointers.values().filter_map(|t| if let Target::Text(o) = t { Some(*o) } else { None })) {
        let start = s.text.get(..o as usize).and_then(|t| t.iter().rposition(|&c| c == 0)).map(|p| p as u32 + 1).unwrap_or(0);
        if let Some(&i) = index.get(&start) { let e = used.entry(all[i].1).or_insert(i); *e = i.min(*e) }
    }
    let mut vs = vec![vec![]; vars.len()];
    let places: Vec<u32> = globals.keys().copied().collect();
    for (at, t) in &list {
        if let Target::Text(o) = t {
            let start = s.text[..*o as usize].iter().rposition(|&c| c == 0).map(|p| p as u32 + 1).unwrap_or(0);
            let v: &mut Vec<usize> = &mut vs[places.partition_point(|p| p <= at) - 1];
            if !v.contains(&index[&start]) { v.push(index[&start]) }
        }
    }
    let mut cs = vec![];
    for (k, t) in code.iter().enumerate() {
        let mut v = vec![];
        if own {
            let to = funcs.get(k + 1).map(|f| f.0).unwrap_or(u32::MAX);
            let mut left: Vec<u32> = spoken.iter().filter(|x| (funcs[k].0..to).contains(&x.0)).map(|x| x.1).collect();
            for b in crate::parse::literals(&crate::parse::lex(t, props.charset())?) {
                if let Some(i) = left.iter().position(|o| script::text_at(s.texts(), *o as usize) == &*b) { v.push(index[&left.remove(i)]) }
            }
            cs.push(v);
            continue;
        }
        for b in crate::parse::literals(&crate::parse::lex(t, props.charset())?) { if let Some(&i) = used.get(&*b) && !v.contains(&i) { v.push(i) } }
        cs.push(v);
    }
    // copies of strings show the order the variables were declared in, when it is not the one in the data
    if own || !copies.is_empty() {
        let with: Vec<usize> = (0..vs.len()).filter(|&i| !vs[i].is_empty()).collect();
        let mut sorted = with.clone();
        sorted.sort_by_key(|&i| vs[i].iter().max());
        if sorted != with {
            let l = format!("#pragma layout {}", globals.values().map(|g| g.0.to_string()).collect::<Vec<_>>().join(" "));
            p.line(&l);
            let (ov, os) = (vars.clone(), vs.clone());
            for (&to, &from) in with.iter().zip(&sorted) { vars[to] = ov[from].clone(); vs[to] = os[from].clone() }
        }
    }
    let mut pos = 0;
    let mut known: HashSet<usize> = HashSet::new();
    let (mut v, mut c) = (0, 0);
    p.line("");
    while v < vars.len() || c < code.len() {
        let first = |x: &[usize], known: &HashSet<usize>| x.iter().filter(|i| !known.contains(i)).min().copied();
        let var = v < vars.len() && match first(&vs[v], &known) {
            None => true,
            Some(a) => cs[c..].iter().find_map(|x| first(x, &known)).is_none_or(|b| a < b),
        };
        let (text, list) = if var { v += 1; (&vars[v - 1], &vs[v - 1]) } else if c < code.len() { c += 1; (&code[c - 1], &cs[c - 1]) } else { v += 1; (&vars[v - 1], &vs[v - 1]) };
        let new: Vec<usize> = list.iter().copied().filter(|i| !known.contains(i)).collect();
        if let (Some(&lo), Some(&hi)) = (new.iter().min(), new.iter().max()) {
            let word = |i: usize| if used.get(all[i].1) == Some(&i) { "string" } else { "resource" };
            let to = if new.iter().copied().eq(lo..=hi) { lo } else { hi + 1 };
            for i in pos..to { let l = format!("#{} {}", word(i), p.quote(all[i].1)); p.line(&l); known.insert(i); }
            known.extend(new);
            pos = pos.max(hi + 1);
        }
        if var { p.out.push_str(text) } else { p.next(text) }
        if !var && c == code.len() || var && c > 0 && c < code.len() { p.line("") }
    }
    for e in &all[pos.min(all.len())..] { let l = format!("#resource {}", p.quote(e.1)); p.line(&l) }
    Ok(p.out)
}

fn mark(types: &Types, t: &Ty, out: &mut HashSet<usize>) {
    match t {
        Ty::Struct(s) => if out.insert(*s) { for f in &types.structs[*s].fields { mark(types, &f.ty, out) } },
        Ty::Array(t, _) | Ty::Ptr(t) | Ty::Func(t) | Ty::Host(t) => mark(types, t, out),
        _ => {}
    }
}

// ---- text to file

/// Strings: every literal once, in the order of the text.
#[derive(Default)]
struct Pool { text: Vec<u8>, at: HashMap<Rc<[u8]>, u32>, /// 2.01: every use has a string of its own.
    every: bool, /// `own_texts`: every use in the code has one; those of the function being compiled that are not used yet.
    ahead: HashMap<Rc<[u8]>, std::collections::VecDeque<u32>> }
impl Pool {
    fn append(&mut self, s: &[u8]) -> u32 { let o = self.text.len() as u32; self.text.extend(s); self.text.push(0); o }
    fn get(&mut self, s: &Rc<[u8]>) -> u32 {
        // the last one stays: a literal can be asked for again
        if let Some(q) = self.ahead.get_mut(s) { return if q.len() > 1 { q.pop_front().unwrap() } else { q[0] } }
        if self.every { return self.append(s) }
        if let Some(&o) = self.at.get(s) { return o }
        let o = self.append(s);
        self.at.insert(s.clone(), o);
        o
    }
}

/// Marks the address of a function that comes later.
const LATER: u32 = 0x4000_0000;

/// `at`: positions of the functions so far, and how much unused code the compiler had removed before them.
struct Linker<'a> { pool: &'a mut Pool, at: &'a [(u32, u32)] }
impl Outer for Linker<'_> {
    fn string(&mut self, s: &Rc<[u8]>) -> u32 { self.pool.get(s) }
    fn unused(&mut self, s: &[u8]) { if self.pool.every { self.pool.append(s); } else { self.pool.get(&s.into()); } }
    fn function(&mut self, k: u32) -> (i32, u8) {
        match self.at.get(k as usize) { Some(&(a, skipped)) => (a as i32, isa::addr_size((a + skipped) as i32)), None => ((LATER | k) as i32, 6) }
    }
}

#[derive(Clone, Copy)]
enum C { Num(i64), Real(f32), Data(u32), Code(u32), Text(u32) }

struct Consts<'a> { types: &'a Types, syms: &'a Syms, pool: &'a mut Pool }

impl Consts<'_> {
    fn place(&mut self, e: &E) -> Res<(u32, Ty)> {
        match e {
            E::Name(n) => match self.syms.get(n) { Some(Sym::Global(o, t)) => Ok((*o, t.clone())), Some(_) => bail!("{n} is not a variable"), None => bail!("{n} is not defined") },
            E::Member(a, n) => {
                let (o, t) = self.place(a)?;
                let Some(f) = self.types.field(&t, n) else { bail!("there is no member {n}") };
                Ok((o + f.off, f.ty.clone()))
            }
            E::Index(a, i) => {
                let (C::Data(o), Ty::Ptr(t)) = self.value(a)? else { bail!("not an array") };
                let (C::Num(i), _) = self.value(i)? else { bail!("the index must be a constant number") };
                Ok(((o as i64 + i * self.types.size(&t) as i64) as u32, (*t).clone()))
            }
            E::Deref(a) => { let (C::Data(o), Ty::Ptr(t)) = self.value(a)? else { bail!("not the address of a variable") }; Ok((o, (*t).clone())) }
            _ => bail!("the initial value of a global variable must be constant"),
        }
    }

    fn value(&mut self, e: &E) -> Res<(C, Ty)> {
        Ok(match e {
            E::Int(v, u, l) => (C::Num(*v), Ty::Int(if *l { 8 } else { 4 }, !u)),
            E::Float(b) => (C::Real(f32::from_bits(*b)), Ty::Float),
            E::Str(s) => (C::Text(self.pool.get(s)), Ty::Int(1, true).ptr()),
            E::Call(f, v) if matches!((&**f, &v[..]), (E::Name(n), [E::Str(_)]) if &**n == "resource") => (C::Text(self.pool.append(if let E::Str(s) = &v[0] { s } else { unreachable!() })), Ty::Int(1, true).ptr()),
            E::Name(n) if let Some(Sym::Func(k, t)) = self.syms.get(n) => (C::Code(*k), Ty::Func(t.clone().into()).ptr()),
            E::Name(n) if let Some(Sym::Host(k, _)) = self.syms.get(n) => (C::Num(*k as i64), INT),
            E::Name(_) | E::Index(..) | E::Member(..) | E::Deref(_) => match self.place(e)? { (o, Ty::Array(t, _)) => (C::Data(o), Ty::Ptr(t)), _ => bail!("the initial value of a global variable must be constant") },
            E::Addr(a) => {
                if let E::Name(n) = &**a && let Some(Sym::Func(..)) = self.syms.get(n) { return self.value(a) }
                let (o, t) = self.place(a)?;
                (C::Data(o), t.ptr())
            }
            E::Cast(t, a) => { let v = self.value(a)?.0; (match (v, t) { (C::Num(v), Ty::Float) => C::Real(v as f32), (C::Real(v), Ty::Int(..)) => C::Num(v as i64), (v, _) => v }, t.clone()) }
            E::Un(op, a) => match self.value(a)? {
                (C::Num(v), t) => (C::Num(match *op { calc::NEG => v.wrapping_neg(), calc::NOT => (v == 0) as i64, _ => !v }), t),
                (C::Real(v), t) if *op == calc::NEG => (C::Real(-v), t),
                _ => bail!("not a constant number"),
            },
            E::Bin(op, a, b) => {
                let ((a, t), (b, u)) = (self.value(a)?, self.value(b)?);
                let step = if let Ty::Ptr(t) = &t { self.types.size(t) as i64 } else { 1 };
                let sum = |o: u32, n: i64| (o as i64 + if *op == 0 { n } else { -n } * step) as u32;
                match (a, b) {
                    (C::Data(o), C::Num(n)) if *op < 2 => (C::Data(sum(o, n)), t),
                    (C::Text(o), C::Num(n)) if *op < 2 => (C::Text(sum(o, n)), t),
                    (C::Num(a), C::Num(b)) => {
                        let v = match *op { 0 => a.wrapping_add(b), 1 => a.wrapping_sub(b), 2 => a.wrapping_mul(b), 3 | 4 if b == 0 => bail!("division by zero"), 3 => a / b, 4 => a % b, 5 => a & b, 6 => a | b, 7 => a ^ b,
                            10 => a >> (b & 63), 11 => a << (b & 63), _ => bail!("this operation cannot be used in the initial value of a global variable") };
                        (C::Num(if matches!(t, Ty::Int(8, _)) || matches!(u, Ty::Int(8, _)) { v } else { v as i32 as i64 }), t)
                    }
                    (C::Real(_), _) | (_, C::Real(_)) => {
                        let r = |c| match c { C::Num(v) => Ok(v as f32), C::Real(v) => Ok(v), _ => Err("not a constant number".to_string()) };
                        let (a, b) = (r(a)?, r(b)?);
                        (C::Real(match *op { 0 => a + b, 1 => a - b, 2 => a * b, 3 => a / b, _ => bail!("this operation cannot be used with float") }), Ty::Float)
                    }
                    _ => bail!("the initial value of a global variable must be constant"),
                }
            }
            _ => bail!("the initial value of a global variable must be constant"),
        })
    }
}

struct Image { data: Vec<u8>, endian: Endian, links: Vec<(u32, C)> }

impl Image {
    fn put(&mut self, off: u32, v: u64, n: usize) {
        let mut b = vec![];
        self.endian.put(&mut b, v, n);
        self.data[off as usize..off as usize + n].copy_from_slice(&b);
    }

    /// 1.02: the initial values of several variables: number, declaration, line.
    fn values(&mut self, v: Vec<(usize, &Var, u32)>, offs: &[(u32, Ty)], types: &Types, syms: &Syms, pool: &mut Pool) -> Res<()> {
        // the last one first
        for (g, v, l) in v.into_iter().rev() {
            if let Some(i) = &v.init { self.init(&mut Consts { types, syms, pool }, &offs[g].1, offs[g].0, i).map_err(|e| format!("line {l}: {}: {e}", v.name))? }
        }
        Ok(())
    }

    fn init(&mut self, c: &mut Consts, t: &Ty, off: u32, i: &Init) -> Res<()> {
        match (t, i) {
            (_, Init::Skip) => {}
            (Ty::Array(e, n), Init::Expr(E::Str(s))) if c.types.size(e) == 1 => {
                if s.len() as u32 > *n { bail!("the text is longer than the array") }
                self.data[off as usize..off as usize + s.len()].copy_from_slice(s);
            }
            (Ty::Array(e, n), Init::List(v)) => {
                if v.len() as u32 > *n { bail!("{} values for an array of {n}", v.len()) }
                for (k, i) in v.iter().enumerate() { self.init(c, e, off + k as u32 * c.types.size(e), i)? }
            }
            (Ty::Struct(s), Init::List(v)) => {
                let types = c.types;
                let d = &types.structs[*s];
                let mut next = 0;
                for i in v {
                    let (k, i) = match i {
                        Init::Named(n, i) => (d.fields.iter().position(|f| f.name == *n).ok_or_else(|| format!("struct {} has no member {n}", d.name))?, &**i),
                        i => (next, i),
                    };
                    let Some(f) = d.fields.get(k) else { bail!("too many values for struct {}", d.name) };
                    self.init(c, &f.ty, off + f.off, i)?;
                    next = k + 1;
                }
            }
            (t, Init::List(v)) if t.scalar() && v.len() <= 1 => if let Some(i) = v.first() { self.init(c, t, off, i)? },
            (t, Init::Expr(e)) if t.scalar() => {
                let n = c.types.size(t) as usize;
                let (v, given) = c.value(e)?;
                // `(void *)0x123` is an address like any other
                if let (C::Num(1..), Ty::Ptr(_), Ty::Ptr(_)) = (v, &given, t) { self.links.push((off, v)); return Ok(()) }
                match (v, t) {
                    (C::Num(v), Ty::Float) => self.put(off, (v as f32).to_bits() as u64, 4),
                    (C::Num(v), _) => self.put(off, v as u64, n),
                    (C::Real(v), Ty::Float) => self.put(off, v.to_bits() as u64, 4),
                    (C::Real(v), Ty::Int(..)) => self.put(off, v as i64 as u64, n),
                    (v, Ty::Ptr(_)) => self.links.push((off, v)),
                    _ => bail!("an address can only be stored in a pointer"),
                }
            }
            _ => bail!("this value does not fit the type of the variable"),
        }
        Ok(())
    }
}

pub fn compile(text: &str, target: Option<Platform>) -> Res<Script> { compile_from(text, target, Source::default()) }

/// The same with what `#include` and `#ifdef` need to know.
pub fn compile_from(text: &str, target: Option<Platform>, source: Source) -> Res<Script> {
    let props = Props::read(text)?;
    let (toks, files) = crate::pre::tokens(text, props.charset(), source);
    toks.and_then(|t| compile_tokens(t, props, target)).map_err(|e| crate::pre::name_file(e, &files))
}

fn compile_tokens(toks: Vec<(crate::parse::Tok, u32)>, mut props: Props, target: Option<Platform>) -> Res<Script> {
    let mut parser = Parser::new(toks, Types::default(), props.charset(), props.version == V201)?;
    parser.resources = props.version <= V201;
    let items = parser.module()?;
    let types = &parser.types;
    let line = |l: u32, e: String| format!("line {l}: {e}");

    // everything that has a name
    let mut syms = Syms::new();
    let (mut size, mut order, mut layout, mut funcs, mut globals) = (0u32, vec![], vec![], 0u32, HashMap::new());
    let mut offs = vec![];
    let mut given = BTreeMap::new();
    let (mut gap, mut leftover) = (vec![], BTreeMap::new());
    for (item, l, _) in &items {
        let (n, s) = match item {
            Item::Func(f, _) => { funcs += 1; (&f.name, Sym::Func(funcs - 1, f.ret.clone())) }
            Item::Host(n, id, t) => (n, Sym::Host(*id, t.clone())),
            Item::Global(v) => {
                let mut t = v.ty.clone().unwrap();
                if let Ty::Array(e, 0) = &t {
                    let n = match &v.init { Some(Init::List(v)) => v.len() as u32, Some(Init::Expr(E::Str(s))) => s.len() as u32 + 1, _ => return Err(line(*l, format!("the size of {} is missing", v.name))) };
                    t = Ty::Array(e.clone(), n);
                }
                offs.push((0, t.clone()));
                globals.insert(v.name.clone(), offs.len() - 1);
                (&v.name, Sym::Global(0, t))
            }
            Item::Pragma(p) => {
                let mut w = p.split_whitespace();
                match w.next() {
                    Some("file") => for w in w { Props::option(&mut given, w).map_err(|e| line(*l, e))? },
                    Some("pointers") => order = w.map(|n| (Name::from(n), *l)).collect(),
                    Some("layout") => layout = w.map(|n| (Name::from(n), *l)).collect(),
                    Some("tail") => props.tail = parser.strings(&p[4..]).map_err(|e| line(*l, e))?.concat(),
                    Some("scfom" | "unused_code" | "align" | "release" | "strings") => {}
                    Some("gap") => gap = parser.strings(&p[3..]).map_err(|e| line(*l, e))?.concat(),
                    Some("leftover") => for w in w {
                        let Some((k, v)) = w.split_once('=').and_then(|(k, v)| Some((k.parse().ok()?, u8::from_str_radix(v, 16).ok()?))) else { return Err(line(*l, format!("number=value expected, found {w}"))) };
                        leftover.insert(k, v);
                    },
                    w => return Err(line(*l, format!("unknown #pragma {}", w.unwrap_or("")))),
                }
                continue;
            }
            _ => continue,
        };
        if syms.insert(n.clone(), s).is_some() { return Err(line(*l, format!("{n} is defined twice"))) }
    }

    // positions in the data: as declared, unless the script says otherwise
    let mut placed = HashSet::new();
    let mut place = vec![];
    for (n, l) in &layout {
        let Some(&g) = globals.get(n) else { return Err(line(*l, format!("{n} is not a global variable"))) };
        if placed.insert(g) { place.push(g) }
    }
    place.extend((0..offs.len()).filter(|g| !placed.contains(g)));
    for &g in &place {
        offs[g].0 = size.next_multiple_of(types.align(&offs[g].1));
        size = offs[g].0 + types.size(&offs[g].1);
    }
    for (n, &g) in &globals { syms.insert(n.clone(), Sym::Global(offs[g].0, offs[g].1.clone())); }

    props.settle(&given);
    if let Some(p) = target { props.retarget(p)? }
    // host functions the script does not declare itself
    for (id, n, t) in Hosts::new(props.game).all() { if !syms.contains_key(n) { syms.insert(n.clone(), Sym::Host(id, t.clone())); } }

    let d = props.dialect();
    let own = props.options["own_texts"] != 0;
    let mut pool = Pool { every: props.version == V201, ..Default::default() };
    let mut image = Image { data: vec![0; size as usize], endian: props.data_endian(), links: vec![] };
    let mut skipped = 0;
    let (mut code, mut at, mut ids): (Vec<Ins>, Vec<(u32, u32)>, Vec<(u16, u32, u16)>) = (vec![], vec![], vec![]);
    let (mut end, mut g) = (0, 0);
    let mut entry = None;
    let (mut align, mut later) = (1, vec![]);
    let mut release: Vec<&str> = vec![];
    for (item, l, strings) in &items {
        match item {
            Item::Resource(v) => for s in v { pool.append(s); },
            Item::Global(v) if d.v1 => {
                // in between the strings; those of the initial values follow at the end
                let o = (pool.text.len() as u32).next_multiple_of(types.align(&offs[g].1).max(std::mem::replace(&mut align, 1)));
                offs[g].0 = o;
                pool.text.resize((o + types.size(&offs[g].1)) as usize, 0);
                syms.insert(v.name.clone(), Sym::Global(o, offs[g].1.clone()));
                later.push((g, v, *l));
                g += 1;
            }
            Item::Global(v) => {
                let (o, t) = offs[g].clone();
                g += 1;
                if let Some(i) = &v.init { image.init(&mut Consts { types, syms: &syms, pool: &mut pool }, &t, o, i).map_err(|e| line(*l, format!("{}: {e}", v.name)))? }
            }
            Item::Func(f, id) => {
                pool.ahead.clear();
                if own { for s in strings { let o = pool.append(s); pool.ahead.entry(s.clone()).or_default().push_back(o); } } else if !d.v2 { for s in strings { pool.get(s); } }
                if &*f.name == "main" { entry = Some(end) }
                if let Some((id, junk)) = id { ids.push((*id, end, junk.unwrap_or(props.options["junk"] as u16))) }
                at.push((end, skipped));
                let t = Lower::new(d, types, &syms, &mut Linker { pool: &mut pool, at: &at }).function(&f.ret, &f.params, &f.body).map_err(|e| line(*l, format!("in {}: {e}", f.name)))?;
                let names: Vec<&Name> = f.body.iter().filter_map(|s| if let Stmt::Decl(v) = s { Some(&v.name) } else { None }).collect();
                let order = std::mem::take(&mut release).iter().map(|n| names.iter().position(|x| &***x == *n).ok_or_else(|| line(*l, format!("#pragma release: {n} is not a variable of {}", f.name)))).collect::<Res<Vec<_>>>()?;
                if !order.is_empty() && (order.len() != names.len() || order.iter().collect::<HashSet<_>>().len() != names.len()) { return Err(line(*l, format!("#pragma release: every variable of {} is expected once", f.name))) }
                let v = codegen::Tree::function(end, d, &t, &order);
                if let Some(i) = v.last() { end = i.off + i.size as u32 }
                code.extend(v);
                pool.ahead.clear();
            }
            Item::Strings(v) => for s in v { pool.get(s); },
            Item::Pragma(p) if **p == *"strings" => { image.data.resize(pool.text.len(), 0); image.values(std::mem::take(&mut later), &offs, types, &syms, &mut pool)? }
            Item::Pragma(p) if let Some(n) = p.strip_prefix("release") => release = n.split_whitespace().collect(),
            Item::Pragma(p) if let Some(n) = p.strip_prefix("align") => align = n.trim().parse::<u32>().ok().filter(|n| n.is_power_of_two()).ok_or_else(|| line(*l, "a power of two is expected".into()))?,
            Item::Pragma(p) if let Some(n) = p.strip_prefix("unused_code") => skipped += n.trim().parse::<u32>().map_err(|_| line(*l, "number expected".into()))?,
            _ => {}
        }
    }
    for i in &mut code { if (i.op == Op::Lea && i.a & 15 == base::CODE || i.op == Op::Call && d.v2) && i.val as u32 & LATER != 0 { i.val = at[(i.val as u32 & !LATER) as usize].0 as i64 } }
    if d.v1 {
        image.data.resize(pool.text.len(), 0);
        image.values(later, &offs, types, &syms, &mut pool)?;
        for (off, v) in std::mem::take(&mut image.links) {
            image.put(off, match v { C::Num(v) => v as u64, C::Data(o) | C::Text(o) => o as u64, _ => return Err("functions have no address in 1.02".into()) }, 4);
        }
        for (o, t) in &offs { let r = *o as usize..(o + types.size(t)) as usize; pool.text[r.clone()].copy_from_slice(&image.data[r]) }
        image.data = pool.text.clone();
        ids = at.iter().enumerate().map(|(i, a)| (i as u16, a.0, 0)).collect();
    }
    if entry.is_none() && !code.is_empty() { bail!("there is no function main") }

    // pointer variables
    let mut vars: Vec<(u32, Ty)> = vec![];
    let mut listed = HashSet::new();
    for (n, l) in &order {
        let Some(&g) = globals.get(n) else { return Err(line(*l, format!("{n} is not a global variable"))) };
        if listed.insert(g) { vars.push(offs[g].clone()) }
    }
    let o = &props.options;
    let set = |k: &str| o[k] != 0;
    if vars.is_empty() && set("extra_map") { vars.extend(items.iter().filter_map(|(i, ..)| if let Item::Global(v) = i { Some(v) } else { None }).filter(|v| v.init.is_some()).map(|v| offs[globals[&v.name]].clone())) }
    let ext_map = if set("extra_map") { build_map(types, &vars, None) } else { vec![] };
    vars.extend(place.iter().filter(|i| !listed.contains(*i)).map(|&i| offs[i].clone()));
    vars.retain(|v| !d.v2 && has_pointer(types, &v.1));
    let links = image.links.iter().map(|l| l.0).collect::<std::collections::BTreeSet<u32>>();
    vars.retain(|(o, t)| links.range(*o..o + types.size(t)).next().is_some());
    let mut live = HashSet::new();
    for (o, t) in &vars { linked(types, t, *o, &links, &mut live) }
    let map = build_map(types, &vars, Some(&live));

    ids.sort();
    let endian = Endian(props.platform == Platform::Ps3);
    let mut s = Script {
        version: props.version, endian, align: o["align"] as u16, code: isa::encode(&code, endian), text: pool.text, data: image.data.clone(), entry: entry.unwrap_or(0),
        funcs: ids.iter().map(|&(id, p, junk)| FuncEntry { id, junk, offset: if endian.0 || d.v2 { p } else { p & 0xffff }, junk_hi: if endian.0 || d.v2 { 0 } else if set("junk_high") { o["junk_high"] as u16 } else { (p >> 16) as u16 } }).collect(),
        map_big: props.platform == Platform::VesperiaPc && !ext_map.is_empty() && !map.is_empty(), map, em_offset: set("extra_position"), ext_map, data_relative: set("data_relative"), file_align: o["file_align"], be_copy: set("both_orders"),
        gap, leftover, converted: set("converted"), tables_first: set("tables_first"), tail: props.tail.clone(), file_size: set("file_size").then(|| o["file_size"]), psp: props.platform == Platform::Psp,
    };
    for (off, v) in std::mem::take(&mut image.links) {
        // a number is the address itself
        if let C::Num(v) = v { image.put(off, v as u64, 4); continue }
        let p = match v { C::Data(o) => s.data_offset() + o, C::Text(o) => s.text_offset() + o, C::Code(k) => s.code_offset() as u32 + at[k as usize].0, _ => unreachable!() };
        image.put(off, p.wrapping_add(s.ptr_base()) as u64, 4);
    }
    s.data = image.data;
    Ok(s)
}

/// Where a compiled script differs from the original.
pub fn difference(a: &Script, b: &Script) -> Option<String> {
    let show = |x: &[u8], p: usize| x[p & !3..].iter().take(8).map(|b| format!("{b:02x}")).collect::<String>();
    let first = |x: &[u8], y: &[u8]| x.iter().zip(y).position(|(a, b)| a != b).unwrap_or(x.len().min(y.len()));
    if a.code != b.code { return Some(format!("code: at {:x} {} {}, {} for {} bytes", first(&a.code, &b.code), show(&a.code, first(&a.code, &b.code)), show(&b.code, first(&a.code, &b.code)), a.code.len(), b.code.len())) }
    if a.text != b.text { return Some(format!("text: at {:x} {} {}, {} for {} bytes", first(&a.text, &b.text), show(&a.text, first(&a.text, &b.text)), show(&b.text, first(&a.text, &b.text)), a.text.len(), b.text.len())) }
    if a.funcs != b.funcs { return Some(format!("funcs: {:x?} <> {:x?}", a.funcs.iter().zip(&b.funcs).find(|(a, b)| a != b), (a.funcs.len(), b.funcs.len()))) }
    for (n, x, y) in [("map", &a.map, &b.map), ("ext", &a.ext_map, &b.ext_map)] { if x != y { return Some(format!("{n}: {:x?} {:?}", x.iter().zip(y).enumerate().find(|(_, (a, b))| a != b), (x.len(), y.len()))) } }
    if a.data != b.data { return Some(format!("data: at {:x} {} {}, {} for {} bytes", first(&a.data, &b.data), show(&a.data, first(&a.data, &b.data)), show(&b.data, first(&a.data, &b.data)), a.data.len(), b.data.len())) }
    if a != b { return Some(format!("header: {:?} {:?}", (a.version, a.align, a.entry, a.em_offset, a.data_relative, a.file_align, a.be_copy, a.converted, a.tables_first, a.map_big, a.file_size), (b.version, b.align, b.entry, b.em_offset, b.data_relative, b.file_align, b.be_copy, b.converted, b.tables_first, b.map_big, b.file_size))) }
    None
}
