"""Authored mechanics-only tests. Never call make_population or chosen."""
import copy
import gzip
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace
import l1_gate as g

# These nouns are deliberately outside the final L1 lexicon.
DUMMY=(("owl","owl","owls","an"),("plumber","plumber","plumbers","a"),("otter","otter","otters","an"))

def fake_row():
    ps=(("E",0,1),);c=("D",1,0)
    clauses=[g.make_sentence(ps[0],DUMMY,0),g.make_sentence(c,DUMMY,1)]
    req={"premises":[clauses[0]["text"]],"conclusion":clauses[1]["text"],"mode":"controlled_literal_v1"}
    typed=g.request_gold(ps,c,DUMMY)
    gold={"id":"dummy-mechanics","eligible":True,"kind":"supported","family":"dummy","label":"refuted",
          "request":req,"gold_typed":typed,"gold_clauses":clauses,"oracle":g.monadic_oracle(ps,c)}
    rows=[];symbols={}
    for sentence_index,clause in enumerate(clauses):
        f=clause["formula"];sp=clause["spans"];m={"kind":"authored_dummy_pattern"}
        cand={"canonical_formula":f,"formula_sha256":g.h(g.canon(f)),"span_map":sp,
              "all_lexical_readings_reusable":True,"sense_resolved":False,"semantic_correctness_verified":False,
              "interpretation_exhaustive":False,"world_commitment":False,
              "symbol_readings":[{"symbol":g.symbol(clause["lemmas"][i]),"lemma":clause["lemmas"][i],"upos":"NOUN","span":sp[k],
                                  "reading":{"lemma":clause["lemmas"][i],"upos":"NOUN","feats":{"Number":"Sing" if clause["number"]=="singular" else "Plur"}}}
                                  for i,k in enumerate(("restrictor_head","predicate_head"))],
              "lexical_evidence":[{"span":span,"source":"source:ewt-lexicon-a7b","sense_resolved":False,"support":{"document_count":2}}
                                  for span in clause["base_spans"]],
              "operator_contract":{"version":"controlled_literal_v1","origin":"supplied_formal_contract_not_learned",
                                   "existential_import_from_universal":False,"scope_semantics_acquired":False,
                                   "marker":clause["quantifier"],"negative_scope_supplied":clause["quantifier"]=="no",
                                   "operation":"exists_restrictor_and_scope" if clause["quantifier"]=="some" else "forall_restrictor_implies_not_scope"},
              "syntax_evidence":{"joint_dependency_instance_verified":False,"syntax_only":True,"compositional_pattern_proposal":True,
                                 "components":[{"matches":[{"source":"source:ewt-syntax-a7","ordinal":0,"pattern":m,"pattern_sha256":g.h(g.canon(m)),"support":{"document_count":2}}]}]}}
        rows.append({"source":clause["text"],"source_sha256":g.h(clause["text"]),"status":"controlled_candidate",
                     "span_map":clause["base_spans"],"candidates":[cand],"canonical_formula":f,
                     "symbol_readings":cand["symbol_readings"],"controlled_consensus_only":True,"selected_syntax_candidate":None,
                     "world_commitment":False,"semantic_correctness_verified":False,"interpretation_exhaustive":False})
        for rd in cand["symbol_readings"]:
            entry=symbols.setdefault(rd["symbol"],{"lemma":rd["lemma"],"upos":"NOUN","occurrences":[],"sense_resolved":False})
            entry["occurrences"].append({"sentence_index":sentence_index,"reading":rd["reading"],"span":rd["span"]})
    proof={"verified":True}
    comp={"typed_request":typed,"language_status":"controlled_candidate","symbol_readings":symbols,
          "premise_candidates":rows[:1],"conclusion_candidates":rows[1:],
          "world_commitment":False,"asserted_world_fact":False,"semantic_correctness_verified":False,"lexical_axioms_injected":False}
    result={"world_commitment":False,"asserted_world_fact":False,"raw_text_persisted":False,"complete_english_understanding":False,
            "status":"conditional_refuted","formal_status":"refuted","compilation":comp,
            "formal_result":{"world_commitment":False,"asserted_world_fact":False,"request_sha256":g.h(g.canon(typed)),
                             "formal_status":"refuted","proof_verification":proof}}
    replay={"ok":True,"result":{"status":"verified_exact_candidate_replay","compilation_replayed":True,
                                "world_commitment":False,"semantic_correctness_proven":False,"formal_verification":{"verification":proof}}}
    result_row={"id":gold["id"],"request":req,"reply":{"ok":True,"result":result},"replay":replay,"infer_ms":1,"verify_ms":1}
    return gold,result_row

class TestMechanics(unittest.TestCase):
    def test_dummy_monadic_oracle(self):
        # Independent truth-type enumeration, not final families or words.
        self.assertEqual(g.monadic_oracle((("U",0,1),("U",1,2)),("U",0,2))["label"],"entailed")
        self.assertEqual(g.monadic_oracle((("E",0,1),),("D",1,0))["label"],"refuted")
        self.assertEqual(g.monadic_oracle((("D",0,1),),("E",1,2))["label"],"underdetermined")
        self.assertEqual(g.monadic_oracle((("E",0,2),("D",2,0)),("X",1,2))["label"],"inconsistent_premises")
    def test_explicit_forms_alpha_and_bytes(self):
        self.assertTrue(all(x not in g.LEXICON for x in DUMMY))
        s=g.make_sentence(("X",0,1),DUMMY,1)
        self.assertEqual(s["text"],"Some owls are not plumbers.")
        self.assertEqual(s["spans"]["negative_cue"]["surface"],"not")
        for span in s["base_spans"]:g.valid_span(span,s["text"].encode())
        f=g.formula(("U",0,1),DUMMY);renamed=copy.deepcopy(f)
        renamed["binder"]=777;renamed["body"]["left"]["args"][0]["binder"]=777;renamed["body"]["right"]["args"][0]["binder"]=777
        self.assertEqual(g.alpha_formula(f),g.alpha_formula(renamed))
        renamed["body"]["right"]["args"][0]["binder"]=1
        with self.assertRaises(ValueError):g.alpha_formula(renamed)
        self.assertNotEqual(g.alpha_formula(g.formula(("D",0,1),DUMMY)),g.alpha_formula(f))
    def test_hash_stream_novelty_and_no_replacement(self):
        a={"id":"dummy-1","request":{"premises":["All owls are otters."],"conclusion":"Some plumbers are owls.","mode":"controlled_literal_v1"}}
        b={"id":"dummy-2","request":{"premises":["Every plumber is an otter."],"conclusion":"No otters are owls.","mode":"controlled_literal_v1"}}
        c={"id":"dummy-3","request":copy.deepcopy(b["request"])}
        with tempfile.TemporaryDirectory() as td:
            p=Path(td)/"hashes.json.gz"
            hash_entry=sorted(g.norm_hashes("ALL  OWLS ARE OTTERS."))[0]
            ledger={"text_sha256":[hash_entry,g.h("unrelated-dummy")],"id_sha256":[]}
            with gzip.open(p,"wt") as f:json.dump(ledger,f)
            rows,counts=g.novelty([a,b,c],p)
            self.assertEqual(counts,{"text_sha256":2,"id_sha256":0})
            self.assertEqual(len(rows),3)
            self.assertEqual([x["eligible"] for x in rows],[False,True,False])
            self.assertEqual(rows[0]["novelty_rejections"],["prior_text_or_document_group"])
            self.assertEqual(rows[2]["novelty_rejections"],["duplicate_complete_generated_group"])
    def test_stream_boundary_and_ledger_id(self):
        with tempfile.TemporaryDirectory() as td:
            p=Path(td)/"crossing.json.gz"
            text_hash=g.h("dummy needle");id_hash=g.h("dummy identifier")
            # Deliberately place the first key across a streaming chunk edge.
            with gzip.open(p,"wt") as f:json.dump({"padding":"x"*((1<<20)-18),"text_sha256":[text_hash],"id_sha256":[id_hash]},f)
            hits,counts=g.scan_ledger(p,{text_hash},{id_hash})
            self.assertEqual(hits,{"text_sha256":{text_hash},"id_sha256":{id_hash}})
            self.assertEqual(counts,{"text_sha256":1,"id_sha256":1})
    def test_freeze_guard_never_generates(self):
        with tempfile.TemporaryDirectory() as td:
            d=Path(td);receipt=d/"receipt.json";receipt.write_text("{}")
            args=SimpleNamespace(receipt=receipt,out=d/"forbidden")
            with patch.object(g,"make_population",side_effect=AssertionError("must not instantiate")):
                with self.assertRaises(ValueError):g.generate(args)
            self.assertFalse(args.out.exists())
    def test_shard_partition_atomic_and_no_partial_score(self):
        self.assertEqual(g.shard_ranges(41),[{"index":0,"start":0,"end":20},{"index":1,"start":20,"end":40},{"index":2,"start":40,"end":41}])
        self.assertEqual(g.shard_ranges(0),[])
        with tempfile.TemporaryDirectory() as td:
            d=Path(td);row=d/"atomic.json"
            g.atomic_json(row,{"id":"dummy-atomic"})
            self.assertEqual(json.loads(row.read_text()),{"id":"dummy-atomic"})
            with self.assertRaises(ValueError):g.atomic_json(row,{"id":"dummy-atomic"})
            run=d/"run";run.mkdir();results=d/"results";results.mkdir()
            gold,observed=fake_row()
            g.write_jsonl(run/"gold-isolated.jsonl",[gold])
            g.write_jsonl(run/"runtime.jsonl",[{"id":gold["id"],"request":gold["request"]}])
            g.write_json(run/"manifest.json",{"files":{name:g.digest(run/name) for name in ("gold-isolated.jsonl","runtime.jsonl")},
                 "eligible":1,"shards":g.shard_ranges(1)})
            # No completed shard directory, so no score is produced.
            with self.assertRaises(ValueError):g.score(SimpleNamespace(run=run,results=results,out=d/"forbidden-score"))
            self.assertFalse((d/"forbidden-score").exists())
    def test_scorer_witness_and_tamper(self):
        gold,row=fake_row()
        r=g.evaluate_row(gold,row)
        self.assertTrue(r["joint_exact"],r)
        self.assertTrue(r["replay_ok"])
        self.assertIsNone(r["integrity_error"])
        altered=copy.deepcopy(row)
        altered["reply"]["result"]["compilation"]["premise_candidates"][0]["candidates"][0]["span_map"]["restrictor_head"]["start_byte"]+=1
        r=g.evaluate_row(gold,altered)
        self.assertFalse(r["source_span_valid"])
        self.assertTrue(r["integrity_error"])
        altered=copy.deepcopy(row);altered["replay"]=None
        self.assertFalse(g.evaluate_row(gold,altered)["replay_ok"])
        control=copy.deepcopy(gold);control["kind"]="ambiguity";control["label"]="withhold"
        self.assertTrue(g.evaluate_row(control,row)["false_proof"])
        altered=copy.deepcopy(row);altered["reply"]["result"]["world_commitment"]=True
        self.assertTrue(g.evaluate_row(gold,altered)["world_overclaim"])
    def test_aggregate_rates_and_rejected_population(self):
        gold,row=fake_row()
        rejected=copy.deepcopy(gold);rejected["id"]="dummy-rejected";rejected["eligible"]=False
        summary,rows=g.aggregate([gold,rejected],[row],{"physical_unchanged":True,"logical_unchanged":True})
        self.assertEqual(summary["population"],{"planned":2,"eligible":1,"novelty_rejected":1})
        self.assertEqual(summary["supported"]["joint_ast_label_witness_overall"]["rate"],1)
        self.assertEqual(summary["gate"],"inconclusive_novelty_denominator")
        self.assertEqual(len(rows),1)
if __name__=="__main__":unittest.main()
