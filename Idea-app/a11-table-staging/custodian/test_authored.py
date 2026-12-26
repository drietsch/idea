#!/usr/bin/env python3
"""Authored metadata-only intake controls; no real corpus file reader."""
import copy,json
from intake import *

def asset(i,article):
    b=("authored toy asset "+i).encode();meta=git_blob_bytes(b)
    return {"asset_id":"toy-asset-"+i,"asset_sha256":meta["sha256"],"git_blob_sha1":meta["git_blob_sha1"],
        "origin_url":"authored://fixture/"+i,"source_article_id":article,"source_revision_locator":"toy-revision-"+i,
        "grant":"CC-BY-SA-4.0","grant_receipt_sha256":H("toy grant "+i),"grant_scope":"textual_data_asset",
        "attribution_receipt_sha256":H("toy attribution "+i),"transform_receipt_sha256":H("toy transform "+i),
        "rights_exceptions_resolved":True,"text_only":True,"immutable_version_verified":True}
def row(i,word):
    art="toy-article-"+i
    return {"case_id":i,"authored_synthetic_only":True,"raw_question":word,"question_id":"synthetic-q-"+i,
       "source_article_id":art,"article_alias_ids":[],"canonical_table_sha256":H("toy table "+i),"table_id":"toy-table-"+i,
       "source_text_items":["toy table markers "+i],"assets":[asset(i,art)],"gold_ast":{"internal_mock":"not real SQL"},
       "gold_denotation":"toy private value","gold_alignments":["toy private alignment"],"public_table":{"synthetic_table":i}}

def main():
    source=source_metadata_preflight()
    bytes_=b"authored example bytes";assert verify_authored_blob(bytes_,git_blob_bytes(bytes_))
    try:verify_authored_blob(bytes_+b"!",git_blob_bytes(bytes_))
    except Blocked:pass
    else:raise AssertionError("altered byte pin accepted")
    rows=[row("A","alpha artificial marker"),row("B","beta artificial marker"),
          row("C","gamma artificial marker"),row("D","delta artificial marker"),
          row("E","prior unique example marker one two three four five six seven eight nine ten eleven twelve"),
          row("F","prior unique example marker one two three four five six seven eight nine ten eleven thirteen"),
          row("G","spliced line zero alpha bravo charlie delta echo foxtrot tail"),
          row("H","unique h fixture"),
          row("I","unique i fixture"),row("J","another j fixture"),row("K","k fixture"),row("L","l fixture")]
    by={r["case_id"]:r for r in rows}
    by["B"]["article_alias_ids"].append(by["A"]["source_article_id"])
    by["B"]["assets"][0]["grant"]="CC-BY-NC-SA-4.0"
    by["D"]["canonical_table_sha256"]=by["C"]["canonical_table_sha256"]
    by["J"]["table_id"]=by["H"]["table_id"]
    by["I"]["assets"][0]["grant_scope"]="software_code_only"
    by["K"]["assets"][0]["source_revision_locator"]=""
    by["L"]["article_alias_ids"].append(by["K"]["source_article_id"])
    prior={"id_sha256":[H(by["C"]["question_id"])],"text_sha256":sorted(forms(by["E"]["raw_question"])),
           "partial_window_sha256":{str(n):[H("alpha bravo charlie delta echo foxtrot")]if n==6 else []for n in NGRAMS}}
    report=scan_authored(rows,prior)
    assert report["planned_raw_rows"]==12 and report["eligible_rows"]==2 and report["excluded_rows"]==10
    groups={frozenset(x["member_case_sha256"]):x for x in report["all_group_rows"]}
    a_b=groups[frozenset(map(H,["A","B"]))];assert not a_b["eligible"] and "unsupported_or_noncommercial_grant"in a_b["exclusion_reasons"]
    c_d=groups[frozenset(map(H,["C","D"]))];assert not c_d["eligible"] and "prior_identity_overlap"in c_d["exclusion_reasons"]
    e_f=groups[frozenset(map(H,["E","F"]))];assert not e_f["eligible"] and "prior_exact_text_overlap"in e_f["exclusion_reasons"]
    g=groups[frozenset([H("G")])];assert not g["eligible"] and "prior_partial_window_overlap"in g["exclusion_reasons"]
    h_j=groups[frozenset(map(H,["H","J"]))];assert h_j["eligible"] and h_j["authorized_split"] in ("train","development","heldout")
    i=groups[frozenset([H("I")])];assert not i["eligible"] and "wrong_grant_scope_code_or_media"in i["exclusion_reasons"]
    k_l=groups[frozenset(map(H,["K","L"]))];assert not k_l["eligible"] and "source_identity_or_revision_missing"in k_l["exclusion_reasons"]
    assert sum(report["split_row_counts"].values())==2
    assert {k for k in candidate_packet_authored(by["H"],report,h_j["authorized_split"])}=={"raw_question","table"}
    assert "raw_question"not in oracle_packet_authored(by["H"],report,h_j["authorized_split"])
    altered=copy.deepcopy(by["H"]);altered["raw_question"]="altered synthetic row"
    for r,split in [(by["A"],h_j["authorized_split"]),(altered,h_j["authorized_split"]),(by["H"],"train" if h_j["authorized_split"]!="train" else "development")]:
        try:candidate_packet_authored(r,report,split)
        except Blocked:pass
        else:raise AssertionError("excluded, tampered, or wrong-split packet released")
    external=copy.deepcopy(rows);external[0]["authored_synthetic_only"]=False
    try:scan_authored(external,prior)
    except Blocked:pass
    else:raise AssertionError("real source admission accepted")
    report["nonvacuous_byte_pin_tamper_refused"]=True
    report["all_exposed_or_rights_blocked_groups_excluded"]=True
    report["group_split_indivisible"]=True
    report["candidate_gold_separation_verified"]=True
    report["real_source_mode_refused"]=True
    report["excluded_tampered_wrong_split_packet_refusals"]=3
    report["metadata_source_gate_status"]=source["status"]
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=="__main__":main()
