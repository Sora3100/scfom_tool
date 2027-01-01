"""Bootstrap for claude_src/common_tools (copied from common_tools/templates/ct.py; do not edit per project).

    import ct            puts common_tools on sys.path, sets CT_PROJECT_ROOT; ct.ROOT / ct.COMMON
    ct.reexport(__name__, 'nds.dis')   used by the one-line stubs that keep `python tools/dis.py` and `import dis`
                                       working for tools that moved to common_tools

common_tools is found through env CLAUDE_COMMON_TOOLS, else by walking up from this file (src/<project>/... ->
claude_src/common_tools); the project root is the nearest folder above this file holding project.json.
"""
import os
import sys

_here = os.path.dirname(os.path.abspath(__file__))


def _up(pred):
    d = _here
    while True:
        r = pred(d)
        if r:
            return r
        p = os.path.dirname(d)
        if p == d:
            return None
        d = p


COMMON = os.environ.get('CLAUDE_COMMON_TOOLS') or _up(
    lambda d: os.path.join(d, 'common_tools') if os.path.isdir(os.path.join(d, 'common_tools', 'ctools')) else None)
if not COMMON:
    raise SystemExit('common_tools not found above %s (set CLAUDE_COMMON_TOOLS)' % _here)
if COMMON not in sys.path:
    sys.path.insert(1 if sys.path and os.path.abspath(sys.path[0] or '.') == _here else 0, COMMON)
ROOT = _up(lambda d: d if os.path.isfile(os.path.join(d, 'project.json')) else None) or os.path.dirname(_here)
os.environ['CT_PROJECT_ROOT'] = ROOT


def reexport(name, target):
    """Make module `name` (a stub file) be `target` from common_tools: run it as a script or alias the import."""
    import importlib
    if name == '__main__':
        import runpy
        sys.argv[0] = os.path.join(COMMON, *target.split('.')) + '.py'
        runpy.run_module(target, run_name='__main__', alter_sys=True)
    else:
        sys.modules[name] = importlib.import_module(target)
