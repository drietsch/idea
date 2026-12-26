#!/usr/bin/env python3
"""Read only exact published predecessor private star registration. Diagnostic, no runtime admission."""
import argparse,collections, pathlib,json,acquire as a
def main():
 p=argparse.ArgumentParser();p.add_argument('legacy',type=pathlib.Path);p.add_argument('output',type=pathlib.Path);x=p.parse_args()
 b=x.legacy.read_bytes();assert a.w.sha(b)=='63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21'
 entries=json.loads(b)['entries']; report={}; counts=collections.Counter()
 for fid,e in entries.items():
  classes=collections.defaultdict(dict)
  f={k:e[k] for k in ('body','contexts','incoming_contexts','outbound_contexts')}
  assert a.w.sha(a.w.canon(f))==fid
  for wid,z in e['witnesses'].items():
   assert a.w.sha(a.w.canon(z))==wid
   part=a.partition(f,z); classes[a.w.sha(a.w.canon(part))][wid]=z
  report[fid]={pid:{'witness_sha256':sorted(ws),'reusable':a.a.support(f,list(ws.values()))['reusable']} for pid,ws in classes.items()}
  counts['bodies']+=1;counts['witnesses']+=len(e['witnesses']);counts['partition_classes']+=len(classes);counts['split_bodies']+=len(classes)>1
  counts['reusable_partition_classes']+=sum(c['reusable'] for c in report[fid].values())
 x.output.mkdir(mode=0o700,parents=True,exist_ok=False)
 a.w.write_private(x.output/'PRIVATE-LEGACY-PARTITIONS.json',report)
 summary={'counts':dict(counts),'canonical_mapping_sha256':a.w.sha(a.w.canon(report)),'private_mapping_file_sha256':a.w.sha((x.output/'PRIVATE-LEGACY-PARTITIONS.json').read_bytes())}
 a.w.write_private(x.output/'AGGREGATE.json',summary);print(json.dumps(summary,sort_keys=True))
if __name__=='__main__':main()
