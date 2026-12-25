"""Generate authored JSONL for actual A8 local protocol; no benchmark input.
Pipe to a fresh disposable IDEA database: python3 persistence-demo.py |
    idea /tmp/a8-demo.grafeo serve
Artifact bytes and claims are synthetic fixture labels, not genuine observations.
"""
import hashlib
import json

def emit(**obj):
    print(json.dumps(obj, ensure_ascii=False))
id = "a8-demo"
def apply(mutation):
    emit(op="evidence-apply", id=id, mutation=mutation)
def event(agent, day):
    return dict(world="fixture", predicate="inspect", agent=agent, theme="cabin",
                time=day, recipient=None)
def observation(source, truth, event, payload, old=None):
    digest=hashlib.sha256(payload.encode()).hexdigest()
    o=dict(source=source, artifact="authored:"+digest, artifact_digest=digest,
           evidence_locator="fixture-row-0", event=event, truth=truth,
           extent={"Positive":"WitnessedOccurrence","Negative":"FullNegativeCoverage"}[truth])
    a=dict(payload=payload,digest=digest)
    if old is None:
        apply(dict(op="observe",observation=o,artifact=a))
    else:
        apply(dict(op="correct",old=old,replacement=o,artifact=a,
                   reason="fixture: corrected source observation"))
t=event("mira","tuesday")
w=event("lena","wednesday")
emit(op="evidence-init",id=id)
for source in ["fixture-a","fixture-b"]:
    apply(dict(op="source",source=dict(id=source,world="fixture",
        attestation="authored synthetic independent-label fixture, not authentic sensor")))
spec=[dict(id="h1",predictions=[dict(event=t,truth="Positive"),dict(event=w,truth="Negative")]),
      dict(id="h2",predictions=[dict(event=t,truth="Negative"),dict(event=w,truth="Positive")])]
experiments=[dict(id="t",event=t),dict(id="w",event=w)]
emit(op="evidence-hypotheses-register",id=id,set="h",spec=spec)
emit(op="evidence-next",id=id,set="h",experiments=experiments)
observation("fixture-a","Positive",t,"authored occurrence witness")
emit(op="evidence-assess",id=id,event=t)
observation("fixture-b","Negative",t,"authored full-negative scope observation")
emit(op="evidence-assess",id=id,event=t)
observation("fixture-a","Negative",t,"authored corrected negative scope observation",old=2)
emit(op="evidence-assess",id=id,event=t)
emit(op="evidence-assess",id=id,event=event("mira","friday"))
emit(op="evidence-next",id=id,set="h",experiments=experiments)
emit(op="evidence-view",id=id)
