//! Names of the functions the games offer to their scripts (`hosts/*.txt`).

use crate::ast::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Game { Xillia, Vesperia, Rebirth, Destiny2 }

impl Game {
    pub fn word(self) -> &'static str { match self { Game::Xillia => "xillia", Game::Vesperia => "vesperia", Game::Rebirth => "rebirth", Game::Destiny2 => "destiny2" } }
    pub fn read(w: &str) -> Option<Game> { [Game::Xillia, Game::Vesperia, Game::Rebirth, Game::Destiny2].into_iter().find(|g| g.word() == w) }
    /// Ending of the game's own script files.
    pub fn ending(self) -> &'static str { match self { Game::Xillia => "sfb", Game::Vesperia | Game::Rebirth => "scr", Game::Destiny2 => "sfm" } }
    /// Whether two games have such scripts.
    pub fn both(self) -> bool { self == Game::Xillia }
    fn list(self) -> &'static str { match self { Game::Xillia => include_str!("../hosts/xillia.txt"), Game::Vesperia => include_str!("../hosts/vesperia.txt"), Game::Rebirth => include_str!("../hosts/rebirth.txt"), Game::Destiny2 => include_str!("../hosts/destiny2.txt") } }
}

/// What the second argument of an interrupt function points to, by kind of interrupt, and the structures scripts keep in the memory of their gadget (function that gives it).
pub const EVENTS: &[(i64, &str)] = &[(1, "ScopeEvent"), (2, "BattleEvent"), (BATTLE2, "BattleEvent2"), (3, "BootEvent"), (4, "LoadCompleteEvent"), (6, "DrawEvent"), (7, "DrawEvent"), (8, "SaveEvent"), (9, "ChangeMapEvent"), (10, "ConversationEvent")];
/// The same for the function of a menu that gets its events.
pub const MENU_EVENTS: &[(i64, &str)] = &[(10, "SEventSystemCallbackFrameworkScript"), (100, "SEventInput"), (200, "SEventDirect"), (201, "SEventDirect"), (202, "SEventDirect"), (203, "SEventDirect"),
    (204, "SEventDirect"), (205, "SEventDirect"), (206, "SEventDirect"), (207, "SEventDirect"), (300, "SEventFocus"), (301, "SEventFocus"), (302, "SEventFocus"), (303, "SEventFocus"),
    (350, "SEventCursor"), (351, "SEventCursor"), (10005, "SEventGrowthMenuCollision"), (10006, "SEventGrowthMenuCollision"), (10007, "SEventGrowthMenuCollision"),
    (10010, "SEventGrowthMenuUpdateDisplay"), (10011, "SEventGrowthMenuUpdateExplain"), (10012, "SEventGrowthMenuSystemWindow"), (10013, "SEventGrowthMenuUpdateProfile"),
    (10020, "SEventGrowthMenuSE"), (10030, "SEventGrowthRelease"), (10031, "SEventGrowthRelease")];
type Kinds = &'static [(i64, &'static str)];
/// Structures with a pointer to data that depends on a kind: positions of the kind and of the pointer, what is there.
pub const COMMANDS: &[(&str, i32, u32, Kinds)] = &[("SMenuGrowthCommand", 0, 4, GROWTH_COMMANDS), ("SMenuControlCreateData", 4, 8, CONTROL_ARGUMENTS)];
const CONTROL_ARGUMENTS: Kinds = &[(1, "SMenuControlCursorArgument"), (2, "SMenuControlListArgument"), (3, "SMenuControlStringArgument"), (4, "SMenuControlGaugeArgument"), (5, "SMenuControlScrollBarArgument"), (6, "SMenuControlHexagonArgument")];
const GROWTH_COMMANDS: Kinds = &[(1, "SMenuGrowthCommandStartup"), (2, "SMenuGrowthCommandClose"), (3, "SMenuGrowthCommandRelease"), (4, "SMenuGrowthCommandChangeOrbSheet"), (5, "SMenuGrowthCommandChangeCharacter"),
    (6, "SMenuGrowthCommandAbsorbCursor"), (7, "SMenuGrowthCommandAutoNavigation"), (8, "SMenuGrowthCommandAutoNavigation"), (9, "SMenuGrowthCommandAutoNavigation"), (10, "SMenuGrowthCommandAutoNavigation"),
    (11, "SMenuGrowthCommandAbsorbCurrentCursor"), (12, "SMenuGrowthCommandCameraZoom"), (13, "SMenuGrowthCommandChangeOrbSheet"), (18, "SMenuGrowthCommandWarpCursor")];
/// The number of the function of a menu that gets its events.
pub const MENU_HANDLER: u16 = 10;
/// Battles of Xillia 2, whose files look like those of Xillia on the PS3.
pub const BATTLE2: i64 = -2;
pub const BUFFERS: (u32, &[&str]) = (85, &["EffectUserBuffer", "EncountSymbolBuffer"]);
/// Structures too long to print where a script uses few of their members.
pub const LONG: &[&str] = &["Global", "EffectUserBuffer"];

/// What is known about the structures of a game: their declarations, the host functions that return one and those that take one.
/// Structures at an address: function, value of argument 1 if it matters, argument, structure.
type Taken = (u32, Option<i64>, usize, &'static str);

/// Stands for a text where a structure is named.
pub const TEXT: &str = "char";

pub fn known(g: Game, first: bool, hosts: &Hosts) -> (&'static str, Vec<(u32, &'static str)>, Vec<Taken>) {
    match g {
        Game::Rebirth => (include_str!("../hosts/rebirth.h"), vec![(1024, "ENV")], vec![(10, None, 0, "MG1EFF")]),
        Game::Destiny2 => ("", vec![], vec![]),
        _ => {
            let mut v: Vec<_> = hosts.all().filter_map(|(id, n, _)| Some((id, signatures(g).get(&**n)?))).flat_map(|(id, s)| s.args.iter().enumerate().filter_map(move |(k, a)| Some((id, None, k, a.shape?)))).collect();
            let c = Constants::of(g, first);
            for l in SIGNATURES.lines().filter_map(|l| l.strip_prefix("PARAM_SHAPES ")) {
                let mut w = l.split(' ');
                let (Some(f), Some(e)) = (w.next(), w.next()) else { continue };
                let (Some(id), Some(e)) = (hosts.all().find(|h| &**h.1 == f).map(|h| h.0), c.enums.get(e)) else { continue };
                for (p, s) in w.filter_map(|w| w.split_once('=')) { if let Some(n) = e.names.iter().find(|n| n.1.0.strip_prefix(e.prefix) == Some(p)) { v.push((id, Some(*n.0), 2, s)) } }
            }
            // names the menu functions get are texts
            v.extend(hosts.all().filter(|h| h.1.contains("menu")).filter_map(|(id, n, _)| Some((id, signatures(g).get(&**n)?))).flat_map(|(id, s)| s.args.iter().enumerate().filter(|(_, a)| a.word.ends_with("_name") && a.shape.is_none()).map(move |(k, _)| (id, None, k, TEXT))));
            v.sort();
            if g != Game::Xillia { return (concat!(include_str!("../hosts/vectors.h"), "\n", include_str!("../hosts/vesperia.h")), vec![], v) }
            // the memory of Xillia 2 has another layout
            (include_str!("../hosts/xillia.h"), if first { vec![(8, "Global"), (297, "EncountSymbolStatusData"), (301, "EncountSymbolLayoutData")] } else { vec![] }, v)
        }
    }
}

/// A structure many scripts have, known by what they do with it.
pub struct Shape { pub game: Game, pub name: &'static str, /// game functions its users call
    pub calls: Vec<&'static str>, /// place, name, `~` for a float and `+` for an unsigned number
    pub members: Vec<(u32, &'static str, Option<char>)>, /// places it always has
    pub needed: Vec<u32> }

impl Shape {
    pub fn member(&self, off: u32) -> Option<&'static str> { self.members.iter().find(|m| m.0 == off).map(|m| m.1).filter(|n| *n != "?") }
}

pub fn shapes() -> &'static [Shape] {
    static S: std::sync::OnceLock<Vec<Shape>> = std::sync::OnceLock::new();
    S.get_or_init(|| include_str!("../hosts/shapes.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| {
        let p: Vec<&str> = l.split('|').map(str::trim).collect();
        let place = |o: &str| u32::from_str_radix(o.trim_end_matches('!'), 16).unwrap();
        let each = || p[3].split(',').map(|m| m.trim().split_once(' ').unwrap());
        let members = each().map(|(o, n)| (place(o), n.trim_end_matches(['~', '+']), n.chars().last().filter(|c| matches!(c, '~' | '+')))).collect();
        let needed = each().filter(|m| m.0.ends_with('!')).map(|m| place(m.0)).collect();
        Shape { game: Game::read(p[0]).unwrap(), name: p[1], calls: p[2].split(' ').collect(), members, needed }
    }).collect())
}

pub struct Hosts { list: HashMap<u32, (Name, Ty)> }

impl Hosts {
    pub fn new(g: Game) -> Hosts {
        Hosts::read(g.list())
    }
    /// The other functions of Rebirth, for effects.
    pub fn effects() -> Hosts { Hosts::read(include_str!("../hosts/rebirth_effect.txt")) }
    fn read(list: &str) -> Hosts {
        Hosts { list: list.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
            let mut w = l.splitn(3, ' ');
            let (id, name) = (w.next()?.parse().ok()?, w.next()?);
            let t = match w.next().unwrap_or("int") {
                "float" => Ty::Float, "void" => Ty::Void, "u32" => UINT, "s64" => Ty::Int(8, true), "u64" => Ty::Int(8, false), "char *" => Ty::Int(1, true).ptr(),
                t if t.ends_with('*') => Ty::Void.ptr(),
                _ => INT,
            };
            Some((id, (name.into(), t)))
        }).collect() }
    }
    pub fn name(&self, id: u32) -> Name { self.list.get(&id).map(|h| h.0.clone()).unwrap_or_else(|| format!("host_{id}").into()) }
    pub fn ty(&self, id: u32) -> Option<&Ty> { self.list.get(&id).map(|h| &h.1) }
    pub fn all(&self) -> impl Iterator<Item = (u32, &Name, &Ty)> { self.list.iter().map(|(k, (n, t))| (*k, n, t)) }
}

/// What an argument or a result is.
pub struct Role { pub word: &'static str, pub values: Option<&'static str>, /// named after the constant given as this argument
    pub like: Option<usize>, /// the function writes to it
    pub output: bool, /// structure at the address
    pub shape: Option<&'static str> }
pub struct Signature { pub args: Vec<Role>, pub result: Role }

const SIGNATURES: &str = include_str!("../hosts/signatures.txt");

const XILLIA: &str = include_str!("../hosts/xillia_constants.txt");
const REBIRTH: &str = include_str!("../hosts/rebirth_constants.txt");
const VESPERIA: &str = include_str!("../hosts/vesperia_constants.txt");
/// The one a script belongs to, in battles of all games.
const MYSELF: &str = "enum SELF MY ECharacterId\nMYSELF 2147483647";

fn role(t: &'static str) -> Role {
    let t = t.trim();
    let output = t.starts_with('&');
    let t = t.trim_start_matches('&');
    let (t, shape) = match t.split_once('=') { Some((t, s)) => (t, Some(s)), None => (t, None) };
    if let Some(k) = t.strip_prefix('@') { return Role { word: "", values: None, like: k.parse().ok(), output, shape } }
    let (word, values) = match t.split_once(':') { Some((w, v)) => (w, Some(v)), None => (t, None) };
    Role { word, values, like: None, output, shape }
}

fn read_signatures(t: &'static str) -> HashMap<&'static str, Signature> {
    t.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let (name, rest) = l.split_once('(')?;
        let (args, result) = rest.split_once(')')?;
        Some((name, Signature { args: args.split(',').filter(|a| !a.trim().is_empty()).map(role).collect(), result: role(result) }))
    }).collect()
}

/// What only one game says about a function goes before what is known for all.
fn merge(own: Role, all: Role) -> Role {
    let nothing = |r: &Role| r.like.is_none() && matches!(r.word, "" | "-");
    let (values, shape, output) = (own.values.or(all.values), own.shape.or(all.shape), own.output || all.output);
    let r = if nothing(&own) || own.word == "value" && !nothing(&all) { all } else { own };
    Role { values, shape, output, ..r }
}

pub fn signatures(g: Game) -> &'static HashMap<&'static str, Signature> {
    static ALL: std::sync::OnceLock<HashMap<&'static str, Signature>> = std::sync::OnceLock::new();
    static VESPERIA: std::sync::OnceLock<HashMap<&'static str, Signature>> = std::sync::OnceLock::new();
    if g != Game::Vesperia { return ALL.get_or_init(|| read_signatures(SIGNATURES)) }
    VESPERIA.get_or_init(|| {
        let mut m = read_signatures(SIGNATURES);
        for (n, own) in read_signatures(include_str!("../hosts/vesperia_signatures.txt")) {
            let s = match m.remove(n) {
                Some(all) => {
                    let mut rest = all.args.into_iter();
                    let mut args: Vec<Role> = own.args.into_iter().map(|a| match rest.next() { Some(b) => merge(a, b), None => a }).collect();
                    args.extend(rest);
                    Signature { args, result: merge(own.result, all.result) }
                }
                None => own,
            };
            m.insert(n, s);
        }
        m
    })
}

#[derive(Default)]
struct Enum { prefix: &'static str, /// in the game
    full: &'static str, names: HashMap<i64, (&'static str, &'static str)> }

/// Named numbers of a game.
#[derive(Default)]
pub struct Constants { enums: HashMap<&'static str, Enum>, values: HashMap<&'static str, (i64, &'static str)>, params: HashMap<&'static str, &'static str> }

impl Constants {
    /// What the members of a known structure hold.
    pub fn of_field(&self, structure: &str, field: &str) -> Option<&'static str> {
        SIGNATURES.lines().filter_map(|l| l.strip_prefix("FIELD_VALUES ")?.split_once(' ')).find(|x| x.0 == structure)?.1.split(' ').filter_map(|w| w.split_once(':')).find(|x| x.0 == field).map(|x| x.1).filter(|e| self.enums.contains_key(e))
    }
    /// An initial value as constants, for flags several of them. In code `|` would be a calculation.
    pub fn spell(&self, e: &str, v: i64) -> Option<Vec<&'static str>> {
        if let Some(n) = self.name(e, v) { return Some(vec![n]) }
        if !e.ends_with("_FLAG") || v <= 0 { return None }
        (0..32).filter(|b| v >> b & 1 != 0).map(|b| self.name(e, 1 << b)).collect()
    }
    fn read(take: &dyn Fn(&str) -> bool, lists: &[&'static str]) -> Constants {
        let mut c = Constants::default();
        let mut now = None;
        for l in lists.iter().flat_map(|l| l.lines()).filter(|l| !l.starts_with('#')) {
            let mut w = l.split(' ');
            let (Some(a), Some(b)) = (w.next(), w.next()) else { continue };
            if a == "enum" {
                now = take(b).then_some(b);
                if let Some(n) = now { c.enums.insert(n, Enum { prefix: w.next().unwrap_or(""), full: w.next().unwrap_or(b), ..Default::default() }); }
                continue;
            }
            let Some(e) = now.and_then(|n| c.enums.get_mut(n)) else { continue };
            let v = b.parse().expect("number");
            let short = a.strip_prefix(e.prefix).unwrap_or(a);
            // of a control, a widget, …: what is left says enough
            let short = ["_PARAM_I_", "_PARAM_F_", "_PARAM_S_"].iter().find_map(|p| short.split_once(p)).map_or(short, |x| x.1);
            e.names.insert(v, (a, &*short.to_lowercase().leak()));
            let full = e.full;
            c.values.insert(a, (v, full));
        }
        // a character or the one the script belongs to
        if let Some(s) = c.enums.get("SELF").and_then(|e| e.names.get(&0x7fffffff)).copied() && let Some(e) = c.enums.get_mut("CHARA") { e.names.insert(0x7fffffff, s); }
        if let Some(l) = SIGNATURES.lines().find_map(|l| l.strip_prefix("PARAM_VALUES ")) { c.params = l.split(' ').filter_map(|w| w.split_once(':')).collect(); }
        c
    }
    /// All, for reading texts. Only for the values: games share names of enums, never a name with two values.
    pub fn all() -> &'static Constants { static C: std::sync::OnceLock<Constants> = std::sync::OnceLock::new(); C.get_or_init(|| Constants::read(&|_| true, &[XILLIA, REBIRTH, VESPERIA])) }
    /// Those that are certain for a script. Scripts of Xillia 2 look like those of Xillia on the PS3, but some numbers mean something else there.
    /// `first`: it is known to be Xillia.
    pub fn of(g: Game, first: bool) -> &'static Constants {
        static FIRST: std::sync::OnceLock<Constants> = std::sync::OnceLock::new();
        static SHARED: std::sync::OnceLock<Constants> = std::sync::OnceLock::new();
        static SELF: std::sync::OnceLock<Constants> = std::sync::OnceLock::new();
        static OF_REBIRTH: std::sync::OnceLock<Constants> = std::sync::OnceLock::new();
        static NONE: std::sync::OnceLock<Constants> = std::sync::OnceLock::new();
        match g {
            Game::Xillia if first => FIRST.get_or_init(|| Constants::read(&|_| true, &[XILLIA, REBIRTH])),
            Game::Xillia => SHARED.get_or_init(|| Constants::read(&|e| !SIGNATURES.lines().filter_map(|l| l.strip_prefix("XILLIA_ONLY ")).any(|l| l.split(' ').any(|w| w == e)), &[XILLIA])),
            Game::Vesperia => SELF.get_or_init(|| Constants::read(&|_| true, &[MYSELF, VESPERIA])),
            Game::Rebirth => OF_REBIRTH.get_or_init(|| Constants::read(&|e| ["WAIT", "EFFECT_TYPE", "EFFECT_FLAG", "EFFECT_ALPHA"].contains(&e), &[REBIRTH])),
            _ => NONE.get_or_init(Constants::default),
        }
    }
    fn get(&self, e: &str, v: i64) -> Option<&(&'static str, &'static str)> { self.enums.get(if e == "CHARA" && !self.enums.contains_key(e) { "SELF" } else { e })?.names.get(&v) }
    pub fn name(&self, e: &str, v: i64) -> Option<&'static str> { self.get(e, v).map(|x| x.0) }
    /// Without what all of them begin with, in lower case.
    pub fn lower(&self, e: &str, v: i64) -> Option<&'static str> { self.get(e, v).map(|x| x.1) }
    pub fn value(&self, n: &str) -> Option<i64> { self.values.get(n).map(|x| x.0) }
    /// Its enum and value.
    pub fn origin(&self, n: &str) -> Option<(&'static str, i64, &'static str)> { self.values.get_key_value(n).map(|(n, x)| (x.1, x.0, *n)) }
    pub fn has(&self, n: &str) -> bool { self.values.contains_key(n) }
    /// Constants for the values of a battle parameter.
    pub fn of_param(&self, short: &str) -> Option<&'static str> { self.params.get(&*short.to_uppercase()).copied().filter(|v| *v != "-") }
}
