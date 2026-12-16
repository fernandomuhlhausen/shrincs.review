# What the recorded traces cover: python3 coverage.py <trace directory>
import gzip,json,glob,re,collections,sys
S=sys.argv[1].rstrip("/")+"/"; c=collections.Counter(); st=collections.defaultdict(collections.Counter); steps=0; writes=0; big=0; deps=collections.Counter(); resets=collections.Counter(); noreset=0; real=0; traces=0
ID=re.compile(r"/(TASK|FND|LEASE|LSE|REV|GRV|ASK|IMN|LEAD|COD|SPC|CON|IMP|PIN|QST|DIG|TOP|PRF|TVS|ADP|EXP|COV|DEC|MIS|ARJ|RSV|BUG|RPT|GML|ses_)[^/]*|/\d+(?=/|$)")
for f in glob.glob(S+"*.gz"):
    L=[json.loads(x) for x in gzip.open(f,"rt",encoding="utf8").read().split("\n") if x]; traces+=1
    isreal=any((l["pre"].get("repo") or {}).get("real") for l in L); real+=isreal
    for i,l in enumerate(L):
        steps+=1
        if "call" in l:
            k="call "+l["call"]["fn"]; c[k]+=1; st[k]["err" if "err" in l["out"] else "ok"]+=1; writes+=bool(l["post"]); continue
        p=l["req"]["path"].split("?")[0]; k=l["req"]["method"]+" "+ID.sub("/:id",p); c[k]+=1; st[k][l["res"]["status"]]+=1; writes+=bool(l["post"])
        for d in l["calls"]: deps[d["dep"]+"."+d["fn"]]+=1
        if i:
            for x in l["pre"]: resets[x]+=1
            noreset+=not l["pre"]
print("traces",traces,"steps",steps,"| steps that write",writes,"| traces on the real content",real,"| later steps with no outside change",noreset,dict(resets)); print("outbound",dict(deps)); print("distinct routes",len(c))
for k,n in c.most_common(100): print(f"{n:5} {k[:62]:62} {dict(st[k])}")
