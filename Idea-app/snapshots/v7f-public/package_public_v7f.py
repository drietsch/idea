#!/usr/bin/env python3
"""Package the reviewed fresh public v7f seed; never opens private databases.
Only exact allowlisted files, deterministic ZIP members, 8 MiB transport parts.
The manifest remains cold_verified=false until independent restore checks pass.
"""
import argparse,hashlib,json,pathlib,shutil,stat,zipfile
CHUNK=8*1024*1024
META_PATH='idea.grafeo.propbank-frames-v3.1/metadata.grafeo'
META_LIC='idea.grafeo.propbank-frames-v3.1/PB-FRAMES-LICENSE.txt'
def digest(p):
 h=hashlib.sha256()
 with pathlib.Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def spec(p,name):return {'path':name,'bytes':p.stat().st_size,'sha256':digest(p)}
def output(p,v):p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def main():
 p=argparse.ArgumentParser(description=__doc__)
 for name in ['seed','base_manifest','receipts','source_checkout','out']:
  p.add_argument('--'+name.replace('_','-'),required=True,type=pathlib.Path)
 p.add_argument('--build-wall-seconds',type=float,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 base=json.loads(a.base_manifest.read_text());r=json.loads((a.receipts/'build-receipt.json').read_text());m=json.loads((a.receipts/'metadata-register.json').read_text())['metadata']
 # Exact base file allowlist plus two independently verified metadata files.
 names=sorted({x['path'] for x in base['files']}|{META_PATH,META_LIC});files=[]
 for name in names:
  f=a.seed/name
  if not f.is_file() or f.is_symlink():raise ValueError('missing or unsafe graph member: '+name)
  files.append(spec(f,name))
 old={x['path']:x for x in base['files']};new={x['path']:x for x in files}
 for name,s in old.items():
  if name not in ('idea.grafeo','NOTICE.md') and s!=new[name]:raise ValueError('unchanged base companion changed: '+name)
 if new[META_PATH]['sha256']!=m['physical_sha256'] or new[META_LIC]['sha256']!=m['license_sha256']:raise ValueError('metadata companion fingerprint mismatch')
 filename='idea-graph-v7f-public.zip';archive=a.out/filename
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
   part=a.out/f'{filename}.part{i:02d}'
   with part.open('xb') as out:out.write(b)
   parts.append({'file':part.name,'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()});i+=1
 tree=[];src=a.source_checkout/'Rust-Research'
 for f in sorted(x for x in src.rglob('*') if x.is_file()):tree.append({'path':f.relative_to(a.source_checkout).as_posix(),'bytes':f.stat().st_size,'sha256':digest(f)})
 tree_digest=hashlib.sha256(json.dumps(tree,sort_keys=True,separators=(',',':')).encode()).hexdigest()
 output(a.out/'source-tree-receipt.json',{'source_commit':r['source_commit'],'source_file_count':len(tree),'source_tree_sha256':tree_digest,'files':tree})
 inv=dict(base['inventory']);inv.update({'propbank_frames_metadata_artifact_sha256':m['prior']['artifact_sha256'],'propbank_frames_documents':7311,'propbank_frames_rolesets':10687,'propbank_frames_roles':27084,'propbank_frames_aliases':15575,'propbank_frames_explicit_role_links':13554,'propbank_frames_ambiguous_label_roles':870,'propbank_frames_incomplete_links':1,'controlled_scope_programs':1,'controlled_scope_observations':14,'authored_role_documents':1,'authored_role_document_candidate_events':4,'authored_role_document_mentions':5})
 distribution=dict(base['distribution']);distribution.update({'propbank_frames_metadata_companion':'separately attributed CC-BY-SA-4.0 adaptation, no examples retained','authored_public_role_demo':True,'fresh_controlled_scope_observations_only':True,'private_v7f_graph_copied':False,'raw_frame_xml_included':False,'private_exposure_ledgers_included':False})
 manifest={'schema':'idea-public-grafeo-snapshot-v1','name':'v7f-public','base_source_commit':r['source_commit'],'source_tree_sha256':tree_digest,'source_file_count':len(tree),'intended_release_tag':'graph-v7f-public','parent_public_snapshot':{'name':'v7d-public','release_commit':'fce1aa7211d3fe0b3d2504b7fe36a676fd404a4a','archive_sha256':base['archive']['sha256'],'logical_main_graph':base['logical_main_graph']},'grafeo_version':'0.6.4','rust_toolchain_tested':'1.101.0','build_verification':{'cargo_locked':True,'source_commit':r['source_commit'],'wall_seconds':a.build_wall_seconds,'binary_sha256':r['idea_binary_sha256'],'note':'isolated fresh target, registry cache already populated; restore and CLI checks measured separately'},'archive':{'file':filename,'bytes':archive.stat().st_size,'sha256':digest(archive),'parts':parts},'files':files,'uncompressed_bytes':sum(x['bytes'] for x in files),'logical_main_graph':r['logical_main_graph'],'inventory':inv,'distribution':distribution,'added_record_kinds':r['added_kinds'],'cold_verified':False}
 output(a.out/'manifest.json',manifest);print(json.dumps({'archive':manifest['archive'],'logical_main_graph':manifest['logical_main_graph'],'files':len(files),'source_tree_sha256':tree_digest},indent=2))
if __name__=='__main__':main()
