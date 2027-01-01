//! The command line.


use rayon::prelude::*;
use scfom_tool::{format, guarded, memory, module};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

#[global_allocator]
static MEMORY: memory::Capped = memory::Capped::new(350 << 20);

const HELP: &str = "\
scfom_tool: decompiles SCFOM scripts to C and compiles them back

  scfom_tool [options] <file or folder>...

A script is decompiled, a decompiled text is compiled; folders are searched for both.

  -o, --output <path>   output file, or a folder for more than one input
  -d, --decompile       only decompile
  -c, --compile         only compile
  -t, --target <name>   compile for another platform: ps3, pc or vesperia_pc; psp or ps2 for the older games
                        (together with -c, scripts are converted directly)
  -g <game>             xillia or xillia2: the game PS3 scripts are from. Their files look alike, but some numbers
                        mean something else in Xillia 2; without this only names that fit both are used
  -D <name>[=<value>]   define a macro, as #define at the start of the text would
  -f, --force           overwrite files that exist
      --verify          only check that scripts compile back to the same bytes
  -h, --help            this text

Without -o, NAME.EXT becomes NAME.EXT_dec in the same folder, and NAME.EXT_dec becomes
NAME.sfb (Xillia, Xillia 2), NAME.scr (Vesperia, Rebirth) or NAME.sfm (Destiny 2).

Games: Tales of Destiny 2, Rebirth, Vesperia, Xillia, Xillia 2.";

#[derive(Default)]
struct Options { output: Option<PathBuf>, decompile: bool, compile: bool, verify: bool, force: bool, defines: Vec<String>, target: Option<module::Platform>, /// The game scripts for the PS3 are from: Xillia, or Xillia 2.
    xillia: Option<bool> }

#[derive(Clone, Copy, PartialEq)]
enum Kind { Script, Text }

/// What a file is, by its first bytes.
fn kind(p: &Path) -> Option<Kind> {
    let mut b = vec![];
    fs::File::open(p).ok()?.take(0x1000).read_to_end(&mut b).ok()?;
    if format::is_scfom(&b) { return Some(Kind::Script) }
    String::from_utf8_lossy(&b).lines().any(|l| l.trim_start_matches('\u{feff}').trim_start().starts_with("#pragma scfom")).then_some(Kind::Text)
}

struct Job { path: PathBuf, kind: Kind, /// Position below the folder it was found in.
    below: PathBuf }

fn search(dir: &Path, root: &Path, out: &mut Vec<Job>) -> std::io::Result<()> {
    let mut v: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    v.sort_by_key(|e| e.file_name());
    for e in v {
        let path = e.path();
        if e.file_type()?.is_dir() { search(&path, root, out)?; continue }
        if let Some(kind) = kind(&path) { out.push(Job { below: path.strip_prefix(root).unwrap().parent().unwrap().into(), path, kind }) }
    }
    Ok(())
}

fn decompiled_name(p: &Path) -> String { format!("{}_dec", p.file_name().unwrap().to_string_lossy()) }

fn compiled_name(p: &Path, ending: &str) -> String {
    let n = p.file_name().unwrap().to_string_lossy();
    let n = n.strip_suffix("_dec").unwrap_or(&n);
    format!("{}.{ending}", n.rsplit_once('.').map(|x| x.0).filter(|x| !x.is_empty()).unwrap_or(n))
}

fn verify(b: &[u8], x: Option<bool>) -> format::Res<()> {
    let s = format::Script::parse(b)?;
    let t = module::decompile(&s, x)?;
    let r = module::compile(&t, None).map_err(|e| format!("compile: {e}"))?;
    if r.write() == b { return Ok(()) }
    Err(module::difference(&r, &s).unwrap_or_else(|| "the file layout differs".into()))
}

/// Does one file; gives the path written to.
fn run(j: &Job, o: &Options, many: bool, unclear: &AtomicBool) -> format::Res<Option<PathBuf>> {
    let io = |e: std::io::Error| e.to_string();
    let b = fs::read(&j.path).map_err(io)?;
    if o.verify { return verify(&b, o.xillia).map(|_| None) }
    let place = |name: String| match &o.output {
        Some(d) if many || d.is_dir() => d.join(&j.below).join(name),
        Some(f) => f.clone(),
        None => j.path.with_file_name(name),
    };
    let (path, data) = if j.kind == Kind::Script && !o.compile {
        let t = module::decompile(&format::Script::parse(&b)?, o.xillia)?;
        if o.xillia.is_none() && { let p = module::Props::read(&t)?; p.platform == module::Platform::Ps3 && p.game.both() } { unclear.store(true, Ordering::Relaxed) }
        (place(decompiled_name(&j.path)), t.into_bytes())
    } else {
        let text = if j.kind == Kind::Script { module::decompile(&format::Script::parse(&b)?, o.xillia)? } else { String::from_utf8(b).map_err(|_| "the text is not UTF-8")? };
        let ending = module::Props::read(&text)?.game.ending();
        (place(compiled_name(&j.path, ending)), module::compile_from(&text, o.target, module::Source { path: (j.kind == Kind::Text).then_some(&*j.path), defines: &o.defines })?.write())
    };
    if !o.force && path.exists() { return Err(format!("{} exists already (-f overwrites it)", path.display())) }
    if let Some(d) = path.parent() { fs::create_dir_all(d).map_err(io)? }
    fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(path))
}

fn main() {
    if std::env::var_os("SCFOM_DEBUG").is_none() { std::panic::set_hook(Box::new(|_| {})) }
    let mut o = Options::default();
    let mut inputs: Vec<PathBuf> = vec![];
    let fail = |e: String| -> ! { eprintln!("{e}"); std::process::exit(2) };
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| fail(format!("{} needs a value", a.to_string_lossy())));
        match a.to_str() {
            Some("-o" | "--output") => o.output = Some(value().into()),
            Some("-d" | "--decompile") => o.decompile = true,
            Some("-c" | "--compile") => o.compile = true,
            Some("-f" | "--force") => o.force = true,
            Some("--verify") => o.verify = true,
            Some("-D") => { let v = value(); o.defines.push(v.into_string().unwrap_or_else(|_| fail("-D needs a name".into()))) }
            Some(s) if s.starts_with("-D") => o.defines.push(s[2..].into()),
            Some("-t" | "--target") => { let v = value(); o.target = Some(v.to_str().and_then(module::Platform::read).unwrap_or_else(|| fail(format!("unknown target {}", v.to_string_lossy())))) }
            Some("-g" | "--game") => o.xillia = Some(match value().to_str() { Some("xillia") => true, Some("xillia2") => false, _ => fail("-g needs xillia or xillia2".into()) }),
            Some("-h" | "--help") => { println!("{HELP}"); return }
            Some(s) if s.starts_with('-') && s.len() > 1 => fail(format!("unknown option {s}, -h shows all")),
            _ => inputs.push(a.into()),
        }
    }
    if inputs.is_empty() { println!("{HELP}"); return }
    if o.compile && o.decompile { fail("-c and -d exclude each other".into()) }
    let mut jobs = vec![];
    let mut failed = 0;
    let folder = inputs.iter().any(|p| p.is_dir());
    for p in &inputs {
        if p.is_dir() { if let Err(e) = search(p, p, &mut jobs) { fail(format!("{}: {e}", p.display())) } continue }
        match kind(p) {
            Some(kind) => jobs.push(Job { path: p.clone(), kind, below: PathBuf::new() }),
            None => { eprintln!("{}: {}", p.display(), if p.exists() { "neither an SCFOM script nor a decompiled one" } else { "not found" }); failed += 1 }
        }
    }
    // in folders the options choose; a file given by itself has to fit
    jobs.retain(|j| {
        let fits = if o.verify || o.decompile { j.kind == Kind::Script } else if o.compile { j.kind == Kind::Text || o.target.is_some() } else { true };
        if !fits && !folder { eprintln!("{}: {}", j.path.display(), if j.kind == Kind::Script { "is a compiled script already (-t converts it)" } else { "is a decompiled script" }); failed += 1 }
        fits
    });
    let many = folder || jobs.len() > 1;
    if many && let Some(d) = &o.output && d.is_file() { fail(format!("{} is a file, but there are several inputs", d.display())) }
    let (done, unclear) = (AtomicUsize::new(0), AtomicBool::new(false));
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8);
    rayon::ThreadPoolBuilder::new().num_threads(threads).build_global().expect("threads");
    let bad = jobs.par_iter().filter(|j| match memory::named(&j.path.to_string_lossy(), || guarded(|| run(j, &o, many, &unclear))) {
        Ok(p) => { done.fetch_add(1, Ordering::Relaxed); if !many && let Some(p) = p { println!("{}", p.display()) } false }
        Err(e) => { eprintln!("{}: {e}", j.path.display()); true }
    }).count() + failed;
    if unclear.into_inner() { eprintln!("With -g xillia or -g xillia2 more names are known in scripts of the PS3.") }
    if many || o.verify { println!("{} done, {bad} failed", done.into_inner()) }
    if bad > 0 { std::process::exit(1) }
}
