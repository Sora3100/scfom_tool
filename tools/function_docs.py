"""Write docs/functions_*.md: every function of the games with its arguments.

    python tools/function_docs.py

From hosts/ (names, signatures, constants), usage.json (tools/function_usage.py) and script_arguments.json
(tools/function_pc.py), both in dumps/roms/scfom_tool.
"""
import json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
GAMES = [('xillia', 'Tales of Xillia and Xillia 2', [('xillia1', 'Xillia'), ('xillia2', 'Xillia 2')], ['xillia'], '.sfb'),
         ('vesperia', 'Tales of Vesperia', [('vesperia', 'Vesperia')], ['vesperia'], '.scr'),
         ('rebirth', 'Tales of Rebirth', [('rebirth', 'Rebirth')], ['rebirth', 'rebirth_effect'], '.scr'),
         ('destiny2', 'Tales of Destiny 2', [('destiny2', 'Destiny 2')], ['destiny2'], '.sfm')]


def lines(f):
    return [l.rstrip('\n') for l in open(os.path.join(ROOT, 'hosts', f + '.txt'), encoding='utf-8') if not l.startswith('#')]


def signatures(ls):
    out = {}
    for l in ls:
        m = re.match(r'([\w.]+)\((.*)\)\s*(.*)$', l)
        if m:
            out[m[1]] = ([a.strip() for a in m[2].split(',') if a.strip()], m[3].strip())
    return out


def own_signatures(all_of_them):
    """Those of Vesperia go first, argument by argument (as in src/hosts.rs)."""
    out = dict(all_of_them)

    def merge(own, other):
        name, shape = own.lstrip('&').partition('=')[::2]
        rest, other_shape = other.lstrip('&').partition('=')[::2]
        if name in ('', '-') or name == 'value' and rest not in ('', '-'):
            name = rest
        mark = '&' if '&' in own[:1] + other[:1] else ''
        shape = shape or other_shape
        return mark + name + ('=' + shape if shape else '')
    for n, (args, result) in signatures(lines('vesperia_signatures')).items():
        a, r = out.get(n, ([], ''))
        k = max(len(args), len(a))
        args, a = args + ['-'] * (k - len(args)), a + ['-'] * (k - len(a))
        out[n] = [merge(x, y) for x, y in zip(args, a)], r if result in ('', '-') else result
    return out


def constants(*files):
    out, now = {}, None
    for f in files:
        for l in lines(f):
            w = l.split()
            if w and w[0] == 'enum':
                now = out.setdefault(w[1], [])
            elif w:
                now.append((w[0], int(w[1])))
    return out


def words():
    ls = lines('arguments')
    return dict(l.split(' ', 1) for l in ls[ls.index('words') + 1:] if l)


ALL, MORE, WORDS = signatures(lines('signatures')), signatures(lines('arguments')), words()
SIG, ENUMS = ALL, {}
# names of the PC code that say nothing
VAGUE = re.compile(r'.|u\d|kk|data|set|no|address|argv.*|str\d|_.*|field_.*|value')
TYPES = {'text': 'text', 'float': 'float', 'int': 'int', 'address': 'address'}


class Arg:
    """What is known about one argument. sure: from the game or its functions, not only from what scripts pass."""
    def __init__(self):
        self.name = self.enum = self.shape = self.like = None
        self.switch = self.out = self.sure = self.optional = False
        self.type, self.values = None, []


def meaning(a):
    if a.like:
        return 'depends on argument %s' % a.like
    if not a.name:
        return None
    w = WORDS.get(a.name) or WORDS.get(re.sub(r'_[a-z0-9]$', '', a.name)) or a.name.replace('_', ' ')
    return w


def top(d, share, least=3):
    if not d:
        return None
    k = max(d, key=lambda x: (d[x], x))
    return k if d[k] >= least and d[k] >= share * sum(d.values()) else None


def function(key, name, used, pc):
    own = MORE.get(key + '.' + name)
    sig, more = [] if own else SIG.get(name, ([], ''))[0], (own or MORE.get(name, ([], '')))[0]
    rest = '...' in more
    more = [m for m in more if m != '...']
    n = max([len(sig), len(more), len(pc)] + ([] if rest else [max((len(u['args']) for u in used), default=0)]))
    if used and not rest:
        n = max(len(u['args']) for u in used)
    fewest = min((int(k) for u in used for k in u['counts']), default=None)
    out = []
    for i in range(n):
        a = Arg()
        given = [u['args'][i] for u in used if i < len(u['args'])]
        merged = {k: {} for k in ('types', 'values', 'names', 'enums')}
        for g in given:
            for k in merged:
                for x, c in g[k].items():
                    merged[k][x] = merged[k].get(x, 0) + c
        s = sig[i] if i < len(sig) else '-'
        if s != '-':
            a.sure = True
            a.out = s.startswith('&')
            s = s.lstrip('&')
            s, _, a.shape = s.partition('=')
            if s[0] == '@':
                a.like = s[1:]
            else:
                a.name, _, a.enum = s.partition(':')
        elif i < len(pc) and not VAGUE.fullmatch(top(pc[i]['names'], .5, 1) or 'a'):
            a.name, a.sure = top(pc[i]['names'], .5, 1), True
        elif i < len(more) and more[i] != '-':
            a.name = more[i]
        else:
            a.name = top(merged['names'], .6)
        if not a.enum:
            a.enum = top(merged['enums'], .5, 1)
        a.type = 'text' if a.name in ('format', 'text') and not a.out else 'address' if a.shape or a.out else top(merged['types'], .5, 1)
        if not a.type and i < len(pc):
            t = pc[i]['types']
            a.type = 'text' if 'text' in t else 'address' if 'vector' in t else 'float' if 'float' in t and 'read' not in t else 'int' if 'bool' in t else None
        a.values = [v for v in sorted(merged['values'], key=lambda k: (-merged['values'][k], k))][:6]
        a.switch = i < len(pc) and 'bool' in pc[i]['types'] and not (a.enum or a.like or a.name == 'value') and set(merged['values']) <= {'0', '1'}
        a.optional = fewest is not None and i >= fewest
        out.append(a)
    return out, rest


def call(name, args, rest):
    p = []
    for i, a in enumerate(args):
        n = a.name or ('value' if a.like else 'arg%d' % (i + 1))
        p.append(('[%s]' if a.optional else '%s') % n)
    seen, twice = {}, [n for n in p if p.count(n) > 1]
    for i, n in enumerate(p):
        if n in twice:
            seen[n] = seen.get(n, 0) + 1
            p[i] = n[:-1] + str(seen[n]) + ']' if n.endswith(']') else n + str(seen[n])
    return '%s(%s)' % (name, ', '.join(p + (['...'] if rest else [])))


def describe(i, a, label):
    kind = 'int' if a.enum else TYPES.get(a.type, 'type unknown')
    if a.shape:
        kind = 'address of `%s`' % a.shape
    m = meaning(a) or 'unknown'
    if a.shape and m.startswith('address of a '):
        m = m[len('address of a '):]
    if a.out:
        m += ', filled in by the function'
    if a.switch and '0' not in m:
        m = 'on or off (1 or 0)' if m == 'unknown' else m + ' (1 yes, 0 no)'
    if a.name and not a.sure:
        m += ' (guess)'
    if a.enum:
        m += '; one of [%s](#constants-of-%s)' % (a.enum, a.enum.lower()) if a.enum in ENUMS else ''
    elif a.values and a.type != 'text':
        m += '; often ' + ', '.join(a.values)
    if a.optional:
        m += '; optional'
    return '%d. `%s` (%s): %s' % (i + 1, label.strip('[]'), kind, m)


def document(key, title, usage, lists, ending, use, pcs):
    global SIG, ENUMS
    SIG = own_signatures(ALL) if key == 'vesperia' else ALL
    lists_of_constants = ['vesperia_constants'] if key == 'vesperia' else ['xillia_constants', 'rebirth_constants']
    ENUMS = constants(*lists_of_constants)
    funcs = []
    for l in lists:
        for x in lines(l):
            w = x.split(' ', 2)
            if len(w) > 1 and w[0].isdigit():
                funcs.append((l, int(w[0]), w[1], w[2] if len(w) > 2 else 'int'))
    names = {f[2]: f[1] for f in funcs}
    pc_names = {n: pcs.get(str(k), {}) for k, n in ((int(x.split()[0]), x.split()[1]) for x in lines('xillia') if x[:1].isdigit())}
    enums, body, unused = set(), [], []
    counts = [0, 0, 0]
    for l, no, name, ret in funcs:
        used = [(label, use[g][name]) for g, label in usage if name in use[g]]
        pc = pc_names.get(name, {})
        args, rest = function(key, name, [u for _, u in used], pc.get('args', []))
        text = call(name, args, rest)
        labels = re.findall(r'[^,()\s]+', text[len(name):])
        note = []
        if ret != 'int':
            note.append('returns `%s`' % ret)
        res = SIG.get(name, ([], ''))[1]
        if res and res != '-' and ret != 'void':
            w = res.split(':')
            r = 'depends on argument %s' % res[1:] if res[0] == '@' else (WORDS.get(w[0]) or w[0].replace('_', ' '))
            note = ['returns `%s`: %s' % (ret, r)]
            if len(w) > 1 and w[1] in ENUMS:
                enums.add(w[1])
                note[0] += ', one of [%s](#constants-of-%s)' % (w[1], w[1].lower())
        if key == 'xillia' and pc.get('empty') and name not in ('create_thread', 'destroy_thread', 'exit'):
            note.append('does nothing in the PC version')
        number = '%d%s' % (no, ' (scripts of effects)' if l.endswith('_effect') else '')
        if not used:
            if re.fullmatch(r'(?:unused_|host_)?\d+', name):
                continue
            unused.append('| %s | `%s` | %s |' % (number, text, '; '.join(note)))
            continue
        for a in args:
            counts[0 if a.sure else 1 if a.name else 2] += 1
            if a.enum in ENUMS:
                enums.add(a.enum)
        body.append('### ' + name)
        body.append('')
        body.append('`%s`' % text)
        body.append('')
        body.append('No. %s. %s%s.' % (number, ''.join(n[0].upper() + n[1:] + '. ' for n in note), 'Called ' + ', '.join('%s times in %s' % (format(u['calls'], ','), lab) if u['calls'] > 1 else 'once in ' + lab for lab, u in used)))
        body.append('')
        for i, a in enumerate(args):
            body.append(describe(i, a, labels[i]))
        if rest:
            body.append('%d. further arguments: %s' % (len(args) + 1, 'the values for the placeholders in the text' if 'printf' in name or 'debug' in name or name in ('open_message', 'open_window', 'info_window_ex') else 'given to the started function'))
        if args or rest:
            body.append('')
    head = ['# Functions of the scripts: ' + title, '',
            'Made by `tools/function_docs.py`; change `hosts/signatures.txt` or `hosts/arguments.txt` instead of this file.', '',
            '- **(guess)**: the name is only concluded from what the scripts pass. Without it, it comes from the game\'s code',
            '  or from what the function is known to do.',
            '- **[argument]**, **optional**: some calls leave it out.',
            '- **often**: the most common numbers in the scripts. **unknown**: nothing points to a meaning.',
            '- **address**: the script passes `&variable` or an array.', '',
            'The scripts use %d of the functions, with %d arguments: %d known, %d guessed, %d unknown.' % (sum(b.startswith('### ') for b in body), sum(counts), *counts), '']
    if key == 'xillia':
        head += ['Names of arguments come from the PC version of Xillia where possible. "Does nothing in the PC version" means its',
                 'code is empty there; on the PS3 it can still do something.', '']
    head += ['Contents: [used functions](#used-functions)' + (', [other functions](#other-functions)' if unused else '') + (', [constants](#constants)' if enums else ''), '']
    out = head + ['## Used functions', ''] + body
    if unused:
        out += ['## Other functions', '', 'No script calls these.', '', '| No. | Call | |', '|---|---|---|'] + unused + ['']
    if enums:
        out += ['## Constants', '', 'Longer lists are in `hosts/%s.txt`.' % lists_of_constants[0], '']
        for e in sorted(enums):
            v = sorted(ENUMS[e], key=lambda x: x[1])
            out += ['### Constants of ' + e, '']
            out += [', '.join('`%s` = %d' % x for x in v[:40]) + (' and %d more' % (len(v) - 40) if len(v) > 40 else ''), '']
    path = os.path.join(ROOT, 'docs', 'functions_%s.md' % key)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, 'w', encoding='utf-8', newline='\n') as h:
        h.write('\n'.join(out).rstrip('\n') + '\n')
    print(key, len(names), 'functions,', len(unused), 'unused; arguments known/guessed/unknown', counts, os.path.getsize(path) // 1024, 'KB')


def main():
    use = json.load(open(os.path.join(paths.dump('roms', 'decompiled'), 'usage.json'), encoding='utf-8'))
    pcs = json.load(open(os.path.join(paths.dump('roms', 'pc'), 'script_arguments.json'), encoding='utf-8'))
    for g in GAMES:
        document(*g, use, pcs)


main()
