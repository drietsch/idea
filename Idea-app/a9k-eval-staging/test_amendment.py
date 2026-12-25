"""Authored mechanics only. NEVER call construct_case/generate or run actual engine."""
import ast, gzip, tempfile, unittest
from prospective_population import TextBuilder, scan_hash_ledger, normhash, SEPARATOR, BYTE_BARRIER
from parallel_gate import schedule, shard_receipt, durable, exclusive
from window_gate import *
MECHANICS_TEXT=('Dëmo inspected an artifact.','Dëmo','inspected','inspect','an artifact','standalone ledger alpha','standalone ledger beta','standalone ledger gamma')
MECHANICS_IDS=tuple(f'a9k-amendment-dev-id-{i}' for i in range(13))
class Mechanics(unittest.TestCase):
    def test_exact_utf8_spans_and_duplicate_identity(self):
        b=TextBuilder();b.duplicate_event('Dëmo','inspected','inspect','an artifact',True);case={'passage':b.text(),'gold':b.gold};wins,held=plan(case['passage']);self.assertEqual(len(wins),2);self.assertEqual(len(held),1);self.assertEqual(len(gold_keys(case,wins)),2)
    def test_same_window_duplicate(self):
        b=TextBuilder();b.duplicate_event('Dëmo','inspected','inspect','an artifact',False);case={'passage':b.text(),'gold':b.gold};wins,_=plan(case['passage']);self.assertEqual(len(wins),1);self.assertEqual(len(gold_keys(case,wins)),2)
    def test_withheld_valid_all_gold(self):
        b=TextBuilder();b.event('Dëmo','inspected','inspect','an artifact',True,extra_suffix=' '+'.'*32);case={'passage':b.text(),'gold':b.gold};wins,held=plan(case['passage']);self.assertEqual(len(wins),0);self.assertEqual(len(held),1);self.assertTrue(any(json.loads(x)['window_id'].startswith('outside-window:') for x in gold_keys(case,wins)))
    def test_ledger_lookup(self):
        with tempfile.TemporaryDirectory() as td:
            p=P(td)/'ledger.json.gz';a,b,c=[normhash(x) for x in MECHANICS_TEXT[-3:]]
            with gzip.open(p,'wt') as f:json.dump({'other':'x'*(1024*1024-15),'id_sha256':[b,c],'text_sha256':[a,c]},f)
            h=scan_hash_ledger(p,{a,b},{a,b});self.assertEqual(h,{'text_sha256':{a},'id_sha256':{b}})
    def test_ledger_missing_fails(self):
        with tempfile.TemporaryDirectory() as td:
            p=P(td)/'ledger.json';p.write_text('{"text_sha256":[]}');self.assertRaises(ValueError,scan_hash_ledger,p,set(),set())
    def test_schedule_exact_partition(self):
        ids=list(MECHANICS_IDS);s=schedule(ids,3);self.assertEqual([x['lane'] for x in s],[0,1,2]);self.assertEqual([i for sh in s for i in sh['indices']],list(range(13)));self.assertEqual([n for sh in s for n in sh['case_ids']],ids);self.assertRaises(ValueError,schedule,ids,5)
    def test_shard_receipt_complete_only(self):
        with tempfile.TemporaryDirectory() as td:
            p=P(td);sh=schedule(list(MECHANICS_IDS),3)[0];d=p/'shards'/'0000';d.mkdir(parents=True)
            self.assertRaises(ValueError,shard_receipt,p,sh,'authored-fake-exec')
            for i,id in zip(sh['indices'],sh['case_ids']):durable(d/f'{i:05}.json',{'id':id,'terminal_error':'authored fake'})
            receipt=shard_receipt(p,sh,'authored-fake-exec');self.assertEqual(receipt['case_count'],5);self.assertEqual(receipt['rows'][0]['sha256'],filehash(d/'00000.json'))
    def test_uncommitted_tmp_recovery_not_rewrite(self):
        with tempfile.TemporaryDirectory() as td:
            p=P(td)/'row.json';P(str(p)+'.tmp').write_text('authored fake partial');durable(p,{'id':MECHANICS_IDS[0]});self.assertRaises(ValueError,durable,p,{'id':MECHANICS_IDS[1]})
    def test_lane_exclusive(self):
        with tempfile.TemporaryDirectory() as td:
            p=P(td)/'lane.lock'
            with exclusive(p):
                with self.assertRaises(BlockingIOError):
                    with exclusive(p):pass

def exposure():
    here=P(__file__).parent
    # Static generator language inventory is known specification, not target
    # instantiation. Record its literal hashes separately from DEV exposure.
    source=here/'prospective_population.py';static=set()
    for node in ast.walk(ast.parse(source.read_text())):
        if isinstance(node,ast.Constant) and isinstance(node.value,str):static.add(normhash(node.value))
    dev_more=('authored-fake-exec','authored fake','authored fake partial','Dëmo inspected an artifact.\n\n'+SEPARATOR+'\n\nDëmo inspected an artifact.','Dëmo inspected an artifact. Dëmo inspected an artifact.','Dëmo inspected an artifact. '+'.'*32)
    return {'schema':'a9k-amendment-dev-exposure-v1','source_sha256':filehash(__file__),'text_sha256':sorted({normhash(s) for s in (*MECHANICS_TEXT,*dev_more)}),'id_sha256':sorted({textsha(s) for s in (*MECHANICS_IDS,'authored-fake-exec')}),'generator_source_sha256':filehash(source),'generator_static_literal_sha256':sorted(static),'scope':'authored test literals only; static generator vocabulary/spec separately committed, not independent target materialization'}
if __name__=='__main__':unittest.main()
