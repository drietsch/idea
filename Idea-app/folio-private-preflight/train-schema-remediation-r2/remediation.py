#!/usr/bin/env python3
"""Prospective R2: resolve exact witnessed blank carrier grouping, not learning."""
import argparse,collections,hashlib,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"train-schema-remediation"))
# Same filename as wrapper; use exact module path rather than import alias.
import importlib.util
spec=importlib.util.spec_from_file_location("train_carrier_r1",HERE.parent/"train-schema-remediation"/"remediation.py")
r1=importlib.util.module_from_spec(spec);sys.modules[spec.name]=r1;spec.loader.exec_module(r1)
from train_carrier_r1 import c,cc,old,require,sha,canon,digest,read,put,private_dir,FIELDS,safe_reason
R1_PINS={"FREEZE-R1.json":"2b13631883fcc1b176cfbb2a541a0a5bbc346b09a328da9483e8d27aad3c8d34",
 "custody/CUSTODY-SEALED.json":"1452371018e62e9b05d71d2ae3c873d56b87a6407dde58d936b42cae71712312",
 "custody/QUALIFICATION.json":"b40c707c4235b2208afa2e89dfbd578b8a2e1820b8a705b6ad68591f97e5d685"}
R1_DISPOSITIONS={"contact_like_private":7,"linked_contact_like_private":2,"malformed_raw":4,"malformed_raw_linkage_unresolved":980,"validation_overlap":11}
def sources():
    return {p.relative_to(c.ROOT).as_posix():sha(p)for p in sorted(HERE.glob("*"))if p.suffix in(".py",".md")and p.is_file()}
def check_r1(path):
    require(all(sha(path/k)==v for k,v in R1_PINS.items()),"r1_frozen_failure_changed")
    f=r1.verify_remediation(path/"FREEZE-R1.json");q=read(path/"custody/QUALIFICATION.json")
    require(q["raw_rows"]==1004 and q["raw_structural_rows"]==1000 and q["dispositions"]==R1_DISPOSITIONS and q["annotation_pairs"]==0,"r1_failure_population")
    return f
SHAPE_SHA="615bd225587d6ee24cb9be91cbc99adca0f95bef92dc5b05f326ce94e1dc1e71"
def check_shape(x):
    require(x["schema"]=="folio-v0-train-r1-blank-carrier-schema-only-discrepancy-v1"and x["malformed_raw_rows"]==4 and x["actual_learner_calls"]==0 and x["raw_text_or_gold_values_displayed"]is False and x["raw_train_sha256"]==r1.FIRST_RAW,"blank_carrier_metadata_mismatch")
    require(x["r1_freeze_sha256"]==R1_PINS["FREEZE-R1.json"]and x["r1_qualification_sha256"]==R1_PINS["custody/QUALIFICATION.json"]and x["r1_seal_sha256"]==R1_PINS["custody/CUSTODY-SEALED.json"],"blind_metadata_r1_pin")
    require(x["structural_pattern_counts"]==[{"blank_string_count":1,"conclusion_nonempty_string":True,"example_id_type":"int","nonstring_count":0,"premises_length":6,"premises_type":"list","rows":4,"story_id_type":"int"}],"blank_carrier_structural_pattern")
def check_r2(path):
    f=read(path)
    require(f["schema"]=="folio-v0-private-training-blank-carrier-r2-v1"and f["r2_source"]==sources()and f["r1_source"]==r1.new_sources()and f["source"]==old.source_inventory(),"source_changed")
    require(f["r1_pins"]==R1_PINS and f["first_campaign_pins"]==r1.FIRST_PINS and f["train_blob_sha256"]==r1.FIRST_RAW and f["validation_delta_sha256"]==old.VAL_DELTA,"data_or_failure_pin")
    require(f["implementation_raw_values_accessed"]is False and f["learner_outputs_before_freeze"]is False and f["premises_only_teacher"]is True and f["blank_carrier_never_teacher"]is True,"contract")
    require(f["blind_blank_carrier_metadata_sha256"]==SHAPE_SHA,"blind_metadata_sha");check_shape(f["blind_blank_carrier_metadata"]);old.rights_check(f["rights"])
    return f
def freeze(argv):
    a=argparse.ArgumentParser()
    for x in ("first","r1_path","shape_metadata","validation_delta","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);r1.check_first(p.first);f=check_r1(p.r1_path);require(sha(p.shape_metadata)==SHAPE_SHA,"blind_metadata_sha");b=read(p.shape_metadata);check_shape(b)
    require(sha(p.validation_delta)==old.VAL_DELTA,"validation_delta_changed")
    put(p.output,{"schema":"folio-v0-private-training-blank-carrier-r2-v1","source":old.source_inventory(),"r1_source":r1.new_sources(),"r2_source":sources(),
      "first_campaign_pins":r1.FIRST_PINS,"r1_pins":R1_PINS,"blind_blank_carrier_metadata":b,"blind_blank_carrier_metadata_sha256":sha(p.shape_metadata),
      "train_blob_sha256":r1.FIRST_RAW,"train_git_blob":old.TRAIN_GIT,"validation_delta_sha256":old.VAL_DELTA,"rights":f["rights"],
      "premises_only_teacher":True,"blank_carrier_never_teacher":True,"conclusion_gold_available":False,"labels_used":False,"implementation_raw_values_accessed":False,"learner_outputs_before_freeze":False})
    print(sha(p.output))
def build_rows(data,validation_hashes):
    records=[];bad=[]
    for l,line in enumerate(data.splitlines(),1):
        try:
            x=c.strict_json(line);require(isinstance(x,dict)and set(x)==FIELDS,"unexpected_train_schema")
            require(type(x["premises"])is list,"invalid_premise_carrier")
            p=x["premises"]
            witnessed_blank=(len(p)==6 and all(type(s)is str for s in p)and sum(not s.strip()for s in p)==1)
            if not witnessed_blank:p=cc.sentences(p)
            q=x["conclusion"]
            require(isinstance(q,str)and q.strip(),"invalid_raw_conclusion")
            require(type(x["story_id"])is int and type(x["example_id"])is int and isinstance(x["source"],str)and x["source"].strip()and type(x["label"])is str,"invalid_source_identifier")
            # Only grouping proxy omits the witnessed blank. Original p
            # stays untouched in custody, and the whole group is quarantined.
            norms=sorted({c.normalized(s)for s in p if s.strip()});require(bool(norms)and all(norms),"empty_normalized_premise")
        except (ValueError,TypeError,KeyError,UnicodeError)as e:
            bad.append({"line":l,"line_sha256":hashlib.sha256(line).hexdigest(),"disposition":"malformed_raw","reason":safe_reason(e)});continue
        available=[s for s in p if s.strip()];texts=available+[q];tset=set().union(*(c.fingerprints(t)for t in texts+["\n".join(available),"\n".join(texts)]))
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
          "annotation_reason":"blank_premise_carrier"if witnessed_blank else None,"gold_premises":None,"witnessed_blank_carrier":witnessed_blank}
        if not witnessed_blank:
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

def main():
    if len(sys.argv)<2:raise SystemExit("freeze|qualify|learn")
    op=sys.argv.pop(1)
    if op=="freeze":freeze(sys.argv[1:])
    elif op=="qualify":
        r1.verify_remediation=check_r2
        # The exact prior custody/receipt procedure is unchanged. Check four
        # witnessed rows explicitly before any complete qualification output.
        def checked(data,validation_hashes):
            rows,bad=build_rows(data,validation_hashes)
            require(sum(r["witnessed_blank_carrier"]for r in rows)==4,"witnessed_blank_population_changed")
            require(all(r["disposition"]!="qualified_annotation_carrier"for r in rows if r["witnessed_blank_carrier"]),"blank_carrier_admitted")
            return rows,bad
        r1.build_rows=checked
        r1.qualify(sys.argv[1:])
    elif op=="learn":
        old.verify_freeze=check_r2
        old.learn(sys.argv[1:])
    else:raise SystemExit("unknown mode")
if __name__=="__main__":main()
