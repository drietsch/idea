import json,pathlib,tempfile,unittest
from unittest.mock import patch
import guarded_measurement as g
class Test(unittest.TestCase):
 def test_no_authorized_row_no_runtime_call(self):
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td);n=p/'next';n.mkdir()
   for f,x in ((p/'start-receipt.json',{'schema':'a9o-private-runtime-guarded-start-receipt-v1','inquiry_id':'authored-inquiry','bank_sha256':'BANK','eligible_manifest_sha256':'MANIFEST'}),(p/'auth.json',{}),(p/'submit.json',{}),(n/'NEXT-ROW-PROPOSAL.json',{'selected_acquisition_row_sha256':'ROW'}),(n/'NEXT-RESULT.json',{}),(n/'CURRENT-STATUS.json',{})):f.write_text(json.dumps(x))
   b={'inquiry_id':'authored-inquiry','bank_sha256':'BANK','eligible_manifest_sha256':'MANIFEST'}
   with patch.object(g.driver,'inputs',return_value=({'ROW':{'partition':'acquisition'}},b,{},{})),patch.object(g.intake,'call') as call:
    with self.assertRaises(ValueError):g.submit(p,p/'bank',p/'start',p/'candidate',p/'binary',p/'db',p/'start-receipt.json',n,p/'auth.json',p/'release',p/'submit.json',p/'out')
    call.assert_not_called();self.assertFalse((p/'out').exists())
if __name__=='__main__':unittest.main()
