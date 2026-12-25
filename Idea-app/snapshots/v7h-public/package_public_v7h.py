#!/usr/bin/env python3
"""Package reviewed v7h public seed with immutable 8 MiB transport parts.

Only files on the published parent manifest allowlist; every licensed companion
must be byte-identical. Cold verification must run on independent restores
before setting cold_verified=true in the output manifest.
"""
import argparse,hashlib,json,pathlib,shutil,stat,zipfile
CHUNK=8*1024*1024
SOURCE='c4356b0f944c73846f1f2ecc20f47b937a708fc2'
TREE='4878aff6cf66fc2548fcb7e0220cb2224e6997a82b738de82fdfc9ba67966a3c'
BASE_MANIFEST='ab63297d47e82b0f090db95ff06ad210770e6d6d8a7cd49978d4f92c0d925230'
BASE_ARCHIVE='69b0501da6501fa38bcd7d6fdf4b885fd55a19f4abad95a2f0c7b5f40d4bcd46'
BASE_LOGICAL={'records':2272,'sha256':'900fecc422743dc89234e9f4bf0519fcfb99589229beb921de8ef6388fad70c0'}
FINAL_LOGICAL={'records':2293,'sha256':'1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'}
KINDS={'IdeaQuantifierProgramInquiry':4,'IdeaQuantifierProgramObservation':13,'IdeaQuantifierProgramPolicy':4}
def digest(p):
    h=hashlib.sha256()
    with pathlib.Path(p).open('rb') as f:
        for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
    return h.hexdigest()
def output(p,v):
    with p.open('x') as out:out.write(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def spec(p,name):return {'path':name,'bytes':p.stat().st_size,'sha256':digest(p)}
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('seed','base_manifest','public_audit','build_verification','generation_receipt','source_tree_receipt','out'):
        p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
    a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    assert digest(a.base_manifest)==BASE_MANIFEST
    base=json.loads(a.base_manifest.read_text());assert base['archive']['sha256']==BASE_ARCHIVE and base['logical_main_graph']==BASE_LOGICAL
    audit=json.loads(a.public_audit.read_text());assert audit['base_prior_records_unchanged']==2272 and audit['base_prior_raw_payload_bytes_equal'] is True and audit['new_record_count']==21 and audit['new_kinds']==KINDS and audit['new_unreviewed_risk_matches']==0 and audit['exact_committed_physical_and_provenance_checks'] is True and audit['raw_corpora_or_private_graph_input'] is False
    assert {k:audit['public_logical_main_graph'][x] for k,x in [('records','records'),('sha256','logical_sha256')]}==FINAL_LOGICAL
    build=json.loads(a.build_verification.read_text());assert build['cargo_locked'] is True and build['source_commit']==SOURCE
    gen=json.loads(a.generation_receipt.read_text());assert gen['source_commit']==SOURCE and gen['source_tree_sha256']==TREE and gen['base_archive_sha256']==BASE_ARCHIVE and gen['final_logical_main_graph']==FINAL_LOGICAL and gen['generated_records']==21 and gen['public_input_audit_sha256']==digest(a.public_audit)
    sr=json.loads(a.source_tree_receipt.read_text());assert sr['source_commit']==SOURCE and sr['source_tree_sha256']==TREE and sr['source_file_count']==83
    names=sorted(x['path'] for x in base['files']);files=[]
    actual={x.relative_to(a.seed).as_posix():x for x in a.seed.rglob('*') if x.is_file()}
    assert set(actual)-{'idea.grafeo.idea.lock'}==set(names)
    for name in names:
        f=a.seed/name
        if not f.is_file() or f.is_symlink():raise ValueError('missing or unsafe graph member: '+name)
        files.append(spec(f,name))
    old={x['path']:x for x in base['files']};new={x['path']:x for x in files}
    for name,s in old.items():
        if name not in ('idea.grafeo','NOTICE.md') and s!=new[name]:raise ValueError('unchanged base companion changed: '+name)
    assert len(files)==19 and new['idea.grafeo']!=old['idea.grafeo'] and new['NOTICE.md']!=old['NOTICE.md']
    fn='idea-graph-v7h-public.zip';archive=a.out/fn
    with zipfile.ZipFile(archive,'x',compression=zipfile.ZIP_DEFLATED,compresslevel=9,allowZip64=True) as z:
        for name in names:
            info=zipfile.ZipInfo(name,date_time=(2026,12,25,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=(stat.S_IFREG|0o644)<<16;info.create_system=3
            with (a.seed/name).open('rb') as src,z.open(info,'w',force_zip64=True) as out:shutil.copyfileobj(src,out)
    parts=[]
    with archive.open('rb') as f:
        i=0
        while True:
            b=f.read(CHUNK)
            if not b:break
            part=a.out/f'{fn}.part{i:02d}'
            with part.open('xb') as out:out.write(b)
            parts.append({'file':part.name,'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()});i+=1
    inv=dict(base['inventory']);inv.update({'controlled_quantifier_inquiries':4,'controlled_quantifier_observations':13,'controlled_quantifier_active_programs':4,'controlled_quantifier_declared_candidate_families':6,'controlled_quantifier_experiment_pool_worlds':84})
    dist=dict(base['distribution']);dist.update({'private_v7h_graph_copied':False,'new_controlled_artifacts_only':True,'authored_controlled_quantifier_measurements_only':True,'raw_english_quantifier_mapping_acquired':False,'human_quantifier_semantics_acquired':False,'a9i_window_smoke_text_persisted':False,'new_independent_evaluation':False})
    manifest={'schema':'idea-public-grafeo-snapshot-v1','name':'v7h-public','base_source_commit':SOURCE,'source_tree_sha256':TREE,'source_file_count':83,'intended_release_tag':'graph-v7h-public','parent_public_snapshot':{'name':'v7g-public','release_commit':'a73027f2ac2ff8a2e260d96da829d150ee0071cf','archive_sha256':BASE_ARCHIVE,'manifest_sha256':BASE_MANIFEST,'logical_main_graph':BASE_LOGICAL},'grafeo_version':'0.6.4','rust_toolchain_tested':'1.101.0','build_verification':build,'candidate_generation_binary_sha256':gen['idea_binary_sha256'],'archive':{'file':fn,'bytes':archive.stat().st_size,'sha256':digest(archive),'parts':parts},'files':files,'uncompressed_bytes':sum(x['bytes'] for x in files),'logical_main_graph':FINAL_LOGICAL,'inventory':inv,'distribution':dist,'added_record_kinds':KINDS,'prior_committed_record_payloads_exactly_unchanged':2272,'prior_committed_raw_payload_bytes_exactly_unchanged':2272,'unchanged_companion_files':17,'public_input_audit_sha256':digest(a.public_audit),'cold_verified':False}
    output(a.out/'manifest.json',manifest);print(json.dumps({'archive':manifest['archive'],'logical_main_graph':FINAL_LOGICAL,'files':len(files),'source_tree_sha256':TREE},indent=2))
if __name__=='__main__':main()
