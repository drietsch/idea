"""Authored native CLI controls; no corpus or original program examples."""
import os,subprocess,json,sys,tempfile
from pathlib import Path
if len(sys.argv)!=2:raise SystemExit('usage: cli_smoke.py COMPARATOR_EXECUTABLE')
exe=Path(sys.argv[1]).resolve(strict=True)
with tempfile.TemporaryDirectory() as work:
    f=Path(work)
    (f/'reg').write_text('(registry (type Number 0) (type String 0) (signature splice () (pos Number Number) Number) (signature textjoin () (pos String String) String))')
    rows={
     'left':'(let (x7 2) (splice x7 3))',
     'good':'(let (x0 ^Number 2) ^Number (splice x0 ^Number 3))',
     'different':'(let (x0 ^Number 2) ^Number (splice ^Number 3 x0))',
     'untyped':'(let (x0 ^Number 2) (splice x0 3))',
     'unknown':'(unknownPrivateSentinel 3)',
     'malformed':'(splice 3',
     'unicode':'(textjoin "PRIVATE_SENTINEL" "é")',
    }
    for k,v in rows.items():(f/k).write_text(v)
    (f/'oversize').write_bytes(b' '*32769)
    (f/'badutf').write_bytes(b'\xff')
    (f/'link').symlink_to('left')
    def run(mode,l,r,expected,status,left=None,right=None):
        cmd=[str(exe),mode,str(f/'reg'),str(f/l),str(f/r)]
        z=subprocess.run(cmd,capture_output=True,timeout=10)
        assert z.returncode==expected,(z.returncode,z.stderr,z.stdout)
        assert not z.stderr
        v=json.loads(z.stdout);assert v['status']==status,v
        assert 'PRIVATE_SENTINEL' not in z.stdout.decode() and 'unknownPrivateSentinel' not in z.stdout.decode()
        assert v['world_execution'] is False and v['human_semantics_verified'] is False
        if left is not None:assert v['left']['status']==left,v
        if right is not None:assert v['right']['status']==right,v
        return v
    assert run('source-pair','left','good',0,'exact_match')['exact_typed_annotation_match'] is True
    assert run('source-pair','left','different',0,'different')['exact_typed_annotation_match'] is False
    assert run('source-pair','left','untyped',2,'comparison_refused','validated','unsupported')['exact_typed_annotation_match'] is None
    run('compare','unknown','good',2,'comparison_refused','unsupported','validated')
    run('compare','left','malformed',2,'comparison_refused','validated','invalid')
    run('compare','oversize','badutf',2,'comparison_refused','resource_refusal','invalid')
    run('compare','link','good',2,'comparison_refused','input_error','validated')
    run('compare','unicode','unicode',0,'exact_match')
    z=subprocess.run([os.fsencode(str(exe)),b'\xff',os.fsencode(str(f/'reg')),os.fsencode(str(f/'left')),os.fsencode(str(f/'good'))],capture_output=True,timeout=10)
    assert z.returncode==2 and not z.stderr and json.loads(z.stdout)['reason']=='unknown_mode'
    rawpath=os.fsencode(str(f))+b'/path-\xff';fd=os.open(rawpath,os.O_WRONLY|os.O_CREAT|os.O_TRUNC,0o600);os.write(fd,rows['left'].encode());os.close(fd)
    z=subprocess.run([os.fsencode(str(exe)),b'source-pair',os.fsencode(str(f/'reg')),rawpath,os.fsencode(str(f/'good'))],capture_output=True,timeout=10)
    assert z.returncode==0 and not z.stderr and json.loads(z.stdout)['status']=='exact_match'
    z=subprocess.run([str(exe),'compare',str(f/'reg'),str(f/'left'),str(f/'good'),'extra'],capture_output=True,timeout=10)
    assert z.returncode==2 and not z.stderr and json.loads(z.stdout)['reason']=='expected_mode_registry_left_right'
print('11/11 native CLI authored controls PASS.')
