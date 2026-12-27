import json,shutil,tempfile,unittest,time,zipfile
from pathlib import Path
import resume_v2 as r
import custody_v2 as c
D=Path(__file__).parent;A=D/"AUTHORED-FIXTURE.json.bz2";C=D/"AUTHORED-CENSUS.bin";R=D/"V2-RECEIPTS.ndjson"
S,CS,RS=[r.fh(x) for x in (A,C,R)]
assert CS=="efa34c4c4bf948b0eb20956d5d81a303b7ead037be5a77a0c6a36d3afe3e65fd" and RS=="e0fc557b74698481574fd3461d8229c03b4bc03de271c28f86eccd35f3828dc3"
class Tests(unittest.TestCase):
 def setUp(self):self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
 def tearDown(self):self.tmp.cleanup()
 def core(self,out,**kw):return r.run(A,C,R,out,S,CS,RS,shard=29,**kw)
 def export(self,out):
  zdir=self.root/(out.name+"-archive");zdir.mkdir();result=[]
  for d in sorted(out.glob("seal-*")):
   z=zdir/(d.name+".zip");m=c.export_seal(d,z);result.append((z,m,r.readj(d/"seal.json")["descriptor"]["parent"]))
  return result
 def restore(self,out,rows):
  if out.exists():shutil.rmtree(out)
  for z,m,p in rows:c.import_seal(z,out,m["archive_sha256"],m["head"],p)
  return rows[-1][1]["head"] if rows else None
 def test_exact_complete(self):
  v=self.core(self.root/"full");m=v["result"];e=json.loads((D/"V2-AUTHORED-RESULT.json").read_bytes())["v2"]
  for k,w in (("records","denominator"),("receipts_sha256","receipt_sha256"),("census_sha256","census_sha256"),("stream_sha256","decompressed_sha256"),("stream_bytes","decompressed_bytes"),("statuses","statuses"),("languages","languages"),("hold_reasons","hold_reasons"),("duplicate_distinct_ids","duplicate_distinct_ids"),("duplicate_source_occurrences","duplicate_source_occurrences"),("duplicate_index_sha256","duplicate_index_sha256"),("projection_bytes","projection_bytes"),("receipt_bytes","receipt_bytes")):self.assertEqual(m[k],e[w],k)
  self.assertEqual(len(list((self.root/"full").glob("seal-*"))),6);self.assertEqual(m["statuses"],{"candidate":15,"duplicate_identity":2,"held":12,"non_english":1})
  self.assertEqual(sum(m["hold_diagnostic"]["counts"]["all"]["occurrences"]),e["hold_rows"]);self.assertTrue(m["hold_diagnostic_native_match"]);self.assertFalse(m["qualifies_actual_source"])
 def test_all_crash_windows(self):
  full=self.core(self.root/"full")
  for i,phase in enumerate(("census","census","global","projection","projection","complete")):
   for timing in ("pre","post","mid") if phase=="projection" else ("pre","post"):
    out=self.root/(timing+str(i))
    with self.assertRaises(r.Stop):self.core(out,crash=(timing,phase,i))
    self.assertEqual(self.core(out,trusted=self.restore(out,self.export(out))),full)
 def test_uncommitted_suffix(self):
  full=self.core(self.root/"full");out=self.root/"suffix"
  with self.assertRaises(r.Stop):self.core(out,crash=("post","global",2))
  rows=self.export(out)
  with self.assertRaises(r.o.Refusal):self.core(out,trusted=rows[1][1]["head"])
  self.assertEqual(self.core(out,trusted=self.restore(out,rows[:2])),full)
 def test_corruption(self):
  out=self.root/"bad";self.core(out);rows=self.export(out)
  with self.assertRaises(r.o.Refusal):self.core(out,trusted="0"*64)
  with self.assertRaises(r.o.Refusal):self.restore(self.root/"gap",rows[1:])
  z,m,p=rows[0];bad=self.root/"bad.zip"
  with zipfile.ZipFile(bad,"w") as a:a.writestr("payload.bin",b"bad");a.writestr("seal.json",b"bad")
  with self.assertRaises(r.o.Refusal):c.import_seal(bad,self.root/"reject",m["archive_sha256"],m["head"],p)
  rd=self.root/"altered.ndjson";data=bytearray(R.read_bytes());data[2]^=1;rd.write_bytes(data)
  with self.assertRaises(r.o.Refusal):r.run(A,C,rd,self.root/"wrong",S,CS,RS,29)
 def test_strict_eof(self):
  for name,data in (("truncated",A.read_bytes()[:-3]),("garbage",A.read_bytes()+b"bad")):
   p=self.root/(name+".bz2");p.write_bytes(data);out=self.root/name
   with self.assertRaises(r.o.Refusal):r.run(p,C,R,out,r.fh(p),CS,RS,29)
   self.assertFalse(any(r.readj(q)["descriptor"]["phase"] in ("global","projection","complete") for q in out.glob("seal-*/seal.json")))
 def test_manifest_budget_and_authorization(self):
  fake="0"*64;scope={"native_binary_sha256":fake,"native_source_sha256":fake}
  m={k:fake for k in c.HASH_FIELDS};m.update(schema="idea-wikidata-v2-native-regeneration-receipt-v1",source_sha256=c.SOURCE_SHA,source_bytes=c.O.ASSET["bytes"],records=c.EXPECTED_RECORDS,census_bytes=81*c.EXPECTED_RECORDS,stream_bytes=1,valid_ids=c.EXPECTED_RECORDS,duplicate_distinct_ids=0,duplicate_source_occurrences=0,projection_bytes=600_000_000,nonprojection_bytes=1_500_000_000,receipt_bytes=2_100_000_000,provisional=True,native_exit_and_eof_verified=True)
  self.assertEqual(c.validate_manifest(m,scope)["receipt_bytes"],2_100_000_000)
  for k,v in (("schema","v1"),("source_sha256",fake),("projection_bytes",1_000_000_001),("nonprojection_bytes",1_500_000_001),("receipt_bytes",2_100_000_001),("records",1),("provisional",False),("native_exit_and_eof_verified",False),("valid_ids",True)):
   with self.assertRaises(r.o.Refusal,msg=k):c.validate_manifest({**m,k:v},scope)
  with self.assertRaises(r.o.Refusal):c.validate_frozen({"authorization":"NOT_AUTHORIZED_TEMPLATE"},fake,fake,fake)
  f={"new_acquisition_receipt_sha256":fake,"native_regeneration_receipt_sha256":fake};now=int(time.time())
  att={"schema":"idea-wikidata-v2-attempt-receipt-v1","freeze_sha256":fake,"attempt_index":0,"initial_started_utc_epoch":now-4100,"attempt_started_utc_epoch":now-10,"previous_outcome":None,"previous_attempt_receipt_sha256":None,"trusted_head":None,"acquisition_receipt_sha256":fake,"native_regeneration_receipt_sha256":fake,"externally_authorized":True}
  c.validate_attempt(att,f,fake,None,now)
  for k,v in (("attempt_index",3),("previous_outcome","wall_timeout"),("initial_started_utc_epoch",now-86401),("trusted_head",fake)):
   with self.assertRaises(r.o.Refusal):c.validate_attempt({**att,k:v},f,fake,None,now)
if __name__=="__main__":unittest.main(verbosity=2)
