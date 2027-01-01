"""Collect the SCFOM scripts of Tales of Rebirth and Tales of Destiny 2 (PS2) from an extracted game folder.

    python tools/ps2_collect.py {tor|tod2} [FOLDER]

FOLDER defaults to machine.json `tales_extract_dir`/{ToR|ToD2}. Every file is searched for script headers, stored
plain or at the start of a Namco LZSS stream (Rebirth's, whose window starts with a byte pattern). Identical scripts are stored once in dumps/roms/scfom_tool/<game>;
index.tsv lists every place a script was found in. Nothing else is written, the folder is only read.
"""
import hashlib, os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths
from ps1 import talesdec

GAMES = {'tor': ('ToR', b'SFM2', '.scr'), 'tod2': ('ToD2', b'SFM_', '.sfm')}


def packed(b, k):
    """script whose compressed stream has its header at k: 9 header bytes and one flag byte before it"""
    h = k - 10
    if h < 0 or b[h] not in (1, 3) or b[k - 1] & 0xf != 0xf:
        return None
    csize, dsize = struct.unpack_from('<II', b, h + 1)
    if not 0 < csize <= len(b) - h - 9 or not csize // 2 < dsize < 1 << 24:
        return None
    return talesdec.decompress(b, h, pattern=True)[2]


def main():
    game = sys.argv[1]
    sub, magic, ending = GAMES[game]
    root = sys.argv[2] if len(sys.argv) > 2 else os.path.join(paths.machine('tales_extract_dir'), sub)
    out = paths.dump('roms', game)
    os.makedirs(out, exist_ok=True)
    seen, index, odd = {}, [], []
    for d, _, fs in os.walk(root):
        for f in sorted(fs):
            p = os.path.join(d, f)
            with open(p, 'rb') as h:
                b = h.read()
            k = b.find(magic)
            while k >= 0:
                rel = os.path.relpath(p, root).replace(os.sep, '/')
                s = b if k == 0 else packed(b, k)
                if s is None:
                    odd.append(f'{rel}\t{k:#x}\t{b[max(k - 12, 0):k + 16].hex()}')
                else:
                    n = hashlib.sha1(s).hexdigest()[:10]
                    if n not in seen:
                        seen[n] = os.path.splitext(f)[0] + '_' + n + ending
                        with open(os.path.join(out, seen[n]), 'wb') as h:
                            h.write(s)
                    index.append(f'{seen[n]}\t{rel}\t{k:#x}\t{len(s)}')
                k = b.find(magic, k + 4)
    with open(os.path.join(out, 'index.tsv'), 'w', newline='\n') as h:
        h.write('\n'.join(index) + '\n')
    print(game, len(seen), 'scripts in', len(index), 'places;', len(odd), 'headers not at the start of a script')
    for o in odd[:12]:
        print('  ', o)


main()
