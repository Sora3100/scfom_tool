//! Decompiles SCFOM scripts of the Tales of games to C and compiles them back.

mod ast;
mod build;
mod charset;
mod codegen;
pub mod format;
mod hosts;
mod infer;
mod isa;
mod low;
mod lower;
pub mod memory;
pub mod module;
mod names;
mod parse;
mod pre;
mod print;
mod script;
mod tree;
mod wide;

/// Turns a panic into an error: a file nobody has seen yet must not end the program.
pub fn guarded<T>(f: impl FnOnce() -> format::Res<T>) -> format::Res<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| Err("internal error, please report this file".into()))
}
