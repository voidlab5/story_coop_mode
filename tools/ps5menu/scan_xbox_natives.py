"""Check whether the PS5 menu's native hashes also appear in the Xbox GTA VI executable.

Usage:  python -I tools/ps5menu/scan_xbox_natives.py <Xbox game exe> tools/ps5menu/ps5_native_table_01.002.001.json
Needs numpy (pip install numpy).

Native hashes are 64-bit constants. If the Xbox build (v1.0.2.1) registers the same
natives as PS5 01.002.001, most of the 6,472 hashes will be found in the exe, usually
packed together in the registration code or a table. The output gives the hit count
and the densest region, which is where to start looking for the Xbox native table.
"""
import json, sys
from collections import Counter
import numpy as np

exe, table = sys.argv[1], sys.argv[2]
hashes = np.array(sorted(int(h, 16) for h, _ in json.load(open(table))), dtype=np.uint64)
data = np.fromfile(exe, dtype=np.uint8)

hits = []
for shift in range(8):  # every byte alignment: hashes may sit inside instructions
    n = (len(data) - shift) // 8
    view = data[shift:shift + n * 8].view('<u8')
    idx = np.nonzero(np.isin(view, hashes))[0]
    hits.extend((idx * 8 + shift).tolist())
hits.sort()

distinct = len({int(data[h:h + 8].view('<u8')[0]) for h in hits})
print(f'{len(hits)} hits, {distinct} of {len(hashes)} distinct PS5 hashes found in {exe}')
if hits:
    for b, c in Counter(h >> 20 for h in hits).most_common(5):
        print(f'  file 0x{b << 20:x}-0x{(b + 1) << 20:x}: {c} hits')
    print('  first hits:', ', '.join(hex(h) for h in hits[:10]))
print('Rough read: thousands of distinct hashes = same native set as PS5; a handful = hashes differ.')
