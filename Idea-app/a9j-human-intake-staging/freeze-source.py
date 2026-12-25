"""Seal source-only mode before any row interpretation."""
import json,zipfile,datetime
from intake import *
root=HERE.parent.parent
ledger=root/'Rust-English-IDEA-A9l-development-exposure-ledger.json.gz'
require(ledger.is_file(),'expected latest prior ledger missing')
require(SOURCE.stat().st_size==SOURCE_BYTES and digest(SOURCE)==SOURCE_SHA,'historical train opaque byte hash mismatch')
require(digest(LICENSE)==LICENSE_SHA and digest(SOURCE_META)==SOURCE_META_SHA and digest(MODULE)==MODULE_SHA,'exact grammar/source pin mismatch')
graph=root/'Idea-app/v7j/idea.grafeo';expected_graph='bbf8ec9c3376b04219cf717498fb502f69c347ff2069ad7e9449f5ba449ebe1c'
require(digest(graph)==expected_graph,'expected development lineage main bytes mismatch')
record={'mode':MODE,'freeze_utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'source_path':'Phase40-preflight/train.json','source_sha256':SOURCE_SHA,'source_bytes':SOURCE_BYTES,'source_rows_expected':EXPECTED_N,
        'source_blob':'f61bcfa8c0b0094e9f219cb0994e46775cfba7b5','license_sha256':digest(LICENSE),'source_meta_sha256':digest(SOURCE_META),'fallback_protocol_sha256':digest(FALLBACK),
        'module_sha256':digest(MODULE),'intake_sha256':digest(HERE/'intake.py'),'test_sha256':digest(HERE/'test_authored_intake.py'),'protocol_sha256':digest(HERE/'PROTOCOL.md'),
        'authored_exposure_sha256':digest(HERE/'DEV-EXPOSURE.json'),'freeze_script_sha256':digest(__file__),'prior_ledger_file':ledger.name,'prior_ledger_sha256':digest(ledger),
        'expected_graph_main_sha256':expected_graph,'expected_graph_logical_sha256':'e2d14c132d9387cd654df248b52a5756d6c3dc63e61a991b87dcb9e9787903cc','expected_graph_records':5696,
        'candidate_execution_separate_freeze_required':True,'label_values_inspected':False,'train_body_interpreted':False,'scope':'explicit user-authorized prior exposed NLVR train only; no dev/test, labels sealed, no feedback'}
json_write(HERE/'FREEZE-RECORD.json',record)
zpath=root/'IDEA-A9J-NLVR-TRAIN-intake-source-only-freeze.zip'
with zipfile.ZipFile(zpath,'x',zipfile.ZIP_DEFLATED,compresslevel=3)as z:
 for name in ('FREEZE-RECORD.json','intake.py','test_authored_intake.py','PROTOCOL.md','DEV-EXPOSURE.json','freeze-source.py'):z.write(HERE/name,name)
 for path,name in [(MODULE,'a9_structured_scene.rs'),(LICENSE,'LICENSE-source.md'),(SOURCE_META,'SOURCE.md'),(FALLBACK,'A9J-EXPOSED-TRAIN-FALLBACK-PROTOCOL.md')]:z.write(path,name)
with zipfile.ZipFile(zpath)as z:
 require(z.testzip() is None,'invalid source-only freeze archive')
 require(h(z.read('FREEZE-RECORD.json'))==digest(HERE/'FREEZE-RECORD.json'),'freeze record archive mismatch')
print(json.dumps({'archive':str(zpath),'bytes':zpath.stat().st_size,'sha256':digest(zpath),'freeze_record_sha256':digest(HERE/'FREEZE-RECORD.json'),'intake_sha256':record['intake_sha256'],'protocol_sha256':record['protocol_sha256'],'test_sha256':record['test_sha256'],'prior_ledger_sha256':record['prior_ledger_sha256']},indent=2))
