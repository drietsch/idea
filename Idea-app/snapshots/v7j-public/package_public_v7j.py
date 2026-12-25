#!/usr/bin/env python3
"""Pack previously reviewed public v7h plus controlled A9j/A9l authored additions."""
import argparse,pathlib,json,hashlib,zipfile,stat,shutil
SOURCE='fa2929b607c3284bd076beb9cb012167861fb60c'
TREE='f0cd814fbb229e1f34d841deb02d2cd894186c3849aba44af62808543097d04e'
GIT_TREE='0eeefbcf2deeefdb8d33f465b18859f1881635b3'
BIN='6235b4e68619bab3d6092abecf0f8336e717f638b8ae85580a008bd537721a26'
BASE_ARCHIVE='cb0c988b71fa123edcd087fa60f9620e7e544df9e0df6fe11599964d5c5614d0'
BASE_MANIFEST='ffbb7ef0bcde0de7f8d5f8f0fd32f7373820828b46c9ec27186fcce2e6ba9bf4'
BASE_LOGICAL={'records':2293,'sha256':'1aefcc740211fd7489ae0f8279f6055a538ef0234465ef5efe91fcd9dbba8181'}
FINAL_LOGICAL={'records':2329,'sha256':'1013bd8ec722546843120e1d95489d1fe96545a25abc220fb34a9df892276135'}
KINDS={'IdeaProceduralAcquisitionInquiry':2,'IdeaProceduralAcquisitionObservation':29,'IdeaProceduralAcquisitionPolicy':2,'IdeaReusableProcedureDefinition':3}
def digest(p):
 h=hashlib.sha256()
 with pathlib.Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def spec(p,name):return {'path':name,'bytes':p.stat().st_size,'sha256':digest(p)}
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ('seed','base_manifest','binary','out'):p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
 a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 assert digest(a.base_manifest)==BASE_MANIFEST and digest(a.binary)==BIN
 base=json.loads(a.base_manifest.read_text());assert base['archive']['sha256']==BASE_ARCHIVE and base['logical_main_graph']==BASE_LOGICAL
 names=sorted(x['path'] for x in base['files']);files=[]
 actual={x.relative_to(a.seed).as_posix():x for x in a.seed.rglob('*') if x.is_file()}
 assert set(actual)-{'idea.grafeo.idea.lock'}==set(names)
 for name in names:
  f=a.seed/name;assert f.is_file() and not f.is_symlink();files.append(spec(f,name))
 old={x['path']:x for x in base['files']};new={x['path']:x for x in files}
 for name,v in old.items():
  if name not in ('idea.grafeo','NOTICE.md'):assert v==new[name],name
 assert len(files)==19 and new['idea.grafeo']!=old['idea.grafeo'] and new['NOTICE.md']!=old['NOTICE.md']
 fn='idea-graph-v7j-public.zip';archive=a.out/fn
 with zipfile.ZipFile(archive,'x',compression=zipfile.ZIP_DEFLATED,compresslevel=9,allowZip64=True) as z:
  for name in names:
   info=zipfile.ZipInfo(name,date_time=(2026,12,25,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=(stat.S_IFREG|0o644)<<16;info.create_system=3
   with (a.seed/name).open('rb') as src,z.open(info,'w',force_zip64=True) as out:shutil.copyfileobj(src,out)
 parts=[]
 with archive.open('rb') as f:
  i=0
  while True:
   b=f.read(8*1024*1024)
   if not b:break
   part=a.out/f'{fn}.part{i:02d}'
   with part.open('xb') as out:out.write(b)
   parts.append({'file':part.name,'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()});i+=1
 inv=dict(base['inventory']);inv.update({'controlled_procedural_inquiries':2,'controlled_procedural_observations':29,'controlled_procedural_active_policies':2,'controlled_procedural_finite_behavior_classes':17496,'controlled_procedural_verified_worlds':340,'controlled_procedure_library_definitions':3,'controlled_procedure_library_promoted':1,'controlled_procedure_library_wrappers':2})
 dist=dict(base['distribution']);dist.update({'private_v7i_graph_copied':False,'private_v7j_graph_copied':False,'authored_controlled_procedural_measurements_only':True,'human_procedural_semantics_acquired':False,'raw_english_procedural_mapping_acquired':False,'controlled_typed_procedural_library_only':True,'search_benefit_claimed':False,'new_independent_evaluation':False})
 build={'cargo_locked':True,'source_commit':SOURCE,'binary_sha256':BIN,'note':'Exact A9l final candidate root build and source-tree receipt; binary copied byte-identically for public archive generation. Public diff auditor separately built; CI recompiles exact source.'}
 manifest={'schema':'idea-public-grafeo-snapshot-v1','name':'v7j-public','base_source_commit':SOURCE,'source_tree_sha256':TREE,'source_file_count':87,'source_git_tree':GIT_TREE,'intended_release_tag':'graph-v7j-public','parent_public_snapshot':{'name':'v7h-public','release_commit':'3dc174725baec7e8346fc8e78552b611ad1db410','archive_sha256':BASE_ARCHIVE,'manifest_sha256':BASE_MANIFEST,'logical_main_graph':BASE_LOGICAL},'grafeo_version':'0.6.4','rust_toolchain_tested':'1.101.0','build_verification':build,'candidate_generation_binary_sha256':BIN,'archive':{'file':fn,'bytes':archive.stat().st_size,'sha256':digest(archive),'parts':parts},'files':files,'uncompressed_bytes':sum(x['bytes'] for x in files),'logical_main_graph':FINAL_LOGICAL,'inventory':inv,'distribution':dist,'added_record_kinds':KINDS,'prior_committed_record_payloads_exactly_unchanged':2293,'prior_committed_raw_payload_bytes_exactly_unchanged':2293,'unchanged_companion_files':17,'cold_verified':False}
 with (a.out/'manifest.json').open('x') as out:out.write(json.dumps(manifest,ensure_ascii=False,indent=2)+'\n')
 print(json.dumps(manifest['archive'],indent=2))
if __name__=='__main__':main()
