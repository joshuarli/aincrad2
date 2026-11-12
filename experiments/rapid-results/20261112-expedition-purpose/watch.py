import os
import pathlib
import re
import signal
import subprocess
import sys
import time

out = pathlib.Path(sys.argv[1])
argv = sys.argv[2:]
def swap():
    raw = subprocess.check_output(['sysctl', 'vm.swapusage'], text=True)
    return float(re.search(r'used = ([0-9.]+)M', raw)[1])
initial_swap = swap()
started = time.monotonic()
peak = 0
reason = 'completed'
with out.with_suffix('.log').open('w') as log, out.with_suffix('.resources.tsv').open('w') as stats:
    proc = subprocess.Popen(argv, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, 'A2_WORKERS': '1'})
    out.with_suffix('.pid').write_text(str(proc.pid))
    stats.write('seconds\towned_rss_kib\thost_rss_kib\tswap_mib\tfree_disk_gib\n')
    while proc.poll() is None:
        rows = subprocess.check_output(['ps', '-axo', 'pid,pgid,rss'], text=True).splitlines()[1:]
        entries = [tuple(map(int, row.split())) for row in rows if row.strip()]
        owned = sum(rss for pid, group, rss in entries if group == proc.pid)
        total = sum(rss for pid, group, rss in entries)
        peak = max(peak, owned)
        current_swap = swap()
        fs = os.statvfs(out.parent)
        free = fs.f_bavail * fs.f_frsize / 2**30
        elapsed = time.monotonic() - started
        stats.write(f'{elapsed:.3f}\t{owned}\t{total}\t{current_swap}\t{free:.2f}\n')
        stats.flush()
        if owned > 24*2**20 or total > 0.8*64*2**20 or current_swap > initial_swap or free < 40 or elapsed > 1200:
            reason = 'resource-limit-or-timeout'
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
            break
        time.sleep(3)
    code = proc.wait()
out.with_suffix('.status').write_text(f'{code}\t{reason}\t{time.monotonic()-started:.3f}\t{peak}\n')
sys.exit(code if code >= 0 else 128-code)
