#!/usr/bin/env python3
"""Private source-only freeze/custody/annotation learning driver. Never fetches."""
import argparse,collections,hashlib,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"pipeline"))
import common as c
from common import require,sha,canon,digest,hash_text,read,put,private_dir
import custodian as cc
from frame_grammar import Grammar,Example,align,spelling,tokenize,instantiate,Refuse,parse
TRAIN_GIT="6b199ee52af24a6e74fda22f87760a8647c9dbbd"
TRAIN_BYTES=787496
VAL_DELTA="0f0eab7ca5063a0e95d59dca4bf75fd8bf9440cf271dd0e14b4f8ba92198822d"
FIELDS={"premises","premises-FOL","conclusion","conclusion-FOL","label"}
MAX_REPLAY_MATCHES=2_000_000
def source_inventory():
    paths=list(HERE.glob("*.py"))+list(HERE.glob("*.md"))
    paths.extend([HERE.parent/"monadic_oracle.py",HERE.parent/"pipeline"/"common.py",HERE.parent/"pipeline"/"custodian.py"])
    return {p.relative_to(c.ROOT).as_posix():sha(p)for p in sorted(paths)}
def rights_check(r):
    require(r["full_official_v0_private_qualified"]is True and r["train_only"]is True and r["private_diagnostic_only"]is True,"rights_or_split")
    require(r["version_commit"]=="5d7bb84c7edab3fb358e057d2807f19cf5cf5e2d"and r["license"]=="CC-BY-SA-4.0","right_version")
    require(r["validation_never_teacher"]is True and isinstance(r["provenance_basis"],list)and bool(r["provenance_basis"]),"rights_evidence_or_validation_guard")
def verify_freeze(p):
    f=read(p)
    require(f["schema"]=="folio-v0-private-training-freeze-v1"and f["source"]==source_inventory(),"frozen_training_source_changed")
    require(f["train_git_blob"]==TRAIN_GIT and f["train_bytes"]==TRAIN_BYTES and f["validation_delta_sha256"]==VAL_DELTA,"frozen_split_changed")
    require(f["no_human_training_before_freeze"]is True and f["no_raw_acquisition_before_freeze"]is True,"freeze_contract")
    rights_check(f["rights"])
    return f
def freeze(argv):
    a=argparse.ArgumentParser()
    for x in ("validation_delta","rights","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);r=read(p.rights);rights_check(r)
    require(sha(p.validation_delta)==VAL_DELTA,"reserved_validation_delta_changed")
    v=read(p.validation_delta);require(len(v["text_sha256"])==v["count"]and len(v["id_sha256"])==v["id_count"],"validation_delta_shape")
    put(p.output,{"schema":"folio-v0-private-training-freeze-v1","source":source_inventory(),
       "train_git_blob":TRAIN_GIT,"train_bytes":TRAIN_BYTES,"path":"data/v0.0/folio-train.jsonl",
       "validation_delta_sha256":VAL_DELTA,"rights_sha256":sha(p.rights),"rights":r,
       "no_human_training_before_freeze":True,"no_raw_acquisition_before_freeze":True,
       "training_only":True,"no_world_authority":True,"no_independent_evaluation_claim":True,
       "max_replay_matches":MAX_REPLAY_MATCHES})
    print(sha(p.output))
def raw_fields(x):
    require(isinstance(x,dict)and set(x)==FIELDS,"unexpected_train_schema")
    require(type(x["premises"])is list,"invalid_premise_carrier")
    p=cc.sentences(x["premises"]);q=x["conclusion"]
    require(isinstance(q,str)and q.strip(),"invalid_raw_conclusion")
    return p,q
def annotate_fields(x,p):
    require(type(x["premises-FOL"])is list,"invalid_formula_carrier")
    g=cc.sentences(x["premises-FOL"]);h=x["conclusion-FOL"];label=x["label"]
    require(isinstance(h,str)and h.strip()and len(p)==len(g),"nonaligned_premises")
    # Preserve the original validation carrier failure policy; labels never
    # forwarded, never used to fit/score the annotation mapping.
    require(isinstance(label,str)and label.casefold()in c.LABELS,"unknown_label")
    return g,h
def shape_error(e):
    s=str(e)
    return s if s in ("unexpected_train_schema","invalid_premise_carrier","invalid_raw_conclusion","invalid_formula_carrier","nonaligned_premises","unknown_label","duplicate_json_key","nonfinite_json_number","empty_normalized_premise")else "invalid_json_or_utf8"
def build_rows(data,validation_hashes):
    records=[];bad=[]
    for l,line in enumerate(data.splitlines(),1):
        try:
            x=c.strict_json(line);p,q=raw_fields(x)
            norms=sorted({c.normalized(s)for s in p});require(all(norms),"empty_normalized_premise")
        except (ValueError,TypeError,KeyError,UnicodeError)as e:
            bad.append({"line":l,"line_sha256":hashlib.sha256(line).hexdigest(),"disposition":"malformed_raw","reason":shape_error(e)});continue
        texts=p+[q];tset=set().union(*(c.fingerprints(t)for t in texts+["\n".join(p),"\n".join(texts)]))
        r={"line":l,"uid":digest(["FOLIO","v0.0","train","physical_line",l,hashlib.sha256(line).hexdigest()]),
          "premise_group_proxy":digest(norms),"group_keys":sorted({c.normalized(s)for s in texts if len(c.normalized(s))>=24}),
          "premises":p,"conclusion":q,"validation_match":bool(tset&validation_hashes),"contact_like":cc.contact_like(texts),
          "annotation_reason":None,"gold_premises":None,"gold_conclusion":None}
        try:r["gold_premises"],r["gold_conclusion"]=annotate_fields(x,p)
        except (ValueError,TypeError,KeyError,UnicodeError)as e:r["annotation_reason"]=shape_error(e)
        records.append(r)
    uf=cc.UF(len(records));keys={};components=collections.defaultdict(list)
    for i,r in enumerate(records):
        for k in [("premise",r["premise_group_proxy"])]+[("text",x)for x in r["group_keys"]]:
            if k in keys:uf.add(i,keys[k])
            else:keys[k]=i
    for i in range(len(records)):components[uf.root(i)].append(i)
    for inds in components.values():
        group=digest([records[i]["uid"]for i in inds])
        hit=any(records[i]["validation_match"]for i in inds);contact=any(records[i]["contact_like"]for i in inds)
        for i in inds:
            r=records[i];r["component"]=group
            if contact:d="contact_like_private"if r["contact_like"]else "linked_contact_like_private"
            elif hit:d="validation_overlap"if r["validation_match"]else "linked_validation_overlap"
            elif bad:d="malformed_raw_linkage_unresolved"
            elif r["annotation_reason"]:d="malformed_annotation"
            else:d="qualified_annotation_carrier"
            r["disposition"]=d
    return records,bad
def pairs_from_rows(rows):
    # De-duplicate exact pair per component, preserve conflicting annotations
    # and all contributing row provenance. No label fields in this projection.
    out={}
    for r in rows:
        if r["disposition"]!="qualified_annotation_carrier":continue
        pairs=list(zip(r["premises"]+[r["conclusion"]],r["gold_premises"]+[r["gold_conclusion"]]))
        for at,(raw,formula)in enumerate(pairs):
            k=digest([r["component"],raw,formula])
            if k not in out:out[k]={"receipt_id":k,"group":r["component"],"raw":raw,"formula":formula,"origins":[]}
            out[k]["origins"].append({"row_uid":r["uid"],"position":at,"role":"conclusion"if at==len(pairs)-1 else "premise"})
    return list(out.values())
def qualify(argv):
    a=argparse.ArgumentParser()
    for x in ("freeze","validation_delta","train_blob","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f=verify_freeze(p.freeze)
    require(sha(p.validation_delta)==VAL_DELTA,"validation_delta_changed")
    v=read(p.validation_delta);validation=set(v["text_sha256"])
    data=p.train_blob.read_bytes();require(len(data)==TRAIN_BYTES,"train_size")
    require(hashlib.sha1(b"blob "+str(len(data)).encode()+b"\x00"+data).hexdigest()==TRAIN_GIT,"train_git_blob")
    rows,bad=build_rows(data,validation);pairs=pairs_from_rows(rows);n=len(data.splitlines())
    counts=collections.Counter(r["disposition"]for r in rows+bad);require(sum(counts.values())==n,"raw_population")
    stats={"raw_rows":n,"raw_structural_rows":len(rows),"malformed_raw_rows":len(bad),"components":len({r["component"]for r in rows}),
      "dispositions":dict(counts),"annotation_reason_counts":dict(collections.Counter(r["annotation_reason"]for r in rows if r["annotation_reason"] is not None)),
      "validation_direct_rows":sum(r["validation_match"]for r in rows),"contact_direct_rows":sum(r["contact_like"]for r in rows),
      "qualified_groups":len({r["component"]for r in rows if r["disposition"]=="qualified_annotation_carrier"}),
      "qualified_rows":counts.get("qualified_annotation_carrier",0),"annotation_pairs":len(pairs),
      "original_pair_occurrences":sum(len(r["origins"])for r in pairs),
      "source_categories_available":False,"official_story_ids_available":False,"labels_forwarded":False,"validation_teacher_used":False,"training_only":True}
    private_dir(p.output)
    rawp=p.output/"ANNOTATION-PAIRS.json";custody=p.output/"TRAIN-CUSTODY.json";stats_p=p.output/"QUALIFICATION.json"
    put(rawp,pairs);put(custody,{"rows":rows,"malformed":bad,"train_blob_sha256":sha(p.train_blob)})
    put(stats_p,stats)
    # Private hash-only exposure for future distinct diagnostic; include all
    # raw values, labels and formulas from complete train corpus, not learner.
    text=set();ids=set()
    def visit(x):
        if isinstance(x,str):text.update(c.fingerprints(x));ids.add(hash_text(x))
        elif isinstance(x,list):
            for y in x:visit(y)
        elif isinstance(x,dict):
            for k,v in x.items():visit(k);visit(v)
    for line in data.splitlines():
        try:visit(c.strict_json(line))
        except (ValueError,TypeError,UnicodeError):ids.add(hashlib.sha256(line).hexdigest())
    delta=p.output/"PRIVATE-TRAIN-EXPOSURE.json";put(delta,{"scope":"FOLIO v0 private official TRAIN only; future external test exposure","count":len(text),"id_count":len(ids),"text_sha256":sorted(text),"id_sha256":sorted(ids)})
    put(p.output/"CUSTODY-SEALED.json",{"schema":"folio-v0-private-training-custody-v1","freeze_sha256":sha(p.freeze),"train_git_blob":TRAIN_GIT,
       "train_blob_sha256":sha(p.train_blob),"validation_delta_sha256":VAL_DELTA,"annotation_pairs_sha256":sha(rawp),"custody_sha256":sha(custody),
       "qualification_sha256":sha(stats_p),"exposure_sha256":sha(delta),"pair_count":len(pairs),"labels_forwarded":False,"validation_teacher_used":False})
    print(canon(stats).decode())

def independent_local_ast(f,stack=()):
    """Independent direct AST normalization, no frame/template instantiation."""
    op=f[0]
    if op=="atom":
        kind,name=f[2]
        if kind=="var":
            require(name in stack,"free_gold_variable")
            d=next(i for i,x in enumerate(reversed(stack))if x==name);term=("bound",d)
        else:term=("constant",spelling(name))
        return ("atom",spelling(f[1]),term)
    if op in ("∀","∃"):return (op,independent_local_ast(f[2],stack+(f[1],)))
    return (op,*(independent_local_ast(x,stack)for x in f[1:]))
def validate_pair_receipt(x):
    require(set(x)=={"receipt_id","group","raw","formula","origins"}and isinstance(x["raw"],str)and isinstance(x["formula"],str),"pair_schema")
    require(x["receipt_id"]==digest([x["group"],x["raw"],x["formula"]])and isinstance(x["origins"],list)and bool(x["origins"]),"pair_provenance")
    require(all(set(o)=={"row_uid","position","role"}for o in x["origins"]),"origin_schema")
def serial_alt(ast,ev):
    return {"ast":ast,"support":[{"receipt_id":i,"group":g,"bindings":[{"slot":s,"words":w}for s,w in sorted(b.items())]}for i,g,b in ev]}
def acquire_inventory(pairs):
    require(len({x["receipt_id"]for x in pairs})==len(pairs),"duplicate_pair_receipt")
    for x in pairs:validate_pair_receipt(x)
    examples=[Example(x["group"],x["receipt_id"],x["raw"],x["formula"])for x in pairs]
    grammar=Grammar()
    try:grammar.learn(examples)
    except Refuse as e:return {"status":"inventory_unsealed","reason":str(e),"pair_denominator":len(pairs),"rules":[],"confirmed_rules":0,"independent_train_replay_complete":False}
    reject=dict(grammar.rejections)
    aligned={}
    for ex in examples:
        if ex.receipt_id in reject:continue
        frame,ast,b=align(ex.raw,ex.formula)
        direct=independent_local_ast(parse(ex.formula))
        require(instantiate(ast,b)==direct,"independent_direct_ast_disagrees")
        aligned[ex.receipt_id]=direct
    inv=grammar.inventory();records=[];checks=0
    # Verify each provisional *eligible* promoted rule on every qualified raw
    # annotation pair to which its complete matcher applies. If exact gold
    # alignment is missing, it cannot silently count as consistent evidence.
    for frame,status,alternatives in inv:
        reasons=collections.Counter();proof=[]
        if status=="eligible":
            ast=next(iter(alternatives))
            try:
                for ex in examples:
                    checks+=1
                    if checks>MAX_REPLAY_MATCHES:raise Refuse("aggregate_rule_replay_budget")
                    try:tokens=tokenize(ex.raw)
                    except Refuse:continue
                    matches=grammar._matches(frame,tokens)
                    if not matches:continue
                    expected=aligned.get(ex.receipt_id)
                    vals=[instantiate(ast,b)for b in matches]
                    result="unaligned_applicable_gold"if expected is None else("match"if all(v==expected for v in vals)else "contradiction")
                    reasons[result]+=1
                    proof.append({"receipt_id":ex.receipt_id,"group":ex.group,"compatible_bindings":len(matches),"result":result})
            except Refuse as e:
                # A global/per-frame cap must not expose any partial promotion.
                return {"status":"inventory_unsealed","reason":str(e),"pair_denominator":len(pairs),"rules":[],"confirmed_rules":0,"independent_train_replay_complete":False}
            status="confirmed_reusable"if not (reasons["contradiction"]or reasons["unaligned_applicable_gold"])else "blocked_applicable_counterevidence"
        records.append({"frame":frame,"rule_id":digest(frame),"status":status,"alternatives":[serial_alt(a,e)for a,e in alternatives.items()],"train_replay":proof,"train_replay_counts":dict(reasons)})
    return {"status":"complete_training_inventory","pair_denominator":len(pairs),"aligned":len(aligned),"alignment_rejections":reject,
      "rule_counts":dict(collections.Counter(r["status"]for r in records)),"confirmed_rules":sum(r["status"]=="confirmed_reusable"for r in records),
      "rules":records,"replay_match_checks":checks,"independent_train_replay_complete":True,
      "literal_lexicon":[{"kind":typ,"words":w,"evidence":[{"receipt_id":i,"group":g}for i,g in sorted(ev)]}for (typ,w),ev in sorted(grammar.lexicon.items())]}
def learn(argv):
    a=argparse.ArgumentParser()
    for x in ("freeze","custody_seal","pairs","qualification","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);verify_freeze(p.freeze);s=read(p.custody_seal);q=read(p.qualification);pairs=read(p.pairs)
    require(s["schema"]=="folio-v0-private-training-custody-v1"and s["freeze_sha256"]==sha(p.freeze)and s["annotation_pairs_sha256"]==sha(p.pairs)and s["qualification_sha256"]==sha(p.qualification)and s["labels_forwarded"]is False and s["validation_teacher_used"]is False,"custody_seal")
    require(len(pairs)==s["pair_count"]==q["annotation_pairs"],"training_pair_population")
    result=acquire_inventory(pairs);private_dir(p.output)
    inv=p.output/"PRIVATE-RULE-INVENTORY.json";put(inv,result)
    rejections=collections.Counter(result.get("alignment_rejections",{}).values())
    summary={"schema":"folio-v0-private-training-summary-v1","qualification":q,"training_inventory_status":result["status"],"inventory_reason":result.get("reason"),
      "annotation_pairs":len(pairs),"aligned":result.get("aligned"),"alignment_rejection_counts":dict(rejections),"rule_counts":result.get("rule_counts"),
      "confirmed_reusable":result["confirmed_rules"],"independent_train_replay_complete":result["independent_train_replay_complete"],
      "independent_human_evaluation":False,"human_accuracy_claim":False,"training_label_used_as_truth":False,"validation_teacher_used":False,
      "world_commitment":False,"canonical_rust_integrated":False,"private_data_released":False,"inventory_sha256":sha(inv),"freeze_sha256":sha(p.freeze),
      "custody_seal_sha256":sha(p.custody_seal)}
    put(p.output/"SUMMARY.json",summary);print(canon(summary).decode())
def main():
    if len(sys.argv)<2:raise SystemExit("freeze|qualify|learn")
    op=sys.argv.pop(1)
    if op=="freeze":freeze(sys.argv[1:])
    elif op=="qualify":qualify(sys.argv[1:])
    elif op=="learn":learn(sys.argv[1:])
    else:raise SystemExit("unknown mode")
if __name__=="__main__":main()
