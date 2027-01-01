"""How the scripts call the games' functions: number of arguments, their types, common numbers and constants.

    python tools/function_usage.py

Reads the decompiled scripts in dumps/roms/scfom_tool/decompiled and writes usage.json next to them, for
tools/function_docs.py. No text of the scripts is kept, only numbers and names.
"""
import collections, glob, json, multiprocessing, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths

FOLDERS = {'xillia1': ['xillia1_pc', 'xillia1_ps3_eu_menus'], 'xillia2': ['xillia2_ps3_eu'], 'vesperia': ['vesperia_pc'], 'rebirth': ['rebirth_ps2', 'rebirth_psp'], 'destiny2': ['destiny2_ps2', 'destiny2_psp']}
HOSTS = {'xillia1': ['xillia'], 'xillia2': ['xillia'], 'vesperia': ['vesperia'], 'rebirth': ['rebirth', 'rebirth_effect'], 'destiny2': ['destiny2']}
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|[()\[\]{},]')
CHUNK = re.compile(r'^(?=[^\s#}][^\n;"]*\) \{$)', re.M)
DECL = re.compile(r'\b(u?int|short|char|float|[us](?:8|16|32|64)|void|[A-Z]\w*) (\**)(\w+)(\[)?')
NUMBER = re.compile(r'-?(?:0x[0-9a-f]+|\d+)$')
FLOAT = re.compile(r'-?\d+\.\d+f?$|-?\d+\.?\d*f$')
MADE = re.compile(r'(?:var|num|ptr|flag|arg|list|text|buffer|vec|field|func|unknown|on|result|value)_?[0-9a-f]*$|[a-z]$')


def hosts(game):
    names = {}
    for f in HOSTS[game]:
        for l in open(os.path.join(ROOT, 'hosts', f + '.txt'), encoding='utf-8'):
            w = l.split()
            if w and w[0].isdigit():
                names[w[1]] = ' '.join(w[2:]) or 'int'
    return names


def constants(game):
    c, e = {}, None
    for f in (['vesperia_constants'] if game == 'vesperia' else ['xillia_constants', 'rebirth_constants']):
        for l in open(os.path.join(ROOT, 'hosts', f + '.txt'), encoding='utf-8'):
            w = l.split()
            if not w or w[0] == '#':
                continue
            if w[0] == 'enum':
                e = w[1]
            else:
                c[w[0]] = e
    return c


def kind(base, stars, array):
    if stars or array:
        return 'text' if base == 'char' and stars != '**' else 'address'
    return 'float' if base == 'float' else 'address' if base[0].isupper() else 'int'


def what(a, types, names):
    """type of an argument, and the plain name it has"""
    if a.startswith('"'):
        return 'text', None
    if FLOAT.match(a) or a.startswith('(float)'):
        return 'float', None
    if a.startswith('&') or a.startswith('{'):
        return 'address', a[1:] if a[1:].isidentifier() else None
    if NUMBER.match(a) or a.startswith('(int)'):
        return 'int', None
    if a.isidentifier():
        return types.get(a), a
    m = re.fullmatch(r'\(\w+ \*+\).*', a)
    if m:
        return 'address', None
    m = re.fullmatch(r'(\w+)\(.*\)', a, re.S)
    if m and m[1] in names:
        return {'int': 'int', 'float': 'float', 'u32': 'int', 'char *': 'text'}.get(names[m[1]]), None
    m = re.fullmatch(r'.*(?:->|\.)([a-zA-Z]\w*)', a, re.S)
    return None, m[1] if m and re.fullmatch(r'[\w>.\[\]-]+', a) else None


def scan(job):
    game, files = job
    names, consts = hosts(game), constants(game)
    call = re.compile(r'(?<![\w.>])(%s)\(' % '|'.join(sorted(map(re.escape, names), key=len, reverse=True)))
    out = {}
    for f in files:
        t = open(f, encoding='utf-8').read()
        shared = {m[3]: kind(m[1], m[2], m[4]) for m in re.finditer(r'^(\w+) (\**)(g_\w+)(\[)?', t, re.M)}
        seen = set()
        for part in CHUNK.split(t):
            types = None
            for m in call.finditer(part):
                line = part.rfind('\n', 0, m.start()) + 1
                if part.startswith('host ', line):
                    continue
                args, depth, start = [], 0, m.end()
                for k in TOKEN.finditer(part, m.end()):
                    c = k[0]
                    if c in '([{':
                        depth += 1
                    elif c in ')]}':
                        if not depth:
                            args.append(part[start:k.start()].strip())
                            break
                        depth -= 1
                    elif c == ',' and not depth:
                        args.append(part[start:k.start()].strip())
                        start = k.end()
                if args == ['']:
                    args = []
                if types is None:
                    types = dict(shared)
                    types.update((d[3], kind(d[1], d[2], d[4])) for d in DECL.finditer(part))
                u = out.setdefault(m[1], {'calls': 0, 'files': 0, 'counts': collections.Counter(), 'args': []})
                u['calls'] += 1
                if m[1] not in seen:
                    seen.add(m[1])
                    u['files'] += 1
                u['counts'][len(args)] += 1
                while len(u['args']) < len(args):
                    u['args'].append({'types': collections.Counter(), 'values': collections.Counter(), 'enums': collections.Counter(), 'names': collections.Counter()})
                for a, r in zip(args, u['args']):
                    if a in consts:
                        r['enums'][consts[a]] += 1
                        r['types']['int'] += 1
                        continue
                    ty, n = what(a, types, names)
                    if ty:
                        r['types'][ty] += 1
                    if NUMBER.match(a):
                        r['values'][a] += 1
                    if n:
                        n = re.sub(r'(?<=[a-z])_?\d+$', '', re.sub(r'^g_', '', n))
                        if n and not MADE.match(n):
                            r['names'][n] += 1
    return game, out


def merge(a, b):
    for n, u in b.items():
        if n not in a:
            a[n] = u
            continue
        o = a[n]
        for k in ('calls', 'files'):
            o[k] += u[k]
        o['counts'] += u['counts']
        for i, r in enumerate(u['args']):
            if i < len(o['args']):
                for k in r:
                    o['args'][i][k] += r[k]
            else:
                o['args'].append(r)


def main():
    root = paths.dump('roms', 'decompiled')
    jobs = []
    for game, folders in FOLDERS.items():
        files = sorted(f for d in folders for f in glob.glob(os.path.join(root, d, '**', '*_dec'), recursive=True))
        jobs += [(game, files[i::16]) for i in range(16)]
    total = {g: {} for g in FOLDERS}
    with multiprocessing.Pool(min(8, os.cpu_count())) as p:
        for game, out in p.imap_unordered(scan, jobs):
            merge(total[game], out)
    for g in total.values():
        for u in g.values():
            for r in u['args']:
                r['values'], r['names'] = dict(r['values'].most_common(12)), dict(r['names'].most_common(6))
    with open(os.path.join(root, 'usage.json'), 'w', encoding='utf-8', newline='\n') as h:
        json.dump(total, h, indent=1, sort_keys=True)
    for g, u in total.items():
        print(g, len(u), 'functions used,', sum(x['calls'] for x in u.values()), 'calls')


if __name__ == '__main__':
    main()
