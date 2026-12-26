#!/usr/bin/env python3
"""Source-only custodian contract prototype.

No network downloader and no actual corpus reader. All executed cases are
authored synthetic metadata/cell/question-string placeholders used only to
exercise deterministic rights, version, novelty and group partition logic.
Real source admission remains an explicit separate authorized phase.
"""
import hashlib,json,re,unicodedata
from collections import defaultdict
from pathlib import Path

HERE=Path(__file__).resolve().parent
APP=HERE.parents[1]
META=APP/"a10-human-licensed-source-research/OFFICIAL-ARTIFACT-METADATA.json"
DELTA=APP/"a10-human-licensed-source-research/PRIVATE-SEARCH-EXPOSURE-DELTA.json"
META_SHA="e5561b612ce1fc6fbc1748f957805f95f1d5e11fb750cd95f4ac14d99639d4fe"
DELTA_SHA="56492a485f3ffe7dc1d4f575154ed4168b5bb660137026c9b89e53df4c0bb681"
LICENSE_SHA="7abe19ec9bb73b36141b999b861d24ad855e808bafe0f81e84cce28556f6c297"
SUPPORTED_DATA_GRANTS={"CC-BY-SA-4.0","CC-BY-SA-3.0","CC-BY-4.0","CC0-1.0","public-domain"}
NGRAMS=(6,8,12);SHINGLE_N=3;JACCARD_NUMERATOR=4;JACCARD_DENOMINATOR=5
SPLIT_SEED="a11-authored-custodian-group-test-only-v1"
class Blocked(ValueError):pass

def need(ok,msg):
    if not ok:raise Blocked(msg)
def canon(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def H(x):return hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
def digest(x):return H(canon(x))
def fhash(p):
    with p.open("rb")as f:return hashlib.file_digest(f,"sha256").hexdigest()
def is_sha(x):return type(x)is str and re.fullmatch(r"[a-f0-9]{64}",x) is not None

def source_metadata_preflight():
    # Only the previous metadata/license grant receipt and private exposure
    # hashes are read. Neither path contains a corpus or raw examples.
    need(fhash(META)==META_SHA and fhash(DELTA)==DELTA_SHA,"exact prior official metadata or exposure delta changed")
    m=json.loads(META.read_bytes())
    need(m["raw_corpus_accessed"] is False and m["candidate_invoked"] is False,"source preflight already exposed")
    sq=m["SQuALL"];wtq=m["WikiTableQuestions_v1.0.2"]
    need(sq["objects"]["LICENSE-data"]["sha256"]==wtq["objects"]["LICENSE"]["sha256"]==LICENSE_SHA,"license pin mismatch")
    need(sq["objects"]["LICENSE-data"]["license"]==wtq["objects"]["LICENSE"]["license"]=="CC-BY-SA-4.0","data grant changed")
    need(sq["objects"]["LICENSE-code"]["license"]=="MIT","software/data grant separation changed")
    return {"schema":"idea-a11-squall-source-pin-preflight-v1","metadata_sha256":META_SHA,"private_metadata_exposure_delta_sha256":DELTA_SHA,
      "dataset":{"repo":sq["publisher_repository"],"commit":sq["observed_main_commit"],"artifact":sq["objects"]["data/squall.json"],
                 "table_tree":sq["objects"]["tables"],"database_tree":sq["objects"]["tables/db"],"table_json_tree":sq["objects"]["tables/json"]},
      "underlying":{"repo":wtq["publisher_repository"],"commit":wtq["tag_commit"],"original_question_blob":wtq["objects"]["data/training.tsv"],
                    "page_tree":wtq["objects"]["page"],"csv_tree":wtq["objects"]["csv"]},
      "dataset_data_license_sha256":LICENSE_SHA,"dataset_software_license_is_not_data_grant":True,
      "actual_asset_bytes_accessed":False,"rights_and_novelty_eligibility_complete":False,
      "required_blockers":["FOLIO phase must finish and separate root intake decision","whole article/table source rights and attribution exceptions",
         "exact immutable local object/asset transforms","full earlier cumulative exposure baseline and group-level novelty",
         "independent heldout membership seal"],"status":"metadata_only_blocked_for_real_assets"}

def git_blob_bytes(b):
    return {"bytes":len(b),"git_blob_sha1":hashlib.sha1(b"blob "+str(len(b)).encode()+b"\x00"+b).hexdigest(),"sha256":H(b)}
def verify_authored_blob(b,expected):
    # This method only consumes caller-supplied authored toy bytes. Do not
    # add a file/network fetch to this prototype.
    need(type(b)is bytes and git_blob_bytes(b)==expected,"immutable object bytes/version mismatch")
    return True

def forms(s):
    need(type(s)is str,"nonstring exposure input")
    c=s.casefold()
    return {H(x)for x in (s,' '.join(s.split()),' '.join(unicodedata.normalize("NFKC",s).casefold().split()),
        ' '.join(unicodedata.normalize("NFC",s).casefold().split()),''.join(c.split()),''.join(x for x in c if x.isalnum()))if x}
def tokens(s):
    return re.findall(r"[^\W_]+",unicodedata.normalize("NFKC",s).casefold(),flags=re.UNICODE)
def windows(s,n):
    t=tokens(s);return {' '.join(t[i:i+n])for i in range(len(t)-n+1)}
def fingerprint(s):
    return {"text_sha256":forms(s),"partial_window_sha256":{str(n):{H(x)for x in windows(s,n)}for n in NGRAMS}}
def near_signature(s):
    return {H(x)for x in windows(s,SHINGLE_N)}
def near(a,b):
    # Prospectively fixed toy threshold, no word weights or label guidance.
    # Real-scale scanner must freeze resource bounds and threshold with root.
    if not a or not b:return False
    return JACCARD_DENOMINATOR*len(a&b)>=JACCARD_NUMERATOR*len(a|b)

def rights_reason(a):
    required={"asset_id","asset_sha256","git_blob_sha1","origin_url","source_article_id","source_revision_locator",
              "grant","grant_receipt_sha256","grant_scope","attribution_receipt_sha256","transform_receipt_sha256",
              "rights_exceptions_resolved","text_only","immutable_version_verified"}
    if type(a)is not dict or set(a)!=required:return "rights_asset_shape_incomplete"
    if not all(type(a[k])is str and a[k] for k in ("asset_id","origin_url","source_article_id","source_revision_locator")):return "source_identity_or_revision_missing"
    if not all(is_sha(a[k])for k in ("asset_sha256","grant_receipt_sha256","attribution_receipt_sha256","transform_receipt_sha256")):return "missing_exact_rights_attribution_transform_pin"
    if type(a["git_blob_sha1"])is not str or re.fullmatch(r"[a-f0-9]{40}",a["git_blob_sha1"])is None:return "missing_git_version_pin"
    if a["grant"]not in SUPPORTED_DATA_GRANTS:return "unsupported_or_noncommercial_grant"
    if a["grant_scope"]!="textual_data_asset":return "wrong_grant_scope_code_or_media"
    if a["rights_exceptions_resolved"] is not True:return "third_party_exception_unresolved"
    if a["text_only"] is not True:return "nontext_media_rights_unresolved"
    if a["immutable_version_verified"] is not True:return "immutable_source_version_unverified"
    return None

class Union:
    def __init__(self,ids):self.parent={k:k for k in ids}
    def find(self,k):
        while self.parent[k]!=k:
            self.parent[k]=self.parent[self.parent[k]];k=self.parent[k]
        return k
    def union(self,a,b):
        x,y=sorted((self.find(a),self.find(b)))
        self.parent[y]=x

def scan_authored(rows,prior):
    """Complete authored metadata rows; no actual source mode.

    Group article identity, redirects, table content, question ID and exact/
    near question overlap. Any exclusion contaminates whole component; split
    only remaining groups deterministically before candidate access.
    Rows are not human-language samples; no text is written in exposure report.
    """
    need(type(rows)is list and 0<len(rows)<=64,"authored-only complete bounded toy population")
    need(set(prior)=={"id_sha256","text_sha256","partial_window_sha256"},"prior exposure inventory shape")
    need(set(prior["partial_window_sha256"])=={str(n)for n in NGRAMS},"partial-window ledger denominator missing")
    ids=[r["case_id"]for r in rows];need(len(ids)==len(set(ids)),"duplicate case identity")
    uf=Union(ids);by=defaultdict(list)
    reasons=defaultdict(set);fingerprints={};near_s={};all_text=set();all_ids=set();all_win={str(n):set()for n in NGRAMS}
    prior_id=set(prior["id_sha256"]);prior_text=set(prior["text_sha256"])
    prior_win={k:set(v)for k,v in prior["partial_window_sha256"].items()}
    row_fields={"case_id","authored_synthetic_only","raw_question","question_id","source_article_id","article_alias_ids",
      "canonical_table_sha256","table_id","source_text_items","assets","gold_ast","gold_denotation","gold_alignments","public_table"}
    for r in rows:
        k=r["case_id"];need(set(r)==row_fields and r["authored_synthetic_only"] is True,"real external source mode not installed")
        need(type(r["assets"])is list and r["assets"],"complete asset set unavailable")
        if not (r["source_article_id"] and r["question_id"] and r["table_id"] and is_sha(r["canonical_table_sha256"])):
            reasons[k].add("source_identity_incomplete")
        source_ids=[r["source_article_id"],*r["article_alias_ids"],r["table_id"],r["question_id"],r["canonical_table_sha256"]]
        for x in source_ids:
            if x:
                hx=H(x);all_ids.add(hx)
                if hx in prior_id:reasons[k].add("prior_identity_overlap")
        for a in r["assets"]:
            reason=rights_reason(a)
            if reason:reasons[k].add(reason)
            # Known historical asset source identity groups independently of
            # display alias or cohort split.
            if type(a)is dict and type(a.get("source_article_id"))is str and a["source_article_id"]:
                source_ids.append(a["source_article_id"])
                ai=H(a["source_article_id"]);all_ids.add(ai)
                if ai in prior_id:reasons[k].add("prior_identity_overlap")
        for x in source_ids:
            if x:by[H(x)].append(k)
        fp={"text_sha256":set(),"partial_window_sha256":{str(n):set()for n in NGRAMS}}
        for s in [r["raw_question"],*r["source_text_items"]]:
            p=fingerprint(s);fp["text_sha256"]|=p["text_sha256"]
            for w,x in p["partial_window_sha256"].items():fp["partial_window_sha256"][w]|=x
        if fp["text_sha256"]&prior_text:reasons[k].add("prior_exact_text_overlap")
        if any(fp["partial_window_sha256"][w]&prior_win[w]for w in prior_win):reasons[k].add("prior_partial_window_overlap")
        all_text|=fp["text_sha256"]
        for w,x in fp["partial_window_sha256"].items():all_win[w]|=x
        fingerprints[k]=forms(r["raw_question"]);near_s[k]=near_signature(r["raw_question"])
    for ks in by.values():
        for k in ks[1:]:uf.union(ks[0],k)
    for i,a in enumerate(ids):
        for b in ids[i+1:]:
            if fingerprints[a]&fingerprints[b] or near(near_s[a],near_s[b]):uf.union(a,b)
    groups=defaultdict(list)
    for k in ids:groups[uf.find(k)].append(k)
    group_rows=[]
    for group in groups.values():
        member_ids=sorted(group)
        bad=sorted(set().union(*(reasons[k]for k in member_ids)))
        group_sha=digest(member_ids)
        rank=int(H(SPLIT_SEED+group_sha)[:16],16)%100
        split=None if bad else "train" if rank<60 else "development" if rank<80 else "heldout"
        group_rows.append({"group_sha256":group_sha,"member_case_sha256":[H(k)for k in member_ids],
                          "row_count":len(member_ids),"eligible":not bad,"exclusion_reasons":bad,"authorized_split":split})
    group_rows.sort(key=lambda g:g["group_sha256"])
    total=sum(g["row_count"]for g in group_rows);eligible=sum(g["row_count"]for g in group_rows if g["eligible"])
    need(total==len(ids),"whole source population lost")
    split_counts={s:sum(g["row_count"]for g in group_rows if g["authorized_split"]==s)for s in ("train","development","heldout")}
    return {"schema":"idea-a11-authored-custodian-preflight-v1","actual_dataset_accessed":False,
        "actual_human_questions":0,"authored_synthetic_only":True,"planned_raw_rows":len(rows),
        "eligible_rows":eligible,"excluded_rows":len(rows)-eligible,"all_group_rows":group_rows,"split_row_counts":split_counts,
        "exact_row_commitments":{H(r["case_id"]):digest(r) for r in rows},
        "gate_pass":False,"gate_reason":"authored toy only; real rights, novelty and population viability not evaluated",
        "exposure_delta":{"count":len(all_text),"id_count":len(all_ids),"text_sha256":sorted(all_text),"id_sha256":sorted(all_ids),
            "partial_window_sha256":{k:sorted(v)for k,v in all_win.items()}}}

def require_authored_release(row,report,split):
    need(row["authored_synthetic_only"] is True and report["authored_synthetic_only"] is True,
         "real release route not installed")
    case=H(row["case_id"])
    need(report["exact_row_commitments"].get(case)==digest(row),"source row changed after frozen eligibility")
    matches=[g for g in report["all_group_rows"] if case in g["member_case_sha256"]]
    need(len(matches)==1 and matches[0]["eligible"] is True and matches[0]["authorized_split"]==split,
         "source group excluded, missing, or belongs to another split")
def candidate_packet_authored(row,report,split):
    require_authored_release(row,report,split)
    return {"raw_question":row["raw_question"],"table":row["public_table"]}
def oracle_packet_authored(row,report,split):
    require_authored_release(row,report,split)
    return {"table":row["public_table"],"gold_ast":row["gold_ast"],"gold_denotation":row["gold_denotation"],"gold_alignments":row["gold_alignments"]}

if __name__=="__main__":print(json.dumps(source_metadata_preflight(),indent=2,sort_keys=True))
