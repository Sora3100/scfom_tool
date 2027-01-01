"""Vesperia's constants, arguments and structures from the list of cscript_tool: the game has two script languages (this one, and
CScript in its scenes and in the battles of the Xbox 360) with the same functions under the same numbers.
python tools/vesperia_names.py  writes hosts/vesperia_constants.txt, hosts/vesperia_signatures.txt and hosts/vesperia.h, and brings
the names in hosts/vesperia.txt up to date."""
import os, re
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
hosts = os.path.join(here, 'hosts')
text = open(os.path.join(here, '..', 'cscript_tool', 'hosts', 'vesperia.h'), encoding='utf-8').read()


def write(name, s):
    with open(os.path.join(hosts, name), 'w', encoding='utf-8', newline='\n') as f:
        f.write(s)


def upper(n):
    return re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', n).upper()


# constants
taken = {}
for f in ('xillia_constants.txt', 'rebirth_constants.txt'):
    for l in open(os.path.join(hosts, f), encoding='utf-8'):
        w = l.split()
        if len(w) == 2 and w[0] != 'enum' and l[0] != '#':
            taken[w[0]] = int(w[1])
out, enums = ['# name value: constants of the scripts, made by tools/vesperia_names.py'], {}
for n, body in re.findall(r'^enum (\w+) \{(.*?)\};', text, re.S | re.M):
    values = re.findall(r'(\w+) = (-?\w+)', body)
    enums[re.sub(r'(?<=[a-z0-9])(?=[A-Z])', '_', n).lower()] = upper(n)
    out.append('enum %s %s_ %s' % (upper(n), upper(n), n))
    for k, v in values:
        assert taken.get(k, int(v, 0)) == int(v, 0), k + ' has another value in another game'
        out.append('%s %d' % (k, int(v, 0)))
write('vesperia_constants.txt', '\n'.join(out) + '\n')

# structures that functions take. Those of vectors.h stay
have = set(re.findall(r'^struct (\w+)', open(os.path.join(hosts, 'vectors.h'), encoding='utf-8').read(), re.M))
rename = {'Mtx': 'Matrix'}
# in this language scripts keep the handles of effects as plain numbers; what the commands hold is in shapes.txt
plain = {'Effect', 'EffectRef', 'EffectGroup', 'EffectCommand'}
structs = {n: b for n, b in re.findall(r'^struct (\w+) \{\n(.*?)^\};', text, re.S | re.M)}
functions = [(int(i), n, [] if a in ('', 'void') else a.split(', ')) for n, a, i in re.findall(r'^host .*?(\w+)\((.*)\) = (\d+);', text, re.M)]


def shape(a):
    m = re.match(r'(\w+) \*(\w*)$', a)
    return m[1] if m and m[1] in structs and m[1] not in plain else None


need, order = [shape(a) for f in functions for a in f[2] if shape(a)], []


def add(n):
    if n in order or rename.get(n, n) in have:
        return
    for m in re.findall(r'^\t(\w+) ', structs[n], re.M):
        if m in structs:
            add(m)
    order.append(n)


for n in need:
    add(n)
body = '\n'.join('struct %s {\n%s};\n' % (n, re.sub(r'\bMtx\b', 'Matrix', structs[n].replace('char_ptr ', 'char *'))) for n in order)
write('vesperia.h', body)

# arguments
out = ['# What the arguments of the functions mean, for Vesperia only; made by tools/vesperia_names.py. Form: signatures.txt']
for i, n, a in functions:
    args = []
    for x in a:
        m = re.search(r'[ *](\w+)(?:\[\d*\])?$', x) if x != '...' else None
        word = m[1] if m and not re.match(r'(?:unsigned|const|\w+_t|int|short|char|float|u?\d+)$', m[1]) and not re.fullmatch(r'\w+', x) else '-'
        s = shape(x)
        e = next((enums[k] for k in sorted(enums, key=len, reverse=True) if word == k or word.endswith('_' + k)), None) if not s and '*' not in x and word != '-' else None
        # a value is what the parameter in front of it says
        k = next((j for j, y in enumerate(args) if y.endswith('_PARAM')), None)
        if word == 'value' and k is not None:
            args.append('@%d' % (k + 1))
            continue
        if word == 'unit':
            e = 'SELF'
        args.append(word + (':' + e if e else '') + ('=' + rename.get(s, s) if s else ''))
    if any(x != '-' for x in args):
        k = next((j for j, y in enumerate(args) if y.endswith('_PARAM')), None)
        out.append('%s(%s)%s' % (n, ', '.join(args), ' @%d' % (k + 1) if k is not None and '_get_' in '_' + n else ''))
write('vesperia_signatures.txt', '\n'.join(out) + '\n')

# names
new, lines, seen = {i: n for i, n, _ in functions if not n.startswith('host_')}, [], set()
for l in open(os.path.join(hosts, 'vesperia.txt'), encoding='utf-8'):
    m = re.match(r'(\d+) (\w+)(.*)', l)
    if m and int(m[1]) in new and new[int(m[1])] != m[2].rstrip('_') and new[int(m[1])] != m[2]:
        print('%s %s -> %s' % (m[1], m[2], new[int(m[1])]))
    if m:
        seen.add(int(m[1]))
print('not in vesperia.txt:', [(i, new[i]) for i in sorted(set(new) - seen)])
print(len(functions), 'functions,', len(enums), 'enums,', len(order), 'structures')
