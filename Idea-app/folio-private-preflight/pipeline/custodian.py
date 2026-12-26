#!/usr/bin/env python3
"""Isolated exact source screening. Never imports/runs IDEA. Prints counts only."""
import argparse,collections,sys
from common import *
sys.path.insert(0,str(BASE))
from monadic_oracle import verdict,Refuse
FIELDS={"premises","premises-FOL","conclusion","conclusion-FOL","label","story-id","example-id","source"}
# Conservative private-data guard; no matched text emitted. These fixed
# contact-like patterns are applied before any candidate/gold execution.
CONTACT_PATTERNS=tuple(re.compile(v,re.IGNORECASE)for v in (
    r"(?<![\w.+-])[\w.+-]+@[\w.-]+\.[A-Za-z]{2,}\b",
    r"\b(?:https?://|www\.)[^\s]+",
    r"(?<!\w)@[A-Za-z0-9_]{2,32}\b",
    r"(?<!\d)(?:\+?\d{1,3}[ .-]?)?(?:\(\d{2,4}\)|\d{2,4})[ .-]\d{2,4}[ .-]\d{2,4}(?!\d)",
    r"(?<!\d)\+?\d{7,15}(?!\d)",
    r"\b\d{1,5}\s+(?:[A-Za-z][A-Za-z.'-]*\s+){1,5}(?:Street|St|Road|Rd|Avenue|Ave|Lane|Ln|Boulevard|Blvd|Drive|Dr|Court|Ct|Way|Terrace|Place|Pl)\b",
    r"\b(?:\d{1,3}\.){3}\d{1,3}\b",
    r"\b(?:SSN|social security|passport|account|card)\s*(?:no\.?|number|#|:)?\s*[A-Z0-9-]{6,}\b",
))
def contact_like(values):
    return any(p.search(v)is not None for v in values for p in CONTACT_PATTERNS)
def identifier(x):
    require(type(x)in (str,int)and len(str(x))<=256 and str(x).strip(),"bad_id")
    return [type(x).__name__,x]
def sentences(x):
    out=x.split("\n")if isinstance(x,str)else x
    require(isinstance(out,list)and bool(out)and all(isinstance(s,str)and s.strip()for s in out),"invalid_premise_carrier")
    # LF is the only declared carrier separator; individual strings retained exactly.
    return out
def row_decode(raw,l):
    x=strict_json(raw)
    require(isinstance(x,dict)and set(x)==FIELDS,"unexpected_validation_schema")
    p=sentences(x["premises"]);g=sentences(x["premises-FOL"])
    q=x["conclusion"];h=x["conclusion-FOL"];label=x["label"];src=x["source"]
    require(isinstance(q,str)and q.strip()and isinstance(h,str)and h.strip()and len(p)==len(g),"nonaligned_premises")
    require(isinstance(label,str)and label.casefold()in LABELS,"unknown_label")
    require(isinstance(src,str)and src.casefold()in ("hyblogic","wikilogic"),"unknown_source")
    story=identifier(x["story-id"]);example=identifier(x["example-id"])
    uid=digest(["FOLIO","v0.0","validation",l,digest(x)])
    req={"premises":p,"conclusion":q,"mode":"controlled_literal_v1"}
    raw_text=p+[q];formal=g+[h]
    ns=["Yale-LILY/FOLIO/v0.0/validation/story/"+str(story[1]),"Yale-LILY/FOLIO/v0.0/validation/example/"+str(example[1])]
    text=set().union(*(fingerprints(s)for s in raw_text+formal+["\n".join(p),"\n".join(g),"\n".join(raw_text),"\n".join(formal)]+ns))
    exact_ids={hash_text(str(story[1])),hash_text(str(example[1]))}
    # Generic numeric identifier collisions are not direct evidence; freeze
    # them as separately unresolved pending source-specific linkage.
    return {"uid":uid,"line":l,"raw_line_sha256":hashlib.sha256(raw).hexdigest(),"story":story,"example":example,"source":src.casefold(),"raw_request":req,
      "gold_premises":g,"gold_conclusion":h,"source_label":LABELS[label.casefold()],"text_hashes":sorted(text),"generic_id_hashes":sorted(exact_ids),
      "group_keys":sorted({normalized(s)for s in raw_text if len(normalized(s))>=24}|{normalized("\n".join(p))})}
class UF:
    def __init__(self,n):self.parents=list(range(n))
    def root(self,i):
        while self.parents[i]!=i:
            self.parents[i]=self.parents[self.parents[i]];i=self.parents[i]
        return i
    def add(self,i,j):
        a,b=self.root(i),self.root(j)
        if a!=b:self.parents[max(a,b)]=min(a,b)
def qualify(data,ledger_hits,topics=(),metadata_hashes=()):
    records=[];bad=[]
    for l,raw in enumerate(data.splitlines(),1):
        try:records.append(row_decode(raw,l))
        except (ValueError,TypeError,KeyError,UnicodeError)as e:
            bad.append({"line":l,"raw_line_sha256":hashlib.sha256(raw).hexdigest(),"disposition":"malformed","reason_code":str(e)if str(e) in ("bad_id","invalid_premise_carrier","unexpected_validation_schema","nonaligned_premises","unknown_label","unknown_source","duplicate_json_key","nonfinite_json_number")else "invalid_json_or_utf8"})
    uf=UF(len(records));keys={};examples={};stories=collections.defaultdict(list);duplicates=set()
    for i,r in enumerate(records):
        st=digest(r["story"]);eid=digest(r["example"])
        stories[st].append(i)
        if eid in examples:
            j=examples[eid];uf.add(i,j);duplicates.update((i,j))
        else:examples[eid]=i
        ks=[("story",st)]+[("text",x)for x in r["group_keys"]]
        for k in ks:
            if k in keys:uf.add(i,keys[k])
            else:keys[k]=i
    story_conflict=set()
    for indexes in stories.values():
        premise={digest(records[i]["raw_request"]["premises"])for i in indexes}
        sources={records[i]["source"]for i in indexes}
        if len(premise)!=1 or len(sources)!=1:story_conflict.update(indexes)
    components=collections.defaultdict(list)
    for i in range(len(records)):components[uf.root(i)].append(i)
    # Rights and contact/privacy flags close over source-story components
    # before the gold parser sees any row in those components.
    for r in records:
        r["rights_qualified"]=r["source"]=="hyblogic"
        r["contact_like"]=contact_like(r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]])
    blocked_for_gold={root for root,inds in components.items()
                      if any(not records[i]["rights_qualified"] or records[i]["contact_like"]for i in inds)}
    for i,r in enumerate(records):
        r["direct_text_overlap"]=bool(ledger_hits&set(r["text_hashes"]))
        r["generic_id_collision"]=bool(ledger_hits&set(r["generic_id_hashes"]))
        # Known source-family metadata topics are distinct from globally
        # meaningless bare-ID collisions. Topic terms frozen before body access.
        corpus_text=" ".join(r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]])
        r["known_source_topic_overlap"]=any(normalized(topic)in normalized(corpus_text)for topic in topics)
        windows=set().union(*(phrase_fingerprints(s)for s in r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]]))
        r["known_source_window_overlap"]=bool(set(metadata_hashes)&windows)
        r["duplicate_id"]=i in duplicates
        r["story_conflict"]=i in story_conflict
        r["gold"]=None
        # Do not parse WikiLogic gold or other rights-linked groups as semantics;
        # rights-screened data is only fingerprinted for source custody.
        if uf.root(i) not in blocked_for_gold:
            try:r["gold"]=verdict(r["gold_premises"],r["gold_conclusion"])
            except Refuse as e:r["gold"]={"status":"unsupported","reason":str(e)}
        r["gold_invalid"]=r["gold"]is not None and r["gold"]["status"] not in ("unsupported",r["source_label"])
        r["raw_limit"]=len(r["raw_request"]["premises"])>16 or any(len(s.encode())>1024 for s in r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]])or sum(len(s.encode())for s in r["raw_request"]["premises"]+[r["raw_request"]["conclusion"]])>8192
    for inds in components.values():
        group=digest([records[i]["uid"]for i in inds])
        flags={k:any(records[i][k]for i in inds)for k in ("duplicate_id","story_conflict","direct_text_overlap","known_source_topic_overlap","known_source_window_overlap","generic_id_collision","gold_invalid","contact_like")}
        flags["rights_unresolved"]=any(not records[i]["rights_qualified"]for i in inds)
        for i in inds:
            r=records[i];r["component"]=group;r["component_flags"]=flags
            if flags["rights_unresolved"]:d="rights_unresolved"
            elif flags["contact_like"]:d="contact_like_private"if r["contact_like"]else "linked_contact_like_private"
            elif flags["duplicate_id"]or flags["story_conflict"]:d="schema_group_conflict"
            elif flags["direct_text_overlap"]:d="direct_overlap"if r["direct_text_overlap"]else "linked_overlap"
            elif flags["known_source_topic_overlap"]or flags["known_source_window_overlap"]:d="known_source_metadata_overlap"if r["known_source_topic_overlap"]or r["known_source_window_overlap"]else "linked_source_metadata_overlap"
            elif flags["gold_invalid"]:d="gold_invalid"if r["gold_invalid"]else "linked_gold_invalid"
            elif r["gold"] is None or r["gold"]["status"]=="unsupported":d="gold_outside_fragment_or_budget"
            else:d="eligible"
            r["disposition"]=d
            # Preserve the stricter earlier bare-ID policy as sensitivity.
            r["strict_numeric_id_disposition"]="unqualified_id_collision"if d in ("eligible","gold_outside_fragment_or_budget")and flags["generic_id_collision"]else d
    return records,bad

def main():
    a=argparse.ArgumentParser()
    for x in ("f0","ledger","metadata_delta","blob","output"):a.add_argument(x,type=Path)
    p=a.parse_args();f=verify_f0(p.f0,p.ledger);require(sha(p.metadata_delta)==f["folio_metadata_delta_sha256"],"source_metadata_delta_changed");delta=read(p.metadata_delta);data=check_blob(p.blob)
    # First pass purely structural hashing. Exact source data never printed.
    targets=set()
    for l,raw in enumerate(data.splitlines(),1):
        try:
            r=row_decode(raw,l);targets.update(r["text_hashes"]);targets.update(r["generic_id_hashes"])
        except (ValueError,TypeError,KeyError,UnicodeError):pass
    hits=ledger_matches(p.ledger,targets)
    rows,bad=qualify(data,hits,f["right_review"]["known_exposed_topics"],set(delta["text_sha256"]));n=len(data.splitlines());require(n==len(rows)+len(bad),"raw_denominator")
    # Malformed rows may hide a linked source/story: no execution if any cannot
    # be assigned reliably. This remains a reported full corpus qualification.
    eligible=[r for r in rows if r["disposition"]=="eligible"]if not bad else []
    if bad:
        for r in rows:
            if r["disposition"]=="eligible":r["disposition"]="malformed_linkage_unresolved"
            if r["strict_numeric_id_disposition"]=="eligible":r["strict_numeric_id_disposition"]="malformed_linkage_unresolved"
    counts=collections.Counter(r["disposition"]for r in rows+bad)
    source_counts=collections.Counter(r["source"]for r in rows)
    stats={"raw_rows":n,"parsed_rows":len(rows),"malformed_rows":len(bad),"story_count":len({digest(r["story"])for r in rows}),
      "components":len({r["component"]for r in rows}),"source_counts":dict(source_counts),"dispositions":dict(counts),
      "eligible":len(eligible),"eligible_story_count":len({digest(r["story"])for r in eligible}),"eligible_component_count":len({r["component"]for r in eligible}),
      "raw_limit_in_eligible":sum(r["raw_limit"]for r in eligible),"eligible_labels":dict(collections.Counter(r["source_label"]for r in eligible)),
      "gold_supported_among_rights_qualified":sum(r["gold"]is not None and r["gold"]["status"]!="unsupported"for r in rows),
      "gold_reason_counts":dict(collections.Counter(r["gold"].get("reason","supported")for r in rows if r["gold"]is not None)),
      "contact_like_rows":sum(r["contact_like"]for r in rows),"direct_text_overlap":sum(r["direct_text_overlap"]for r in rows),"generic_id_collision":sum(r["generic_id_collision"]for r in rows),
      "known_source_topic_overlap":sum(r["known_source_topic_overlap"]for r in rows),"known_source_window_overlap":sum(r["known_source_window_overlap"]for r in rows),
      "strict_numeric_id_sensitivity":dict(collections.Counter(r["strict_numeric_id_disposition"]for r in rows)),
      "novelty_limit":"exact recorded exposure and documented group links only"}
    require(sum(counts.values())==n and counts.get("eligible",0)==len(eligible),"census_accounting")
    private_dir(p.output)
    rawp=p.output/"RAW-ONLY.json";goldp=p.output/"GOLD-CUSTODY.json";statp=p.output/"QUALIFICATION.json"
    put(rawp,[{"uid":r["uid"],"request":r["raw_request"],"request_sha256":digest(r["raw_request"])}for r in eligible])
    put(goldp,{"rows":rows,"malformed":bad,"blob_sha256":sha(p.blob),"prior_ledger_matches":sorted(hits)})
    put(statp,stats)
    f2={"schema":"folio-private-f2-v1","f0_sha256":sha(p.f0),"raw_blob_sha256":sha(p.blob),
      "raw_git_blob":RAW_BLOB,"raw_only_sha256":sha(rawp),"gold_custody_sha256":sha(goldp),"qualification_sha256":sha(statp),
      "eligible_ids":[r["uid"]for r in eligible],"candidate_outputs_accessed":False,"no_training":True}
    put(p.output/"F2-SEALED.json",f2)
    print(canon(stats).decode())
if __name__=="__main__":main()
