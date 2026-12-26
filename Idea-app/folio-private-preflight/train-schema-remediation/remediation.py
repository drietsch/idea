#!/usr/bin/env python3
"""Prospective exact official TRAIN seven-field carrier correction.
No corpus access on import; no candidate or changed learner semantics.
"""
import argparse,collections,hashlib,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"training-only"))
import train_driver as old
import common as c
from common import require,sha,canon,digest,read,put,private_dir
import custodian as cc
FIRST_PINS={"FREEZE.json":"a60e5dd59482e6fc0239d3a046f5fd6dc9bdb13971466cdb7cb34e832e56a2ca",
 "custody/CUSTODY-SEALED.json":"4866df3479f7d69d88599d2425c3e647a31afd4c3d3b8e0fd64df2fc2f757ddd",
 "custody/QUALIFICATION.json":"16a71361b34a1005b24502903581d1b2023f233072b84bf619e97d19129ee619",
 "SCHEMA-DISCREPANCY.json":"03596854bdcf055a6a17b8d31272b8f6fc68891246c1da26ddd8ccfa1eb020ed",
 "custody/PRIVATE-TRAIN-EXPOSURE.json":"4d9e43cd12634cc52e45ff07cdc0c63009a2ccfa91d242dbec548022fa5da3c1"}
FIRST_RAW="008d34b750d31fa7f014e953228adf4db81ec34bbda9e7f67c96c60438d1e6b2"
SHAPE={"conclusion":"str","example_id":"int","label":"str","premises":"list","premises-FOL":"list","source":"str","story_id":"int"}
FIELDS=set(SHAPE)
def new_sources():
    return {p.relative_to(c.ROOT).as_posix():sha(p)for p in sorted(HERE.glob("*"))if p.suffix in(".py",".md")and p.is_file()}
def check_first(path):
    require(all(sha(path/k)==v for k,v in FIRST_PINS.items()),"first_train_campaign_changed")
    f=read(path/"FREEZE.json");q=read(path/"custody/QUALIFICATION.json");d=read(path/"SCHEMA-DISCREPANCY.json")
    require(f["source"]==old.source_inventory(),"original_learner_source_changed")
    require(q["raw_rows"]==1004 and q["dispositions"]=={"malformed_raw":1004}and q["annotation_pairs"]==0,"original_failure_changed")
    require(d["raw_sha256"]==FIRST_RAW and d["rows"]==1004 and d["shapes"]==[{"fields":SHAPE,"rows":1004}]and d["actual_conclusion_FOL_available"]is False and d["actual_learner_calls"]==0 and d["raw_text_or_gold_values_displayed"]is False,"schema_only_discrepancy_changed")
    return f
def verify_remediation(p):
    f=read(p)
    require(f["schema"]=="folio-v0-private-training-carrier-remediation-v1"and f["source"]==old.source_inventory()and f["remediation_source"]==new_sources(),"source_changed")
    require(f["first_campaign_pins"]==FIRST_PINS and f["train_blob_sha256"]==FIRST_RAW and f["train_git_blob"]==old.TRAIN_GIT and f["validation_delta_sha256"]==old.VAL_DELTA,"data_pin")
    require(f["premises_only_teacher"]is True and f["conclusion_gold_available"]is False and f["labels_used"]is False and f["implementation_raw_values_accessed"]is False and f["learner_outputs_before_freeze"]is False,"remediation_contract")
    old.rights_check(f["rights"])
    return f
def freeze(argv):
    a=argparse.ArgumentParser()
    for x in ("first_campaign","validation_delta","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f=check_first(p.first_campaign)
    require(sha(p.validation_delta)==old.VAL_DELTA==f["validation_delta_sha256"],"validation_delta_changed")
    old.rights_check(f["rights"])
    put(p.output,{"schema":"folio-v0-private-training-carrier-remediation-v1","source":old.source_inventory(),"remediation_source":new_sources(),
      "first_campaign_pins":FIRST_PINS,"train_blob_sha256":FIRST_RAW,"train_git_blob":old.TRAIN_GIT,"raw_population":1004,
      "validation_delta_sha256":old.VAL_DELTA,"rights":f["rights"],"known_schema":SHAPE,"premises_only_teacher":True,
      "conclusion_gold_available":False,"labels_used":False,"implementation_raw_values_accessed":False,"learner_outputs_before_freeze":False,
      "training_only":True,"world_authority":False,"candidate_inference":False})
    print(sha(p.output))
def safe_reason(e):
    s=str(e)
    return s if s in ("unexpected_train_schema","invalid_premise_carrier","invalid_raw_conclusion","invalid_source_identifier","empty_normalized_premise","nonaligned_premises","invalid_formula_carrier","duplicate_json_key","nonfinite_json_number")else "invalid_json_or_utf8"
def build_rows(data,validation_hashes):
    records=[];bad=[]
    for l,line in enumerate(data.splitlines(),1):
        try:
            x=c.strict_json(line);require(isinstance(x,dict)and set(x)==FIELDS,"unexpected_train_schema")
            require(type(x["premises"])is list,"invalid_premise_carrier");p=cc.sentences(x["premises"]);q=x["conclusion"]
            require(isinstance(q,str)and q.strip(),"invalid_raw_conclusion")
            require(type(x["story_id"])is int and type(x["example_id"])is int and isinstance(x["source"],str)and x["source"].strip()and type(x["label"])is str,"invalid_source_identifier")
            norms=sorted({c.normalized(s)for s in p});require(all(norms),"empty_normalized_premise")
        except (ValueError,TypeError,KeyError,UnicodeError)as e:
            bad.append({"line":l,"line_sha256":hashlib.sha256(line).hexdigest(),"disposition":"malformed_raw","reason":safe_reason(e)});continue
        texts=p+[q];tset=set().union(*(c.fingerprints(t)for t in texts+["\n".join(p),"\n".join(texts)]))
        # IDs scoped to exact source family/release/split, not matching
        # unrelated bare numerical IDs or fabricating validation IDs.
        story=digest(["Yale-LILY/FOLIO","v0.0","train","story_id",x["story_id"]])
        example=digest(["Yale-LILY/FOLIO","v0.0","train","example_id",x["example_id"]])
        category=x["source"].casefold()
        # Source category is metadata only, never license qualification;
        # unknown values are counted without displaying values.
        source_category=category if category in ("wikilogic","hyblogic")else "other_or_unrecognized"
        r={"line":l,"uid":digest(["FOLIO","v0.0","train","physical_line",l,hashlib.sha256(line).hexdigest()]),
          "official_story_id_pin":story,"official_example_id_pin":example,"source_category":source_category,
          "source_value_pin":digest(x["source"]),"premise_group_proxy":digest(norms),"group_keys":sorted({c.normalized(s)for s in texts if len(c.normalized(s))>=24}),
          "premises":p,"conclusion":q,"validation_match":bool(tset&validation_hashes),"contact_like":cc.contact_like(texts),
          "annotation_reason":None,"gold_premises":None}
        try:
            require(type(x["premises-FOL"])is list,"invalid_formula_carrier")
            g=cc.sentences(x["premises-FOL"]);require(len(p)==len(g),"nonaligned_premises")
            r["gold_premises"]=g
        except (ValueError,TypeError,KeyError,UnicodeError)as e:r["annotation_reason"]=safe_reason(e)
        records.append(r)
    uf=cc.UF(len(records));keys={};examples={};stories=collections.defaultdict(list);duplicates=set()
    for i,r in enumerate(records):
        st=r["official_story_id_pin"];eid=r["official_example_id_pin"];stories[st].append(i)
        if eid in examples:
            j=examples[eid];uf.add(i,j);duplicates.update((i,j))
        else:examples[eid]=i
        ks=[("official_story",st),("premise",r["premise_group_proxy"])]+[("text",x)for x in r["group_keys"]]
        for k in ks:
            if k in keys:uf.add(i,keys[k])
            else:keys[k]=i
    story_conflict=set()
    for inds in stories.values():
        if len({records[i]["premise_group_proxy"]for i in inds})!=1 or len({records[i]["source_value_pin"]for i in inds})!=1:story_conflict.update(inds)
    components=collections.defaultdict(list)
    for i in range(len(records)):components[uf.root(i)].append(i)
    for inds in components.values():
        group=digest([records[i]["uid"]for i in inds])
        hit=any(records[i]["validation_match"]for i in inds);contact=any(records[i]["contact_like"]for i in inds)
        broken=any(records[i]["annotation_reason"]is not None for i in inds)
        conflicting=any(i in story_conflict or i in duplicates for i in inds)
        for i in inds:
            r=records[i];r["component"]=group;r["story_conflict"]=i in story_conflict;r["duplicate_example_id"]=i in duplicates
            if contact:d="contact_like_private"if r["contact_like"]else "linked_contact_like_private"
            elif hit:d="validation_overlap"if r["validation_match"]else "linked_validation_overlap"
            elif conflicting:d="source_group_conflict"if r["story_conflict"]or r["duplicate_example_id"]else "linked_source_group_conflict"
            elif bad:d="malformed_raw_linkage_unresolved"
            elif broken:d="malformed_annotation"if r["annotation_reason"]else "linked_malformed_annotation"
            else:d="qualified_annotation_carrier"
            r["disposition"]=d
    return records,bad
def pairs_from_rows(rows):
    out={}
    for r in rows:
        if r["disposition"]!="qualified_annotation_carrier":continue
        # Conclusions have no FOL teacher and must never be guessed.
        for at,(raw,formula)in enumerate(zip(r["premises"],r["gold_premises"])):
            k=digest([r["component"],raw,formula])
            if k not in out:out[k]={"receipt_id":k,"group":r["component"],"raw":raw,"formula":formula,"origins":[]}
            out[k]["origins"].append({"row_uid":r["uid"],"position":at,"role":"premise"})
    return list(out.values())
def qualify(argv):
    a=argparse.ArgumentParser()
    for x in ("freeze","first_campaign","validation_delta","train_blob","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);verify_remediation(p.freeze);check_first(p.first_campaign)
    require(sha(p.validation_delta)==old.VAL_DELTA,"validation_delta_changed")
    val=set(read(p.validation_delta)["text_sha256"])
    data=p.train_blob.read_bytes();require(len(data)==old.TRAIN_BYTES and sha(p.train_blob)==FIRST_RAW,"exact_same_train_bytes")
    require(hashlib.sha1(b"blob "+str(len(data)).encode()+b"\x00"+data).hexdigest()==old.TRAIN_GIT,"train_git_blob")
    rows,bad=build_rows(data,val);pairs=pairs_from_rows(rows);n=len(data.splitlines())
    counts=collections.Counter(r["disposition"]for r in rows+bad);require(n==1004 and sum(counts.values())==n,"raw_population")
    stats={"raw_rows":n,"raw_structural_rows":len(rows),"malformed_raw_rows":len(bad),"components":len({r["component"]for r in rows}),
      "official_story_ids_available":True,"official_story_count":len({r["official_story_id_pin"]for r in rows}),
      "source_categories_available":True,"source_category_counts":dict(collections.Counter(r["source_category"]for r in rows)),
      "source_category_not_rights_authority":True,"dispositions":dict(counts),
      "annotation_reason_counts":dict(collections.Counter(r["annotation_reason"]for r in rows if r["annotation_reason"]is not None)),
      "validation_direct_rows":sum(r["validation_match"]for r in rows),"contact_direct_rows":sum(r["contact_like"]for r in rows),
      "duplicate_example_rows":sum(r["duplicate_example_id"]for r in rows),"source_story_conflict_rows":sum(r["story_conflict"]for r in rows),
      "qualified_groups":len({r["component"]for r in rows if r["disposition"]=="qualified_annotation_carrier"}),
      "qualified_rows":counts.get("qualified_annotation_carrier",0),"annotation_pairs":len(pairs),
      "original_pair_occurrences":sum(len(r["origins"])for r in pairs),
      "premises_only_teacher":True,"conclusion_gold_available":False,"conclusions_used_as_teacher":0,"labels_forwarded":False,"label_values_used":False,"validation_teacher_used":False,"training_only":True}
    private_dir(p.output)
    rawp=p.output/"ANNOTATION-PAIRS.json";custody=p.output/"TRAIN-CUSTODY.json";stats_p=p.output/"QUALIFICATION.json"
    put(rawp,pairs);put(custody,{"rows":rows,"malformed":bad,"train_blob_sha256":FIRST_RAW});put(stats_p,stats)
    # First custody already fingerprinted every exact source value. Preserve
    # rather than recompute and never feed this exposure output to learner.
    delta=p.first_campaign/"custody/PRIVATE-TRAIN-EXPOSURE.json"
    put(p.output/"PRIVATE-TRAIN-EXPOSURE.json",read(delta))
    exposure_sha=sha(p.output/"PRIVATE-TRAIN-EXPOSURE.json");require(exposure_sha==FIRST_PINS["custody/PRIVATE-TRAIN-EXPOSURE.json"],"prior_complete_exposure_changed")
    put(p.output/"CUSTODY-SEALED.json",{"schema":"folio-v0-private-training-custody-v1","freeze_sha256":sha(p.freeze),"train_git_blob":old.TRAIN_GIT,
       "train_blob_sha256":FIRST_RAW,"validation_delta_sha256":old.VAL_DELTA,"annotation_pairs_sha256":sha(rawp),"custody_sha256":sha(custody),
       "qualification_sha256":sha(stats_p),"exposure_sha256":exposure_sha,"pair_count":len(pairs),"labels_forwarded":False,"validation_teacher_used":False,"schema_remediation":True,"premises_only_teacher":True})
    print(canon(stats).decode())
def main():
    if len(sys.argv)<2:raise SystemExit("freeze|qualify|learn")
    op=sys.argv.pop(1)
    if op=="freeze":freeze(sys.argv[1:])
    elif op=="qualify":qualify(sys.argv[1:])
    elif op=="learn":
        require(old.verify_freeze.__module__=="train_driver","learner_import")
        old.verify_freeze=verify_remediation
        old.learn(sys.argv[1:])
    else:raise SystemExit("unknown mode")
if __name__=="__main__":main()
