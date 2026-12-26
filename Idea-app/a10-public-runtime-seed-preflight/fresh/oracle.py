"""Independent direct-membership reference; not imported by the learner or teacher."""
from itertools import product

IDS = tuple(f"seed-sim-{i:02}" for i in range(1, 7))
NAMES = IDS + ("intersection-nat", "intersection-positive", "intersection-empty")
APPLICABLE = (IDS[0], IDS[2], IDS[3], IDS[4], IDS[5], "intersection-positive", "intersection-empty")
EXCLUDED = {IDS[1]: "depends_on_more_than_restrictor_and_intersection_counts",
            "intersection-nat": "not_boolean"}

def worlds():
    # Deterministic independent 340 labeled complete worlds; lexicographic membership codes.
    for size in range(1, 5):
        u = [f"synthetic-{i}" for i in range(size)]
        for tags in product((0,1,2,3), repeat=size):
            yield {"universe": u.copy(), "restrictor": [k for k,t in zip(u,tags) if t in (1,3)],
                   "scope": [k for k,t in zip(u,tags) if t in (2,3)], "complete_membership": True}

def direct(name, w):
    # Use list membership, no candidate AST, set teacher, program receipts, or behavior ID.
    r, s, u = w["restrictor"], w["scope"], w["universe"]
    if w["complete_membership"] is not True or not 1 <= len(u) <= 4 or len(u)!=len(set(u)) or any(k not in u for k in r+s):
        raise ValueError("oracle requires complete synthetic domain")
    overlap = sum(k in s for k in r)
    if name == IDS[0]:
        return overlap > 1 and any(k not in s for k in r)
    if name == IDS[1]:
        return any(k in s for k in r) and any(k not in r for k in s)
    if name == IDS[2]:
        return overlap == 1
    if name == IDS[3]:
        return overlap > 1
    if name == IDS[4]:
        return 2 * overlap > len(r)
    if name == IDS[5]:
        return all(k in s for k in r)
    if name == "intersection-nat":
        return overlap
    if name == "intersection-positive":
        return any(k in s for k in r)
    if name == "intersection-empty":
        return not any(k in s for k in r)
    raise ValueError("unsupported fixed name")

def table(name):
    """Fixed independent r=1..4 and n=0..r oracle; external scope cannot enter."""
    out=[]
    for r in range(1,5):
        u=[f"synthetic-{i}" for i in range(r)]
        for n in range(r+1):
            out.append(direct(name, {"universe":u,"restrictor":u,"scope":u[:n],"complete_membership":True}))
    return out
