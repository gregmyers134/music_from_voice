"""Fetch only the sung-vowel files needed from VocalSet (CC BY 4.0, Zenodo record 10200775)
using HTTP range requests, so the 2.5 GB archive is not downloaded whole."""
import sys, os, re
from remotezip import RemoteZip
URL = "https://zenodo.org/api/records/10200775/files/VocalSet.zip/content"
out = sys.argv[1]
os.makedirs(out, exist_ok=True)
with RemoteZip(URL) as z:
    names = z.namelist()
    open(os.path.join(out, "_all_names.txt"), "w").write("\n".join(names))
    pat = re.compile(r"/(long_tones|scales|arpeggios)/(straight|slow_forte|fast_forte)/[^/]*_(a|i|u)\.wav$")
    want = [n for n in names if pat.search(n) and "__MACOSX" not in n]
    print("total entries", len(names), "wanted", len(want), flush=True)
    for k, n in enumerate(want):
        dst = os.path.join(out, os.path.basename(n))
        if not os.path.exists(dst):
            with z.open(n) as src, open(dst, "wb") as f:
                f.write(src.read())
        if k % 40 == 0:
            print(k, n, flush=True)
print("done")
