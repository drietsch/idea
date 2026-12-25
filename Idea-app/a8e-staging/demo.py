"""Controlled A8e demonstration via actual IDEA local stdio API.

Run on a fresh disposable database or explicitly hash-confirmed disposable base copy. Simulator is authored and
deterministic; public source, private generated database/report. No corpus.
"""
import hashlib
import json
from pathlib import Path
import subprocess
import sys

if len(sys.argv) not in (4,5):
    raise SystemExit("usage: demo.py IDEA_BINARY FRESH_DATABASE FRESH_REPORT [EXPLICIT_BASE_SHA256]")
binary, db, report = map(Path, sys.argv[1:4])
if report.exists():
    raise SystemExit("refusing to overwrite report")
if db.exists():
    if len(sys.argv)!=5 or hashlib.sha256(db.read_bytes()).hexdigest()!=sys.argv[4]:
        raise SystemExit("existing database needs an explicit exact base SHA256; use a disposable copy")
elif len(sys.argv)==5:
    raise SystemExit("expected existing base database")
p = subprocess.Popen([str(binary.resolve()), str(db.resolve()), "serve"],
                     stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
ledger = "l"
target = dict(predicate="lift", theme="platform", time="three-ticks", recipient=None)
exposures = []

def call(op, **args):
    p.stdin.write(json.dumps(dict(op=op, **args))+"\n")
    p.stdin.flush()
    reply = json.loads(p.stdout.readline())
    if not reply["ok"]:
        raise RuntimeError(f"{op}: {reply['error']}")
    return reply["result"]

def mutate(**mutation):
    return call("evidence-apply", id=ledger, mutation=mutation)

def observed_world(world, load, marker):
    call("observe", id=world, world={"objects":{f"rig-{d}":{"drive":str(d)}
         for d in range(8)}, "complete_objects":True})
    packet = dict(schema="context-boundary-features-v1",features=dict(load=load,marker=marker))
    r=mutate(op="source",source=dict(id=world,world=world,attestation=json.dumps(packet)))
    return r["revision"]-1

def measure(world, load, drive, purpose):
    h=v=0
    reached=False
    heights=[]
    for _ in range(3):
        v+=drive-load
        nxt=h+v
        if nxt<=0: h=v=0
        elif nxt>=6: h,v,reached=6,0,True
        else: h=nxt
        heights.append(h)
    entity=f"rig-{drive}"
    payload=json.dumps(dict(schema="authored-lift-demo-v1",world=world,entity=entity,
                          load=load,drive=drive,heights=heights,reached=reached,purpose=purpose))
    digest=hashlib.sha256(payload.encode()).hexdigest()
    o=dict(source=world,artifact="artifact-"+digest,artifact_digest=digest,
           evidence_locator="/heights",event=dict(world=world,agent=entity,**target),
           truth="Positive" if reached else "Negative",
           extent="WitnessedOccurrence" if reached else "FullNegativeCoverage")
    r=mutate(op="observe",observation=o,artifact=dict(payload=payload,digest=digest))
    index=r["revision"]-1
    exposures.append(dict(world=world,entity=entity,observation=index,
                          artifact_digest=digest,reached=reached,purpose=purpose))
    return index

def seed(world, context, load, marker):
    index=observed_world(world,load,marker)
    call("context-register",id=context,descriptor=dict(load=load,marker=marker))
    call("context-bind",world=world,context=context,ledger=ledger,source_index=index,
         attestation="authored simulated seed fixture")
    inquiry="seed-"+context
    step=call("context-start",id=inquiry,label="lift reaches platform",world=world,
              context=context,target=target)
    while step["status"]=="ask":
        entity=step["experiment"]["entity"]
        i=measure(world,load,int(entity.removeprefix("rig-")),"seed-acquisition")
        step=call("context-feedback",id=inquiry,world=world,entity=entity,
                  ledger=ledger,observation=i,active=True)
    assert step["status"]=="learned"
    call("context-activate",id=inquiry)
    return index

def case(name,world,load,drive,purpose,experiment=None):
    i=measure(world,load,drive,name)
    entity=f"rig-{drive}"
    return call("boundary-measure",id="b",spec=dict(id=name,world=world,entity=entity,
                probe=entity,observation=i,purpose=purpose,experiment=experiment))

def ask(text):
    r=call("boundary-ask-english",id="b",question=text)
    return dict(question=text,result=r)

try:
    call("evidence-init",id=ledger)
    worlds=[
        ("old-seed",seed("old-seed","light",2,"amber")),
        ("new-seed",seed("new-seed","heavy",4,"blue")),
        ("crossed-light",observed_world("crossed-light",2,"blue")),
        ("crossed-heavy",observed_world("crossed-heavy",4,"amber"))]
    spec=dict(label="lift reaches platform",target=target,
              domains={"load":dict(kind="integer",values=[2,4]),
                       "marker":dict(kind="category",values=["amber","blue"])},
              references=[dict(context="light",world="old-seed"),
                          dict(context="heavy",world="new-seed")],
              probes=[dict(id=f"rig-{d}",entities=[f"rig-{d}",f"rig-{d}"]) for d in [3,5]])
    call("boundary-start",id="b",spec=spec)
    for world,index in worlds:
        call("boundary-world",id="b",world=world,ledger=ledger,source_index=index)
    case("seed-old-case","old-seed",2,3,"boundary")
    case("seed-new-case","new-seed",4,3,"boundary")
    candidate="Under load 2 and marker blue in world crossed-light, which context applies?"
    initial=ask(candidate)
    assert initial["result"]["reason"]=="ambiguous_context"
    call("boundary-experiment",id="b",spec=dict(id="cross-probe",
         features=dict(load=2,marker="blue"),probe="rig-3"))
    assert call("boundary-next",id="b")["choice"]["experiment"]["id"]=="cross-probe"
    case("cross-boundary-case","crossed-light",2,3,"boundary","cross-probe")
    call("boundary-activate",id="b")
    for w,load,prefix in [("crossed-light",2,"cross"),("crossed-heavy",4,"other")]:
        for d in (3,5): case(f"{prefix}-check-{d}",w,load,d,"applicability")
        call("boundary-bind",id="b",world=w)
    qs=[
        "In world crossed-light, with load 2 and marker blue, does rig-3 lift platform during three-ticks?",
        "Given marker amber and load is 4 in world crossed-heavy, does rig-3 lift platform during three-ticks?",
        "In world crossed-heavy under load = 4, does the selected rule apply to rig-3?",
        candidate,
        "In world crossed-light, if load is 4, does rig-3 lift platform during three-ticks?"]
    results=[ask(q) for q in qs]
    assert [r["result"]["status"] for r in results]==[
        "conditional_program_outcome","conditional_program_outcome",
        "rule_applicability","context_candidate","abstain"]
    assert [r["result"]["answer"] for r in results]==[True,False,True,"light",None]
    before=call("inspect")["records"]
    _=ask(qs[0])
    after=call("inspect")["records"]
    assert before==after, "English read-only query changed graph"
    report.write_text(json.dumps(dict(scope="authored development fixture",
        initial=initial,answers=results,exposures=exposures,read_only=True),indent=2))
    print(json.dumps(dict(database=str(db),report=str(report),queries=len(results),observations=len(exposures),
                          read_only=True,actual_local_protocol=True)))
finally:
    p.stdin.close()
    if p.wait()!=0:
        raise RuntimeError("IDEA local protocol failed")
