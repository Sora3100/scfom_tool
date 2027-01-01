"""Collect the SCFOM scripts of Tales of Rebirth and Tales of Destiny 2 on PSP from the disc image.

    python tools/psp_collect.py {tor|tod2} [ISO]

ISO defaults to the game in machine.json `psp_iso_dir`. Every file of the archive (DAT.BIN or FILE.FPB) is unpacked (Namco LZSS
and the deflate of Destiny 2) and searched for script headers, also in the packed files inside of packs. Identical scripts
are stored once in dumps/roms/scfom_tool/<game>_psp; index.tsv lists every place a script was found in.
"""
import hashlib, mmap, multiprocessing, os, struct, sys, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths
from ps1 import talesdec
from ps2.iso import Iso, SEC

GAMES = {'tor': ('Tales of Rebirth.iso', 'DAT.BIN', b'SFM2' + struct.pack('<I', 20100), '.scr'), 'tod2': ('Tales of Destiny 2.iso', 'FILE.FPB', b'SFM_' + struct.pack('<I', 1020), '.sfm')}


def table(exe, size):
    """Start of every file: the longest rising list of `offset | padding` words in the program that ends at the archive's size"""
    best = []
    for bits in (6, 11):
        mask, run = ~((1 << bits) - 1) & 0xffffffff, []
        for (w,) in struct.iter_unpack('<I', exe[:len(exe) & ~3]):
            w = (w & mask, w & ~mask)
            if run and w[0] >= run[-1][0]:
                run.append(w)
                continue
            if len(run) > len(best) and size * .95 < run[-1][0] <= size:
                best = run
            run = [w]
    return [(a, b - a - pad) for (a, pad), (b, _) in zip(best, best[1:]) if b - a - pad > 0]


def unpacked(b, k):
    """the packed file at k, or None"""
    if k + 9 > len(b) or b[k] not in (1, 3, 4):
        return None
    csize, dsize = struct.unpack_from('<II', b, k + 1)
    if not 8 < csize <= len(b) - k - 9 or not csize // 2 < dsize < 1 << 26:
        return None
    if b[k] == 4:
        try:
            s = zlib.decompressobj(-15).decompress(b[k + 9:k + 9 + csize])
        except zlib.error:
            return None
    else:
        try:
            s = talesdec.decompress(b, k, pattern=True)[2]
        except IndexError:
            return None
    return s if len(s) == dsize else None


def scripts(b, magic, where=''):
    """every script in a file: plain ones, and those in packed files on the 4 byte grid"""
    k = b.find(magic)
    while k >= 0:
        size = struct.unpack_from('<I', b, k + 8)[0] if k + 12 <= len(b) else 0
        if 0x20 < size <= len(b) - k:
            yield where + '%#x' % k, b[k:k + size]
        k = b.find(magic, k + 4)
    for k in range(0, len(b) - 9, 4):
        if b[k] in (1, 3, 4) and not b[k + 4] and not b[k + 8]:
            s = unpacked(b, k)
            if s:
                yield from scripts(s, magic, where + '%#x/' % k)


def one(job):
    iso, at, size, no, magic = job
    with open(iso, 'rb') as f:
        f.seek(at)
        b = f.read(size)
    return no, b[0] if b else 0, list(scripts(b, magic))


def main():
    game = sys.argv[1]
    name, archive, magic, ending = GAMES[game]
    path = sys.argv[2] if len(sys.argv) > 2 else paths.rom(name, 'psp_iso_dir')
    iso = Iso(path)
    lba, size, _ = iso.find('PSP_GAME/USRDIR/' + archive)
    files = table(iso.read_file('PSP_GAME/SYSDIR/BOOT.BIN'), size)
    out = paths.dump('roms', game + '_psp')
    seen, index = {}, []
    with multiprocessing.Pool(max(1, os.cpu_count() // 2)) as pool:
        for no, kind, found in pool.imap(one, [(path, lba * SEC + a, n, i, magic) for i, (a, n) in enumerate(files)], 8):
            for where, s in found:
                n = hashlib.sha1(s).hexdigest()[:10]
                if n not in seen:
                    seen[n] = '%05d_%s%s' % (no, n, ending)
                    with open(os.path.join(out, seen[n]), 'wb') as f:
                        f.write(s)
                index.append('%s\t%s\t%s\t%d' % (seen[n], no, where, len(s)))
    with open(os.path.join(out, 'index.tsv'), 'w', newline='\n') as f:
        f.write('\n'.join(index) + '\n')
    print(game, len(files), 'files in the archive;', len(seen), 'scripts in', len(index), 'places')


if __name__ == '__main__':
    main()
