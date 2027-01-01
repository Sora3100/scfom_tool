# scfom_tool

Decompiles the SCFOM scripts of the Tales of games to C and compiles them back. A script that is decompiled and
compiled again without a change gives the same bytes.

| Game | Files | Platforms | SCFOM |
|---|---|---|---|
| Tales of Destiny 2 | `SFM_` | PS2, PSP | 1.02 |
| Tales of Rebirth | `SFM2` | PS2, PSP | 2.01 |
| Tales of Vesperia | `SCFOMBIN` (`.scr`) | Xbox 360 (effects only), PS3, PC (Definitive Edition) | 3.01 |
| Tales of Xillia, Xillia 2 | `SCFOMBIN` (`.SFB`, `.MNUSCB`) | PS3, PC (Xillia Remastered) | 3.16 |

Vesperia's scenes are in another format (TSS), which `cscript_tool` handles. The Xbox 360 version also has the scripts of battles
as TSS. Its SCFOM files are built like those of the PS3, so the texts say `ps3`.
Rebirth's scripts are built the same way on PS2 and PSP, so their texts say `ps2` for both; Destiny 2 has `ps2` and `psp`.

## Use

```
scfom_tool BTL_AI_JUD.SFB                 writes BTL_AI_JUD.SFB_dec next to it
scfom_tool BTL_AI_JUD.SFB_dec             writes BTL_AI_JUD.sfb
scfom_tool scripts -o text                a folder: scripts are decompiled, texts compiled, subfolders kept
scfom_tool -c scripts -o out              only compiles (-d: only decompiles)
scfom_tool -t pc BTL_AI_JUD.SFB_dec       compiles for another platform (ps3, pc, vesperia_pc, ps2, psp)
scfom_tool -D DEBUG -D LEVEL=2 a.sfb_dec  defines macros for #ifdef and #if
scfom_tool -c -t ps3 a.sfb -o b.sfb       converts a compiled script
scfom_tool --verify scripts               checks that scripts compile back to the same bytes
```

Compiled files get the ending `.sfb` (Xillia, Xillia 2), `.scr` (Vesperia, Rebirth) or `.sfm` (Destiny 2). Files that exist are
only overwritten with `-f`. The kind of a file is told by its content, not by its name. Conversion changes the
format only; it does not make a script of one release fit the functions or data of another.

## The text

It is C with the types `s8 u8 s16 u16 int u32 s64 u64 float`, UTF-8 text and the game's functions by name.
Names of variables, structs and the script's own functions are not in the files. They are made up from what the script
does with them and can be renamed freely: a value that goes to `btl_set_param_i(..., BUPI_TARGET, ...)` is called
`target`, a function that waits for a motion `wait_motion_1a2c`. The number at the end is its position in the code.
`argN`, `varN`, `field_N` and `func_N` are left where nothing is known. Many functions only call another one; they are
like that in the games' scripts and are named after what they call.

Structures of Xillia Remastered that a script uses have their original names and members, such as the events and commands
of the menus (`SEventInput`, `SMenuGrowthCommandCameraZoom`).

A game function without a known name is written with its number; Destiny 2 has no list of names.

Constants of the games are written by name, and the `enum`s a script uses are printed at its start. The names are
those of Xillia Remastered. The PS3 version of Xillia has the same numbers, Xillia 2 has other ones for some things, and
their files can't be told apart: say which game it is with `-g xillia` or `-g xillia2`, or only what fits both is named.
Vesperia only uses the few that are the same there. The few of Rebirth
(`hosts/rebirth_constants.txt`) come from comparing a script's source with its compiled form. All of them can be used in
new code without the `enum`, and scripts can have `enum`s of their own.
A number made of several flags has their names in a comment: `0x11400 /* SWF_NO_LINE_LOOP | ... */`.
A list of whole numbers with a float among them shows it in a comment: `0x42b40000 /* 90.0f */`.

New code can use the C preprocessor: `#define` (with and without parameters) and `#undef`, `#if`, `#ifdef`, `#ifndef`,
`#elif`, `#else`, `#endif`, `defined`, `#include "file"` (next to the file it is written in), `#pragma once` and `#error`.
Constants of the games count in `#if`, names of an `enum` in the script do not. `#` and `##` in macros and `...` as a
parameter are not supported. The first line `#pragma scfom ...` can't depend on an `#if` or come from an included file.
Compiled scripts hold nothing of all this, so decompiled ones never have it.

Things C can't say are written as pragmas. They only matter for getting the same bytes back, except for the first
line, `export` and the resources; new code needs none of them.

| | |
|---|---|
| `#pragma scfom 3.16 xillia ps3 ...` | first line: SCFOM version, game, platform |
| `export(5) void f(void)` | function the game calls by this number |
| `#resource "..."`, `#string "..."` | text that no code refers to |
| `resource("...")` | text in the resource table |
| `#pragma file own_texts=1` | the code has a copy of a text for every use, as in files of the Xbox 360; otherwise it shares them |
| `#pragma file`, `layout`, `pointers`, `strings`, `align`, `gap`, `tail` | how the file is laid out |
| `#pragma release a b` | order in which variables are freed |
| `#pragma unused_code N` | code behind the end of a function |
| `#pragma leftover ...` | bytes the game never reads (Destiny 2) |

## Build

`cargo build --release` (Rust 1.88 or newer), any platform. The tool limits itself to 350 MB of memory.
On GitHub: Actions, Build, Run workflow; it runs only when started by hand. It builds for Windows and Linux (x64 and ARM64) and macOS
(one program for Intel and Apple Silicon).

## Tests

`project.json` declares them. `tests/cli.py` needs no game data; the `exact_*` jobs run `--verify` over scripts from the games,
which are not part of this repository. `tools/*_collect.py` collect them from game files.

## Functions of the games

`docs/functions_*.md` lists the functions a script can call with their arguments: [Xillia and Xillia 2](docs/functions_xillia.md),
[Vesperia](docs/functions_vesperia.md), [Rebirth](docs/functions_rebirth.md), [Destiny 2](docs/functions_destiny2.md). They are
made by `tools/function_docs.py` from `hosts/signatures.txt`, `hosts/arguments.txt`, the code of the PC version of Xillia
(`tools/function_pc.py`) and the calls in all scripts (`tools/function_usage.py`).

## Names

`hosts/signatures.txt` says what the arguments and results of the games' functions mean. The names of variables and
functions come from it, so a line added there improves every script that uses the function. `hosts/same_functions.md`
tells functions apart that do nearly the same.

`hosts/xillia.h` (Xillia) and `hosts/vectors.h` (Vesperia) have the structures these functions use. Names of structures,
members and constants of Xillia are those of the PC version; `hosts/xillia_constants.txt` is made by
`tools/constants.py`. Of `Global` and `EffectUserBuffer` a decompiled script shows only the members it uses, the rest is
in `hosts/xillia.h`. Xillia 2 has its own battle event (`BattleEvent2`) and otherwise only gets the names that are certain to be the same there.

Vesperia's constants, structures and part of its argument names (`hosts/vesperia_constants.txt`, `hosts/vesperia.h`,
`hosts/vesperia_signatures.txt`) are made by `tools/vesperia_names.py` from the list of `cscript_tool`: the game's scenes and the
battles of the Xbox 360 are in that tool's format, with the same functions.

The names of the games' functions are in the games: Vesperia's in the PC version's program, those of Xillia in the PC version's
classes, and Rebirth's in a second program on the PSP disc, which still has its symbols (`tools/rebirth_names.py` reads them).
Where a game uses a name twice, the second one ends with `_2`, because C needs different names.

The games have no names for the functions of Destiny 2 and those in `hosts/rebirth_effect.txt`; they are named after what
their code does, or `host_` and the number where that is unclear.

`hosts/shapes.txt` has structures of the scripts themselves, such as the lists of effects to start at a certain frame,
for all games. No game has names for these and most of their members: they are named after what the scripts do with them.
A structure only gets such names if its members fit and the functions around it call the game functions listed there.
The same goes for the members `accel`, `offset`, `corners`, `parent`, `count`, `color`, `size`, `stage` and `buttons` in
`hosts/rebirth.h`. Members whose use is unclear keep their place as name (`field_1c`).

`hosts/*_text.txt` are the character tables of Rebirth and Destiny 2.

## Licence

Copyright (c) 2026 Sora3100. GNU General Public License, version 3 only: see `LICENSE`. It covers this tool, not the games:
their scripts, and texts decompiled from them, belong to their owners.
