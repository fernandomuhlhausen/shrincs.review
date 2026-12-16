"""Exact thresholds for equal-cost WOTS+C signer operations. Python 3."""
from math import comb

M = 16**32
CAP = 65536
counts = [1]
for _ in range(32):
    counts = [sum(counts[max(0,i-15):i+1]) for i in range(len(counts)+15)]
assert sum(counts) == M and counts == counts[::-1]
for s, count in enumerate(counts):
    assert count == sum((-1)**j * comb(32,j)*comb(s-16*j+31,31)
                        for j in range(s//16+1))
assert all(counts[s] < counts[s+1] for s in range(240))

def margin(s, budget):
    # Positive when s+1 beats s. Neither cap is binding at these comparisons.
    k = budget-s
    assert 1 <= k <= CAP
    return (M-counts[s])**k - M*(M-counts[s+1])**(k-1)

starts = [1]
for s in range(240):
    # The ratio of the adjacent failure probabilities strictly decreases
    # before the cap. Exponential search followed by integer bisection.
    lo, hi = 1, 2
    while margin(s,s+hi) < 0:
        lo, hi = hi, 2*hi
    while hi-lo > 1:
        mid = (hi+lo)//2
        if margin(s,s+mid) > 0:
            hi = mid
        else:
            lo = mid
    assert margin(s,s+lo) < 0 < margin(s,s+hi)
    starts.append(s+hi)

assert all(x < y for x,y in zip(starts,starts[1:]))
assert starts[230:] == [295,303,313,325,340,360,389,433,513,697,1615]
print('Sum and first winning budget')
for s,b in enumerate(starts):
    print(s,b)

def success(s,b):
    k = min(CAP,max(0,b-s))
    den = M**k
    return (den-(M-counts[s])**k)*10**9//den

for b in (300,306,541,1000):
    winner = max(s for s,start in enumerate(starts) if start<=b)
    print('Budget, winner, successes per billion rounded down at winner and 240',
          b,winner,success(winner,b),success(240,b))
