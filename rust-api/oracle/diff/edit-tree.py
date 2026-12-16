#!/usr/bin/env python3
"""Makes a content tree that differs from another as months of work would, for an import with much to do:
retired, changed and renamed tasks, findings and reviews gone or changed, other point values and caps.

    python3 -I edit-tree.py TREE NEW

NEW shares the files it does not change with TREE. The edits depend on the file's place in the sorted list only."""
import os, re, shutil, sys

src, out = os.path.realpath(sys.argv[1]), sys.argv[2]
os.makedirs(out)
for name in os.listdir(src):
    if name in ("tasks", "findings", "reviews", "policy", "graph"):
        shutil.copytree(f"{src}/{name}", f"{out}/{name}")
        os.system(f"chmod -R u+w '{out}/{name}'")
    else:
        # Hard links, because the loaders refuse a symbolic link that leaves the tree. Nothing below writes to these files.
        if os.path.isdir(f"{src}/{name}"):
            shutil.copytree(f"{src}/{name}", f"{out}/{name}", copy_function=os.link)
        else:
            os.link(f"{src}/{name}", f"{out}/{name}")

def files(d, end=".md"):
    return sorted(os.path.join(r, f) for r, _, fs in os.walk(f"{out}/{d}") for f in fs if f.endswith(end))

def edit(path, *subs):
    text = open(path, encoding="utf-8").read()
    for pattern, new in subs:
        text = re.sub(pattern, new, text, count=1, flags=re.M)
    open(path, "w", encoding="utf-8").write(text)

count = {}
def did(what):
    count[what] = count.get(what, 0) + 1

for i, p in enumerate(files("tasks")):
    if i % 97 == 0:
        os.remove(p); did("task removed")
    elif i % 53 == 0:
        edit(p, (r'^title: "(.*)"$', r'title: "Amended: \1"'), (r"^priority: \d+$", f"priority: {i % 100}"), (r"^slots: \d+$", f"slots: {1 + i % 4}")); did("task changed")
    elif i % 71 == 0:
        edit(p, (r'^min_tier: "T\d"$', 'min_tier: "T2"'), (r'^points_basis: ".*"$', 'points_basis: "250"')); did("task tier and points changed")
    elif i % 83 == 0:
        edit(p, (r'^baseline: "R\d+"$', 'baseline: "R1"')); did("task baseline changed")

findings = sorted(os.listdir(f"{out}/findings"))
for i, d in enumerate(findings):
    path = f"{out}/findings/{d}"
    f = f"{path}/finding.md"
    reviews = sorted(os.path.join(r, x) for r, _, fs in os.walk(path) for x in fs if x.startswith("REV-"))
    if i % 211 == 0:
        shutil.rmtree(path); did("finding removed")
    elif not os.path.exists(f):
        continue
    elif i % 37 == 0:
        edit(f, (r'^claimed_severity: "?\w+"?$', f'claimed_severity: "{["low", "medium", "high", "critical"][i % 4]}"')); did("finding severity changed")
    elif i % 41 == 0 and reviews:
        os.remove(reviews[0]); did("finding review removed")
    elif i % 43 == 0 and reviews:
        edit(reviews[-1], (r'^verdict: "?valid"?$', 'verdict: "invalid"')); did("finding review turned")

for i, p in enumerate(files("reviews")):
    if i % 29 == 0:
        os.remove(p); did("object review removed")

edit(f"{out}/policy/points.yaml", (r"^version: .*$", "version: points-test"), (r"^null_result_accepted: \d+$", "null_result_accepted: 55"),
     (r"^null_result_daily_cap: \d+$", "null_result_daily_cap: 200"), (r"^review_matched_object: \d+$", "review_matched_object: 30"), (r"^duplicate_spam_penalty: -\d+$", "duplicate_spam_penalty: -333"))
print(count)
