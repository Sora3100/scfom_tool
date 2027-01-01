"""Collect every SCFOM script from the Vesperia (PC) archives into dumps/roms/scfom_tool/vesperia. Nothing else is written.

    python tools/vesperia_collect.py ARCHIVE.svo [...] [-j N] [-o FOLDER]

Walks FPS4 archives and TLZC compressed files recursively in memory. Identical scripts are stored once;
index_<archive>.tsv lists every place a script was found in.
"""
import argparse, concurrent.futures as cf, hashlib, lzma, mmap, os, re, struct, sys, zlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import paths
from tales.containers import fps4, tlzc

MAGIC = b'SCFOMBIN'


def walk(b, path, found, errs):
    m = bytes(b[:8])
    if m == MAGIC:
        found.append((path, bytes(b)))
    elif m[:4] == b'TLZC':
        try:
            walk(tlzc(bytes(b)), path, found, errs)
        except (ValueError, zlib.error, lzma.LZMAError, struct.error) as x:
            errs.append((path, str(x)))
    elif m[:4] == b'FPS4':
        mv = memoryview(b)
        for i, name, s, z in fps4(b):
            if s is None:
                errs.append((path, 'entry %d is in another file' % i))
            else:
                walk(mv[s:s + z], path + '/' + name, found, errs)
    elif len(b) < 1 << 24 and MAGIC in bytes(b):
        errs.append((path, 'SCFOMBIN inside an unknown container'))


def job(a):
    arc, i, name, s, z = a
    f = open(arc, 'rb')
    f.seek(s)
    found, errs = [], []
    walk(f.read(z), os.path.basename(arc) + '/' + name, found, errs)
    return found, errs


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('archives', nargs='+')
    ap.add_argument('-j', type=int, default=6)
    ap.add_argument('-o', default='vesperia', help='folder below dumps/roms/scfom_tool')
    o = ap.parse_args()
    out = str(paths.dump('roms', o.o))
    os.makedirs(out, exist_ok=True)
    names = {f for f in os.listdir(out) if f.endswith('.scr')}
    seen = {hashlib.sha1(open(os.path.join(out, f), 'rb').read()).hexdigest()[:10] for f in names}
    for arc in o.archives:
        with open(arc, 'rb') as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
            jobs = [(arc, *t) for t in fps4(m) if t[2] is not None]
        rows, bad = [], []
        with cf.ProcessPoolExecutor(o.j) as ex:
            for found, errs in ex.map(job, jobs, chunksize=4):
                bad += errs
                for path, data in found:
                    h = hashlib.sha1(data).hexdigest()[:10]
                    last = path.rsplit('/', 1)[1]
                    # the battle archive names its scripts (AI_*, MA_*, BTL_EP_*)
                    name = '%s.scr' % (last if re.match('[A-Z]+_', last) and '.' not in last else
                                       path.split('/', 1)[1].replace('/', '_').replace('.', '_') + '_' + h)
                    rows.append((h, name, path, data))
        n = 0
        for h, name, path, data in rows:
            if h in seen:
                continue
            seen.add(h); n += 1
            if name in names:
                name = '%s_%s.scr' % (name[:-4], h)
            names.add(name)
            with open(os.path.join(out, name), 'wb') as f:
                f.write(data)
        with open(os.path.join(out, 'index_%s.tsv' % os.path.basename(arc)), 'w') as f:
            f.writelines('%s\t%s\n' % (h, p) for h, _, p, _ in rows)
        ext = sum('another file' in e for _, e in bad)
        bad = [x for x in bad if 'another file' not in x[1]]
        print(os.path.basename(arc), 'files', len(jobs), 'scripts', len(rows), 'new unique', n, 'external entries', ext,
              'errors', len(bad), bad[:4], flush=True)
