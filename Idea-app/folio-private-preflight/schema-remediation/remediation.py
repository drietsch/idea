#!/usr/bin/env python3
"""Distinct F0R five-field carrier and proxy grouping. No corpus access on import.
Original oracle, candidate, raw runner, scorer and F0 source remain unchanged.
"""
import argparse,collections,sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
OLD=HERE.parent/"pipeline"
sys.path.insert(0,str(OLD))
import common as c
from common import require,sha,canon,digest,hash_text,read,put,private_dir
import custodian as old
PINNED_FIRST={
 "F0.json":"8d811c56fe99ecc6ee151ae8fa75bb9966877e100ee7f7c6e0e9917e60236660",
 "custody/F2-SEALED.json":"32ab576192c6e48c56a3d77b289f9f31ecfbf7ccb586f0eb6e41ec8d0f27866e",
 "SUMMARY.json":"3ec293ee62070cf3c4bf9794ecf6e872184e0b4b17b992c70dcbf8da777e401a",
 "SCHEMA-DISCREPANCY.json":"9581710f192f2aac9ff12d06ffa986557903e5e2efc2577b010c95f404898e07"}
FIRST_RAW_SHA="6922c988ef10987bd6545568ee8e63e897af80994591fa20539767da58f8e3d1"
FIELDS={"premises","premises-FOL","conclusion","conclusion-FOL","label"}
SHAPE={"premises":"list","premises-FOL":"list","conclusion":"str","conclusion-FOL":"str","label":"str"}
def sources():
    return {p.relative_to(c.ROOT).as_posix():sha(p)for p in sorted(HERE.glob("*"))if p.suffix in (".py",".md")and p.is_file()}
def check_first(path):
    require(all(sha(path/k)==v for k,v in PINNED_FIRST.items()),"original_failed_campaign_changed")
    f=read(path/"F0.json");s=read(path/"SUMMARY.json");x=read(path/"SCHEMA-DISCREPANCY.json")
    require(f["source"]==c.actual_source(),"original_source_changed")
    require(s["eligible"]==s["admitted"]==0 and s["coverage"] is None and s["qualification"]["dispositions"]=={"malformed":204},"original_failure_not_exact")
    require(x["rows"]==204 and x["shapes"]==[{"fields":SHAPE,"rows":204}]and x["candidate_inference_calls"]==0 and x["raw_text_or_gold_values_displayed"]is False and x["raw_sha256"]==FIRST_RAW_SHA,"shape_only_discrepancy_changed")
    return f
def check_rights(r):
    require(r["full_official_v0_private_qualified"]is True and r["validation_only"]is True and r["private_diagnostic_only"]is True,"rights_unqualified")
    require(r["source_categories_available"]is False and r["official_story_ids_available"]is False,"fabricated_source_identity")
    require(r["version_commit"]=="5d7bb84c7edab3fb358e057d2807f19cf5cf5e2d"and r["license"]=="CC-BY-SA-4.0","right_version")
    require(r["known_exposed_topics"]==["wild turkey"]and isinstance(r["provenance_basis"],list)and bool(r["provenance_basis"]),"rights_evidence_or_topic")
def verify_f0r(path,ledger=None):
    f=read(path)
    require(f["schema"]=="folio-private-f0r-schema-remediation-v1"and f["remediation_source"]==sources()and f["source"]==c.actual_source(),"source_changed")
    require(f["first_campaign_pins"]==PINNED_FIRST and f["raw_blob_sha256"]==FIRST_RAW_SHA,"prior_failure_pin")
    require(f["raw_values_accessed_by_implementation"]is False and f["candidate_outputs_accessed"]is False and f["same_pre_access_ledger"]is True and f["private_only"]is True and f["no_training"]is True,"freeze_contract")
    check_rights(f["right_review"])
    if ledger is not None:require(sha(ledger)==f["cumulative_ledger_sha256"],"pre_access_ledger_changed")
    return f

def freeze(argv):
    a=argparse.ArgumentParser()
    for x in ("first_campaign","binary","graph","ledger","metadata_delta","right_review","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f=check_first(p.first_campaign)
    r=read(p.right_review);check_rights(r)
    c.verify_candidate(read(c.BASE/"SOURCE-ONLY-PIN.json"),p.binary,p.graph)
    require(sha(p.ledger)==f["cumulative_ledger_sha256"]and sha(p.metadata_delta)==f["folio_metadata_delta_sha256"],"not_exact_preaccess_ledger_or_metadata")
    require(sha(p.binary)==f["candidate_binary_sha256"],"candidate_changed")
    out={"schema":"folio-private-f0r-schema-remediation-v1","source":c.actual_source(),"remediation_source":sources(),
        "first_campaign_pins":PINNED_FIRST,"raw_blob_sha256":FIRST_RAW_SHA,"validation":f["validation"],
        "graph_logical_sha256":f["graph_logical_sha256"],"graph_records":f["graph_records"],"graph_manifest_sha256":f["graph_manifest_sha256"],
        "candidate_binary_sha256":f["candidate_binary_sha256"],"source_only_prior_pin_sha256":f["source_only_prior_pin_sha256"],
        "cumulative_ledger_sha256":f["cumulative_ledger_sha256"],"folio_metadata_delta_sha256":f["folio_metadata_delta_sha256"],
        "right_review_sha256":sha(p.right_review),"right_review":r,"known_schema":SHAPE,"raw_population":204,
        "group_proxy":"normalized full premise set, shared whole nontrivial normalized utterance, transitive closure",
        "raw_values_accessed_by_implementation":False,"candidate_outputs_accessed":False,"same_pre_access_ledger":True,"private_only":True,"no_training":True}
    put(p.output,out);print(sha(p.output))

def row_decode(raw,l):
    x=c.strict_json(raw)
    require(isinstance(x,dict)and set(x)==FIELDS,"unexpected_validation_schema")
    require(type(x["premises"])is list and type(x["premises-FOL"])is list,"invalid_premise_carrier")
    p=old.sentences(x["premises"]);g=old.sentences(x["premises-FOL"])
    q=x["conclusion"];h=x["conclusion-FOL"];label=x["label"]
    require(isinstance(q,str)and q.strip()and isinstance(h,str)and h.strip()and len(p)==len(g),"nonaligned_premises")
    require(isinstance(label,str)and label.casefold()in c.LABELS,"unknown_label")
    uid=digest(["FOLIO","v0.0","validation","physical_line",l,digest(x)])
    req={"premises":p,"conclusion":q,"mode":"controlled_literal_v1"}
    raw_text=p+[q];formal=g+[h]
    texts=raw_text+formal+["\n".join(p),"\n".join(g),"\n".join(raw_text),"\n".join(formal)]
    text=set().union(*(c.fingerprints(s)for s in texts))
    prem=sorted({c.normalized(s)for s in p})
    require(all(prem),"empty_normalized_premise")
    group=digest(prem)
    keys=sorted({c.normalized(s)for s in raw_text if len(c.normalized(s))>=24})
    return {"uid":uid,"line":l,"raw_line_sha256":hashlib.sha256(raw).hexdigest(),
      "premise_group_proxy":group,"group_keys":keys,"raw_request":req,"gold_premises":g,"gold_conclusion":h,
      "source_label":c.LABELS[label.casefold()],"text_hashes":sorted(text)}
import hashlib

def qualify_data(data,ledger_hits,topics,metadata_hashes):
    records=[];bad=[]
    for l,raw in enumerate(data.splitlines(),1):
        try:records.append(row_decode(raw,l))
        except (ValueError,TypeError,KeyError,UnicodeError)as e:
            bad.append({"line":l,"raw_line_sha256":hashlib.sha256(raw).hexdigest(),"disposition":"malformed",
              "reason_code":str(e)if str(e) in ("unexpected_validation_schema","invalid_premise_carrier","nonaligned_premises","unknown_label","empty_normalized_premise","duplicate_json_key","nonfinite_json_number")else "invalid_json_or_utf8"})
    uf=old.UF(len(records));keys={};exact_queries={};duplicate=set()
    for i,r in enumerate(records):
        p=r["raw_request"]["premises"];q=r["raw_request"]["conclusion"]
        query=digest([r["premise_group_proxy"],c.normalized(q)])
        if query in exact_queries:
            j=exact_queries[query];uf.add(i,j);duplicate.update((i,j))
        else:exact_queries[query]=i
        ks=[("premise_set",r["premise_group_proxy"])]+[("text",k)for k in r["group_keys"]]
        for k in ks:
            if k in keys:uf.add(i,keys[k])
            else:keys[k]=i
    components=collections.defaultdict(list)
    for i in range(len(records)):components[uf.root(i)].append(i)
    for i,r in enumerate(records):
        texts=r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]]
        r["contact_like"]=old.contact_like(texts)
        r["direct_text_overlap"]=bool(ledger_hits&set(r["text_hashes"]))
        r["known_source_topic_overlap"]=any(c.normalized(t)in c.normalized(" ".join(texts))for t in topics)
        windows=set().union(*(c.phrase_fingerprints(s)for s in texts))
        r["known_source_window_overlap"]=bool(metadata_hashes&windows)
        r["duplicate_query"]=i in duplicate
        r["raw_limit"]=len(texts)-1>16 or any(len(s.encode())>1024 for s in texts)or sum(len(s.encode())for s in texts)>8192
    for inds in components.values():
        group=digest([records[i]["uid"]for i in inds])
        flags={k:any(records[i][k]for i in inds)for k in ("contact_like","direct_text_overlap","known_source_topic_overlap","known_source_window_overlap","duplicate_query")}
        # Never pass contact-linked or novelty-excluded groups through gold
        # parsing. Gold independently qualifies remaining rows only.
        blocked=any(flags.values())or bool(bad)
        for i in inds:
            r=records[i];r["component"]=group;r["component_flags"]=flags;r["gold"]=None
            if not blocked:
                try:r["gold"]=old.verdict(r["gold_premises"],r["gold_conclusion"])
                except old.Refuse as e:r["gold"]={"status":"unsupported","reason":str(e)}
            r["gold_invalid"]=r["gold"]is not None and r["gold"]["status"]not in ("unsupported",r["source_label"])
        flags["gold_invalid"]=any(records[i]["gold_invalid"]for i in inds)
        for i in inds:
            r=records[i]
            if flags["contact_like"]:d="contact_like_private"if r["contact_like"]else "linked_contact_like_private"
            elif flags["duplicate_query"]:d="duplicate_query_group"
            elif flags["direct_text_overlap"]:d="direct_overlap"if r["direct_text_overlap"]else "linked_overlap"
            elif flags["known_source_topic_overlap"]or flags["known_source_window_overlap"]:d="known_source_metadata_overlap"if r["known_source_topic_overlap"]or r["known_source_window_overlap"]else "linked_source_metadata_overlap"
            elif bool(bad):d="malformed_linkage_unresolved"
            elif flags["gold_invalid"]:d="gold_invalid"if r["gold_invalid"]else "linked_gold_invalid"
            elif r["gold"]is None or r["gold"]["status"]=="unsupported":d="gold_outside_fragment_or_budget"
            else:d="eligible"
            r["disposition"]=d
            # Existing scorer expects this field, but strict bare-ID analysis
            # has no denominator because the exact release contains no IDs.
            r["strict_numeric_id_disposition"]="not_applicable_no_source_ids"
    return records,bad

def qualify(argv):
    a=argparse.ArgumentParser()
    for x in ("f0r","first_campaign","ledger","metadata_delta","blob","output"):a.add_argument(x,type=Path)
    p=a.parse_args(argv);f=verify_f0r(p.f0r,p.ledger);check_first(p.first_campaign)
    require(sha(p.metadata_delta)==f["folio_metadata_delta_sha256"],"metadata_changed")
    delta=read(p.metadata_delta);data=c.check_blob(p.blob)
    require(sha(p.blob)==FIRST_RAW_SHA and len(data.splitlines())==204,"reserved_validation_changed")
    targets=set()
    for l,raw in enumerate(data.splitlines(),1):
        try:targets.update(row_decode(raw,l)["text_hashes"])
        except (ValueError,TypeError,KeyError,UnicodeError):pass
    hits=c.ledger_matches(p.ledger,targets)
    rows,bad=qualify_data(data,hits,f["right_review"]["known_exposed_topics"],set(delta["text_sha256"]))
    n=len(rows)+len(bad);require(n==204,"complete_population")
    eligible=[r for r in rows if r["disposition"]=="eligible"]
    counts=collections.Counter(r["disposition"]for r in rows+bad)
    stats={"raw_rows":n,"parsed_rows":len(rows),"malformed_rows":len(bad),
      "official_story_ids_available":False,"source_category_available":False,
      "premise_group_proxies":len({r["premise_group_proxy"]for r in rows}),
      "components":len({r["component"]for r in rows}),"dispositions":dict(counts),
      "eligible":len(eligible),"eligible_premise_group_proxies":len({r["premise_group_proxy"]for r in eligible}),
      "eligible_component_count":len({r["component"]for r in eligible}),"raw_limit_in_eligible":sum(r["raw_limit"]for r in eligible),
      "eligible_labels":dict(collections.Counter(r["source_label"]for r in eligible)),
      "gold_supported_among_novel_privacy_qualified":sum(r["gold"]is not None and r["gold"]["status"]!="unsupported"for r in rows),
      "gold_reason_counts":dict(collections.Counter(r["gold"].get("reason","supported")for r in rows if r["gold"]is not None)),
      "contact_like_rows":sum(r["contact_like"]for r in rows),"direct_text_overlap":sum(r["direct_text_overlap"]for r in rows),
      "duplicate_query_rows":sum(r["duplicate_query"]for r in rows),
      "known_source_topic_overlap":sum(r["known_source_topic_overlap"]for r in rows),"known_source_window_overlap":sum(r["known_source_window_overlap"]for r in rows),
      "strict_numeric_id_sensitivity_applicable":False,"novelty_limit":"exact recorded exposure and conservative content-group proxies, not official story closure or paraphrase novelty"}
    require(sum(counts.values())==n and counts.get("eligible",0)==len(eligible),"census_accounting")
    private_dir(p.output)
    rawp=p.output/"RAW-ONLY.json";goldp=p.output/"GOLD-CUSTODY.json";statp=p.output/"QUALIFICATION.json"
    put(rawp,[{"uid":r["uid"],"request":r["raw_request"],"request_sha256":digest(r["raw_request"])}for r in eligible])
    put(goldp,{"rows":rows,"malformed":bad,"blob_sha256":sha(p.blob),"prior_ledger_matches":sorted(hits)})
    put(statp,stats)
    # Reserve for subsequent, distinct campaign exposure checks only, never
    # compare this heldout validation population against its own contents.
    raw_delta=set();ids=set()
    def visit(x):
        if isinstance(x,str):raw_delta.update(c.fingerprints(x));ids.add(hash_text(x))
        elif isinstance(x,list):
            for y in x:visit(y)
        elif isinstance(x,dict):
            for k,v in x.items():visit(k);visit(v)
    for line in data.splitlines():
        try:visit(c.strict_json(line))
        except (ValueError,TypeError,UnicodeError):ids.add(hashlib.sha256(line).hexdigest())
    raw_delta.update(targets)
    exposure=p.output/"PRIVATE-POSTCAMPAIGN-EXPOSURE.json"
    put(exposure,{"scope":"Reserved exact FOLIO v0 validation; future campaign only, no self-screening","count":len(raw_delta),"id_count":len(ids),"text_sha256":sorted(raw_delta),"id_sha256":sorted(ids)})
    f2={"schema":"folio-private-f2-v1","f0_sha256":sha(p.f0r),"raw_blob_sha256":sha(p.blob),"raw_git_blob":c.RAW_BLOB,
       "raw_only_sha256":sha(rawp),"gold_custody_sha256":sha(goldp),"qualification_sha256":sha(statp),"eligible_ids":[r["uid"]for r in eligible],
       "candidate_outputs_accessed":False,"no_training":True,"postcampaign_exposure_sha256":sha(exposure),"schema_remediation":True}
    put(p.output/"F2-SEALED.json",f2)
    print(canon(stats).decode())

def main():
    if len(sys.argv)<2:raise SystemExit("freeze|qualify|run|score")
    op=sys.argv.pop(1)
    if op=="freeze":freeze(sys.argv[1:])
    elif op=="qualify":qualify(sys.argv[1:])
    elif op=="run":
        import runner
        # Only the outer frozen-input checker is replaced; inference,
        # exact replay, read-only snapshot and shard sealing are unchanged.
        require(runner.verify_f0 is c.verify_f0,"runner_integrity")
        runner.verify_f0=verify_f0r
        runner.main()
    elif op=="score":
        import score
        require(score.verify_f0 is c.verify_f0,"scorer_integrity")
        score.verify_f0=verify_f0r
        score.main()
    else:raise SystemExit("unknown mode")
if __name__=="__main__":main()
