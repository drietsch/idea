"""Authored mechanics only. Never materialize frozen world pool/targets."""
import argparse
import json
import pathlib
import tempfile
import unittest
from unittest import mock
import procedural_gate as g

# Deliberately separate authored micro-world IDs. This is a fixed named
# all-pass development exercise, never part of generated independent cases.
W0={"universe":["authored-fixture-a","authored-fixture-b"],"restrictor":[],"scope":["authored-fixture-a"],"complete_membership":True}
W1={"universe":["authored-fixture-a","authored-fixture-b"],"restrictor":["authored-fixture-a"],"scope":["authored-fixture-b"],"complete_membership":True}
W2={"universe":["authored-fixture-a","authored-fixture-b"],"restrictor":["authored-fixture-a"],"scope":["authored-fixture-a"],"complete_membership":True}
AUTHORED_ALL_PASS={"kind":"literal","comparison":"eq","left":"r_minus_s","right":"const0","negate":False}
AST={"op":"literal","literal":{"op":"atom","atom":{"op":"equal","left":{"op":"cardinality","set":{"op":"difference","left":"restrictor","right":"scope"}},"right":{"op":"constant","value":0}}}}

def fake_space():
    # Tiny hand-labelled mechanics universe. Neither pool() nor catalog() is
    # called. Three toy class bitvectors chosen by hand, not independent gold.
    s=g.IndependentSpace.__new__(g.IndependentSpace);s.worlds=[W0,W1,W2]
    s.groups={g.world_counts(w):[i] for i,w in enumerate(s.worlds)}
    s.behaviors=[0b001,0b010,0b101];s.ids=["authored-one","authored-two","authored-three"]
    s.all=0b111;s.wmask={}
    for i,w in enumerate(s.worlds):s.wmask[g.world_counts(w)]=sum(((b>>i)&1)<<k for k,b in enumerate(s.behaviors))
    return s

class Mechanics(unittest.TestCase):
    def test_exact_world_counts_and_ast_compiler_order(self):
        self.assertEqual(g.world_counts(W0),(1,0,1,0))
        self.assertEqual(g.world_counts(W1),(0,1,1,0))
        self.assertEqual(g.world_counts(W2),(1,0,0,1))
        self.assertEqual([g.controller_eval(AUTHORED_ALL_PASS,w) for w in (W0,W1,W2)],[True,False,True])
        self.assertEqual([g.ast_evaluate(AST,w) for w in (W0,W1,W2)],[True,False,True])
        ordered,truth,n,d=g.ast_program(g.ordered_value(AST),g.world_counts(W2))
        self.assertEqual(g.canon(ordered,False),g.canon(AST,False));self.assertTrue(truth)
        self.assertEqual((n,d),(6,4))
        self.assertEqual(g.behavior_hex(0b101,3),"0000000000000005")
        self.assertEqual(g.behavior_sha(0b101,3),g.h('"0000000000000005"'))
        self.assertEqual(g.world_id(W2),"astworld-"+g.h(g.canon(W2,False))[:32])
    def test_authored_small_ast_proof_rejects_hash_tamper(self):
        # Three authored mechanics worlds only; patch denominator solely to
        # exercise generic receipt validation. Not an independent gate result.
        bits=0b101;ast_hash=g.typed_hash(AST);bsha=g.behavior_sha(bits)
        cand={"representative_ast":AST,"representative_ast_sha256":ast_hash,
              "finite_behavior_sha256":bsha,"behavior_id":"b-"+bsha,"nodes":6,"depth":4,
              "composite":False,"generated_equivalent_representative_forms":1}
        proof={"worlds_checked":3,"direct_and_learner_ast_node_steps":36,
               "finite_behavior_sha256":bsha,"representative_ast_sha256":ast_hash,
               "complete_frozen_domain_equivalence":True,"unbounded_equivalence_claimed":False}
        with mock.patch.object(g,"WORLD_COUNT",3):
            got,info=g.ast_proof(cand,proof,[W0,W1,W2],{bits:AUTHORED_ALL_PASS},{bits:AUTHORED_ALL_PASS})
            self.assertEqual(got,bits);self.assertEqual(info["ast_nodes"],6)
            bad=dict(proof,finite_behavior_sha256="0"*64)
            with self.assertRaises(ValueError):g.ast_proof(cand,bad,[W0,W1,W2],{bits:AUTHORED_ALL_PASS},{bits:AUTHORED_ALL_PASS})
            bad=dict(cand,behavior_id="b-"+"0"*64)
            with self.assertRaises(ValueError):g.ast_proof(bad,proof,[W0,W1,W2],{bits:AUTHORED_ALL_PASS},{bits:AUTHORED_ALL_PASS})
    def test_equivalent_behavior_distinct_lineage_not_novel(self):
        other={"kind":"literal","comparison":"gt","left":"r_minus_s","right":"const0","negate":True}
        self.assertNotEqual(g.controller_lineage(AUTHORED_ALL_PASS),g.controller_lineage(other))
        self.assertEqual(g.target_vector(AUTHORED_ALL_PASS,[W0,W1,W2]),g.target_vector(other,[W0,W1,W2]))
    def test_ast_tamper_and_membership_errors(self):
        bad=json.loads(g.canon(AST))
        bad["literal"]["atom"]["left"]["set"]["right"]="restrictor"
        with self.assertRaises(ValueError):g.ast_evaluate(bad,W2)
        bad=json.loads(g.canon(AST));bad["literal"]["atom"]["right"]["value"]=3
        with self.assertRaises(ValueError):g.ast_evaluate(bad,W2)
        bad=json.loads(g.canon(AST));bad["literal"]["atom"]["left"],bad["literal"]["atom"]["right"]=bad["literal"]["atom"]["right"],bad["literal"]["atom"]["left"]
        with self.assertRaises(ValueError):g.ast_evaluate(bad,W2)
        with self.assertRaises(ValueError):g.world_counts(dict(W2,scope=["unauthorized-fixture-id"]))
        with self.assertRaises(ValueError):g.world_counts(dict(W2,complete_membership=False))
    def test_complete_partition_maximin_unknown_no_elimination_and_conflict(self):
        s=fake_space();a=s.analysis([]);sel=s.expected_next([],a,None)["selection"]
        self.assertEqual(sel["experiment"]["world"],W0)
        self.assertEqual(sel["guaranteed_elimination"],1);self.assertEqual(sel["partition_probes"],9)
        self.assertEqual(sel["true_witness_behavior_id"],"authored-one")
        self.assertEqual(sel["false_witness_behavior_id"],"authored-two")
        e={"key":"authored-0","world":W0,"truth":None,"supersedes":None,"selection":sel}
        aa=s.analysis([e]);self.assertEqual(aa["survivor_count"],3);self.assertEqual(aa["support"]["unknown_worlds"],1)
        self.assertEqual(s.expected_next([e],aa,None)["selection"]["experiment"]["world"],W1)
        p={"key":"authored-1","world":W1,"truth":True,"supersedes":None,"selection":None}
        n={"key":"authored-2","world":W1,"truth":False,"supersedes":None,"selection":None}
        aa=s.analysis([p,n]);self.assertEqual(aa["support"]["contradictory_worlds"],1)
        self.assertEqual(s.expected_next([p,n],aa,None)["status"],"abstain_conflicting_measurements")
        fix={"key":"authored-3","world":W1,"truth":True,"supersedes":"authored-2","selection":None}
        aa=s.analysis([p,n,fix]);self.assertEqual(aa["support"]["contradictory_worlds"],0);self.assertEqual(aa["survivor_count"],1)
    def test_passive_equal_budget_no_premature_unique(self):
        s=fake_space();x=s.passive(0b101,1)
        self.assertEqual(x["labels_used"],1);self.assertFalse(x["unique_supported_activation"])
        y=s.passive(0b101,3);self.assertTrue(y["exact_finite"]);self.assertEqual(y["labels_used"],3)
    def test_authorization_before_independent_pool_or_seed(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/"unauthorized.json";g.atomic_json(p,{"mode":g.MODE,"heldout_generation_authorized":False})
            with mock.patch.object(g,"pool",side_effect=AssertionError("pool must not be constructed")),mock.patch.object(g,"catalog",side_effect=AssertionError("catalog must not be constructed")):
                with self.assertRaisesRegex(ValueError,"durable exact freeze"):
                    g.generate(argparse.Namespace(receipt=p))
    def test_atomic_record_and_no_score_before_complete_receipts(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td);r=g.sealed({"authored":True},"record_sha256")
            g.atomic_json(p/"case.json",r);g.verify_record(g.read_json(p/"case.json"),"record_sha256")
            with self.assertRaises(ValueError):g.atomic_json(p/"case.json",r)
            twin=p/"case.json.tmp";twin.write_bytes((p/"case.json").read_bytes())
            g.quarantine_temp(twin,p)
            self.assertEqual(g.read_json(p/"case.json"),r);self.assertFalse(twin.exists())
            bad=dict(r,authored=False)
            with self.assertRaises(ValueError):g.verify_record(bad,"record_sha256")
            d=p/"dataset";d.mkdir();out=p/"results";out.mkdir()
            g.atomic_json(d/"manifest.json",{"mode":g.MODE,"total":53,"partitions":g.partition(53)})
            # No runtime or gold files exist. Must fail before trying them.
            with self.assertRaisesRegex(ValueError,"no score"):
                g.check_completed(d,out)
    def test_exact_call_journal_resume(self):
        with tempfile.TemporaryDirectory() as td:
            folder=pathlib.Path(td)
            rpc=g.RPC(folder/"authored-bin",folder/"authored-db",folder)
            fake={"ok":True,"result":{"authored":True}}
            with mock.patch.object(rpc,"ask_live",return_value=(fake,None,1.0)):
                self.assertEqual(rpc.call("start","procedural-start",id="authored-inquiry",spec={"authored":True}),fake)
            rpc2=g.RPC(folder/"authored-bin",folder/"authored-db",folder)
            with mock.patch.object(rpc2,"ask_live",return_value=(fake,None,2.0)):
                self.assertEqual(rpc2.call("start","procedural-start",id="authored-inquiry",spec={"authored":True}),fake)
                rpc2.check_replay_prefix_consumed()
            rpc3=g.RPC(folder/"authored-bin",folder/"authored-db",folder)
            with self.assertRaisesRegex(ValueError,"request drift"):
                rpc3.call("start","procedural-start",id="changed",spec={"authored":True})
    def test_bad_lineage_review_rejected_without_catalog(self):
        dev={"schema":"idea-a9j-development-target-exclusions-v1","known_hypothesis_catalog_is_not_target_exposure":True,
             "development_target_count":10,"development_world_label_count":3400,
             "exclude_observed_target_behaviors_and_controller_lineages":[]}
        with self.assertRaises(ValueError):g.dev_review(dev)
    def test_driver_only_sends_opaque_ids_and_selected_boolean_label(self):
        # Pure fake wire transport; no actual engine or independent task.
        sel={"experiment":{"id":g.world_id(W1),"world":W1}}
        fake_rpc=mock.Mock();calls=[]
        responses=[
            {"ok":True,"result":{}}, # start
            {"ok":True,"result":{"selection":sel,"status":"ask"}},
            {"ok":True,"result":{}}, # observe
            {"ok":True,"result":{"selection":None,"status":"ready_for_activation"}},
            {"ok":True,"result":{"active_policy":{"version":0},"historical_policy_count":1}},
        ]
        for _ in range(4):responses.extend([{"ok":True,"result":{"answer":False}},{"ok":True,"result":{"verified":True}}])
        responses.extend([{"ok":True,"result":{}},{"ok":True,"result":{}}])
        def fake(tag,op,**kw):
            calls.append((tag,op,kw));return responses.pop(0)
        fake_rpc.call.side_effect=fake
        row={"id":"a9j-independent-authored-fixture","kind":"supported","controller":AUTHORED_ALL_PASS,
             "application_worlds":[W1,W1,W1,W1],"cold_process_replay":False}
        d=g.Driver(fake_rpc,row,[W0,W1,W2]);result=d.run()
        self.assertEqual(len(result["events"]),1);self.assertIs(result["events"][0]["truth"],False)
        start=calls[0][2]["spec"];self.assertEqual(start["operator_symbol"],"opaque-authored-fixture")
        self.assertNotIn("controller",start)
        observe=calls[2][2]["feedback"];self.assertEqual(set(observe),{"experiment_id","truth","source"})
        self.assertEqual(observe["experiment_id"],g.world_id(W1));self.assertIs(observe["truth"],False)
        self.assertTrue(all(op!="procedural-simulate" for _,op,_ in calls));self.assertEqual(responses,[])

if __name__=="__main__":unittest.main()
