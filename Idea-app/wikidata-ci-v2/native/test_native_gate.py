"""Authored-only gate checks; no execute() or actual source."""
import native_gate as g,json,tempfile,os
from pathlib import Path
assert g.sha((g.ROOT/"NATIVE-SOURCE-MANIFEST.sha256").read_bytes())
g.source_manifest((g.ROOT/"NATIVE-SOURCE-MANIFEST.sha256").read_bytes())
def valid():
 x={k:"1"*64 for k in g.HASH_FIELDS};x.update(schema="idea-wikidata-v2-native-custody-freeze-v1",asset=g.A,caps=g.N,authorization="separate_parent_authorized_exact_private_acquisition_v2",custody_directory_only=True,predownload_free_bytes=5200000000,python_version="invented",rustc_version="rustc 1.101.0 (4fe83d837 2026-12-22)")
 for k in ("source_sha256","notice_sha256","asset_pin_sha256"):x[k]=g.C[k]
 return json.loads(g.canon(x))
def try_freeze(v):
 b=g.canon(v);return g.freeze(b,g.sha(b))
def refusal(f):
 try:f()
 except g.Refused:return
 raise AssertionError("not refused")
raw=(g.ROOT/"FREEZE-TEMPLATE.json").read_bytes();refusal(lambda:g.freeze(raw,g.sha(raw)))
f=valid();assert try_freeze(f)==f
for k,x in [("authorization","NOT_AUTHORIZED_TEMPLATE"),("source_sha256","0"*64),("notice_sha256","0"*64),("oracle_sha256","UNSET"),("predownload_free_bytes",True),("scope_sha256",True)]:
 v=valid();v[k]=x;refusal(lambda:try_freeze(v))
v=valid();v["caps"]["native_nonprojection_bytes"]+=1;refusal(lambda:try_freeze(v))
v=valid();v["asset"]["bytes"]=1;refusal(lambda:try_freeze(v))
p={"schema":"idea-wikidata-v2-preacquisition-scope-v1","authorization":"separate_parent_authorized_v2_exact_private_scope","source_asset":g.A,"caps":g.C["shared_caps"],"recovery_policy":g.C["recovery_policy"],"memory_bytes":536870912,"campaign_started_utc_epoch":1,"custody_directory_only":True,"sqlite_version":"invented"}
for k in ("source_sha256","notice_sha256","asset_pin_sha256","exposure_sha256","native_binary_sha256","native_source_sha256","oracle_sha256","controller_sha256","launcher_sha256","hold_diagnostic_sha256","python_sha256","python_version","predownload_free_bytes"):p[k]=f[k]
assert g.pre_scope(g.canon(p),f)==p
p["oracle_sha256"]="0"*64;refusal(lambda:g.pre_scope(g.canon(p),f))
with tempfile.TemporaryDirectory() as d:
 d=Path(d).resolve();d.chmod(0o700);x=d/"invented";x.write_bytes(b"fixture");x.chmod(0o600);assert g.small(x)==b"fixture";assert g.hashes(x,True)[0]==g.sha(b"fixture")
 link=d/"link";link.symlink_to(x);refusal(lambda:g.small(link));refusal(lambda:g.tree(d));link.unlink();os.link(x,link);refusal(lambda:g.small(x));link.unlink();x.chmod(0o644);refusal(lambda:g.small(x))
print("authored wrapper gate checks PASS (template, invalid pins/caps/source, shared provenance, manifest, mode/symlink/hardlink)")
