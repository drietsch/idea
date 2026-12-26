#!/usr/bin/env python3
"""Prospective independent complete actual CLI gate; run only on frozen private copy."""
import argparse,collections,hashlib,json,os,pathlib,subprocess
P=pathlib.Path
H=lambda b:hashlib.sha256(b if isinstance(b,bytes)else b.encode()).hexdigest()
ARTIFACT='8e5a3d4d90ee3d33d5a2f46e130d5eda71017a7f049ef828c5927bf91780fd25'
LICENSE='57e8fc849e5b9e787768a81ecbfc92ed2906e1e1500f42900cd596a78d501c09'
AUDIT='791df8356b88bf51f0ea798022f9cc4508bc378cc04914bf33bfbe26ffde695d'
def req(v,m):
    if not v:raise RuntimeError(m)
def canon(v):return json.dumps(v,ensure_ascii=True,sort_keys=True,separators=(',',':')).encode()
def manifest(path):
    # All actual files in isolated fixture parent except persistent cooperative lock.
    return {str(p.relative_to(path)):H(p.read_bytes())for p in path.rglob('*')if p.is_file()and not p.name.endswith('.idea.lock')}
def run(exe,db,*args):
    r=subprocess.run([str(exe),str(db),*map(str,args)],capture_output=True,check=True)
    return json.loads(r.stdout)
def expected(v):
    docs={x['source_path_sha256']:x for x in v['documents']};classes={x['class_id_sha256']:x for x in v['classes']}
    roles=collections.defaultdict(list);members=collections.defaultdict(list)
    for x in v['direct_roles']:roles[x['class_id_sha256']].append(x)
    for x in v['members']:members[x['lemma_casefold_sha256']].append(x)
    result={}
    for k,rows in members.items():
        good=[];held=[]
        for r in rows:
            if 'member_name'in r:good.append({'member':r,'class':classes[r['class_id_sha256']],'direct_class_local_role_labels':roles[r['class_id_sha256']],'source_document':docs[r['source_path_sha256']],'status':'source_attributed_unresolved_candidate','role_assignment':False,'sense_resolved':False,'world_commitment':False,'template_authority':False})
            else:held.append(r)
        result[k]={'status':'source_attributed_unresolved_candidates'if good else 'unresolved_held_or_unknown','match_count':len(rows),'complete':False,'sense_resolved':False,'world_commitment':False,'template_authority':False,'candidates':good,'held_shadow':held,'held_shadow_veto':bool(held),'source_artifact_sha256':ARTIFACT,'license_sha256':LICENSE}
    return result
def main():
    a=argparse.ArgumentParser()
    for k in ('exe','db','artifact','license','audit','out'):a.add_argument('--'+k,type=P,required=True)
    a.add_argument('--execute-frozen',action='store_true');a=a.parse_args()
    req(a.execute_frozen and not a.out.exists(),'frozen isolated actual gate required')
    req(H(a.artifact.read_bytes())==ARTIFACT and H(a.license.read_bytes())==LICENSE and H(a.audit.read_bytes())==AUDIT,'source pin drift')
    # DB already exists in isolated copied fixture. Before registration root must
    # run and archive incumbent role/raw regression, exact Book and physical hashes.
    before=manifest(a.db.parent);reg=run(a.exe,a.db,'verbnet-prior-register',a.artifact,a.license,a.audit)
    req(reg['inserted']==1 and reg['verified'] is True,'expected single additive source root')
    post=manifest(a.db.parent)
    re=run(a.exe,a.db,'verbnet-prior-register',a.artifact,a.license,a.audit)
    req(re['inserted']==0,'idempotence')
    # Writable open/close of main db may alter physical bytes; establish new baseline.
    pinned=manifest(a.db.parent);v=json.loads(a.artifact.read_bytes());ex=expected(v)
    audit=run(a.exe,a.db,'verbnet-prior-audit')
    req(audit['lookup_count']==4580 and audit['lookup_receipt_hashes']=={k:H(canon(x))for k,x in ex.items()},'complete independent lookup digest mismatch')
    cats={}
    for k,r in ex.items():
        cat='mixed'if r['candidates']and r['held_shadow']else 'visible'if r['candidates']else 'held'
        cats.setdefault(cat,k)
    for k in cats.values():
        actual=run(a.exe,a.db,'verbnet-prior-lookup-hash',k);req(actual==ex[k],'cold hash query mismatch')
        if actual['candidates']:
            lemma=actual['candidates'][0]['member']['member_name']
            req(run(a.exe,a.db,'verbnet-prior-lookup',lemma)==actual,'ASCII lexical query mismatch')
    unknown=run(a.exe,a.db,'verbnet-prior-lookup-hash','0'*64)
    req(unknown['match_count']==0 and not unknown['complete'] and not unknown['sense_resolved'],'unknown authority')
    req(manifest(a.db.parent)==pinned,'read-only graph files changed')
    # Exact same receipt and tampering can be tested using private temporary files
    # outside fixture parent. No source values printed in test result.
    k=cats['mixed'];receipt=a.out.with_suffix('.private-receipt.json')
    req(not receipt.exists(),'fresh receipt')
    with receipt.open('xb')as f:f.write(canon(ex[k]))
    req(run(a.exe,a.db,'verbnet-prior-verify',k,receipt)['verified']is True,'receipt verify')
    receipt.unlink()
    with receipt.open('xb')as f:f.write(canon({**ex[k],'sense_resolved':True}))
    r=subprocess.run([str(a.exe),str(a.db),'verbnet-prior-verify',k,str(receipt)],capture_output=True)
    req(r.returncode!=0,'forged receipt accepted');receipt.unlink()
    req(manifest(a.db.parent)==pinned,'verify changed graph')
    with a.out.open('x')as f:json.dump({'registered_single_root':True,'idempotent':True,'all_lookup_hashes':4580,'cold_controls':len(cats)+1,'physical_no_write':True,'forged_receipt_rejected':True,'before_manifest_sha256':H(canon(before)),'after_registration_manifest_sha256':H(canon(post)),'query_baseline_manifest_sha256':H(canon(pinned)),'world_commitment':False,'sense_resolved':False,'template_authority':False},f,sort_keys=True)
if __name__=='__main__':main()
