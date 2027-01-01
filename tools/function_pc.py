"""What the PC version of Xillia calls the arguments of the script functions.

    python tools/function_pc.py setup.json setup_globals.tsv     (both are kept in dumps/roms/scfom_tool/pc)

SETUP: listing of TO11Script..cctor (gh.py call disassemble_function), GLOBALS: gh.py list list_globals --tsv.
Uses script_functions.c/.tsv (and script_functions2.c, the methods these hand all arguments to) in dumps/roms/scfom_tool/pc (decompiled methods and their addresses) and the metadata
dump of the game. Writes script_arguments.json there: number -> method, whether it does nothing, names and enums per argument.
"""
import collections, json, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths

PC = paths.dump('roms', 'pc')
META = os.path.join(paths.dump('roms'), '..', 'waymarker', 'ildump', 'acs.cs')
EMPTY = '1804b6d60'
# functions without a name that look something up by its number
LOOKUP = {'FUN_18081abe0': 'unit', 'FUN_1804b1770': 'id', 'FUN_18077f190': 'id'}
CAST = r'(?:\((?:undefined\d?|u?int\d*(?:_t)?|uint|longlong|ulonglong|float|double|bool|byte|char|short|ushort|[A-Z]\w*)(?: \*+)?\))'


def numbers(setup, names):
    g = {}
    for l in open(names, encoding='utf-8'):
        m = re.match(r'"?_ZN10MethodInfo10TO11Script(\d+)(\S*) @ ([0-9a-f]+) ', l)
        if m:
            g[int(m[3], 16)] = m[2][:int(m[1])]
    out, cur = {}, None
    for x in json.load(open(setup, encoding='utf-8'))['instructions']:
        x = x['instruction']
        m = re.match(r'MOV R8,qword ptr \[0x([0-9a-f]+)\]', x)
        if m:
            cur = g.get(int(m[1], 16))
            continue
        m = re.match(r'MOV EDX,0x([0-9a-f]+)$', x)
        n = int(m[1], 16) if m else None
        m = re.match(r'MOV qword ptr \[RDI \+ 0x([0-9a-f]+)\],RBX', x)
        if m:
            n = (int(m[1], 16) - 0x20) // 8
        if n is not None and cur:
            out[n], cur = cur, None
    return out


def methods():
    """Class_Method -> [(static, parameter names, the enum each is of or None)], and the enums"""
    out, cls = collections.defaultdict(list), None
    enums = set(re.findall(r'^(?:\[Flags\] )?enum ([\w.]+)', open(META, encoding='utf-8').read(), re.M))
    for l in open(META, encoding='utf-8'):
        if l[0] not in ' {}\n':
            m = re.match(r'(?:\[Flags\] )?(?:class|struct|static class|interface) ([\w.`]+)', l)
            cls = re.sub(r'`\d+', '', m[1]).replace('.', '_') if m else None
        elif cls:
            m = re.match(r'  (static )?(?:virtual |override |abstract )*[\w.`<>\[\],]+ (\w+)\((.*)\);', l)
            if m:
                params = [p.split() for p in re.split(r', (?![^<]*>)', m[3]) if p]
                new = (bool(m[1]), [p[-1] for p in params], [next((w for w in p[:-1] if w in enums), None) for p in params])
                out[cls + '_' + m[2]].append(new)
                out[cls.split('_')[-1] + '_' + m[2]].append(new)
    return out, {e.replace('.', '_'): e for e in enums}


def split(s, k):
    """arguments of the call whose bracket opens before k"""
    out, d, a = [], 0, k
    for i in range(k, len(s)):
        c = s[i]
        if c == '(':
            d += 1
        elif c == ')':
            if not d:
                out.append(s[a:i].strip())
                return out
            d -= 1
        elif c == ',' and not d:
            out.append(s[a:i].strip())
            a = i + 1
    return out


def plain(n):
    """a name of the program as the scripts would write it"""
    n = re.sub(r'^(?:m_|_)', '', n)
    m = re.match(r'(?:[ifbnpue]|str|sz|vec|psz|ui|lp)([A-Z].*)', n)
    n = m[1] if m else n
    return re.sub(r'(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])', '_', n).lower()


def made(v):
    return bool(re.match(r'(?:[a-zA-Z]{0,6}Var\d+|local_\w+|in_\w+|FUN_\w+|param_\d+|uStack\w+|auVar\w*|extraout\w*|this\w*|method|argv|arg|unaff\w*|value|result|_?__this|lVar\d+|ap+\w*Var\d+)$', v))


def arguments(body, meta, enums):
    names, types, kinds = (collections.defaultdict(collections.Counter) for _ in range(3))
    body = re.sub(r'//[^\n]*', '', body)
    body = re.sub(r'\s+', ' ', body)
    table, var, kept = {}, {}, None
    for s in re.split(r'[;{}]', body):
        s = s.strip()
        m = re.fullmatch(r'(\w+) = ' + CAST + r'*\(arg->fields\)\.argv', s)
        if m:
            table[m[1]] = m[0].split('=')[1].count('float')
            var.pop(m[1], None)
            continue
        s = re.sub(r'\(arg->fields\)\.argv\[(\d\w*)\]', lambda m: f'@{int(m[1], 0)}@', s)
        s = re.sub(r'\*\(arg->fields\)\.argv\b', '@0@', s)
        for p in table:
            s = re.sub(r'\*\((\w+) \*\)\(%s \+ (\w+)\)' % p, lambda m: f'({m[1]})@{int(m[2], 0)}@' if m[2][0].isdigit() else m[0], s)
            s = re.sub(r'\*\(%s \+ (\d+)\)|\b%s\[(\w+)\]' % (p, p), lambda m: f'@{int(m[1] or m[2], 0)}@' if (m[1] or m[2])[0].isdigit() else m[0], s)
            s = re.sub(r'(?<![\w)\]])\*(?:\((\w+) \*\))?%s\b' % p, lambda m: (f'({m[1]})' if m[1] else '') + '@0@', s)

        def number(a):
            m = re.fullmatch(CAST + r'*(?:@(\d+)@|(\w+))(?: [!=]= [01])?', a)
            if not m:
                return None
            return int(m[1]) if m[1] else var.get(m[2])
        # a number read as a float goes through a union
        m = re.match(r'.*stack_var\)?\.u1 = (.*)$', s)
        if m:
            kept = number(m[1])
        m = re.fullmatch(r'(\w+) = \*\(float \*\)&?.*stack_var\)?', s)
        if m and kept is not None:
            var[m[1]] = kept
            types[kept]['float'] += 1
            continue
        m = re.fullmatch(r'(\w+) = \(?(.*?)\)? (?:==|!=) (?:0|1|0x0)', s)
        if m and number(m[2]) is not None:
            n = number(m[2])
            var[m[1]] = n
            types[n]['bool'] += 1
            if not made(m[1]):
                names[n][plain(m[1])] += 3
            continue
        assign = re.match(r'(?:if \(|while \()?(\w+) = (.*)', s)
        for m in re.finditer(r'\b([A-Za-z]\w*)\(', s):
            f = m[1]
            args = split(s, m.end())
            if f in ('if', 'while', 'switch', 'return', 'for'):
                continue
            hit = [(i, number(a)) for i, a in enumerate(args)]
            if not any(n is not None for _, n in hit):
                continue
            if f in ('TO11Script_getStringArg', 'TO11Script_getStringArgSpan', 'TO11Script_getVecArg'):
                for i, n in hit:
                    if n is None:
                        continue
                    types[n]['text' if 'String' in f else 'vector'] += 1
                    if assign and assign[2].startswith(('TO11', '(')):
                        var[assign[1]] = n
                        if not made(assign[1]):
                            names[n][plain(assign[1])] += 3
                continue
            if f in LOOKUP and hit[0][1] is not None:
                names[hit[0][1]][LOOKUP[f]] += 4
                continue
            found = meta.get(re.sub(r'_\d+$', '', f)) or meta.get(f) or []
            for i, n in hit:
                if n is None:
                    continue
                if re.search(' [!=]= [01]$', args[i]):
                    types[n]['bool'] += 1
                for static, params, kind in found:
                    skip = (0 if static else 1)
                    if len(args) - 1 - skip - len(params) not in (0, 1):
                        continue
                    k = i - skip - (len(args) - 1 - skip - len(params))
                    if 0 <= k < len(params):
                        names[n][plain(params[k])] += 2
                        if kind[k]:
                            kinds[n][kind[k]] += 1
                        break
        if assign:
            m = re.fullmatch(CAST + r'*@(\d+)@', assign[2].strip())
            if m:
                var[assign[1]] = int(m[1])
                if not made(assign[1]):
                    names[int(m[1])][plain(assign[1])] += 3
            else:
                m = re.fullmatch(CAST + r'*(\w+)', assign[2].strip())
                if m and m[1] in var:
                    var[assign[1]] = var[m[1]]
                elif 'String' not in assign[2] and 'getVecArg' not in assign[2]:
                    var.pop(assign[1], None)
            m = re.search(r'->static_fields->(\w+)$', s.split(' = ')[0])
        m = re.match(r'.*(?:->|\.)(\w+) = (.*)$', s)
        if m:
            n = number(m[2].strip())
            if n is not None and not m[1].startswith(('m_Buffer', 'fields')):
                names[n][plain(re.sub(r'^s(?=[A-Z])', '', m[1]))] += 1
        for m in re.finditer(r'(\(\w+\))?@(\d+)@', s):
            t = (m[1] or 'read').strip('()')
            types[int(m[2])][t] += 1
            e = re.sub('__?Enum$', '', t)
            if e in enums:
                kinds[int(m[2])][enums[e]] += 1
    return names, types, kinds


def main():
    num = numbers(*sys.argv[1:3])
    addr = dict(l.rstrip('\n').split('\t') for l in open(os.path.join(PC, 'script_functions.tsv'), encoding='utf-8') if l.strip())
    code = {}
    for part in re.split(r'^//==== ', ''.join(open(os.path.join(PC, f), encoding='utf-8').read() for f in ('script_functions.c', 'script_functions2.c')), flags=re.M)[1:]:
        k, _, b = part.partition('\n')
        code[k.strip().replace('0x', '')] = b
    (meta, enums), out = methods(), {}
    for n, m in sorted(num.items()):
        a = addr.get(m)
        r = {'method': m, 'empty': a == EMPTY}
        if a in code and a != EMPTY:
            b = code[a] + ''.join(code.get(f, '') for f in re.findall(r'\b(TO11Btl\w*Script_Script_\w+)\(arg,', code[a]))
            names, types, kinds = arguments(b, meta, enums)
            top = max(list(names) + list(types), default=-1) + 1
            r['args'] = [{'names': dict(names[i].most_common(4)), 'types': dict(types[i]), 'enums': dict(kinds[i])} for i in range(top)]
        out[n] = r
    with open(os.path.join(PC, 'script_arguments.json'), 'w', encoding='utf-8', newline='\n') as h:
        json.dump(out, h, indent=1)
    v = out.values()
    print(len(out), 'functions,', sum(r['empty'] for r in v), 'do nothing,', sum('args' in r for r in v), 'read;', sum(bool(a['names']) for r in v for a in r.get('args', [])), 'of', sum(len(r.get('args', [])) for r in v), 'arguments named,', sum(bool(a['enums']) for r in v for a in r.get('args', [])), 'of an enum')


main()
