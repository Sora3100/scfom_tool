//! C source text to the program of `ast`.

use crate::ast::*;
use crate::format::Res;
use crate::isa::calc;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, PartialEq, Debug)]
pub enum Tok {
    Name(Name),
    /// value, unsigned, 64 bit
    Int(i64, bool, bool),
    Float(u32),
    Str(Rc<[u8]>),
    Char(u8),
    Op(&'static str),
    /// Rest of a line that starts with #.
    Hash(Rc<str>),
    End,
}

const OPS: [&str; 56] = [
    ">>>=", "<<<=", "...", ">>>", "<<<", ">>=", "<<=", "->", "++", "--", "&&", "||", "==", "!=", ">=", "<=", ":=", "+=", "-=",
    "*=", "/=", "%=", "&=", "|=", "^=", ">>", "<<", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", "<", ">", "=", "?", ":",
    ";", ",", ".", "(", ")", "[", "]", "{", "}", "@", "$", "`", "\\", "#",
];

/// Tokens with their line numbers.
pub fn lex(s: &str, charset: crate::charset::Charset) -> Res<Vec<(Tok, u32)>> {
    let mut out = lex_from(s, charset, 1, true)?;
    out.push((Tok::End, 1 + s.bytes().filter(|&c| c == b'\n').count() as u32));
    Ok(out)
}

/// The same for a part that starts at `line`, without the end. `fresh`: at the start of a line, where # is special.
pub fn lex_from(s: &str, charset: crate::charset::Charset, mut line: u32, mut fresh: bool) -> Res<Vec<(Tok, u32)>> {
    let b = s.as_bytes();
    let (mut i, mut out) = (0, vec![]);
    while i < b.len() {
        let c = b[i];
        if c == b'\n' { line += 1; i += 1; fresh = true; continue }
        if c.is_ascii_whitespace() || s[i..].starts_with('\u{feff}') { i += if c < 128 { 1 } else { 3 }; continue }
        if b[i..].starts_with(b"//") { while i < b.len() && b[i] != b'\n' { i += 1 } continue }
        if b[i..].starts_with(b"/*") {
            let n = s[i + 2..].find("*/").ok_or_else(|| format!("line {line}: comment without an end"))?;
            line += b[i..i + 2 + n].iter().filter(|&&c| c == b'\n').count() as u32;
            i += n + 4;
            continue;
        }
        let at = line;
        if c == b'#' && fresh {
            let e = s[i..].find('\n').map(|n| i + n).unwrap_or(b.len());
            out.push((Tok::Hash(s[i + 1..e].trim().into()), at));
            i = e;
            continue;
        }
        fresh = false;
        let t = if c.is_ascii_alphabetic() || c == b'_' {
            let e = i + b[i..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            let n = &s[i..e];
            i = e;
            Tok::Name(n.into())
        } else if c.is_ascii_digit() || c == b'.' && b.get(i + 1).is_some_and(|c| c.is_ascii_digit()) {
            number(s, &mut i).map_err(|e| format!("line {line}: {e}"))?
        } else if c == b'"' || c == b'\'' {
            let v = string(s, &mut i, c, charset).map_err(|e| format!("line {line}: {e}"))?;
            if c == b'"' { Tok::Str(v.into()) } else { let [c] = v[..] else { return Err(format!("line {line}: '...' holds one byte")) }; Tok::Char(c) }
        } else {
            let o = OPS.iter().find(|o| s[i..].starts_with(**o)).ok_or_else(|| format!("line {line}: unexpected {:?}", s[i..].chars().next().unwrap()))?;
            i += o.len();
            Tok::Op(o)
        };
        out.push((t, at));
    }
    Ok(out)
}

fn number(s: &str, i: &mut usize) -> Res<Tok> {
    let b = s.as_bytes();
    let hex = b[*i..].starts_with(b"0x") || b[*i..].starts_with(b"0X");
    let from = *i + if hex { 2 } else { 0 };
    let mut e = from;
    let mut real = false;
    while let Some(&c) = b.get(e) {
        let exp = !hex && (c == b'e' || c == b'E');
        if if hex { c.is_ascii_hexdigit() } else { c.is_ascii_digit() || c == b'.' || exp } {
            real |= c == b'.' || exp;
            e += 1;
            if exp && matches!(b.get(e), Some(b'-' | b'+')) { e += 1 }
        } else { break }
    }
    let t = &s[from..e];
    let n = b[e..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
    let suffix = s[e..e + n].to_ascii_lowercase();
    *i = e + n;
    if !hex && (real || suffix == "f") {
        if !matches!(&*suffix, "" | "f") { return Err(format!("number ending in {suffix}")) }
        return Ok(Tok::Float(t.parse::<f32>().map_err(|_| format!("number {t}"))?.to_bits()));
    }
    let (u, l) = match &*suffix { "" | "l" => (false, false), "u" | "ul" => (true, false), "ll" => (false, true), "ull" | "llu" => (true, true), _ => return Err(format!("number ending in {suffix}")) };
    let v = u64::from_str_radix(t, if hex { 16 } else { 10 }).map_err(|_| format!("number {t}"))?;
    if !l && v > u32::MAX as u64 { return Err(format!("{t} needs the ending ll")) }
    // 32-bit values are stored with their sign
    Ok(Tok::Int(if l { v as i64 } else { v as u32 as i32 as i64 }, u, l))
}

fn string(s: &str, i: &mut usize, end: u8, charset: crate::charset::Charset) -> Res<Vec<u8>> {
    let b = s.as_bytes();
    let mut v = vec![];
    *i += 1;
    loop {
        let Some(&c) = b.get(*i) else { return Err("text without an end".into()) };
        if c >= 128 {
            let c = s[*i..].chars().next().unwrap();
            v.extend(charset.encode(c).ok_or_else(|| format!("{c} does not exist in the text of this game"))?);
            *i += c.len_utf8();
            continue;
        }
        *i += 1;
        if c == end { return Ok(v) }
        if c == b'\n' { return Err("text without an end".into()) }
        if c != b'\\' { v.push(c); continue }
        let Some(&c) = b.get(*i) else { return Err("text without an end".into()) };
        *i += 1;
        v.push(match c {
            b'n' => b'\n', b't' => b'\t', b'r' => b'\r',
            b'0'..=b'7' => {
                let mut n = (c - b'0') as u32;
                for _ in 0..2 { if let Some(&d @ b'0'..=b'7') = b.get(*i) { n = n * 8 + (d - b'0') as u32; *i += 1 } }
                n as u8
            }
            b'x' => {
                let h = s.get(*i..*i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).ok_or("\\x needs two digits")?;
                *i += 2;
                h
            }
            c => c,
        });
    }
}

pub struct Parser {
    toks: Vec<(Tok, u32)>,
    pos: usize,
    pub types: Types,
    names: HashMap<Name, usize>,
    /// Parameters of the declaration read last.
    params: Vec<(Name, Ty)>,
    charset: crate::charset::Charset,
    /// 2.01: braces count, and a variable of a `for` belongs to the block around it.
    v2: bool,
    /// `resource("…")` in functions
    pub resources: bool,
    /// Members of structures that have no layout yet.
    open: HashMap<usize, Vec<(Name, Ty)>>,
}

/// The strings among tokens.
pub fn literals(t: &[(Tok, u32)]) -> Vec<Rc<[u8]>> { t.iter().filter_map(|t| if let Tok::Str(s) = &t.0 { Some(s.clone()) } else { None }).collect() }

/// Declarations outside of functions.
pub enum Item {
    Global(Var),
    /// with its number in the function table
    Func(Func, Option<(u16, Option<u16>)>),
    Host(Name, u32, Ty),
    Pragma(Rc<str>),
    /// Strings that exist before the code uses them.
    Strings(Vec<Rc<[u8]>>),
    /// Strings the code does not share.
    Resource(Vec<Rc<[u8]>>),
}

macro_rules! bail { ($($t:tt)*) => { return Err(format!($($t)*)) } }

impl Parser {
    /// The names of all structures in the text are known from the start, `types` holds the ones defined elsewhere.
    pub fn new(mut toks: Vec<(Tok, u32)>, types: Types, charset: crate::charset::Charset, v2: bool) -> Res<Parser> {
        let own = enums(&mut toks)?;
        for t in &mut toks { if let Tok::Name(n) = &t.0 && let Some(v) = own.get(n).copied().or_else(|| crate::hosts::Constants::all().value(n)) { t.0 = Tok::Int(v, false, false) } }
        let mut p = Parser { toks, pos: 0, names: types.structs.iter().enumerate().map(|(i, s)| (s.name.clone(), i)).collect(), types, params: vec![], charset, v2, resources: v2, open: HashMap::new() };
        for w in p.toks.windows(3) {
            if let [(Tok::Name(s), _), (Tok::Name(n), _), (Tok::Op("{"), _)] = w && &**s == "struct" && !p.names.contains_key(n) {
                p.names.insert(n.clone(), p.types.structs.len());
                p.types.structs.push(StructDef { name: n.clone(), ..Default::default() });
            }
        }
        Ok(p)
    }

    pub fn line(&self) -> u32 { self.toks[self.pos.min(self.toks.len() - 1)].1 }
    pub fn peek(&self) -> &Tok { &self.toks[self.pos].0 }
    fn ahead(&self, n: usize) -> &Tok { &self.toks[(self.pos + n).min(self.toks.len() - 1)].0 }
    pub fn next(&mut self) -> Tok {
        let t = self.toks[self.pos].0.clone();
        if self.pos + 1 < self.toks.len() { self.pos += 1 }
        t
    }
    pub fn is(&self, o: &str) -> bool { match self.peek() { Tok::Op(p) => *p == o, Tok::Name(n) => &**n == o, _ => false } }
    pub fn eat(&mut self, o: &str) -> bool { let r = self.is(o); if r { self.next(); } r }
    pub fn expect(&mut self, o: &str) -> Res<()> { if self.eat(o) { Ok(()) } else { bail!("{o} expected, found {}", self.shown()) } }
    fn shown(&self) -> String {
        match self.peek() {
            Tok::Name(n) => n.to_string(), Tok::Op(o) => o.to_string(), Tok::Int(v, ..) => v.to_string(), Tok::Float(b) => crate::print::float(*b),
            Tok::Str(s) => crate::print::quote(s, self.charset), Tok::Char(_) => "a character".into(), Tok::Hash(h) => format!("#{h}"), Tok::End => "the end of the file".into(),
        }
    }
    pub fn name(&mut self) -> Res<Name> { if let Tok::Name(n) = self.peek() { let n = n.clone(); self.next(); Ok(n) } else { bail!("name expected, found {}", self.shown()) } }

    // ---- types

    fn base_type(&self, t: &Tok) -> Option<Ty> {
        let Tok::Name(n) = t else { return None };
        Some(match &**n {
            "void" => Ty::Void, "char" | "s8" => Ty::Int(1, true), "u8" => Ty::Int(1, false), "short" | "s16" => Ty::Int(2, true), "u16" => Ty::Int(2, false),
            "int" | "s32" => INT, "u32" => UINT, "s64" => Ty::Int(8, true), "u64" => Ty::Int(8, false), "float" => Ty::Float,
            _ => Ty::Struct(*self.names.get(n)?),
        })
    }
    pub fn is_type(&self) -> bool { self.is("struct") || self.base_type(self.peek()).is_some() }
    fn is_type_at(&self, n: usize) -> bool { self.base_type(self.ahead(n)).is_some() || matches!(self.ahead(n), Tok::Name(s) if &**s == "struct") }

    pub fn base(&mut self) -> Res<Ty> {
        self.eat("struct");
        let Some(t) = self.base_type(self.peek()) else { bail!("type expected, found {}", self.shown()) };
        self.next();
        Ok(t)
    }

    /// `*x[3]` after the type's name; the name can be missing.
    pub fn declarator(&mut self, mut t: Ty, host: bool) -> Res<(Option<Name>, Ty)> {
        while self.eat("*") { t = t.ptr() }
        if self.is("(") && matches!(self.ahead(1), Tok::Op("*")) || self.is("(") && matches!(self.ahead(1), Tok::Name(n) if &**n == "host") {
            self.next();
            let result_of_host = host;
            let host = self.eat("host");
            let inner = self.pos;
            let mut open = 1;
            while open > 0 {
                match self.next() { Tok::Op("(") => open += 1, Tok::Op(")") => open -= 1, Tok::End => bail!(") expected"), _ => {} }
            }
            let t = self.suffix(t, host)?;
            let end = self.pos;
            self.pos = inner;
            let r = self.declarator(t, result_of_host)?;
            self.expect(")")?;
            self.pos = end;
            return Ok(r);
        }
        let name = if let Tok::Name(n) = self.peek() { let n = n.clone(); self.next(); Some(n) } else { None };
        let t = self.suffix(t, host)?;
        Ok((name, t))
    }

    fn suffix(&mut self, t: Ty, host: bool) -> Res<Ty> {
        if self.eat("[") {
            let n = if self.is("]") { 0 } else { self.count()? };
            self.expect("]")?;
            return Ok(Ty::Array(self.suffix(t, host)?.into(), n));
        }
        if self.eat("(") {
            let mut v = vec![];
            if self.is("void") && matches!(self.ahead(1), Tok::Op(")")) { self.next(); }
            while !self.eat(")") {
                if !v.is_empty() { self.expect(",")? }
                if self.eat("...") { self.expect(")")?; break }
                let b = self.base()?;
                let (n, t) = self.declarator(b, false)?;
                v.push((n.unwrap_or_else(|| "".into()), t));
            }
            let t = self.suffix(t, false)?;
            self.params = v;
            return Ok(if host { Ty::Host(t.into()) } else { Ty::Func(t.into()) });
        }
        Ok(t)
    }

    fn count(&mut self) -> Res<u32> {
        match self.next() { Tok::Int(v @ 0.., ..) => Ok(v as u32), _ => bail!("array size expected") }
    }

    /// Type without a name, as in a cast.
    fn abstract_type(&mut self) -> Res<Ty> {
        let b = self.base()?;
        let (n, t) = self.declarator(b, false)?;
        if n.is_some() { bail!("name in a type") }
        Ok(t)
    }

    pub fn structure(&mut self) -> Res<()> {
        self.expect("struct")?;
        let n = self.name()?;
        self.expect("{")?;
        let mut f: Vec<(Name, Ty)> = vec![];
        while !self.eat("}") {
            let b = self.base()?;
            loop {
                let (n, t) = self.declarator(b.clone(), false)?;
                let Some(n) = n else { bail!("name of a member expected") };
                if f.iter().any(|x| x.0 == n) { bail!("two members are called {n}") }
                f.push((n, t));
                if !self.eat(",") { break }
            }
            self.expect(";")?;
        }
        self.expect(";")?;
        let i = self.names[&n];
        if self.open.insert(i, f).is_some() { bail!("struct {n} is defined twice") }
        Ok(())
    }

    /// Gives a structure its layout, those of its members first.
    fn lay_out(&mut self, i: usize) -> Res<()> {
        let Some(f) = self.open.remove(&i) else {
            if self.types.structs[i].size == 0 { bail!("struct {} contains itself or is not defined", self.types.structs[i].name) }
            return Ok(());
        };
        for (_, t) in &f { if let Ty::Struct(s) = element(t) { self.lay_out(*s)? } }
        self.types.structs[i] = self.types.layout(self.types.structs[i].name.clone(), f);
        Ok(())
    }

    /// The strings in a line.
    pub fn strings(&self, s: &str) -> Res<Vec<Rc<[u8]>>> {
        lex(s, self.charset)?.into_iter().filter(|t| t.0 != Tok::End).map(|t| if let Tok::Str(s) = t.0 { Ok(s) } else { Err("text in \"\" expected".to_string()) }).collect()
    }

    /// The whole file: declarations with their lines and the strings in them.
    pub fn module(&mut self) -> Res<Vec<(Item, u32, Vec<Rc<[u8]>>)>> {
        let r = self.items();
        r.map_err(|e| format!("line {}: {e}", self.line()))
    }

    fn items(&mut self) -> Res<Vec<(Item, u32, Vec<Rc<[u8]>>)>> {
        // structures first, they can be used before they are defined
        let mut depth = 0;
        for i in 0..self.toks.len() {
            match &self.toks[i].0 {
                Tok::Op("{") => depth += 1,
                Tok::Op("}") => depth -= 1,
                Tok::Name(n) if depth == 0 && &**n == "struct" && matches!(self.toks[i + 2].0, Tok::Op("{")) => { self.pos = i; self.structure()? }
                _ => {}
            }
        }
        for i in 0..self.types.structs.len() { self.lay_out(i)? }
        self.pos = 0;
        let mut out = vec![];
        while *self.peek() != Tok::End {
            let (from, line) = (self.pos, self.line());
            for i in self.item()? { out.push((i, line, vec![])) }
            if let Some(o) = out.last_mut() { o.2 = literals(&self.toks[from..self.pos]) }
        }
        Ok(out)
    }

    fn item(&mut self) -> Res<Vec<Item>> {
        if self.eat(";") { return Ok(vec![]) }
        if let Tok::Hash(h) = self.peek().clone() {
            self.next();
            let (w, rest) = h.split_once(char::is_whitespace).unwrap_or((&h, ""));
            return Ok(vec![match w {
                "pragma" => Item::Pragma(rest.trim().into()), "string" => Item::Strings(self.strings(rest)?), "resource" => Item::Resource(self.strings(rest)?),
                w => bail!("unknown line #{w}"),
            }]);
        }
        if self.is("struct") && matches!(self.ahead(2), Tok::Op("{")) {
            while !self.eat("}") { self.next(); }
            self.expect(";")?;
            return Ok(vec![]);
        }
        let host = self.eat("host");
        let mut id = None;
        if self.eat("export") {
            self.expect("(")?;
            let n = self.count()?;
            let small = |n| u16::try_from(n).map_err(|_| "the number of a function must be below 65536");
            // the second number: what is left in the table next to the first
            id = Some((small(n)?, if self.eat(",") { Some(small(self.count()?)?) } else { None }));
            self.expect(")")?;
        }
        let b = self.base()?;
        let mut out = vec![];
        loop {
            let (n, t) = self.declarator(b.clone(), host)?;
            let Some(name) = n else { bail!("name expected") };
            match t {
                Ty::Host(t) => { self.expect("=")?; let id = self.count()?; out.push(Item::Host(name, id, (*t).clone())) }
                Ty::Func(t) => {
                    if self.is("{") { out.push(Item::Func(self.body(name, (*t).clone())?, id)); return Ok(out) }
                }
                t => {
                    let init = if self.eat("=") { Some(self.init()?) } else { None };
                    out.push(Item::Global(Var { ty: Some(t), name, init, register: false }));
                }
            }
            if !self.eat(",") { break }
        }
        self.expect(";")?;
        Ok(out)
    }

    /// Function after its declarator was read.
    pub fn body(&mut self, name: Name, ret: Ty) -> Res<Func> {
        let params = std::mem::take(&mut self.params);
        if params.iter().any(|p| p.0.is_empty()) { bail!("a parameter of {name} has no name") }
        let body = self.block()?;
        Ok(Func { name, ret, params, body })
    }

    // ---- statements

    fn block(&mut self) -> Res<Vec<Stmt>> {
        self.expect("{")?;
        let mut v = vec![];
        while !self.eat("}") {
            if *self.peek() == Tok::End { bail!("}} expected") }
            self.stmt(&mut v)?;
        }
        Ok(v)
    }

    /// Body of a loop or `if`: a block or one statement.
    fn inner(&mut self) -> Res<Vec<Stmt>> {
        if self.is("{") { let b = self.block()?; return Ok(if self.v2 { vec![Stmt::Block(b)] } else { b }) }
        if let Tok::Hash(_) = self.peek() {
            let mut v = vec![];
            self.stmt(&mut v)?;
            v.extend(self.inner()?);
            return Ok(v);
        }
        let mut v = vec![];
        if !self.eat(";") { self.stmt(&mut v)? }
        Ok(v)
    }

    fn cond(&mut self) -> Res<E> {
        self.expect("(")?;
        let e = self.expr()?;
        self.expect(")")?;
        Ok(e)
    }

    fn is_decl(&self) -> bool { self.is("auto") || self.is("register") || self.is_type() }

    /// Variables up to the semicolon.
    fn decls(&mut self, out: &mut Vec<Stmt>) -> Res<()> {
        let register = self.eat("register");
        if self.eat("auto") {
            let name = self.name()?;
            self.expect("=")?;
            let init = Some(Init::Expr(self.assign()?));
            out.push(Stmt::Decl(Var { ty: None, name, init, register }));
            return Ok(());
        }
        let b = self.base()?;
        loop {
            let (n, t) = self.declarator(b.clone(), false)?;
            let Some(name) = n else { bail!("name of a variable expected") };
            let init = if self.eat("=") { Some(self.init()?) } else { None };
            out.push(Stmt::Decl(Var { ty: Some(t), name, init, register }));
            if !self.eat(",") { return Ok(()) }
        }
    }

    pub fn init(&mut self) -> Res<Init> {
        if self.is("{") { return Ok(Init::List(self.list()?)) }
        if self.is("_") { self.next(); return Ok(Init::Skip) }
        if self.is(".") {
            self.next();
            let n = self.name()?;
            self.expect("=")?;
            return Ok(Init::Named(n, self.init()?.into()));
        }
        Ok(Init::Expr(self.assign()?))
    }

    fn list(&mut self) -> Res<Vec<Init>> {
        self.expect("{")?;
        let mut v = vec![];
        while !self.eat("}") {
            v.push(self.init()?);
            if !self.eat(",") { self.expect("}")?; break }
        }
        Ok(v)
    }

    fn stmt(&mut self, out: &mut Vec<Stmt>) -> Res<()> {
        if let Tok::Hash(h) = self.peek().clone() {
            let Some(rest) = h.strip_prefix("resource") else { bail!("unknown line #{h}") };
            self.next();
            out.push(Stmt::Text(self.strings(rest)?));
            return Ok(());
        }
        if self.is("{") { out.push(Stmt::Block(self.block()?)); return Ok(()) }
        if self.is_decl() { self.decls(out)?; return self.expect(";") }
        if let (Tok::Name(n), Tok::Op(":")) = (self.peek().clone(), self.ahead(1)) {
            self.next();
            self.next();
            out.push(if &*n == "default" { Stmt::Default } else { Stmt::Label(n) });
            return Ok(());
        }
        let word = if let Tok::Name(n) = self.peek() { n.clone() } else { "".into() };
        let s = match &*word {
            "if" => {
                let mut arms = vec![];
                let mut els = None;
                loop {
                    self.next();
                    let c = self.cond()?;
                    arms.push((c, self.inner()?));
                    if !self.eat("else") { break }
                    if !self.is("if") { els = Some(self.inner()?); break }
                }
                out.push(Stmt::If(arms, els));
                return Ok(());
            }
            "while" => { self.next(); let c = self.cond()?; out.push(Stmt::While(c, self.inner()?)); return Ok(()) }
            "do" => {
                self.next();
                let b = self.inner()?;
                self.expect("while")?;
                Stmt::DoWhile(b, self.cond()?)
            }
            "for" => {
                self.next();
                self.expect("(")?;
                let mut init = vec![];
                let own = self.is_decl();
                if own { self.decls(&mut init)? } else if !self.is(";") { init.push(Stmt::Expr(self.expr()?)) }
                self.expect(";")?;
                let cond = if self.is(";") { None } else { Some(self.expr()?) };
                self.expect(";")?;
                let inc = if self.is(")") { None } else { Some(self.expr()?) };
                self.expect(")")?;
                init.push(Stmt::For { init: None, cond, inc, body: self.inner()? });
                // a variable of the loop lives in a block of its own
                if own && !self.v2 { out.push(Stmt::Block(init)) } else { out.append(&mut init) }
                return Ok(());
            }
            "switch" => { self.next(); let e = self.cond()?; out.push(Stmt::Switch(e, self.block()?)); return Ok(()) }
            "case" => {
                self.next();
                let lo = self.assign()?;
                let hi = if self.eat("...") { Some(self.assign()?) } else { None };
                out.push(Stmt::Case(lo, hi));
                return self.expect(":");
            }
            "break" => { self.next(); Stmt::Break }
            "continue" => { self.next(); Stmt::Continue }
            "goto" => { self.next(); Stmt::Goto(self.name()?) }
            "return" => { self.next(); Stmt::Return(if self.is(";") { None } else { Some(self.expr()?) }) }
            _ => Stmt::Expr(self.expr()?),
        };
        out.push(s);
        self.expect(";")
    }

    // ---- expressions

    pub fn expr(&mut self) -> Res<E> {
        let e = self.assign()?;
        if !self.is(",") { return Ok(e) }
        let mut v = vec![e];
        while self.eat(",") { v.push(self.assign()?) }
        Ok(E::Comma(v))
    }

    pub fn assign(&mut self) -> Res<E> {
        let a = self.choice()?;
        let Tok::Op(o) = *self.peek() else { return Ok(a) };
        let Some(op) = calc::NAMES.iter().skip(calc::SET as usize).position(|n| *n == o) else { return Ok(a) };
        self.next();
        let op = op as u8 + calc::SET;
        if op == calc::COPY && self.is("{") { return Ok(E::AssignList(value(a).into(), self.list()?)) }
        Ok(E::Assign(op, value(a).into(), self.assign()?.into()))
    }

    fn choice(&mut self) -> Res<E> {
        let c = self.or()?;
        if !self.eat("?") { return Ok(c) }
        let a = self.assign()?;
        self.expect(":")?;
        Ok(E::Cond(c.into(), a.into(), self.choice()?.into()))
    }

    fn or(&mut self) -> Res<E> {
        let a = self.and()?;
        if !self.is("||") { return Ok(a) }
        let mut a = a;
        while self.eat("||") { a = E::Or(vec![a, self.and()?]) }
        Ok(a)
    }

    fn and(&mut self) -> Res<E> {
        let a = self.binary(5)?;
        if !self.is("&&") { return Ok(a) }
        let mut a = value(a);
        while self.eat("&&") { a = E::And(vec![a, value(self.binary(5)?)]) }
        Ok(a)
    }

    fn binary(&mut self, p: u8) -> Res<E> {
        let mut a = self.unary()?;
        loop {
            let Tok::Op(o) = *self.peek() else { return Ok(a) };
            let Some((op, q)) = (0..=22).filter(|o| !(12..=16).contains(o)).map(|op| (op, crate::print::binary(op))).find(|(_, b)| b.0 == o).map(|(op, b)| (op, b.1)) else { return Ok(a) };
            if q < p { return Ok(a) }
            self.next();
            a = E::Bin(op, value(a).into(), value(self.binary(q + 1)?).into());
        }
    }

    fn unary(&mut self) -> Res<E> {
        let Tok::Op(o) = *self.peek() else { return self.postfix() };
        match o {
            "-" if matches!(self.ahead(1), Tok::Int(..) | Tok::Float(_)) => {
                self.next();
                Ok(match self.next() { Tok::Int(v, u, l) => E::Int(v.wrapping_neg(), u, l), Tok::Float(b) => E::Float(b ^ 1 << 31), _ => unreachable!() })
            }
            "-" | "~" | "!" => { self.next(); Ok(E::Un(match o { "-" => calc::NEG, "!" => calc::NOT, _ => 13 }, value(self.unary()?).into())) }
            "*" => { self.next(); Ok(E::Deref(value(self.unary()?).into())) }
            "&" => { self.next(); Ok(E::Addr(value(self.unary()?).into())) }
            "++" | "--" => { self.next(); Ok(E::IncDec(false, o == "--", value(self.unary()?).into())) }
            "(" if self.is_type_at(1) => {
                self.next();
                let t = self.abstract_type()?;
                self.expect(")")?;
                if self.is("{") { let l = self.list()?; return self.suffixes(E::Compound(t, l)) }
                Ok(E::Cast(t, value(self.unary()?).into()))
            }
            _ => self.postfix(),
        }
    }

    fn postfix(&mut self) -> Res<E> {
        let e = match self.next() {
            Tok::Int(v, u, l) => E::Int(v, u, l),
            Tok::Float(b) => E::Float(b),
            Tok::Char(c) => E::Int(c as i8 as i64, false, false),
            Tok::Str(s) => {
                let mut s = s.to_vec();
                while let Tok::Str(t) = self.peek() { s.extend(&t[..]); self.next(); }
                E::Str(s.into())
            }
            Tok::Name(n) if self.resources && &*n == "resource" => {
                self.expect("(")?;
                let mut v = vec![];
                loop {
                    let Tok::Str(s) = self.next() else { bail!("text in \"\" expected") };
                    v.push(s);
                    if !self.eat(",") { break }
                }
                self.expect(")")?;
                E::Resource(v)
            }
            Tok::Name(n) if &*n == "__float" => {
                self.expect("(")?;
                let Tok::Int(v, ..) = self.next() else { bail!("bits of a float expected") };
                self.expect(")")?;
                E::Float(v as u32)
            }
            Tok::Name(n) if &*n == "sizeof" => {
                self.expect("(")?;
                let start = self.pos;
                let Ok(t) = self.abstract_type() else {
                    self.pos = start;
                    let e = self.expr()?;
                    self.expect(")")?;
                    return self.suffixes(E::SizeOf(e.into()));
                };
                self.expect(")")?;
                E::Int(self.types.size(&t) as i64, false, false)
            }
            Tok::Name(n) => E::Name(n),
            Tok::Op("(") => {
                let e = self.expr()?;
                self.expect(")")?;
                // `(a && b)` is computed as a value where `a && b` is a chain of tests
                if matches!(e, E::And(_)) { E::And(vec![e]) } else { e }
            }
            _ => { self.pos -= 1; bail!("value expected, found {}", self.shown()) }
        };
        self.suffixes(e)
    }

    fn suffixes(&mut self, mut e: E) -> Res<E> {
        loop {
            let Tok::Op(o) = *self.peek() else { return Ok(e) };
            if !matches!(o, "(" | "[" | "." | "->" | "++" | "--") { return Ok(e) }
            self.next();
            let a = value(e);
            e = match o {
                "(" => {
                    let mut v = vec![];
                    while !self.eat(")") {
                        if !v.is_empty() { self.expect(",")? }
                        v.push(self.assign()?);
                    }
                    E::Call(a.into(), v)
                }
                "[" => { let i = self.expr()?; self.expect("]")?; E::Index(a.into(), i.into()) }
                "." => E::Member(a.into(), self.name()?),
                "->" => E::Arrow(a.into(), self.name()?),
                _ => E::IncDec(true, o == "--", a.into()),
            };
        }
    }
}

/// Takes the `enum`s out of the text: name and value of their constants.
fn enums(toks: &mut Vec<(Tok, u32)>) -> Res<HashMap<Name, i64>> {
    let mut v = HashMap::new();
    let mut i = 0;
    while i < toks.len() {
        if !matches!(&toks[i].0, Tok::Name(n) if &**n == "enum") { i += 1; continue }
        let start = i;
        let line = toks[i].1;
        let bad = |t: Option<&(Tok, u32)>| format!("line {}: enum {{ NAME = number, ... }}; expected", t.map(|t| t.1).unwrap_or(line));
        i += 1;
        if let Tok::Name(_) = toks[i].0 { i += 1 }
        if toks[i].0 != Tok::Op("{") { return Err(bad(toks.get(i))) }
        i += 1;
        let mut next = 0;
        while toks[i].0 != Tok::Op("}") {
            let Tok::Name(n) = toks[i].0.clone() else { return Err(bad(toks.get(i))) };
            i += 1;
            if toks[i].0 == Tok::Op("=") {
                i += 1;
                let minus = toks[i].0 == Tok::Op("-");
                if minus { i += 1 }
                let Tok::Int(x, ..) = toks[i].0 else { return Err(bad(toks.get(i))) };
                next = if minus { -x } else { x };
                i += 1;
            }
            if v.insert(n.clone(), next).is_some() { return Err(format!("line {}: {n} is defined twice", toks[i].1)) }
            next += 1;
            if toks[i].0 == Tok::Op(",") { i += 1 } else if toks[i].0 != Tok::Op("}") { return Err(bad(toks.get(i))) }
        }
        i += 1;
        if toks.get(i).is_some_and(|t| t.0 == Tok::Op(";")) { i += 1 }
        toks.drain(start..i);
        i = start;
    }
    Ok(v)
}

/// An operand: parentheses around `&&` were only needed for the order.
fn value(e: E) -> E {
    match e { E::And(mut v) if matches!(v[..], [E::And(_)]) => v.pop().unwrap(), e => e }
}

fn element(t: &Ty) -> &Ty { if let Ty::Array(t, _) = t { element(t) } else { t } }
