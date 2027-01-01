"""The command line: what is done with a file, where the result goes, what is never overwritten.

    python tests/cli.py scfom_tool.exe
"""
import os, subprocess, sys, tempfile

TOOL = os.path.abspath(sys.argv[1])
TEXT = '#pragma scfom %s %s %s\n\nint g_count = 3;\nint g_sum = 0;\n\nvoid main(void) {\n\tint i;\n\n\tfor (i = 0; i < g_count; i++) {\n\t\tg_sum += i;\n\t}\n}\n'
XILLIA, VESPERIA, REBIRTH, DESTINY2 = ('3.16', 'xillia', 'ps3'), ('3.01', 'vesperia', 'ps3'), ('2.01', 'rebirth', 'ps2'), ('1.02', 'destiny2', 'ps2')


def run(*a, ok=True):
    r = subprocess.run([TOOL, *a], capture_output=True, text=True, encoding='utf-8')
    assert (r.returncode == 0) == ok, (a, r.returncode, r.stdout, r.stderr)
    return r.stdout + r.stderr


def put(p, b):
    os.makedirs(os.path.dirname(p) or '.', exist_ok=True)
    open(p, 'wb').write(b if isinstance(b, bytes) else b.encode())


def get(p):
    return open(p, 'rb').read()


def preprocessor(plain):
    """Texts with directives that must give the same script as the one without, and errors."""
    head = '#pragma scfom %s %s %s\n' % XILLIA
    body = TEXT.split('\n', 1)[1]
    same = {
        'define': head + '#define COUNT 3\n#define ADD(a, b) a += (b) /* x */\n' + body.replace('= 3', '= COUNT').replace('g_sum += i', 'ADD(g_sum, i)'),
        # a macro over several lines, one in the arguments of another, one that names itself
        'nested': head + '#define TWICE(x) x\n#define ALL(a, \\\n  b) a += b\n#define g_sum g_sum\n' + body.replace('g_sum += i', 'ALL(TWICE(TWICE(g_sum)),\n i)'),
        'if': head + '#if 0\nthis isn\'t code /*\n#else\n*/ "\n#if 1\n#endif\n#elif defined(NO) || !defined NO && (0x10 >> 2) == 4 && (1 ? 2 : 1 / 0) == 2\n' + body + '#else\n#error no\n#endif\n',
        'comment': head + '#if 0 /* a\n#endif */\nnot code\n#endif /* b\n#if */\n' + body,
        'ifdef': head + '#ifdef DEBUG\nint bad = ;\n#endif\n#ifndef DEBUG\n' + body + '#endif',
        'undef': head + '#define g_count 5\n#undef g_count\n' + body,
        'text': head + '#define i "x"\n#undef i\n#define g "g_sum"\n' + body,
        'constant': head + '#if WAIT_ID == 2 && UNKNOWN == 0\n' + body + '#endif\n',
        'include': head + '#include "inc/a.h"\n#include "inc/a.h"\n' + body.replace('= 3', '= COUNT'),
        'include_all': head + '#include <inc/all.h>\n',
    }
    put('pre/inc/a.h', '#pragma once\n#include "../b.h"\nstruct Unused { int x; };\n')
    put('pre/b.h', '#ifndef B\n#define B\n#include "b.h"\n#define COUNT 3\n#endif\n')
    put('pre/inc/all.h', head + body)
    for name, text in same.items():
        put('pre/%s.sfb_dec' % name, text)
        run('pre/%s.sfb_dec' % name)
        assert get('pre/%s.sfb' % name) == plain, name
    # -D
    put('pre/d.sfb_dec', head + '#ifdef DEBUG\n' + body.replace('= 3', '= COUNT') + '#endif\n')
    run('-D', 'DEBUG', '-DCOUNT=3', 'pre/d.sfb_dec')
    assert get('pre/d.sfb') == plain
    put('pre/inc/bad.h', '\nint x = ;\n')
    for text, want in (
        ('#if 1\n', 'line 2: #if without #endif'),
        ('#endif\n', 'line 2: #endif without #if'),
        ('#if 1\n#else\n#else\n#endif\n', 'line 4: #else after #else'),
        ('#error stop here\n', 'line 2: #error stop here'),
        ('#include "none.h"\n', 'none.h not found'),
        ('#include "inc/bad.h"\n', 'bad.h, line 2:'),
        ('#include "../pre/e.sfb_dec"\n', 'includes itself'),
        ('#define A 1\n#define A 2\n', 'line 3: A is defined already'),
        ('#define F(a) a\nint x = F(1, 2);\n', 'line 3: F takes 1 arguments, not 2'),
        ('#define F(a) a\nint x = F(1;\n', 'line 3: F(...) has no end'),
        ('#define F(a) #a\n', 'line 2: # and ##'),
        ('#if 1 / 0\n#endif\n', 'line 2: division by zero'),
        ('#if 1 +\n#endif\n', "line 2: the condition of #if can't be read"),
        ('#define X0 1 1\n' + ''.join('#define X%d X%d X%d\n' % (n, n - 1, n - 1) for n in range(1, 40)) + 'int x = X39;\n', 'becomes too long'),
        ('#define A 1\n\nint x = ;\n', 'line 4: '),
    ):
        put('pre/e.sfb_dec', head + text)
        e = run('pre/e.sfb_dec', ok=False)
        assert want in e, (text[:80], e)


def known_structures():
    """Structures of the game are found again: by interrupt, by parameter, in the memory of all scripts."""
    head = '#pragma scfom 3.16 xillia pc\n\nhost int *get_global() = 8;\n\n'
    put('known.sfb_dec', head + '''struct Boot { u32 result; char *text; int param; };
struct Scope { char *name; int chara; int msg; };
struct Command { int id; int kind; int rest[8]; };
struct All { int unknown[594]; char wait; };

void on_scope(struct Scope *a) { if (a->msg == 1) { printf(a->name); } }

export(65535) void f(int n, int *a) {
	switch (a[0]) {
	case 1: on_scope(a[1]); break;
	case 3: ((struct Boot *)a[1])->result = 1; ((struct All *)get_global())->wait = 1; break;
	}
}

export(1) void g(int group) {
	struct Command c;
	c.id = 83;
	c.kind = 1;
	btl_effect_group_set_param(group, 4100, &c);
}

export(0) void main(void) { }
'''.replace('struct Boot *', 'Boot *').replace('struct Scope *', 'Scope *').replace('struct All *', 'All *').replace('struct Command c', 'Command c'))
    run('known.sfb_dec')
    first = get('known.sfb')
    run('-f', 'known.sfb')
    back = get('known.sfb_dec').decode()
    for want in ('((BootEvent *)args[1])->result = 1', 'ScopeEvent *event_info', '->msg == INTERRUPT_SCOPE_MSG_', 'GroupCommand ', 'EFF_BTC_000}', '.kind = eBTL_EFF_GROUP_COMMAND_KIND_DELETE', '->bBattleEventWaitBoot = 1'):
        assert want in back, (want, back)
    assert 'aRTMapGadgetCtrl' not in back, back
    run('-f', 'known.sfb_dec')
    assert get('known.sfb') == first
    # an element set right after the declaration is no initial value
    put('element.sfb_dec', head + 'export(0) void main(void) {\n\tint c[10];\n\tc[0] = 83;\n\tprintf(c);\n}\n')
    run('element.sfb_dec')
    first = get('element.sfb')
    run('-f', 'element.sfb')
    run('-f', 'element.sfb_dec')
    assert get('element.sfb') == first
    # every use of a text in the code with a copy of its own, while variables share theirs
    put('own.scr_dec', '#pragma scfom 3.01 vesperia ps3 old sjis\n#pragma file own_texts=1\n\nchar *g_a = "ONE";\nchar *g_b = "ONE";\n\nexport(0) void main(void) {\n\tprintf_("ONE");\n\tprintf_("TWO");\n\tprintf_("ONE");\n}\n')
    run('own.scr_dec')
    first = get('own.scr')
    assert first.count(b'ONE\0') == 3 and first.count(b'TWO\0') == 1, first
    run('-f', 'own.scr')
    assert 'own_texts=1' in get('own.scr_dec').decode()
    run('-f', 'own.scr_dec')
    assert get('own.scr') == first
    # a structure of the scripts, known by what they do with it; without that it has no names
    text = '#pragma scfom 3.01 vesperia vesperia_pc old sjis\n\nstruct T { u32 a; int g; float f; u32 on; };\nT g_t[8];\n\nexport(0) void main(void) {\n\tT *p = g_t + 1;\n\tif (p->on && p->f > 1.0f && p->a) { %s(p->g); p->on = 0; }\n\tsuspend(1, 1);\n}\n'
    for call, there in (('btl_boot_effect_group', True), ('btl_is_chara', False)):
        put('shape.scr_dec', text % call)
        run('-f', 'shape.scr_dec')
        first = get('shape.scr')
        run('-f', 'shape.scr')
        back = get('shape.scr_dec').decode()
        assert ('struct TimedGroup {' in back and '->active = 0;' in back) == there, back
        run('-f', 'shape.scr_dec')
        assert get('shape.scr') == first
    # effects of Rebirth have other functions
    put('effect.scr_dec', '#pragma scfom 2.01 rebirth ps2\n\nhost int go() = 3;\n\nint g_a[4] = {1, 2, 3, 4};\n\nexport(0) int main(void) {\n\tgo(g_a, 0);\n\treturn 0;\n}\n')
    run('effect.scr_dec')
    first = get('effect.scr')
    run('-f', 'effect.scr')
    assert 'start_effect(g_' in get('effect.scr_dec').decode(), get('effect.scr_dec').decode()
    run('-f', 'effect.scr_dec')
    assert get('effect.scr') == first


def menus():
    """Events, commands and flags of a menu have the names of the game; Xillia 2 has other numbers for some things."""
    put('menu.mnuscb_dec', '''#pragma scfom 3.16 xillia ps3

struct Event { u32 kind; int *data; };
struct Give { int kind; int *data; };
struct Zoom { u32 a; float b; float c; };

void move(float *a) { printf("%f", a[0]); }

void work(Event *e) {
	switch (e->kind) {
	case 200: move(e->data); break;
	case 10020: printf("%d", e->data[0]); break;
	}
}

export(1) void a(void) { }
export(3) void b(void) { }
export(10) int c(Event *e) { work(e); return 0; }

export(0) void main(void) {
	Zoom z;
	z.a = 1;
	z.b = 2.0f;
	z.c = 3.0f;
	Give g;
	g.kind = 4;
	g.data = (int *)&z;
	command_menu_growth_scene(&g);
	set_message_window_flag(0x22200);
	btl_set_param_i(1, 2, 3);
}
''')
    run('menu.mnuscb_dec')
    first = get('menu.sfb')
    texts = {}
    for game in ('xillia', 'xillia2', None):
        o = run('-f', '-d', *(['-g', game] if game else []), 'menu.sfb')
        assert ('With -g' in o) == (game is None), o
        texts[game] = back = get('menu.sfb_dec').decode()
        for want in ('initialize(void)', 'framework(void)', '(SEventData *', 'case EVENT_TYPE_OPEN:', 'mFrame', 'SMenuGrowthCommandChangeOrbSheet ', '.mFadeFrame = 2.0f', 'MENU_GROWTH_COMMAND_ID_CHANGE_ORB_SHEET', '/* MWF_NO_DRAW_WINDOW | MWF_SET_MESSAGE_SPEED | '):
            assert want in back, (game, want, back)
        run('-f', 'menu.sfb_dec')
        assert get('menu.sfb') == first
        assert '1 done, 0 failed' in run('--verify', *(['-g', game] if game else []), 'menu.sfb')
    assert 'BUPI_' in texts['xillia'] and 'BUPI_' not in texts['xillia2'] and 'BUPI_' not in texts[None], texts
    assert 'needs xillia' in run('-g', 'vesperia', 'menu.sfb', ok=False)


def psp():
    """Destiny 2 on the PSP: other left over bytes, do while, and both indexes of a[i][j] before the address"""
    text = ('#pragma scfom 1.02 destiny2 %s\n\nint g_a[6][4] = {{1, 2, 3, 4}, {5}};\n\nexport(0) int main(void) {\n\tint i = 0;\n\tint j;\n\tint sum = 0;\n'
            '\tdo {\n\t\tfor (j = 0; j < 4; j++) { g_a[i][j] += g_a[i + 1][3]; sum += g_a[j][i] + g_a[2][j]; }\n\t} while (++i < 5);\n\treturn sum;\n}\n')
    for name in ('psp', 'ps2'):
        put(name + '.sfm_dec', text % name)
        run(name + '.sfm_dec')
        assert '1 done, 0 failed' in run('--verify', name + '.sfm')
        run('-d', '-f', name + '.sfm')
        back = get(name + '.sfm_dec').decode()
        assert back.startswith('#pragma scfom 1.02 destiny2 ' + name) and '} while (' in back and '[index][i] += ' in back, back
    assert get('psp.sfm') != get('ps2.sfm')
    for a, b in (('psp', 'ps2'), ('ps2', 'psp')):
        run('-c', '-t', b, a + '.sfm', '-o', 'to_' + b + '.sfm')
        assert get('to_' + b + '.sfm') == get(b + '.sfm'), (a, b)


def test():
    # one text: same folder, the game's ending
    for game, name, want in ((XILLIA, 'a.txt', 'a.sfb'), (VESPERIA, 'B.SCR_dec', 'B.scr'), (REBIRTH, 'c.scr_dec', 'c.scr'), (DESTINY2, 'd.sfm_dec', 'd.sfm')):
        put('one/' + name, TEXT % game)
        run('one/' + name)
        assert os.path.exists('one/' + want), want
    first = get('one/a.sfb')
    assert first[:8] == b'SCFOMBIN'
    # back: the name plus _dec, and the same bytes from it
    run('one/a.sfb')
    os.remove('one/a.sfb')
    run('one/a.sfb_dec')
    assert get('one/a.sfb') == first
    # nothing is overwritten without -f
    put('one/a.sfb', b'mine')
    assert 'exists already' in run('one/a.sfb_dec', ok=False)
    assert get('one/a.sfb') == b'mine'
    run('-f', 'one/a.sfb_dec')
    assert get('one/a.sfb') == first
    # -o: a file for one input, a folder for several
    run('one/a.sfb_dec', '-o', 'x.bin')
    assert get('x.bin') == first
    run('one/a.sfb_dec', 'one/B.scr', '-o', 'many')
    assert sorted(os.listdir('many')) == ['B.scr_dec', 'a.sfb']
    # a folder: every script and text in it, folders kept, other files left alone
    put('tree/s/k.sfb', first)
    put('tree/s/t/l.sfb_dec', TEXT % XILLIA)
    put('tree/note.txt', 'nothing')
    put('tree/empty', b'')
    assert '2 done, 0 failed' in run('tree', '-o', 'out')
    assert sorted(os.path.relpath(os.path.join(r, f), 'out').replace(os.sep, '/') for r, _, fs in os.walk('out') for f in fs) == ['s/k.sfb_dec', 's/t/l.sfb']
    assert '1 done, 0 failed' in run('-d', 'tree', '-o', 'out_d')
    assert '1 done, 0 failed' in run('-c', 'tree', '-o', 'out_c')
    assert os.path.exists('out_d/s/k.sfb_dec') and os.path.exists('out_c/s/t/l.sfb')
    # -c and -d refuse what does not fit
    assert 'compiled script already' in run('-c', 'tree/s/k.sfb', ok=False)
    assert 'is a decompiled script' in run('-d', 'one/a.sfb_dec', ok=False)
    run('-c', '-d', 'tree', ok=False)
    assert 'neither' in run('tree/note.txt', ok=False)
    assert 'not found' in run('missing', ok=False)
    # another platform, and back to the first one
    run('-t', 'pc', 'one/a.sfb_dec', '-o', 'pc.sfb')
    assert get('pc.sfb') != first
    run('-c', '-t', 'ps3', 'pc.sfb', '-o', 'ps3.sfb')
    assert get('ps3.sfb') == first
    # enums and named constants are numbers, comments nothing
    put('enum.sfb_dec', (TEXT % XILLIA).replace('int g_count = 3;', 'enum Size {\n\tSIZE_NONE,\n\tSIZE_ALL = 3,\n};\n\nint g_count = SIZE_ALL /* all */;').replace('g_sum = 0', 'g_sum = SIZE_NONE'))
    run('enum.sfb_dec')
    assert get('enum.sfb') == first
    put('twice.sfb_dec', (TEXT % XILLIA) + 'enum { A = 1, A = 2 };\n')
    assert 'line 13: A is defined twice' in run('twice.sfb_dec', ok=False)
    # lists stay arrays, and Rebirth's constants have their names
    put('list.scr_dec', TEXT.replace('int i;', 'int i;\n\tint n[] = {4, 5, 6};').replace('+= i', '+= n[i], wait(WAIT_CLOCK, n[i])') % REBIRTH)
    run('list.scr_dec')
    run('-f', 'list.scr')
    back = get('list.scr_dec').decode()
    assert '[] = {4, 5, 6};' in back and 'wait(WAIT_CLOCK, ' in back, back
    known_structures()
    psp()
    menus()
    preprocessor(first)
    # an error names the file and the line
    put('bad.sfb_dec', (TEXT % XILLIA).replace('i++', 'i+*'))
    assert 'bad.sfb_dec' in run('bad.sfb_dec', ok=False) and not os.path.exists('bad.sfb')


with tempfile.TemporaryDirectory(dir=os.environ.get('COOP_BUILD_DIR')) as d:
    home = os.getcwd()
    os.chdir(d)
    try:
        test()
    finally:
        os.chdir(home)   # Windows keeps a current folder from being deleted
print('ok')
