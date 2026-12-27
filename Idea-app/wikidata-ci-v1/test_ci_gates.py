"""Authored-only event/memory tests, no network or data-source invocation."""
import json,os,resource,subprocess,sys,tempfile,unittest
from pathlib import Path
import ci_run as c
from ci_constants import *
class Tests(unittest.TestCase):
    def test_exact_base_nonforce_single_update(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'event.json';head='a'*40
            e={'created':False,'deleted':False,'forced':False,'before':BASE_COMMIT,'after':head}
            env={'GITHUB_ACTIONS':'true','GITHUB_REPOSITORY':REPO,'GITHUB_REF':BRANCH,'GITHUB_EVENT_NAME':'push','GITHUB_RUN_ATTEMPT':'1','GITHUB_SHA':head,'GITHUB_RUN_ID':'1234','GITHUB_EVENT_PATH':str(p)}
            p.write_text(json.dumps(e));identity=c.event_gate(env);self.assertEqual(identity['github_run_id'],1234);self.assertEqual(identity['github_base_sha'],BASE_COMMIT);self.assertEqual(identity['github_head_sha'],head)
            for k,v in [('created',True),('deleted',True),('forced',True),('before','0'*40),('after','b'*40)]:
                p.write_text(json.dumps({**e,k:v}))
                with self.assertRaises(RuntimeError):c.event_gate(env)
            p.write_text(json.dumps(e))
            for k,v in [('GITHUB_RUN_ATTEMPT','2'),('GITHUB_REF','refs/heads/main'),('GITHUB_EVENT_NAME','workflow_dispatch'),('GITHUB_REPOSITORY','other/fork')]:
                with self.assertRaises(RuntimeError):c.event_gate({**env,k:v})
    def test_aggregate_memory_inheritance(self):
        self.assertEqual(SUPERVISOR_MEMORY+2*NATIVE_MEMORY,TOTAL_MEMORY)
        self.assertEqual(SUPERVISOR_MEMORY+INDEPENDENT_MEMORY,TOTAL_MEMORY)
        # Spawn a separate authored supervisor; native-like child starts one bzip2
        # and verifies its inherited address-space cap while waiting for stdin.
        script=r'''
import resource,subprocess,sys,bz2
S=64*1024**2;N=224*1024**2;I=448*1024**2;T=512*1024**2
resource.setrlimit(resource.RLIMIT_AS,(S,T))
assert resource.getrlimit(resource.RLIMIT_AS)==(S,T)
native=r"""
import resource,subprocess,bz2
N=224*1024**2
assert resource.getrlimit(resource.RLIMIT_AS)==(N,N)
p=subprocess.Popen(['/usr/bin/bzip2','-dc'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
with open('/proc/'+str(p.pid)+'/limits') as f:
    s=next(x for x in f if x.startswith('Max address space'))
assert s.split()[3:5]==[str(N),str(N)],s
out,err=p.communicate(bz2.compress(b'authored nonce'))
assert p.returncode==0 and out==b'authored nonce' and not err
"""
p=subprocess.run([sys.executable,'-c',native],preexec_fn=lambda:resource.setrlimit(resource.RLIMIT_AS,(N,N)),capture_output=True)
assert p.returncode==0,p.stderr
ind="import resource; assert resource.getrlimit(resource.RLIMIT_AS)==(448*1024**2,448*1024**2)"
p=subprocess.run([sys.executable,'-c',ind],preexec_fn=lambda:resource.setrlimit(resource.RLIMIT_AS,(I,I)),capture_output=True)
assert p.returncode==0,p.stderr
'''
        p=subprocess.run([sys.executable,'-c',script],capture_output=True)
        self.assertEqual(p.returncode,0,p.stderr)
    def test_child_sentinel_never_exported(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); tmp=root/'runner';tmp.mkdir();fake=root/'fake-native'
            sentinel='AUTHORED-PRIVATE-LEAK-SENTINEL-771191'
            fake.write_text('#!/usr/bin/env python3\nimport sys,pathlib\np=pathlib.Path(sys.argv[2]);p.mkdir();(p/"temp-checkpoint").write_text("'+sentinel+'")\nprint("'+sentinel+'")\nprint("parse error: '+sentinel+'",file=sys.stderr)\nsys.exit(1)\n')
            fake.chmod(0o700)
            env={**os.environ,'RUNNER_TEMP':str(tmp)}
            p=subprocess.run([sys.executable,str(Path(c.__file__)),'--authored-only','--native-binary',str(fake)],env=env,capture_output=True)
            self.assertEqual(p.returncode,3);self.assertEqual(json.loads(p.stdout),{'complete_exact_v1_independent':False,'status':3});self.assertEqual(p.stderr,b'')
            self.assertNotIn(sentinel.encode(),p.stdout+p.stderr);self.assertFalse(any(tmp.iterdir()))
if __name__=='__main__':unittest.main(verbosity=2)
