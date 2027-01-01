//! The C preprocessor: `#define`, `#if` and `#include` in the text of a script.

use crate::ast::Name;
use crate::charset::Charset;
use crate::format::Res;
use crate::parse::{Tok, lex_from};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Where a text comes from and what is defined before it starts.
#[derive(Default, Clone, Copy)]
pub struct Source<'a> {
    /// `#include` looks next to it.
    pub path: Option<&'a Path>,
    /// `NAME` or `NAME=VALUE`
    pub defines: &'a [String],
}

/// Lines of included files have the number of the file above these bits.
const FILE: u32 = 20;
const DEPTH: usize = 50;
/// Tokens macros may make, against ones that double each other.
const MOST: usize = 1_000_000;

type Place = (Tok, u32);
/// A token and the macros it came from, which do not apply to it again.
type Hidden = (Tok, u32, Option<Rc<From>>);

/// The last macro a token came from, and the ones before it.
struct From { name: Name, before: Option<Rc<From>> }

fn came_from(mut f: &Option<Rc<From>>, n: &Name) -> bool {
    while let Some(x) = f { if x.name == *n { return true } f = &x.before }
    false
}

struct Macro { params: Option<Vec<Name>>, body: Vec<Tok> }

struct Pre { charset: Charset, macros: HashMap<Name, Macro>, files: Vec<PathBuf>, open: Vec<PathBuf>, once: HashSet<PathBuf>, out: Vec<Place>, made: usize }

fn at<T>(line: u32, r: Res<T>) -> Res<T> { r.map_err(|e| if e.starts_with("line ") { e } else { format!("line {line}: {e}") }) }

/// The word of a directive and what follows it.
fn directive(l: &str) -> Option<(&str, &str)> {
    let l = l.trim_start_matches('\u{feff}').trim_start().strip_prefix('#')?.trim_start();
    let n = l.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(l.len());
    let w = &l[..n];
    (matches!(w, "define" | "undef" | "if" | "ifdef" | "ifndef" | "elif" | "else" | "endif" | "include" | "error") || w == "pragma" && l[n..].trim() == "once").then_some((w, &l[n..]))
}

/// Does the quote at the start have its other one? Alone it is a character like any other, as in "isn't".
fn closed(b: &[u8]) -> bool {
    let mut i = 1;
    while i < b.len() && b[i] != b[0] { i += 1 + (b[i] == b'\\') as usize }
    i < b.len()
}

/// A line without its comments. `inside`: a comment goes on from the line before.
fn plain(l: &str, inside: &mut bool) -> String {
    let (b, mut i, mut v) = (l.as_bytes(), 0, vec![]);
    let mut quote = 0;
    while i < b.len() {
        if *inside { if b[i..].starts_with(b"*/") { *inside = false; i += 2 } else { i += 1 } continue }
        if quote != 0 {
            if b[i] == b'\\' && i + 1 < b.len() { v.push(b[i]); i += 1 } else if b[i] == quote { quote = 0 }
        } else if b[i..].starts_with(b"//") { break }
        else if b[i..].starts_with(b"/*") { *inside = true; v.push(b' '); i += 2; continue }
        else if (b[i] == b'"' || b[i] == b'\'') && closed(&b[i..]) { quote = b[i] }
        v.push(b[i]);
        i += 1;
    }
    String::from_utf8(v).expect("only ASCII is taken out")
}

/// The tokens of a script. The second result names the files that lines of errors belong to.
pub fn tokens(text: &str, charset: Charset, source: Source) -> (Res<Vec<Place>>, Vec<PathBuf>) {
    if source.defines.is_empty() && !text.lines().any(|l| directive(l).is_some()) { return (crate::parse::lex(text, charset), vec![]) }
    let mut p = Pre { charset, macros: HashMap::new(), files: vec![source.path.unwrap_or(Path::new("")).into()], open: vec![], once: HashSet::new(), out: vec![], made: 0 };
    let r = p.all(text, source);
    (r.map(|_| p.out), p.files)
}

/// An error with the name of the file in front, if it is in an included one.
pub fn name_file(e: String, files: &[PathBuf]) -> String {
    let Some((n, rest)) = e.strip_prefix("line ").and_then(|r| r.split_once(':')) else { return e };
    match n.parse::<u32>() { Ok(n) if n >> FILE > 0 && let Some(f) = files.get((n >> FILE) as usize) => format!("{}, line {}:{rest}", f.display(), n & ((1 << FILE) - 1)), _ => e }
}

impl Pre {
    fn all(&mut self, text: &str, source: Source) -> Res<()> {
        for d in source.defines {
            let (n, v) = d.split_once('=').unwrap_or((d, "1"));
            self.define(&format!("{n} {v}"), 0).map_err(|e| format!("-D {d}: {}", e.trim_start_matches("line 0: ")))?;
        }
        self.open.extend(source.path.and_then(|p| p.canonicalize().ok()));
        self.file(text, 0)?;
        let last = text.lines().count().max(1) as u32;
        self.out.push((Tok::End, last));
        Ok(())
    }

    fn file(&mut self, text: &str, file: usize) -> Res<()> {
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() >= 1 << FILE { return Err("the file has too many lines".into()) }
        let base = (file as u32) << FILE;
        // open #if: line, is its part used, was one used already, was there an #else
        let mut ifs: Vec<(u32, bool, bool, bool)> = vec![];
        let mut inside = false;
        let mut code = String::new();
        let mut start = 1;
        let mut i = 0;
        while i < lines.len() {
            let n = base + i as u32 + 1;
            let l = lines[i];
            i += 1;
            let live = ifs.iter().all(|x| x.1);
            let Some((word, rest)) = directive(l).filter(|_| !inside) else {
                plain(l, &mut inside);
                let own = file == 0 || !l.trim_start_matches('\u{feff}').trim_start().starts_with("#pragma scfom");
                if live && own { code.push_str(l) }
                code.push('\n');
                continue;
            };
            self.code(&code, base + start)?;
            let mut rest = plain(rest, &mut inside);
            while rest.trim_end().ends_with('\\') && i < lines.len() {
                rest.truncate(rest.trim_end().len() - 1);
                rest += &plain(lines[i], &mut inside);
                i += 1;
            }
            code.clear();
            start = i as u32 + 1;
            let rest = rest.trim();
            match word {
                "if" | "ifdef" | "ifndef" => {
                    let yes = live && match word { "if" => at(n, self.condition(rest, n))?, w => at(n, self.known(rest))? == (w == "ifdef") };
                    // inside of a part that is not used none is
                    ifs.push((n, yes, yes || !live, false));
                }
                "elif" | "else" => {
                    let Some(&(from, _, done, other)) = ifs.last() else { return Err(format!("line {n}: #{word} without #if")) };
                    if other { return Err(format!("line {n}: #{word} after #else")) }
                    let yes = !done && (word == "else" || at(n, self.condition(rest, n))?);
                    *ifs.last_mut().unwrap() = (from, yes, done || yes, word == "else");
                }
                "endif" => if ifs.pop().is_none() { return Err(format!("line {n}: #endif without #if")) },
                _ if !live => {}
                "define" => self.define(rest, n)?,
                "undef" => { at(n, self.known(rest))?; self.macros.remove(rest); }
                "error" => return Err(format!("line {n}: #error {rest}")),
                "pragma" => self.once.extend(self.open.last().cloned()),
                _ => at(n, self.include(rest, file))?,
            }
            // a comment that began here goes on in the code
            if inside && ifs.iter().all(|x| x.1) { code.push_str("/*\n"); start = i as u32 }
        }
        self.code(&code, base + start)?;
        if let Some(x) = ifs.last() { return Err(format!("line {}: #if without #endif", x.0)) }
        Ok(())
    }

    fn include(&mut self, rest: &str, from: usize) -> Res<()> {
        let name = rest.strip_prefix('"').and_then(|r| r.strip_suffix('"')).or_else(|| rest.strip_prefix('<')?.strip_suffix('>')).filter(|n| !n.is_empty()).ok_or("#include \"file\" expected")?;
        let path = self.files[from].parent().unwrap_or(Path::new("")).join(name.replace('\\', "/"));
        let full = path.canonicalize().map_err(|_| format!("{} not found", path.display()))?;
        if self.once.contains(&full) { return Ok(()) }
        // with #ifndef around it a file may include itself
        if self.open.len() >= DEPTH { return Err(format!("{name} includes itself")) }
        if self.files.len() >= 1 << (32 - FILE) { return Err("too many files".into()) }
        let text = String::from_utf8(std::fs::read(&full).map_err(|e| format!("{}: {e}", path.display()))?).map_err(|_| format!("{} is not UTF-8", path.display()))?;
        self.files.push(path);
        self.open.push(full);
        let r = self.file(&text, self.files.len() - 1);
        self.open.pop();
        r
    }

    fn known(&self, n: &str) -> Res<bool> {
        if n.is_empty() || n.starts_with(|c: char| c.is_ascii_digit()) || n.contains(|c: char| !c.is_ascii_alphanumeric() && c != '_') { return Err(format!("a name is expected, found {n:?}")) }
        Ok(self.macros.contains_key(n))
    }

    fn define(&mut self, s: &str, line: u32) -> Res<()> {
        let n = s.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(s.len());
        let name = &s[..n];
        at(line, self.known(name))?;
        if name == "defined" { return Err(format!("line {line}: defined can't be a macro")) }
        let mut rest = &s[n..];
        let mut params = None;
        if let Some(r) = rest.strip_prefix('(') {
            let (p, r) = r.split_once(')').ok_or_else(|| format!("line {line}: ) expected"))?;
            let v: Vec<&str> = if p.trim().is_empty() { vec![] } else { p.split(',').map(|x| x.trim()).collect() };
            for (i, x) in v.iter().enumerate() {
                at(line, self.known(x))?;
                if v[..i].contains(x) { return Err(format!("line {line}: parameter {x} is there twice")) }
            }
            params = Some(v.into_iter().map(Name::from).collect());
            rest = r;
        }
        let body: Vec<Tok> = lex_from(rest, self.charset, line, false)?.into_iter().map(|t| t.0).collect();
        if body.contains(&Tok::Op("#")) { return Err(format!("line {line}: # and ## in macros are not supported")) }
        if let Some(o) = self.macros.get(name) && (o.params != params || o.body != body) { return Err(format!("line {line}: {name} is defined already, with another value")) }
        self.macros.insert(name.into(), Macro { params, body });
        Ok(())
    }

    /// Code between two directives.
    fn code(&mut self, s: &str, line: u32) -> Res<()> {
        let t = lex_from(s, self.charset, line, true)?;
        let t = self.expand(t)?;
        self.out.extend(t);
        Ok(())
    }

    fn expand(&mut self, t: Vec<Place>) -> Res<Vec<Place>> {
        if self.macros.is_empty() { return Ok(t) }
        Ok(self.replace(t.into_iter().map(|(t, l)| (t, l, None)).collect(), 0)?.into_iter().map(|(t, l, _)| (t, l)).collect())
    }

    fn replace(&mut self, mut todo: VecDeque<Hidden>, depth: usize) -> Res<Vec<Hidden>> {
        let mut out = vec![];
        while let Some((t, line, hide)) = todo.pop_front() {
            let name = match &t { Tok::Name(n) if !came_from(&hide, n) && self.macros.contains_key(n) => n.clone(), _ => { out.push((t, line, hide)); continue } };
            let mut args: Vec<Vec<Hidden>> = vec![];
            if let Some(params) = self.macros[&name].params.clone() {
                // without parentheses it is just a name
                if !matches!(todo.front(), Some((Tok::Op("("), ..))) { out.push((t, line, hide)); continue }
                if depth >= DEPTH { return Err(format!("line {line}: {name}: macros are nested too deep")) }
                todo.pop_front();
                args.push(vec![]);
                let mut open = 0;
                loop {
                    let Some(x) = todo.pop_front() else { return Err(format!("line {line}: {name}(...) has no end")) };
                    match x.0 {
                        Tok::Op(")") if open == 0 => break,
                        Tok::Op(",") if open == 0 => { args.push(vec![]); continue }
                        Tok::Op("(") => open += 1,
                        Tok::Op(")") => open -= 1,
                        Tok::Hash(_) => return Err(format!("line {}: a line with # inside of {name}(...)", x.1)),
                        _ => {}
                    }
                    args.last_mut().unwrap().push(x);
                }
                if params.is_empty() && args.len() == 1 && args[0].is_empty() { args.clear() }
                if args.len() != params.len() { return Err(format!("line {line}: {name} takes {} arguments, not {}", params.len(), args.len())) }
                for a in &mut args { *a = self.replace(std::mem::take(a).into(), depth + 1)? }
            }
            let m = &self.macros[&name];
            let hide = Some(Rc::new(From { name: name.clone(), before: hide }));
            let mut new: Vec<Hidden> = vec![];
            for b in &m.body {
                match m.params.iter().flatten().position(|p| matches!(b, Tok::Name(n) if n == p)) {
                    Some(k) => new.extend(args[k].iter().cloned()),
                    None => new.push((b.clone(), line, hide.clone())),
                }
                if self.made + new.len() > MOST { return Err(format!("line {line}: {name} becomes too long")) }
            }
            self.made += new.len();
            for x in new.into_iter().rev() { todo.push_front(x) }
        }
        Ok(out)
    }

    fn condition(&mut self, s: &str, line: u32) -> Res<bool> {
        let t = lex_from(s, self.charset, line, false)?;
        // `defined X` comes before macros are replaced
        let mut v = vec![];
        let mut i = 0;
        while i < t.len() {
            if t[i].0 != Tok::Name("defined".into()) { v.push(t[i].clone()); i += 1; continue }
            let bracket = matches!(t.get(i + 1), Some((Tok::Op("("), _)));
            i += 1 + bracket as usize;
            let Some((Tok::Name(n), _)) = t.get(i) else { return Err("a name is expected after defined".into()) };
            v.push((Tok::Int(self.macros.contains_key(n) as i64, false, false), line));
            i += 1;
            if bracket { if !matches!(t.get(i), Some((Tok::Op(")"), _))) { return Err(") expected after defined".into()) } i += 1 }
        }
        let v = self.expand(v)?;
        let mut m = Math { t: v.into_iter().map(|t| t.0).collect(), at: 0, depth: 0 };
        let r = m.choice(true)?;
        if m.at < m.t.len() { return Err("the condition of #if can't be read".into()) }
        Ok(r != 0)
    }
}

/// The value of a condition. `live`: it counts, a division by zero in it is an error.
struct Math { t: Vec<Tok>, at: usize, depth: usize }

impl Math {
    fn eat(&mut self, o: &str) -> bool { let r = matches!(self.t.get(self.at), Some(Tok::Op(p)) if *p == o); self.at += r as usize; r }

    fn choice(&mut self, live: bool) -> Res<i64> {
        self.depth += 1;
        if self.depth > 200 { return Err("the condition is nested too deep".into()) }
        let c = self.binary(0, live)?;
        let r = if self.eat("?") {
            let a = self.choice(live && c != 0)?;
            if !self.eat(":") { return Err(": expected in the condition".into()) }
            let b = self.choice(live && c == 0)?;
            if c != 0 { a } else { b }
        } else { c };
        self.depth -= 1;
        Ok(r)
    }

    fn binary(&mut self, level: usize, live: bool) -> Res<i64> {
        const LEVELS: [&[&str]; 10] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<=", ">=", "<", ">"], &["<<", ">>"], &["+", "-"], &["*", "/", "%"]];
        let Some(ops) = LEVELS.get(level) else { return self.single(live) };
        let mut a = self.binary(level + 1, live)?;
        while let Some(o) = ops.iter().find(|o| self.eat(o)) {
            let b = self.binary(level + 1, live && match *o { "||" => a == 0, "&&" => a != 0, _ => true })?;
            a = match *o {
                "||" => (a != 0 || b != 0) as i64, "&&" => (a != 0 && b != 0) as i64,
                "|" => a | b, "^" => a ^ b, "&" => a & b, "==" => (a == b) as i64, "!=" => (a != b) as i64,
                "<=" => (a <= b) as i64, ">=" => (a >= b) as i64, "<" => (a < b) as i64, ">" => (a > b) as i64,
                "<<" => a.wrapping_shl(b as u32), ">>" => a.wrapping_shr(b as u32), "+" => a.wrapping_add(b), "-" => a.wrapping_sub(b), "*" => a.wrapping_mul(b),
                _ if b == 0 => if live { return Err("division by zero in #if".into()) } else { 0 },
                "/" => a.wrapping_div(b), _ => a.wrapping_rem(b),
            };
        }
        Ok(a)
    }

    fn single(&mut self, live: bool) -> Res<i64> {
        let mut signs = vec![];
        while let Some(o) = ["!", "~", "-", "+"].into_iter().find(|o| self.eat(o)) { signs.push(o) }
        let mut v = if self.eat("(") {
            let v = self.choice(live)?;
            if !self.eat(")") { return Err(") expected in the condition".into()) }
            v
        } else {
            let t = self.t.get(self.at).cloned();
            self.at += 1;
            match t {
                // the lexer gives 32-bit values their sign
                Some(Tok::Int(v, _, false)) => v as u32 as i64,
                Some(Tok::Int(v, ..)) => v,
                Some(Tok::Char(c)) => c as i64,
                // constants of the games are known, everything else is 0
                Some(Tok::Name(n)) => crate::hosts::Constants::all().value(&n).unwrap_or(0),
                _ => return Err("the condition of #if can't be read".into()),
            }
        };
        for o in signs.into_iter().rev() { v = match o { "!" => (v == 0) as i64, "~" => !v, "-" => v.wrapping_neg(), _ => v } }
        Ok(v)
    }
}
