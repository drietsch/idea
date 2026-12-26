#!/usr/bin/env python3
"""Final blind whole-population scorer. No IDEA call; gold cannot feed runner."""
import argparse,collections,itertools,sys
from common import *
sys.path.insert(0,str(BASE))
from monadic_oracle import parse,symbols,verdict,Refuse,Budget,evaluate
def to_ast(f,reverse,env=()):
    op=f["op"]
    if op=="atom":
        require(f["predicate"]in reverse and len(f["args"])==1,"predicate_not_aligned")
        a=f["args"][0];require(a["kind"]=="var"and a["binder"]in env,"constant_or_unbound_candidate")
        return ("atom",reverse[f["predicate"]],("var","b"+str(a["binder"])))
    if op=="not":return ("¬",to_ast(f["body"],reverse,env))
    if op in ("all","exists"):
        b=f["binder"];require(b not in env,"candidate_shadow")
        return ("∀"if op=="all"else"∃","b"+str(b),to_ast(f["body"],reverse,env+(b,)))
    if op in ("and","or"):
        fs=[to_ast(a,reverse,env)for a in f["items"]];require(len(fs)>=2,"candidate_connective_arity")
        z=fs[0]
        for x in fs[1:]:z=("∧"if op=="and"else"∨",z,x)
        return z
    require(op in ("implies","iff","xor"),"candidate_operator_unknown")
    return ({"implies":"→","iff":"↔","xor":"⊕"}[op],to_ast(f["left"],reverse,env),to_ast(f["right"],reverse,env))
def equivalence(g,c,preds):
    bits={p:1<<i for i,p in enumerate(sorted(preds))};budget=Budget()
    n=2**len(bits)
    try:
        for i in range(1,n+1):
            for types in itertools.combinations(range(n),i):
                budget.models+=1
                if evaluate(g,types,{},bits,{},budget)!=evaluate(c,types,{},bits,{},budget):
                    return "different"
        return "equivalent"
    except Refuse:return "equivalence_budget"
def compare_formula(r,receipt):
    c=receipt["compilation"];typed=c["typed_request"];sr=c["symbol_readings"]
    gold=[parse(s)for s in r["gold_premises"]+[r["gold_conclusion"]]]
    gp,gc=set(),set()
    for g in gold:symbols(g,gp,gc)
    if gc or typed["signature"]["constants"]:return "unmapped_constants"
    folded={g.casefold():g for g in gp}
    if len(folded)!=len(gp):return "ambiguous_gold_predicate_names"
    sig=typed["signature"]["predicates"]
    if set(sig)!=set(sr)or any(v!=1 for v in sig.values()):return "unmapped_candidate_signature"
    reverse={}
    for k,v in sr.items():
        name=v.get("lemma","").casefold()
        if name not in folded:return "unmatched_literal_predicate"
        reverse[k]=folded[name]
    if set(reverse.values())!=gp or len(reverse)!=len(gp):return "nonbijective_predicate_mapping"
    forms=typed["premises"]+[typed["conclusion"]]
    if len(forms)!=len(gold):return "formula_count_mismatch"
    try:statuses=[equivalence(g,to_ast(x,reverse),gp)for g,x in zip(gold,forms)]
    except (ValueError,TypeError,KeyError,Refuse):return "unsupported_candidate_formula"
    if all(x=="equivalent"for x in statuses):return "equivalent_all_sentences"
    if "different"in statuses:return "different_formula"
    return "formula_equivalence_budget"
def main():
    a=argparse.ArgumentParser()
    for x in ("f0","f2","gold","qualification","shards","output"):a.add_argument(x,type=Path)
    p=a.parse_args();f=verify_f0(p.f0);s=read(p.f2);g=read(p.gold);q=read(p.qualification)
    require(s["f0_sha256"]==sha(p.f0)and s["gold_custody_sha256"]==sha(p.gold)and s["qualification_sha256"]==sha(p.qualification),"gold_seal")
    rows=[r for r in g["rows"]if r["disposition"]=="eligible"]
    require([r["uid"]for r in rows]==s["eligible_ids"]and len(rows)==q["eligible"],"eligible_denominator")
    rpc={}
    for path in sorted(p.shards.glob("*/SEALED.json")):
        v=read(path);require(v["schema"]=="folio-private-raw-shard-v1"and v["f0_sha256"]==sha(p.f0)and v["f2_sha256"]==sha(p.f2)and v["no_graph_write"]is True,"shard_seal")
        start,count=v["start"],v["count"]
        require(v["ids"]==s["eligible_ids"][start:start+count]and len(v["rpc_sha256"])==count,"shard_shape")
        for i in range(start,start+count):
            pathrel=f"row-{i:04d}/RPC.json";x=path.parent/pathrel
            require(i not in rpc and sha(x)==v["rpc_sha256"][pathrel],"duplicate_or_tampered_shard")
            rpc[i]=read(x)
    require(set(rpc)==set(range(len(rows))),"incomplete_eligible_denominator_no_score")
    counts=collections.Counter();strict_counts=collections.Counter();formulas=collections.Counter();by_label=collections.defaultdict(collections.Counter);groups=collections.defaultdict(collections.Counter);details=[]
    for i,r in enumerate(rows):
        replay_gold=verdict(r["gold_premises"],r["gold_conclusion"])
        require(replay_gold==r["gold"]and replay_gold["status"]==r["source_label"],"gold_oracle_replay")
        x=rpc[i];require(x["uid"]==r["uid"]and x["request_sha256"]==digest(r["raw_request"]),"raw_receipt_identity")
        status=x["status"];formula="not_admitted"
        if status=="verified_answer":
            v=x["infer"]["result"];require(x["replay"]["result"]==v and x["verify"]["result"]["status"]=="verified_exact_candidate_replay","verified_receipt")
            answer=ANSWER[v["status"]];require(answer==v["formal_status"]and v["world_commitment"]is False,"conditional_authority")
            result="correct"if answer==r["source_label"]else "incorrect"
            formula=compare_formula(r,v)
        elif status=="verified_abstention":result="abstain"
        elif status in ("transport_or_cli_refusal","invalid_receipt","replay_failure"):result=status
        else:raise ValueError("unrecognized_receipt_status")
        counts[result]+=1;
        if r["strict_numeric_id_disposition"]=="eligible":strict_counts[result]+=1
        formulas[formula]+=1;by_label[r["source_label"]][result]+=1;groups[r["component"]][result]+=1
        details.append({"uid":r["uid"],"component":r["component"],"status":result,"formula":formula})
    n=len(rows);correct=counts["correct"];admitted=correct+counts["incorrect"]
    require(sum(counts.values())==n and sum(formulas.values())==n,"whole_score_accounting")
    ratio=lambda x,y:x/y if y else None
    macro=lambda k:sum(v[k]/sum(v.values())for v in groups.values())/len(groups)if groups else None
    summary={"schema":"folio-private-complete-diagnostic-v1","qualification":q,"eligible_results":dict(counts),"formula_alignment":dict(formulas),
      "correct":correct,"admitted":admitted,"eligible":n,"coverage":ratio(admitted,n),"precision":ratio(correct,admitted),"overall_accuracy":ratio(correct,n),
      "raw_population_correct_lower_bound":ratio(correct,q["raw_rows"]),"raw_population_admitted_lower_bound":ratio(admitted,q["raw_rows"]),
      "strict_numeric_id_sensitivity":{"eligible":sum(strict_counts.values()),"results":dict(strict_counts),"correct":strict_counts["correct"],"admitted":strict_counts["correct"]+strict_counts["incorrect"],
        "coverage":ratio(strict_counts["correct"]+strict_counts["incorrect"],sum(strict_counts.values())),"precision":ratio(strict_counts["correct"],strict_counts["correct"]+strict_counts["incorrect"]),"overall_accuracy":ratio(strict_counts["correct"],sum(strict_counts.values()))},
      "component_macro_accuracy":macro("correct"),"truth_label_results":{k:dict(v)for k,v in by_label.items()},
      "complete_eligible_population_scored":True,"whole_english_understanding_claim":False,"training":False,"private_data_released":False,
      "f0_sha256":sha(p.f0),"f2_sha256":sha(p.f2),"exact_details_sha256":digest(details)}
    put(p.output,summary);print(canon(summary).decode())
if __name__=="__main__":main()
