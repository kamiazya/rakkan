"""Counts for docs/contributing/results/2026-12-05-fixed-pixels.md.

Usage: python3 crates/rakkan-eval/fixed-pixels-count.py RUN_DIR [NATIVE_DIR | --by-condition]
RUN_DIR: a rakkan-eval output with --chip-grid; fixed runs are recognised by summary.md
(`--fixed-px`). With NATIVE_DIR: trial-by-trial comparison of reads (same image, condition,
marked), and the same per image (sign test, t interval of the mean difference). With
--by-condition: the reads lost by each variant per condition."""
import json, math, sys
from collections import defaultdict

def cp_upper(k, n, conf=0.95):
    if n == 0:
        return float('nan')
    if k >= n:
        return 1.0
    a = 1 - conf
    def cdf(p):
        return sum(math.comb(n, i) * p**i * (1 - p)**(n - i) for i in range(k + 1))
    lo, hi = k / n, 1.0
    for _ in range(80):
        mid = (lo + hi) / 2
        if cdf(mid) > a:
            lo = mid
        else:
            hi = mid
    return hi

def cp_interval(k, n, conf=0.95):
    """Two-sided Clopper-Pearson interval of k / n."""
    if n == 0:
        return float('nan'), float('nan')
    lo = 0.0 if k == 0 else 1 - cp_upper(n - k, n, 1 - (1 - conf) / 2)
    return lo, cp_upper(k, n, 1 - (1 - conf) / 2)

def sign_test(better, worse):
    """Exact two-sided sign test: the probability of a split at least this uneven."""
    n = better + worse
    if n == 0:
        return 1.0
    k = min(better, worse)
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2**n)

def t_quantile(df, q=0.975):
    """Quantile of Student's t by Simpson integration of its density."""
    c = math.exp(math.lgamma((df + 1) / 2) - math.lgamma(df / 2)) / math.sqrt(df * math.pi)
    pdf = lambda x: c * (1 + x * x / df) ** (-(df + 1) / 2)
    def cdf(x, m=2000):
        h = x / m
        return 0.5 + h / 3 * sum((1 if i in (0, m) else 4 if i % 2 else 2) * pdf(i * h) for i in range(m + 1))
    lo, hi = 0.0, 50.0
    for _ in range(60):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if cdf(mid) < q else (lo, mid)
    return (lo + hi) / 2

def fine(c, downscales):
    """The groups of the report's tables: the resizes of --downscales apart from the
    standard resizes read as is, and the restored resizes apart from both."""
    if c.startswith('resize'):
        return 'restored' if c.endswith('restored') else 'downscales' if downscales else 'resized as is'
    return group(c)

def group(c):
    if c.startswith('shift'):
        return 'shifted'
    if c.startswith('crop'):
        return 'cropped'
    if c.startswith('resize'):
        return 'resized'
    return 'untouched'  # none, jpeg-*

def top(e, k):
    return [r for _, r in sorted((-v, r) for r, v in enumerate(e))[:k]]

def jstat(e8, c=4):
    out = []
    for r in range(c):
        ks = [k for k in range(len(e8)) if k % c == r and k % 8 != 0]
        out.append(sum(e8[k] for k in ks) / len(ks))
    return out

def decide(ps):
    ids = {p['id'] for p in ps}
    if not ps:
        return None
    return ids.pop() if len(ids) == 1 else 'unknown'

def load(d):
    return [json.loads(l) for l in open(f'{d}/trials.jsonl')]

def variants(t, fixed):
    g = (t.get('chip_grid') or [None])[0]
    v = {}
    if fixed:
        v['n-full'] = lambda p: True
        v['n-sub0'] = lambda p: p['dx'] % 4 == 0 and p['dy'] % 4 == 0
        v['n-0'] = lambda p: p['dx'] == 0 and p['dy'] == 0
        pre = 'n-'
    else:
        pre = ''
    if 'estimates' in t:
        # Level H: the identity and the top-ranked estimated map only (`c2` of
        # 2026-12-05-prestage-experiments.md).
        maps = ([1, 0, 0, 1],) + tuple(e['map'] for e in t['estimates'][:1])
        v[f'{pre}c2'] = lambda p: p.get('map') in maps
    if g is not None:
        for k in (1, 2):
            cx, cy = top(g['cols'], k), top(g['rows'], k)
            v[f'{pre}d{k}'] = (lambda cx, cy: lambda p: p['dx'] % 4 in cx and p['dy'] % 4 in cy)(cx, cy)
            if not fixed:
                jx, jy = top(jstat(g['cols8']), k), top(jstat(g['rows8']), k)
                v[f'j{k}'] = (lambda jx, jy: lambda p: p['dx'] % 4 in jx and p['dy'] % 4 in jy)(jx, jy)
    return v

def main():
    d = sys.argv[1]
    fixed = '--fixed-px' in open(f'{d}/summary.md').read()
    ts = load(d)
    marked = [t for t in ts if t['marked']]
    unmarked = [t for t in ts if not t['marked']]
    print(f'== {d}  fixed={fixed}  marked={len(marked)} unmarked={len(unmarked)}')
    fp = sum(t['result_tau0'] == 'detected' for t in unmarked)
    unk_u = sum(t['result_tau0'] == 'unknown' for t in unmarked)
    wrong = sum(t['result_tau0'] == 'detected' and t['decoded_id'] != t['embedded_id'] for t in marked)
    unk_m = sum(t['result_tau0'] == 'unknown' for t in marked)
    print(f'unmarked detected {fp}, unmarked unknown {unk_u}; marked wrong {wrong}, marked unknown {unk_m}')
    psnr = [list(json.loads(l)['psnr_by_amplitude'].values())[0] for l in open(f'{d}/images.jsonl')]
    print(f'PSNR mean {sum(psnr)/len(psnr):.2f} min {min(psnr):.2f}')
    # reads and restricted variants per group
    stats = defaultdict(lambda: defaultdict(lambda: [0, 0, 0, 0]))  # group -> var -> [reads, lost, wrong, unknown]
    full = defaultdict(lambda: [0, 0])
    for t in marked:
        gname = group(t['condition'])
        read = t['result_tau0'] == 'detected' and t['decoded_id'] == t['embedded_id']
        full[gname][0] += read
        full[gname][1] += 1
        if not read:
            continue
        for name, f in variants(t, fixed).items():
            dec = decide([p for p in t['passing_hypotheses'] if f(p)])
            s = stats[gname][name]
            s[0] += 1
            if dec != t['embedded_id']:
                s[1] += 1
            if dec not in (None, 'unknown', t['embedded_id']):
                s[2] += 1
            if dec == 'unknown':
                s[3] += 1
    for gname in ('untouched', 'resized', 'cropped', 'shifted'):
        if gname not in full:
            continue
        r, n = full[gname]
        line = f'  {gname:9s} reads {r}/{n}'
        for name, (k, lost, w, u) in stats[gname].items():
            lo, hi = cp_interval(lost, k)
            line += f' | {name}: {lost} lost {100*lost/k if k else 0:.2f}% (<= {100*cp_upper(lost, k):.2f}%; 95% {100*lo:.2f}-{100*hi:.2f}%) w{w} u{u}'
        print(line)
    # per condition reads
    pc = defaultdict(lambda: [0, 0])
    for t in marked:
        pc[t['condition']][0] += t['result_tau0'] == 'detected' and t['decoded_id'] == t['embedded_id']
        pc[t['condition']][1] += 1
    print('  per condition: ' + ', '.join(f'{c} {a}/{b}' for c, (a, b) in pc.items()))
    if len(sys.argv) > 2 and sys.argv[2] == '--by-condition':
        names = None
        lost = defaultdict(lambda: defaultdict(int))
        for t in marked:
            if not (t['result_tau0'] == 'detected' and t['decoded_id'] == t['embedded_id']):
                continue
            v = variants(t, fixed)
            names = names or list(v)
            for name, f in v.items():
                lost[t['condition']][name] += decide([p for p in t['passing_hypotheses'] if f(p)]) != t['embedded_id']
        for c in pc:
            print(f'    {c}: reads {pc[c][0]}; lost ' + ', '.join(f'{n} {lost[c][n]}' for n in (names or [])))
        sys.argv = sys.argv[:2]
    # JPEG pull: share of 0 estimates on unmarked trials, per axis
    if unmarked and unmarked[0].get('chip_grid'):
        for label, cond in (('JPEG', lambda c: 'jpeg' in c), ('no JPEG', lambda c: 'jpeg' not in c)):
            sel = [t for t in unmarked if cond(t['condition'])]
            if not sel:
                continue
            zd = sum((top(t['chip_grid'][0]['cols'], 1)[0] == 0) + (top(t['chip_grid'][0]['rows'], 1)[0] == 0) for t in sel)
            hist = defaultdict(int)
            for t in sel:
                hist[top(t['chip_grid'][0]['cols'], 1)[0]] += 1
                hist[top(t['chip_grid'][0]['rows'], 1)[0]] += 1
            line = f'  unmarked {label}: d estimate 0 on {zd}/{2*len(sel)} axes ({100*zd/(2*len(sel)):.1f}%) hist {dict(sorted(hist.items()))}'
            if not fixed:
                zj = sum((top(jstat(t['chip_grid'][0]['cols8']), 1)[0] == 0) + (top(jstat(t['chip_grid'][0]['rows8']), 1)[0] == 0) for t in sel)
                line += f'; j estimate 0 on {zj}/{2*len(sel)} ({100*zj/(2*len(sel)):.1f}%)'
            print(line)
        # misses on JPEG shift conditions with a nonzero true offset (native only)
        if not fixed:
            for st in ('d', 'j'):
                miss = at0 = 0
                for t in marked:
                    c = t['condition']
                    if not (c.startswith('shift') and 'jpeg' in c):
                        continue
                    ox, oy = map(int, c.split('+')[0].split('-')[1:3])
                    g = t['chip_grid'][0]
                    ex = top(g['cols'] if st == 'd' else jstat(g['cols8']), 1)[0]
                    ey = top(g['rows'] if st == 'd' else jstat(g['rows8']), 1)[0]
                    for est, true in ((ex, (-ox) % 4), (ey, (-oy) % 4)):
                        if true != 0 and est != true:
                            miss += 1
                            at0 += est == 0
                if miss:
                    print(f'  {st}1 wrong axes on JPEG shifts (true offset != 0): {miss}, at 0: {at0} ({100*at0/miss:.0f}%)')
    # comparison with a native run
    if len(sys.argv) > 2:
        nat = {(t['image'], t['condition']): t for t in load(sys.argv[2]) if t['marked']}
        cmp = defaultdict(lambda: [0, 0, 0, 0])  # gained, lost, both, neither
        for t in marked:
            o = nat[(t['image'], t['condition'])]
            a = t['result_tau0'] == 'detected' and t['decoded_id'] == t['embedded_id']
            b = o['result_tau0'] == 'detected' and o['decoded_id'] == o['embedded_id']
            k = 0 if a and not b else 1 if b and not a else 2 if a else 3
            cmp[group(t['condition'])][k] += 1
        for gname, (ga, lo, bo, ne) in cmp.items():
            print(f'  vs native {gname}: fixed gains {ga}, loses {lo}, both {bo}, neither {ne}')
        # The image as the unit: per image and group, (gained - lost) / trials; a sign test
        # over the images whose difference is not 0, and a t interval of the mean.
        down = any('lanczos' in t['condition'] for t in marked)
        per = defaultdict(lambda: defaultdict(lambda: [0, 0]))  # group -> image -> [net, trials]
        for t in marked:
            o = nat[(t['image'], t['condition'])]
            a = t['result_tau0'] == 'detected' and t['decoded_id'] == t['embedded_id']
            b = o['result_tau0'] == 'detected' and o['decoded_id'] == o['embedded_id']
            e = per[fine(t['condition'], down)][t['image']]
            e[0] += int(a) - int(b)
            e[1] += 1
        for gname, imgs in per.items():
            d = [100 * net / n for net, n in imgs.values()]
            m = sum(d) / len(d)
            better, worse = sum(x > 0 for x in d), sum(x < 0 for x in d)
            sd = math.sqrt(sum((x - m) ** 2 for x in d) / (len(d) - 1)) if len(d) > 1 else 0.0
            half = t_quantile(len(d) - 1) * sd / math.sqrt(len(d)) if len(d) > 1 else float('nan')
            print(f'  by image {gname}: {better} better, {worse} worse of {len(d)}, sign test p = {sign_test(better, worse):.2g}; '
                  f'mean {m:+.2f} points, 95% {m - half:+.2f} to {m + half:+.2f}')

main()
