"""Package to give to others: python tools/share.py  -> build/scfom_tool_share.zip (programs for Windows and Linux, documents, test)."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ct
from ctools import rustshare

START = """# scfom_tool: start here

Decompiles SCFOM scripts (Tales of Destiny 2, Rebirth, Vesperia, Xillia, Xillia 2) to C and compiles them back.

1. Pick the program: `scfom_tool_linux_x64` (`uname -m` says x86_64), `scfom_tool_linux_arm64` (aarch64) or
   `scfom_tool.exe` (Windows). They need nothing installed. On Linux: `chmod +x scfom_tool_linux_*`.
2. Check it: `python3 tests/cli.py ./scfom_tool_linux_x64` must print `ok`. It needs no game files. The Linux programs
   were built on Windows and had not been run when this was packed.
3. Decompile: `./scfom_tool_linux_x64 -d scripts -o text`. Compile: `./scfom_tool_linux_x64 -c text -o out`.
   Check that scripts come back byte for byte: `./scfom_tool_linux_x64 --verify scripts`.

- `README.md`: all options and the language of the text. It also mentions files of the source code that are not here.
- `docs/functions_*.md`: every function of the games with its arguments. Search them for `### name`, they are long.
- Keep the `#pragma scfom` line at the top of a decompiled text: it says which game and platform to compile for.
"""


if __name__ == '__main__':
    rustshare.share(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'scfom_tool', START)
