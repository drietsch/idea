import io,os,tempfile,hashlib,unittest,socket,urllib.error,sys
from pathlib import Path
from unittest.mock import patch
import ci_run_v2 as c
B=b'authored-fake-sensitive-only'; A={'filename':'authored.bz2','bytes':len(B),'md5':hashlib.md5(B).hexdigest(),'sha1':hashlib.sha1(B).hexdigest()}; H=hashlib.sha256(B).hexdigest(); U='https://invalid.example/path'
class Resp(io.BytesIO):
    status=200
    headers={'Content-Length':str(len(B))}
    def geturl(self):return U
class Test(unittest.TestCase):
    def setUp(self):self.tmp=tempfile.TemporaryDirectory();self.p=Path(self.tmp.name).resolve();os.umask(0o077)
    def tearDown(self):self.tmp.cleanup()
    def failed(self,fn,code,source=A,hash_=H):
        with patch.object(c,'check_free',lambda *a:None):
            with self.assertRaises(c.Refusal) as e:c.receive(self.p,source,U,hash_,fn)
        self.assertEqual(e.exception.code,code);self.assertNotIn(B.decode(),str(e.exception))
    def test_seal(self):
        with patch.object(c,'check_free',lambda *a:None):
            self.assertEqual(c.receive(self.p,A,U,H,lambda _:Resp(B)).read_bytes(),B)
    def test_redirect(self):
        def fn(_):raise urllib.error.HTTPError(U,302,B.decode(),{},None)
        self.failed(fn,'open_redirect')
    def test_http(self):
        def fn(_):raise urllib.error.HTTPError(U,503,B.decode(),{},None)
        self.failed(fn,'open_http')
    def test_connect_timeout(self):
        def fn(_):raise socket.timeout(B.decode())
        self.failed(fn,'open_timeout')
    def test_read_timeout(self):
        class R(Resp):
            def read(self,*a):raise socket.timeout(B.decode())
        self.failed(lambda _:R(B),'read_timeout')
    def test_short(self):self.failed(lambda _:Resp(B[:-1]),'length')
    def test_digest(self):self.failed(lambda _:Resp(B),'stream_digest',hash_='0'*64)
    def test_postwrite(self):
        with patch.object(c.g,'hashes',return_value=('0'*64,A['md5'],A['sha1'],len(B))):
            self.failed(lambda _:Resp(B),'postwrite_digest')
    def test_receipt(self):
        r=c.receipt(B.decode(),B.decode(),{});self.assertEqual(r['failure'],'unknown');self.assertEqual(r['last_completed'],'none');self.assertNotIn(B.decode(),str(r))
    def test_hardlink_copy(self):
        p=self.p/'bin';p.write_bytes(B);p.chmod(0o700);os.link(p,self.p/'other')
        with self.assertRaises(c.g.Refused):c.digest(p)
        out=c.fresh_exec(p,self.p/'copy');self.assertEqual(out.stat().st_nlink,1);self.assertEqual(c.digest(out),H)
    def test_child_exit_private(self):
        for name in ('native','independent'):
            with self.assertRaises(c.Refusal) as e:
                c.supervise([sys.executable,'-c','import sys; print("authored-fake-sensitive-only"); sys.exit(7)'],self.p,self.p/(name+'.log'),self.p/(name+'.err'),name,5,224*1024**2)
            self.assertEqual(e.exception.code,name+'_exit')
            self.assertNotIn(B.decode(),str(e.exception))
    def test_pending_scope(self):
        self.assertNotEqual(c.scope_value(),c.scope_value(c.AUTH))
if __name__=='__main__':unittest.main()
