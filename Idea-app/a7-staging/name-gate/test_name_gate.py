"""Small EXPOSED authored scorer unit, not independent test data."""
import copy
import unittest
from name_gate import assess, make_event, keys

# Authored dev text: "Télu thanked Varo." (only this fixture is used).
class ContractTest(unittest.TestCase):
    def setUp(self):
        text,event=make_event("thank","Télu","Varo",past="thanked")
        self.assertEqual(text,"Télu thanked Varo.")
        for role in event["roles"].values():role["kind"]="name"
        self.gold={"event":event,"reference_contract":"local_distinct"}
        self.pred={"status":"candidate","event":copy.deepcopy(event),"reference_status":"document_local"}
        self.pred["event"]["roles"]["agent"]["entity_id"]="dev/e1"
        self.pred["event"]["roles"]["theme"]["entity_id"]="dev/e2"
    def test_exact(self):
        self.assertEqual(assess(self.gold,self.pred),("candidate",True,True,True))
    def test_multibyte(self):
        self.assertEqual(self.gold["event"]["roles"]["agent"]["end_byte"],5)
        self.assertEqual(self.gold["event"]["predicate_span"]["start_byte"],6)
        self.assertEqual(len(keys("Télu thanked Varo.")),2)
    def test_swap(self):
        roles=self.pred["event"]["roles"]
        roles["agent"],roles["theme"]=roles["theme"],roles["agent"]
        self.assertEqual(assess(self.gold,self.pred),("binding_error",False,False,False))
    def test_unsupported(self):
        self.assertEqual(assess(self.gold,{"status":"unsupported_parse"}),("unsupported_parse",False,False,True))
    def test_identity_missing(self):
        self.pred["event"]["roles"]["agent"].pop("entity_id")
        self.assertEqual(assess(self.gold,self.pred),("missing_reference",True,False,False))
    def test_unresolved(self):
        self.gold["reference_contract"]="identity_unresolved"
        self.pred["reference_status"]="unresolved"
        for r in self.pred["event"]["roles"].values():r.pop("entity_id")
        self.assertEqual(assess(self.gold,self.pred),("candidate",True,True,True))

if __name__=="__main__":unittest.main()
