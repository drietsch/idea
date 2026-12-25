#!/usr/bin/env python3
"""Package the reviewed fresh v7g public seed; no private DB input.
Exact v7f file allowlist; unchanged companions; deterministic ZIP; 8 MiB parts.
"""
import argparse,hashlib,json,pathlib,shutil,stat,subprocess,zipfile
CHUNK=8*1024*1024
SOURCE='2be20193208b1086de65453f4ec3bdf6f365dd6a'
SOURCE_TREE='8a6f502ee9d739eedf7acf32c2717556cc1f0b039ba94f89b8195bde46583753'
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
 base=json.loads(a.base_manifest.read_text());r=json.loads((a.receipts/'build-receipt.json').read_text());context=json.loads((a.receipts/'controlled-context.json').read_text())
 assert r['source_commit']==SOURCE and r['base_archive_sha256']==base['archive']['sha256']
 names=sorted(x['path'] for x in base['files']);files=[]
 for name in names:
  f=a.seed/name
  if not f.is_file() or f.is_symlink():raise ValueError('missing or unsafe graph member: '+name)
  files.append(spec(f,name))
 old={x['path']:x for x in base['files']};new={x['path']:x for x in files}
 for name,s in old.items():
  if name not in ('idea.grafeo','NOTICE.md') and s!=new[name]:raise ValueError('unchanged base companion changed: '+name)
 filename='idea-graph-v7g-public.zip';archive=a.out/filename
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
 tree=[]
 assert subprocess.check_output(['git','-C',str(a.source_checkout),'rev-parse','HEAD'],text=True).strip()==SOURCE
 paths=sorted((x for x in subprocess.check_output(['git','-C',str(a.source_checkout),'ls-files','-z','Rust-Research']).decode().split('\x00') if x),key=pathlib.PurePosixPath)
 for name in paths:
  f=a.source_checkout/name;tree.append({'path':name,'bytes':f.stat().st_size,'sha256':digest(f)})
 tree_digest=hashlib.sha256(json.dumps(tree,sort_keys=True,separators=(',',':')).encode()).hexdigest()
 assert len(tree)==76 and tree_digest==SOURCE_TREE
 output(a.out/'source-tree-receipt.json',{'source_commit':SOURCE,'source_file_count':len(tree),'source_tree_sha256':tree_digest,'files':tree})
 inv=dict(base['inventory']);inv.update({'raw_operational_report_plan_bindings':r['scope_binding_count'],'authored_local_reference_attestations':r['reference_feedback_count'],'controlled_context_reference_programs':len(context['reference_programs']),'controlled_context_boundary_versions':2,'controlled_context_active_boundary':'public-v7g-boundary-v1','controlled_context_ledger_revision':r['context_ledger_revision'],'controlled_context_worlds':len(context['worlds'])})
 dist=dict(base['distribution']);dist.update({'private_v7g_graph_copied':False,'private_source_ledgers_included':False,'private_exposure_ledgers_included':False,'new_controlled_artifacts_only':True,'authored_local_reference_attestations_only':True,'new_independent_evaluation':False})
 manifest={'schema':'idea-public-grafeo-snapshot-v1','name':'v7g-public','base_source_commit':SOURCE,'source_tree_sha256':tree_digest,'source_file_count':len(tree),'intended_release_tag':'graph-v7g-public','parent_public_snapshot':{'name':'v7f-public','release_commit':'e83ee807d331da40b22d0ea61a28a4160a65ed45','archive_sha256':base['archive']['sha256'],'logical_main_graph':base['logical_main_graph']},'grafeo_version':'0.6.4','rust_toolchain_tested':'1.101.0','build_verification':{'cargo_locked':True,'source_commit':SOURCE,'wall_seconds':a.build_wall_seconds,'binary_sha256':r['idea_binary_sha256'],'note':'isolated fresh target, registry cache already populated; restore and CLI checks measured separately'},'archive':{'file':filename,'bytes':archive.stat().st_size,'sha256':digest(archive),'parts':parts},'files':files,'uncompressed_bytes':sum(x['bytes'] for x in files),'logical_main_graph':r['logical_main_graph'],'inventory':inv,'distribution':dist,'added_record_kinds':r['added_kinds'],'cold_verified':False}
 output(a.out/'manifest.json',manifest);print(json.dumps({'archive':manifest['archive'],'logical_main_graph':manifest['logical_main_graph'],'files':len(files),'source_tree_sha256':tree_digest},indent=2))
if __name__=='__main__':main()
