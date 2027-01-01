//! The C program: what the decompiler writes and the parser reads.

use std::collections::HashMap;
use std::rc::Rc;

pub type Name = Rc<str>;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Ty {
    Void,
    /// bytes, signed
    Int(u8, bool),
    Float,
    Ptr(Rc<Ty>),
    /// element, count (0: from the initial value)
    Array(Rc<Ty>, u32),
    /// index into `Module::structs`
    Struct(usize),
    /// Function with this result type.
    Func(Rc<Ty>),
    /// Host function (a number, called through the game).
    Host(Rc<Ty>),
}

pub const INT: Ty = Ty::Int(4, true);
pub const UINT: Ty = Ty::Int(4, false);

impl Ty {
    pub fn ptr(self) -> Ty { Ty::Ptr(self.into()) }
    pub fn scalar(&self) -> bool { matches!(self, Ty::Int(..) | Ty::Float | Ty::Ptr(_)) }
    /// Class of a value of this type on the stack.
    pub fn class(&self) -> u8 {
        match self {
            Ty::Float => 2,
            Ty::Int(_, false) => 1,
            _ => 0,
        }
    }
    /// Kind of a variable of this type in memory.
    pub fn kind(&self) -> u8 {
        match self {
            Ty::Int(n, s) => (match n { 1 => 4, 2 => 8, 4 => 12, _ => 16 }) + !s as u8,
            Ty::Float => 14,
            _ => 12,
        }
    }
    pub fn of_kind(k: u8) -> Ty {
        match k {
            2 | 14 => Ty::Float,
            0..=3 => Ty::Int(4, k == 0),
            _ => Ty::Int(match k >> 2 { 1 => 1, 2 => 2, 3 => 4, _ => 8 }, k & 1 == 0),
        }
    }
}

pub type X = Box<E>;

#[derive(Clone, PartialEq, Debug)]
pub enum E {
    /// value, unsigned, 64 bit
    Int(i64, bool, bool),
    Float(u32),
    Str(Rc<[u8]>),
    /// 2.01: a string (the last one) and those without a use that come before it
    Resource(Vec<Rc<[u8]>>),
    Name(Name),
    /// `calc` operation: NEG, 13 (~), NOT
    Un(u8, X),
    Deref(X),
    Addr(X),
    /// after the value is read, decrement
    IncDec(bool, bool, X),
    Bin(u8, X, X),
    And(Vec<E>),
    Or(Vec<E>),
    Assign(u8, X, X),
    /// a = {...}
    AssignList(X, Vec<Init>),
    Cond(X, X, X),
    /// 1.02: the size of a variable; the code computes its address first
    SizeOf(X),
    Comma(Vec<E>),
    Call(X, Vec<E>),
    Cast(Ty, X),
    Index(X, X),
    Member(X, Name),
    Arrow(X, Name),
    /// (T){...}
    Compound(Ty, Vec<Init>),
}

#[derive(Clone, PartialEq, Debug)]
pub enum Init {
    Expr(E),
    List(Vec<Init>),
    /// Member without a value.
    Skip,
    /// `.name = value`
    Named(Name, Box<Init>),
}

#[derive(Clone, PartialEq, Debug)]
pub struct Var { pub ty: Option<Ty>, pub name: Name, pub init: Option<Init>, /// Read directly by operators (3.01).
    pub register: bool }

#[derive(Clone, PartialEq, Debug)]
pub enum Stmt {
    Decl(Var),
    Block(Vec<Stmt>),
    Expr(E),
    Return(Option<E>),
    If(Vec<(E, Vec<Stmt>)>, Option<Vec<Stmt>>),
    While(E, Vec<Stmt>),
    For { init: Option<Box<Stmt>>, cond: Option<E>, inc: Option<E>, body: Vec<Stmt> },
    DoWhile(Vec<Stmt>, E),
    Switch(E, Vec<Stmt>),
    Case(E, Option<E>),
    Default,
    Break,
    Continue,
    Goto(Name),
    Label(Name),
    /// Strings without a use, at their place among the others.
    Text(Vec<Rc<[u8]>>),
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct StructDef { pub name: Name, pub fields: Vec<Field>, pub size: u32, pub align: u32 }
#[derive(Clone, PartialEq, Debug)]
pub struct Field { pub name: Name, pub ty: Ty, pub off: u32 }

#[derive(Clone, PartialEq, Debug)]
pub struct Func {
    pub name: Name,
    pub ret: Ty,
    pub params: Vec<(Name, Ty)>,
    pub body: Vec<Stmt>,
}


/// Types known to a script.
#[derive(Clone, Default, Debug)]
pub struct Types { pub structs: Vec<StructDef> }

impl Types {
    pub fn size(&self, t: &Ty) -> u32 {
        match t {
            Ty::Void | Ty::Func(_) | Ty::Host(_) => 1,
            Ty::Int(n, _) => *n as u32,
            Ty::Float | Ty::Ptr(_) => 4,
            Ty::Array(e, n) => self.size(e) * n,
            Ty::Struct(s) => self.structs[*s].size,
        }
    }
    pub fn align(&self, t: &Ty) -> u32 {
        match t {
            Ty::Array(e, _) => self.align(e),
            Ty::Struct(s) => self.structs[*s].align,
            Ty::Int(8, _) => 8,
            t => self.size(t).max(1),
        }
    }
    pub fn field(&self, t: &Ty, name: &str) -> Option<&Field> {
        let Ty::Struct(s) = t else { return None };
        self.structs[*s].fields.iter().find(|f| &*f.name == name)
    }
    /// A structure of the given size with all gaps between the members filled.
    pub fn filled(&self, name: Name, members: Vec<Field>, size: u32) -> StructDef {
        let mut fields = vec![];
        let (mut end, mut align) = (0, 1);
        for f in members {
            let a = self.align(&f.ty);
            crate::infer::pad(&mut fields, &mut end, f.off, a);
            align = align.max(a);
            end = f.off + self.size(&f.ty);
            fields.push(f);
        }
        if size.is_multiple_of(4) { align = align.max(4) }
        crate::infer::pad(&mut fields, &mut end, size, align);
        let align = fields.iter().map(|f| self.align(&f.ty)).max().unwrap_or(1);
        StructDef { name, fields, size, align }
    }
    /// Lays out the members in order.
    pub fn layout(&self, name: Name, fields: Vec<(Name, Ty)>) -> StructDef {
        let mut d = StructDef { name, fields: vec![], size: 0, align: 1 };
        for (name, ty) in fields {
            let a = self.align(&ty);
            let off = d.size.next_multiple_of(a);
            d.size = off + self.size(&ty);
            d.align = d.align.max(a);
            d.fields.push(Field { name, ty, off });
        }
        d.size = d.size.next_multiple_of(d.align);
        d
    }
}

/// What a name outside of functions means.
#[derive(Clone, Debug)]
pub enum Sym {
    /// position in the data section
    Global(u32, Ty),
    /// key given to `FnAddr`, result type
    Func(u32, Ty),
    Host(u32, Ty),
}

pub type Syms = HashMap<Name, Sym>;
