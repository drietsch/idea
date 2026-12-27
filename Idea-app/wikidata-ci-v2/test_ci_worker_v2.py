"""Authored-only worker diagnostic injections. No actual source or network."""
import contextlib,io,tempfile,unittest,os,json
from pathlib import Path
from unittest.mock import patch
import ci_worker_v2 as w
class Tests(unittest.TestCase):
 def test_diagnostics_entrypoint(self):
  cases=[
   ('native_refs_rechecked','native_census_mismatch','census_row_mismatch'),
   ('native_refs_rechecked','actual_v2_global_native_pin_mismatch','global_identity_mismatch'),
   ('independent_global_matched','native_receipt_mismatch','receipt_row_mismatch'),
   ('native_refs_rechecked','truncated_compressed_member','strict_eof_or_framing'),
   ('native_completed_upstream','native_manifest_pin','native_manifest_mismatch'),
   ('native_completed_upstream','v2_approved_scope_hash','scope_refused'),
   ('native_completed_upstream','source_pin','source_or_input_pin_mismatch'),
   ('native_refs_rechecked','custody_resource_cap','budget'),
   ('independent_global_matched','final_summary','final_seal_mismatch'),
   ('native_refs_rechecked','SENSITIVE-TEXT-DO-NOT-EXPORT','unknown')]
  for marker,token,expected in cases:
   with self.subTest(token=expected),tempfile.TemporaryDirectory() as d:
    p=Path(d);os.chmod(p,0o700)
    def injected(*args):
     args[-1][0]=marker
     raise w.O.Refusal(token)
    buf=io.StringIO()
    with contextlib.redirect_stdout(buf),contextlib.redirect_stderr(buf),patch.object(w,'execute',injected):
     self.assertEqual(w.main([d,'0'*64,'0'*64,'0'*64,'0'*64,'fake']),2)
    self.assertEqual(buf.getvalue(),'')
    self.assertEqual(w.r.readj(p/'independent-status.json'),w.status(marker,expected))
    self.assertNotIn('SENSITIVE-TEXT', (p/'independent-status.json').read_text())
    self.assertFalse((p/'private-final-result.json').exists())
 def test_unknown_and_memory(self):
  self.assertEqual(w.failure_code(RuntimeError('native_census_mismatch')),'unknown')
  self.assertEqual(w.failure_code(MemoryError('sentinel')),'memory_budget')
  self.assertEqual(w.status('sentinel','sentinel'),w.status(w.MARKERS[0],'unknown'))
 def test_refused_pending_actual(self):
  with tempfile.TemporaryDirectory() as d:
   p=Path(d);os.chmod(p,0o700)
   self.assertEqual(w.main([d,'0'*64,'0'*64,'0'*64,'0'*64,'fake']),2)
   self.assertEqual(w.r.readj(p/'independent-status.json')['failure'],'custody_refused')
 def test_full_authored_seal_replay(self):
  d=Path(__file__).parent/'independent'
  a,c,r=(d/'AUTHORED-FIXTURE.json.bz2',d/'AUTHORED-CENSUS.bin',d/'V2-RECEIPTS.ndjson')
  with tempfile.TemporaryDirectory() as td:
   ledger=Path(td)/'ledger'
   result=w.r.run(a,c,r,ledger,*[w.r.fh(x) for x in (a,c,r)],shard=29)
   self.assertEqual(w.validate_local_seals(ledger,30,29,result['head'],result['result']),6)
   self.assertEqual(result['result']['statuses'],{'candidate':15,'duplicate_identity':2,'held':12,'non_english':1})
   with self.assertRaises(w.O.Refusal):w.validate_local_seals(ledger,30,29,'0'*64,result['result'])
   with self.assertRaises(w.O.Refusal):w.validate_local_seals(ledger,30,30,result['head'],result['result'])
   with self.assertRaises(w.O.Refusal):w.validate_local_seals(ledger,30,29,result['head'],{})
 def test_public_fixed_shape(self):
  import public_final_v2 as pub
  d=Path(__file__).parent/'independent'
  a,c,r=(d/'AUTHORED-FIXTURE.json.bz2',d/'AUTHORED-CENSUS.bin',d/'V2-RECEIPTS.ndjson')
  with tempfile.TemporaryDirectory() as td:
   result=w.r.run(a,c,r,Path(td)/'ledger',*[w.r.fh(x) for x in (a,c,r)],shard=29)
   v=result['result'];m={k:'0'*64 for k in ('native_binary_sha256','native_source_sha256','native_freeze_sha256')}
   pins={k:'0'*64 for k in ('asset','census','receipts','manifest','summary','acq','scope','freeze','result')}
   x=pub._aggregate({**v,'untrusted':'SENSITIVE-TEXT-DO-NOT-EXPORT'},m,pins,result['head'])
   self.assertNotIn('SENSITIVE-TEXT',json.dumps(x))
   self.assertEqual(x['dispositions']['candidate'],15)
   self.assertEqual(x['dispositions']['duplicate_identity'],2)
   self.assertEqual(x['dispositions']['oversized_unvalidated'],0)
   self.assertFalse(x['lexical_candidate_authority'])
 def test_acquisition_exact(self):
  a={'schema':'idea-wikidata-v2-acquisition-receipt-v1','asset':w.O.ASSET,'asset_sha256':w.c.SOURCE_SHA,'asset_bytes':w.O.ASSET['bytes'],'publisher_md5':w.O.ASSET['md5'],'publisher_sha1':w.O.ASSET['sha1'],'separately_received':True,'verified':True}
  self.assertTrue(w.acquisition_matches(a))
  self.assertFalse(w.acquisition_matches({**a,'separately_received':False}))
  self.assertFalse(w.acquisition_matches({**a,'private_extra':'sentinel'}))
if __name__=='__main__':unittest.main(verbosity=2)
