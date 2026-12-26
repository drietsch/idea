#!/usr/bin/env python3
"""Prospective independent source/generation/tamper gate on isolated fixture only."""
import argparse,hashlib,json,pathlib,shutil,subprocess
P=pathlib.Path
H=lambda b:hashlib.sha256(b).hexdigest()
ARTIFACT='8e5a3d4d90ee3d33d5a2f46e130d5eda71017a7f049ef828c5927bf91780fd25'
LICENSE='57e8fc849e5b9e787768a81ecbfc92ed2906e1e1500f42900cd596a78d501c09'
AUDIT='791df8356b88bf51f0ea798022f9cc4508bc378cc04914bf33bfbe26ffde695d'
KEY='source:verbnet-3.4-narrow-v7'
def req(v,m):
    if not v:raise RuntimeError(m)
def canon(v):return json.dumps(v,ensure_ascii=True,sort_keys=True,separators=(',',':')).encode()
def run(exe,db,*args):
    r=subprocess.run([str(exe),str(db),*map(str,args)],capture_output=True,check=True)
    return json.loads(r.stdout)
def rpc(exe,db,ns,v):
    r=subprocess.run([str(exe),str(db),'a12-'+ns+'-serve'],input=canon(v)+b'\n',capture_output=True,check=True)
    lines=r.stdout.splitlines();req(len(lines)==1,'exact RPC response count');return json.loads(lines[0])
def book(exe,db):
    b=run(exe,db,'question-book');rows={x['key']:x['record']for x in b['records']};req(len(rows)==b['record_count'],'Book census');return b,rows
def fingerprint(root):
    return {str(p.relative_to(root)):H(p.read_bytes())for p in root.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def failed(exe,db,*args):
    return subprocess.run([str(exe),str(db),*map(str,args)],capture_output=True).returncode!=0
def main():
    a=argparse.ArgumentParser()
    for k in ('exe','db','artifact','license','audit','tamper-root','out'):a.add_argument('--'+k,type=P,required=True)
    a.add_argument('--namespace',choices=['role','raw'],required=True);a.add_argument('--id',required=True);a.add_argument('--execute-frozen',action='store_true');a=a.parse_args()
    req(a.execute_frozen and not a.out.exists() and not a.tamper_root.exists(),'fresh isolated actual gate required')
    req(H(a.artifact.read_bytes())==ARTIFACT and H(a.license.read_bytes())==LICENSE and H(a.audit.read_bytes())==AUDIT,'source pins')
    # Run on a frozen isolated clone with an existing valid root from ONLY one
    # supported namespace. Role/raw roots may not be combined.
    b,rows=book(a.exe,a.db);req(KEY not in rows and 'a12-'+a.namespace+'-authored:'+a.id in rows,'fixture root absent/already registered')
    other='raw'if a.namespace=='role'else'role'
    req(not any(k.startswith('a12-'+other+'-authored:')for k in rows),'wrong mixed fixture')
    old=rpc(a.exe,a.db,a.namespace,{'op':'generation'});req(old['ok'],'old generation failed')
    before=old['result']['generation_sha256'];external_before=old['result']['external_generation_sha256']
    payload={'op':'status','generation_sha256':before,'id':a.id,'payload':None}
    req(rpc(a.exe,a.db,a.namespace,payload)['ok'],'fixture root must be current before registration')
    reg=run(a.exe,a.db,'verbnet-prior-register',a.artifact,a.license,a.audit);req(reg['inserted']==1,'single source root registration')
    b2,rows2=book(a.exe,a.db);req(set(rows2)-set(rows)=={KEY}and all(rows2[k]==v for k,v in rows.items())and len(rows2)==len(rows)+1,'prior Book changed beyond exact new root')
    r=rows2[KEY];req(r['kind']=='IdeaVerbNetLexicalPrior'and not r['links']and r['value']['world_commitment']is False,'prior record authority')
    comp=P(str(a.db)+'.verbnet-3.4-narrow-v7');notice=comp/'AUTHOR-LICENSE-NOTICE.txt';graph=comp/'prior.grafeo'
    req(notice.read_bytes()==a.license.read_bytes()and H(graph.read_bytes())==r['value']['physical_sha256'],'cold exact notice/graph pin')
    now=rpc(a.exe,a.db,a.namespace,{'op':'generation'});req(now['ok'],'new generation failed')
    after=now['result']['generation_sha256'];ext=now['result']['external_generation_sha256'];req(after!=before and ext!=external_before,'generation did not change')
    old_stale=rpc(a.exe,a.db,a.namespace,payload);req(not old_stale['ok'] and ('stale' in old_stale['error']),'old current-generation check did not refuse')
    new_stale=rpc(a.exe,a.db,a.namespace,{**payload,'generation_sha256':after})
    expected='authored role dependency generation stale'if a.namespace=='role'else'stale raw source generation'
    req(not new_stale['ok'] and new_stale['error']==expected,'new generation bypassed dependency staleness')
    req(book(a.exe,a.db)[1]==rows2,'stale read changed Book')
    baseline=fingerprint(a.db.parent)
    req(run(a.exe,a.db,'verbnet-prior-summary')['status']=='registered_source_attributed_unresolved_prior','cold summary')
    req(fingerprint(a.db.parent)==baseline,'read-only query wrote fixture')
    # Corruption tests only on fresh isolated cloned fixtures. Never touch original.
    a.tamper_root.mkdir(mode=0o700)
    for name in ('graph_byte','notice_byte','notice_missing','graph_missing'):
        dest=a.tamper_root/name;shutil.copytree(a.db.parent,dest)
        db=dest/a.db.name;cp=P(str(db)+'.verbnet-3.4-narrow-v7')
        p=cp/('prior.grafeo'if name.startswith('graph')else'AUTHOR-LICENSE-NOTICE.txt')
        if name.endswith('_missing'):p.unlink()
        else:
            raw=bytearray(p.read_bytes());req(bool(raw),'empty tamper input');raw[0]^=1;p.write_bytes(raw)
        corrupt=fingerprint(dest);req(failed(a.exe,db,'verbnet-prior-summary'),'corrupt companion accepted')
        req(fingerprint(dest)==corrupt,'refusal modified corrupt fixture')
    # Bad artifact/license/audit registration source refusal, independently cloned.
    for field in ('artifact','license','audit'):
        dest=a.tamper_root/('bad_'+field);shutil.copytree(a.db.parent,dest)
        db=dest/a.db.name;bad=a.tamper_root/('bad_'+field+'.input')
        src=getattr(a,field);raw=bytearray(src.read_bytes());raw[0]^=1;bad.write_bytes(raw)
        args=[a.artifact,a.license,a.audit];args[('artifact','license','audit').index(field)]=bad
        req(failed(a.exe,db,'verbnet-prior-register',*args),'bad registration source accepted')
        req(book(a.exe,db)[1]==rows2,'bad source changed existing Book')
    req(fingerprint(a.db.parent)==baseline,'tamper controls touched original fixture')
    result={'namespace':a.namespace,'one_additive_root':True,'prior_book_rows_unchanged':len(rows),'license_exact_bytes':True,'old_generation_refused':True,'new_dependency_generation_refused':True,'cold_companion_corruption_refused':4,'bad_source_pin_refused':3,'read_only_physical_unchanged':True,'prior_global_generation_not_rebased':True,'before_book_sha256':b['logical_sha256'],'after_book_sha256':b2['logical_sha256'],'world_commitment':False,'sense_resolved':False,'template_authority':False}
    with a.out.open('x')as f:json.dump(result,f,sort_keys=True)
if __name__=='__main__':main()
