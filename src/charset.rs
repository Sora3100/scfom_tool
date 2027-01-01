//! How the text of a script is stored.

use crate::hosts::Game;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The game's characters in the order of their codes, and the codes by character.
pub struct Table { chars: Vec<char>, codes: HashMap<char, [u8; 2]> }

#[derive(Clone, Copy, Default)]
pub enum Charset { #[default] Utf8, Sjis, Own(&'static Table) }

/// Codes have 0x99..0xa0 or 0xe0.. as the first byte, the second byte is one of 187.
const ROW: usize = 187;
fn code(n: usize) -> [u8; 2] {
    let (row, i) = ((n / ROW) as u8, (n % ROW) as u8 + 0x40);
    let i = i + (i >= 0x5c) as u8;
    [if row < 7 { 0x99 + row } else { 0xe0 - 7 + row }, i + (i >= 0x7f) as u8]
}

impl Table {
    fn new(text: &str) -> Table {
        let chars: Vec<char> = text.chars().filter(|c| !matches!(c, '\n' | '\r')).collect();
        let mut codes = HashMap::new();
        for (n, &c) in chars.iter().enumerate() { codes.entry(c).or_insert(code(n)); }
        Table { chars, codes }
    }
    fn char(&self, b: [u8; 2]) -> Option<char> {
        let row = match b[0] { 0x99..0xa0 => b[0] - 0x99, 0xe0.. => b[0] - 0xe0 + 7, _ => return None } as usize;
        let i = match b[1] { 0x40..=0x5b => 0x40, 0x5d..=0x7e => 0x41, 0x80..=0xfc => 0x42, _ => return None };
        self.chars.get(row * ROW + (b[1] - i) as usize).copied()
    }
}

impl Charset {
    pub fn of(game: Game) -> Option<Charset> {
        static TABLES: [OnceLock<Table>; 2] = [OnceLock::new(), OnceLock::new()];
        let (n, text) = match game { Game::Rebirth => (0, include_str!("../hosts/rebirth_text.txt")), Game::Destiny2 => (1, include_str!("../hosts/destiny2_text.txt")), _ => return None };
        Some(Charset::Own(TABLES[n].get_or_init(|| Table::new(text))))
    }

    /// The character at the start of `b` and its length, if it reads back as the same bytes.
    pub fn first(self, b: &[u8]) -> Option<(char, usize)> {
        if b[0] < 128 { return Some((b[0] as char, 1)) }
        // half-width characters as in Shift-JIS
        if let (Charset::Own(_), 0xa1..0xe0) = (self, b[0]) { return char::from_u32(0xff61 + (b[0] - 0xa1) as u32).map(|c| (c, 1)) }
        (1..=b.len().min(4)).find_map(|n| {
            let c = match self {
                Charset::Own(t) => t.char(b[..n].try_into().ok()?)?,
                Charset::Sjis => one(&encoding_rs::SHIFT_JIS.decode_without_bom_handling_and_without_replacement(&b[..n])?)?,
                Charset::Utf8 => one(std::str::from_utf8(&b[..n]).ok()?)?,
            };
            (self.encode(c).as_deref() == Some(&b[..n])).then_some((c, n))
        })
    }

    pub fn encode(self, c: char) -> Option<Vec<u8>> {
        let mut b = [0; 4];
        let s = c.encode_utf8(&mut b);
        match self {
            _ if c.is_ascii() => Some(s.as_bytes().to_vec()),
            Charset::Utf8 => Some(s.as_bytes().to_vec()),
            Charset::Sjis => { let (v, _, bad) = encoding_rs::SHIFT_JIS.encode(s); (!bad).then(|| v.into_owned()) }
            Charset::Own(_) if (0xff61..0xffa0).contains(&(c as u32)) => Some(vec![(c as u32 - 0xff61) as u8 + 0xa1]),
            Charset::Own(t) => t.codes.get(&c).map(|c| c.to_vec()),
        }
    }
}

fn one(s: &str) -> Option<char> { let mut c = s.chars(); let r = c.next()?; c.next().is_none().then_some(r) }
