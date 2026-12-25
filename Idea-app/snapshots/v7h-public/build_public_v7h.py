#!/usr/bin/env python3
"""Fresh reviewed public v7h from the exact published v7g ZIP only.

The caller supplies the pinned exact Rust source checkout, its --locked binary
and the public-only audit helper compiled from public_snapshot_diff.rs. No
private graph inputs or publishing operations are accepted.
"""
import argparse,hashlib,json,pathlib,subprocess,sys,time,shutil
SOURCE='c4356b0f944c73846f1f2ecc20f47b937a708fc2'
TREE='4878aff6cf66fc2548fcb7e0220cb2224e6997a82b738de82fdfc9ba67966a3c'
BASE_MANIFEST='ab63297d47e82b0f090db95ff06ad210770e6d6d8a7cd49978d4f92c0d925230'
BASE_ARCHIVE='69b0501da6501fa38bcd7d6fdf4b885fd55a19f4abad95a2f0c7b5f40d4bcd46'
BASE_LOGICAL={'records':2272,'sha256':'900fecc422743dc89234e9f4bf0519fcfb99589229beb921de8ef6388fad70c0'}
FINAL_LOGICAL={'records':2293,'sha256':'1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'}
def digest(p):
    h=hashlib.sha256()
    with pathlib.Path(p).open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()
def ck(v,msg):
    if not v:raise ValueError(msg)
def verify_source(checkout,receipt):
    d=json.loads(receipt.read_text());ck(d['source_commit']==SOURCE and d['source_file_count']==83 and d['source_tree_sha256']==TREE and len(d['files'])==83,'wrong reviewed source receipt')
    rows=sorted(d['files'],key=lambda x:pathlib.PurePosixPath(x['path']))
    ck(hashlib.sha256(json.dumps(rows,sort_keys=True,separators=(',',':')).encode()).hexdigest()==TREE,'source receipt digest')
    for r in rows:
        f=checkout/r['path'];ck(f.is_file() and not f.is_symlink() and f.stat().st_size==r['bytes'] and digest(f)==r['sha256'],'source file mismatch: '+r['path'])
    # An actual Git checkout is preferred; a verified file-only checkout is
    # allowed. Extra audit helper is allowed ONLY under its exact example path
    # and never participates in compilation of the IDEA application binary.
    if (checkout/'.git').exists():
        commit=subprocess.check_output(['git','-C',str(checkout),'rev-parse','HEAD'],text=True).strip();ck(commit==SOURCE,'not pinned source commit')
        tracked=subprocess.check_output(['git','-C',str(checkout),'ls-files','-z','Rust-Research']).decode().split('\0')
        ck({x for x in tracked if x}=={r['path'] for r in rows},'tracked source inventory mismatch')
    else:
        all_files={f.relative_to(checkout).as_posix() for f in (checkout/'Rust-Research').rglob('*') if f.is_file() and 'target' not in f.relative_to(checkout).parts}
        expected={r['path'] for r in rows}
        ck(all_files-{'Rust-Research/examples/public_snapshot_diff.rs'}==expected,'file-only source inventory mismatch')
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('source_checkout','idea_bin','audit_bin','v7g_manifest','restore_script','destination','receipts'):
        p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
    a=p.parse_args();scripts=pathlib.Path(__file__).resolve().parent;dest=a.destination.absolute();receipt=a.receipts.absolute()
    verify_source(a.source_checkout,scripts/'source-tree-receipt.json')
    ck(digest(a.v7g_manifest)==BASE_MANIFEST,'not published exact v7g manifest')
    m=json.loads(a.v7g_manifest.read_text());ck(m['archive']['sha256']==BASE_ARCHIVE and m['logical_main_graph']==BASE_LOGICAL,'not exact reviewed parent')
    ck(not dest.exists() and not receipt.exists(),'fresh destination/receipt directory required')
    receipt.mkdir(parents=True,exist_ok=False);base=receipt/'base-public-audit-copy'
    restore=lambda where:subprocess.run([sys.executable,str(a.restore_script),str(a.v7g_manifest),str(where)],check=True)
    t=time.monotonic();restore(dest);restore_wall=time.monotonic()-t;restore(base)
    b=a.idea_bin.absolute()
    def audit(db):
        v=json.loads(subprocess.run([str(b),str(db),'snapshot-audit'],check=True,capture_output=True,text=True,timeout=120).stdout)
        return {'records':v['records'],'sha256':v['logical_sha256']}
    ck(audit(base/'idea.grafeo')==BASE_LOGICAL and audit(dest/'idea.grafeo')==BASE_LOGICAL,'restored prior logical hash mismatch')
    demo=scripts/'controlled_quantifier_demo.py';ck(digest(demo)=='522e7eafc39b14958689c3cdc536abb1359fd41ca4c5602f1569a77d10f1670e','controlled demo script changed')
    subprocess.run([sys.executable,str(demo),str(b),str(dest/'idea.grafeo'),str(receipt/'acquisition-private.json')],check=True)
    ck(audit(dest/'idea.grafeo')==FINAL_LOGICAL,'derived graph digest mismatch')
    diff=receipt/'record-diff-private.json';subprocess.run([str(a.audit_bin.absolute()),str(base/'idea.grafeo'),str(dest/'idea.grafeo'),str(diff)],check=True)
    subprocess.run([sys.executable,str(scripts/'audit_public_inputs.py'),str(diff),str(receipt/'public-audit.json'),'--exposure',str(receipt/'exposure-delta-private.json')],check=True)
    shutil.copyfile(scripts/'NOTICE.md',dest/'NOTICE.md')
    result={'classification':'public v7g-only controlled A9h append','source_commit':SOURCE,'source_tree_sha256':TREE,'base_archive_sha256':BASE_ARCHIVE,'base_manifest_sha256':BASE_MANIFEST,'base_logical_main_graph':BASE_LOGICAL,'final_logical_main_graph':FINAL_LOGICAL,'generated_records':21,'idea_binary_sha256':digest(b),'auditor_binary_sha256':digest(a.audit_bin),'restore_wall_seconds':round(restore_wall,3),'public_input_audit_sha256':digest(receipt/'public-audit.json'),'world_commitment':False,'new_independent_evaluation':False}
    with (receipt/'build-receipt.json').open('x') as out:out.write(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
if __name__=='__main__':main()
