"""Source-only light mock mechanics, no real app or independent data."""
import pathlib,sys,unittest,os,signal
from unittest.mock import patch
from rpc_transport_v2 import *
P=pathlib.Path
MOCK=P(__file__).with_name('mock_rpc_child.py')
def cmd(mode):return [sys.executable,str(MOCK),mode]
def mgr(mode='normal',lifecycle='phase-serial',**kw):return SerialManager({'document':cmd(mode),'lexical':cmd(mode),'ceiling':cmd(mode)},mode=lifecycle,min_available_kib=0,timeout=kw.pop('timeout',2),close_timeout=kw.pop('close_timeout',1),**kw)
class Mechanics(unittest.TestCase):
 def captured_failure(self,m,op='fake-op'):
  primary=None
  try:m.call('document',op,{'text':'authored fake transport'})
  except BaseException as e:primary=exc_record(e)
  r=m.finish(primary);self.assertIsNotNone(primary);self.assertEqual(r['status'],'terminal_failure');self.assertIsNone(r['active_after_finish']);return r
 def test_phase_serial_one_live(self):
  m=mgr();p=m.proxies();p['document'].call('plan',text='authored fake');p['document'].call('plan',text='authored fake second');p['lexical'].call('plan',text='authored fake');p['document'].call('runtime',text='authored fake');r=m.finish();self.assertEqual(r['status'],'pass');self.assertEqual(r['launches'],3);self.assertEqual(r['max_simultaneous_live_children'],1);self.assertEqual(len(r['calls']),4);self.assertTrue(all(x['exit']['returncode']==0 and x['closed']for x in r['children']))
 def test_fresh_baseline_phase_digest_parity(self):
  rs=[]
  for lifecycle in('fresh-per-rpc','phase-serial'):
   m=mgr(lifecycle=lifecycle);m.call('document','fake-op',{'text':'authored fake'});m.call('document','fake-op',{'text':'authored fake'});r=m.finish();self.assertEqual(r['status'],'pass');rs.append(r)
  self.assertEqual(rs[0]['launches'],2);self.assertEqual(rs[1]['launches'],1);self.assertEqual([x['semantic_sha256']for x in rs[0]['calls']],[x['semantic_sha256']for x in rs[1]['calls']])
 def test_full_short_write(self):
  original=os.write
  m=mgr();
  with patch('rpc_transport_v2.os.write',side_effect=lambda fd,b:original(fd,b[:3])):out,_,_=m.call('document','fake-op',{'text':'authored fake UTF-8 É'})
  r=m.finish();self.assertEqual(out['echo']['text'],'authored fake UTF-8 É');self.assertEqual(r['children'][0]['events'][0]['sent_bytes'],r['calls'][0]['request_bytes']);self.assertEqual(r['status'],'pass')
 def test_primary_cleanup_separate(self):
  r=self.captured_failure(mgr('refusal_then_exit'));self.assertEqual(r['primary']['code'],'rpc_refusal_or_envelope');self.assertEqual(r['children'][0]['exit']['returncode'],7);self.assertTrue(any(x['code']=='nonzero_exit'for x in r['cleanup_errors']))
 def test_exit7_numeric(self):
  r=self.captured_failure(mgr('exit7'));self.assertEqual(r['children'][0]['exit']['returncode'],7)
 def test_signal_numeric(self):
  r=self.captured_failure(mgr('signal'));self.assertEqual(r['children'][0]['exit']['signal'],signal.SIGTERM);self.assertEqual(r['children'][0]['exit']['signal_name'],'SIGTERM')
 def test_premature_clean_eof_rejected(self):
  r=self.captured_failure(mgr('eof0'));self.assertEqual(r['children'][0]['exit']['returncode'],0)
 def test_malformed_and_duplicate(self):
  for x in('bad_json','duplicate'):
   r=self.captured_failure(mgr(x));self.assertEqual(r['primary']['code'],'malformed_json')
 def test_timeout_and_deliberate_kill_distinct(self):
  r=self.captured_failure(mgr('timeout',timeout=.05,close_timeout=.05));self.assertEqual(r['primary']['code'],'request_timeout');self.assertTrue(r['children'][0]['deliberate_kill']);self.assertEqual(r['children'][0]['exit']['signal'],signal.SIGKILL)
 def test_bounded_stderr(self):
  r=self.captured_failure(mgr('stderr_overflow',stderr_cap=1024,close_timeout=.1));self.assertEqual(r['primary']['code'],'stderr_cap');c=r['children'][0];self.assertGreater(c['stderr_bytes'],1024);self.assertLessEqual(c['stderr_capture_bytes'],4096);self.assertTrue(c['stderr_truncated'])
 def test_nonzero_close_rejects_valid_reply(self):
  r=self.captured_failure(mgr('close7',lifecycle='fresh-per-rpc'));self.assertEqual(r['primary']['code'],'request_child_close_failure');self.assertEqual(r['children'][0]['exit']['returncode'],7);self.assertEqual(r['calls'],[])
 def test_extra_stdout(self):
  r=self.captured_failure(mgr('extra_stdout'));self.assertEqual(r['primary']['code'],'unexpected_stdout_after_reply')
 def test_blocked_write_deadline(self):
  m=mgr('no_read',timeout=.05,close_timeout=.05);primary=None
  try:m.call('document','fake-large',{'text':'x'*(256*1024)})
  except BaseException as e:primary=exc_record(e)
  r=m.finish(primary);self.assertEqual(r['status'],'terminal_failure');self.assertEqual(r['primary']['code'],'request_timeout');ev=r['children'][0]['events'][0];self.assertLess(ev['sent_bytes'],ev['request_bytes']);self.assertTrue(r['children'][0]['deliberate_kill'])
 def test_valid_reply_close_timeout_terminal(self):
  r=self.captured_failure(mgr('close_timeout',lifecycle='fresh-per-rpc',close_timeout=.05));self.assertEqual(r['primary']['code'],'request_child_close_failure');self.assertTrue(r['children'][0]['timed_out']);self.assertTrue(r['children'][0]['deliberate_kill']);self.assertEqual(r['calls'],[])
 def test_resource_guard_no_child(self):
  m=SerialManager({'document':cmd('normal')},min_available_kib=3*1024*1024)
  with patch('rpc_transport_v2.mem_available',return_value=1024):r=self.captured_failure(m)
  self.assertEqual(r['primary']['code'],'host_headroom');self.assertEqual(r['launches'],0)
if __name__=='__main__':unittest.main()
