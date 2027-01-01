"""The names of Rebirth's functions, from the game: python tools/rebirth_names.py [ISO]

The PSP version has a second program in its archive (DAT.BIN), linked with its symbols. The table of the functions a script can
call is in it; the symbols of its entries are the names. This prints number and name, and compares them with hosts/rebirth.txt.
"""
import os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths
from ps2.iso import Iso, SEC
import psp_collect

HOST = 'hostfunc_'


def symbols(b):
    """{address: name} of the functions, and the program's bytes with their address"""
    at, size, count = struct.unpack_from('<I', b, 32)[0], *struct.unpack_from('<2H', b, 46)
    sections = [struct.unpack_from('<10I', b, at + size * i) for i in range(count)]
    names = {}
    for s in sections:
        if s[1] == 2:
            text = sections[s[6]][4]
            for name, value, _, info, _, _ in struct.iter_unpack('<3I2BH', b[s[4]:s[4] + s[5]]):
                if info & 15 == 2:
                    names[value] = b[text + name:b.index(b'\0', text + name)].decode()
    return names, [(s[3], b[s[4]:s[4] + s[5]]) for s in sections if s[1] == 1]


def table(b):
    """The longest list of pointers to functions named hostfunc_*; its places are the numbers"""
    names, parts = symbols(b)
    best = []
    for _, d in parts:
        run = []
        for (w,) in [*struct.iter_unpack('<I', d[:len(d) & ~3]), (0,)]:
            n = names.get(w, '')
            if n.startswith(HOST):
                run.append(n[len(HOST):])
                continue
            best, run = max(best, run, key=len), []
    return best


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else paths.rom('Tales of Rebirth.iso', 'psp_iso_dir')
    iso = Iso(path)
    lba, size, _ = iso.find('PSP_GAME/USRDIR/DAT.BIN')
    with open(path, 'rb') as f:
        for start, n in psp_collect.table(iso.read_file('PSP_GAME/SYSDIR/BOOT.BIN'), size):
            f.seek(lba * SEC + start)
            if f.read(4) == b'\x7fELF':
                f.seek(-4, 1)
                b = f.read(n)
                if HOST.encode() in b:
                    break
        else:
            sys.exit('no program with symbols in the archive')
    names = table(b)
    with open(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'hosts', 'rebirth.txt'), encoding='utf-8') as f:
        have = {int(l.split()[0]): l.split()[1] for l in f if l[:1].isdigit()}
    for i, n in enumerate(names):
        print(i, n, '' if have.get(i) == n else '  (hosts/rebirth.txt: %s)' % have.get(i))
    print(len(names), 'names,', sum(have.get(i) == n for i, n in enumerate(names)), 'as in hosts/rebirth.txt')


if __name__ == '__main__':
    main()
