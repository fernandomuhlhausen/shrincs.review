#!/usr/bin/env python3
"""Compares the databases imports.ts and imports.rs left in OUT: schema, and every row of every table with its types.

    python3 -I imports.py OUT

Prints per step the rows compared, the first difference of each table that differs, and what the step wrote to the
ledger and the audit log, so that an empty comparison does not pass for a good one."""
import glob, os, sqlite3, sys

out, bad = sys.argv[1], 0
key = lambda p: int(os.path.basename(p).split("-")[1])
before = {}
for ts in sorted(glob.glob(f"{out}/ts-*.db"), key=key):
    step = os.path.basename(ts)[3:-3]
    a, b = (sqlite3.connect(f"file:{p}?mode=ro", uri=True) for p in (ts, f"{out}/rust-{step}.db"))
    a.text_factory = b.text_factory = bytes
    schema = "SELECT type, name, tbl_name, sql FROM sqlite_master ORDER BY type, name"
    if a.execute(schema).fetchall() != b.execute(schema).fetchall():
        bad += 1
        print(f"{step}: the schemas differ")
    total, differ = 0, 0
    for (name,) in a.execute("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").fetchall():
        name = name.decode()
        cols = [c[1].decode() for c in a.execute(f'PRAGMA table_info("{name}")')]
        sql = f'SELECT * FROM "{name}" ORDER BY rowid'
        x, y = a.execute(sql), b.execute(sql)
        wrong = 0
        while True:
            p, q = x.fetchone(), y.fetchone()
            if p is None and q is None:
                break
            total += 1
            # 1 == 1.0 in Python: compare the types too.
            if p != q or [type(v) for v in p] != [type(v) for v in q]:
                wrong += 1
                if wrong == 1:
                    if p is None or q is None:
                        print(f"{step}: {name}: only in {'rust' if p is None else 'ts'}: {str(p or q)[:600]}")
                    else:
                        print(f"{step}: {name}: row {str(p[0])[:60]}")
                        for c, v, w in zip(cols, p, q):
                            if v != w or type(v) is not type(w):
                                i = next((i for i in range(min(len(v), len(w))) if v[i] != w[i]), min(len(v), len(w))) if isinstance(v, bytes) and isinstance(w, bytes) else 0
                                cut = lambda s: s[max(0, i - 60):i + 160] if isinstance(s, bytes) else s
                                print(f"    {c}\n      ts   {cut(v)}\n      rust {cut(w)}")
        if wrong:
            differ += 1
            print(f"{step}: {name}: {wrong} rows differ")
    bad += differ
    tell = lambda sql: ", ".join(f"{k.decode()} {n}" for k, n in a.execute(sql))
    seen, ledger = before.get("audit", 0), before.get("ledger", 0)
    print(f"{step}: {total} rows compared, {differ} tables differ")
    print("    audit: ", tell(f"SELECT op, COUNT(*) FROM audit WHERE seq > {seen} GROUP BY op"))
    print("    ledger:", tell(f"SELECT event, COUNT(*) FROM ledger WHERE seq > {ledger} GROUP BY event"))
    before = {t: a.execute(f"SELECT COALESCE(MAX(seq), 0) FROM {t}").fetchone()[0] for t in ("audit", "ledger")}
print("equal" if not bad else f"{bad} differences")
sys.exit(bad > 0)
