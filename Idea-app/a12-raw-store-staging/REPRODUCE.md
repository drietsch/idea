# Reproduce A12.4 on a fresh synthetic graph

Run in the repository root, not against a live knowledge graph. This authored gate does not need WordNet, VerbNet, FOLIO, FraCaS or any external text. Build the native Rust program using the checked-in lockfile; the recorded run used rustc/cargo 1.101.0, `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 cargo build --locked --offline --bin idea` from `Rust-Research`. Populate the Cargo cache first through the normal locked dependency workflow if needed. Exact binary checksums are environment-specific; a new build is a new candidate and must be frozen before executing the test.

Download the immutable reviewed [synthetic seed ZIP](https://raw.githubusercontent.com/drietsch/idea/52b8b73d25a6f714c34e4ac9d8799b54026fe3e4/Idea-app/snapshots/fresh-synthetic-runtime-v1/idea-fresh-synthetic-runtime-seed.zip). Check archive SHA-256 `53b281521dafea9aa4bedc3def584930466d7139a3bad5767e1670be8e1f9fdf` and the extracted graph SHA-256 `fa77862e59b5051ca850d7a75c29ce466f81cf9bd885928c9035e0265358a5f3` (1,343 records). Use a new empty run directory. The checked-in test-only authored role fixture `Rust-Research/src/idea/AUTHORED-EVENT-BITS.txt` has SHA-256 `4d891dd0a1063a82dee745d9608ccdfb08871ae2c65c396cbf582166a7dc1769`.

The original driver is preserved, including the audit-layout mistake in its *final* external-staleness suffix. Reproduce the main and independently freeze the layout-only correction as follows. In these examples `work` is a new sibling directory for outputs, `seed` is the extracted seed path (untouched), and `binary` is the path to the freshly built native `idea` executable. Keep the two immutable frozen JSON objects and first log. Never replace a failed main run with a successful-looking summary.

```bash
# Shell variables: binary, seed, work. Use absolute paths.
python - "$binary" "$seed" "$work/main-freeze.json" <<'PY'
import sys, pathlib, hashlib, json
p=pathlib.Path; sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
binary,seed,out=map(p,sys.argv[1:]); stage=p('Idea-app/a12-raw-store-staging')
sys.path.insert(0,str(stage.resolve())); import actual_driver as d
assert not out.exists() and sha(seed)=='fa77862e59b5051ca850d7a75c29ce466f81cf9bd885928c9035e0265358a5f3'
fixture=d.ind.sha(d.start_payload()); extension=d.ind.sha(d.ext_payload())
assert fixture=='6694fe658fe8e3b72ca64e221f2f18e1bd4b7cd9c1ee6a4176ecd74eb5c8950f'
assert extension=='4aec7fed87483de0a64319d23a0aecda589ed2c4a08fe7bb1e29bf878c6ee801'
freeze={'schema':'idea-a12-raw-native-actual-freeze-v1','binary_sha256':sha(binary),'seed_sha256':sha(seed),'driver_sha256':sha(stage/'actual_driver.py'),'fixture_sha256':fixture,'extension_fixture_sha256':extension,'no_actual_output_before_freeze':True,'source_sha256':{str(f):sha(f) for f in [stage/'actual_driver.py',stage/'post_audit.py',stage/'typed_pins.py',p('Idea-app/a12-raw-core-staging/independent.py'),p('Idea-app/a12-raw-bridge-preflight/authored_oracle.py'),p('Rust-Research/Cargo.lock')]}}
out.write_text(json.dumps(freeze,indent=2,sort_keys=True)+'\n')
PY
python Idea-app/a12-raw-store-staging/actual_driver.py "$binary" "$seed" "$work/first" "$work/main-freeze.json" > "$work/first.log" 2>&1
```

The initial driver should stop specifically at the first read-only check of `stale-source`, because that directory mistakenly contains both the graph and its changing audit files. It must have completed the main stage and its corrected Book. **Stop on any other failure.** Inspect the first log and preserve the original layout failure. The following recipe asserts that the graph itself was unchanged and only the RPC log changed, freezes every input before starting the separately isolated suffix, then invokes the original independent combined auditor.

```bash
python - "$binary" "$seed" "$work" <<'PY'
import sys,pathlib,hashlib,json
p=pathlib.Path;sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
binary,seed,work=map(p,sys.argv[1:]); first=work/'first'; out=work/'suffix-freeze.json'
assert not out.exists() and not (first/'SUMMARY.json').exists()
checks=[json.loads(line) for line in (first/'stale-source/READ-ONLY-CHECKS.jsonl').read_text().splitlines()]
assert len(checks)==1 and checks[0]['sequence']==1 and not checks[0]['exact_no_write']
check=checks[0]; a,b=check['physical_before'],check['physical_after']; assert set(a)==set(b)=={'idea.grafeo','RPC-RECORDS.jsonl','READ-ONLY-CHECKS.jsonl'}
assert a['idea.grafeo']==b['idea.grafeo']==sha(first/'graph/idea.grafeo')==sha(first/'stale-source/idea.grafeo') and a['RPC-RECORDS.jsonl']!=b['RPC-RECORDS.jsonl']
names=['BOOK-base.json','BOOK-ready.json','BOOK-corrected.json','CENSUS-raw-initial.json','CENSUS-raw-extension.json','INITIAL-INDEPENDENT-AUDIT.json','EXTENSION-INDEPENDENT-AUDIT.json','READ-ONLY-CHECKS.jsonl','RPC-RECORDS.jsonl','graph/idea.grafeo','stale-source/READ-ONLY-CHECKS.jsonl','stale-source/RPC-RECORDS.jsonl','stale-source/idea.grafeo']
main=p('Idea-app/a12-raw-store-staging'); suffix=p('Idea-app/a12-raw-store-stale-layout-remediation')
freeze={'schema':'a12-raw-stale-layout-audit-only-prospective-freeze-v1','binary_sha256':sha(binary),'seed_sha256':sha(seed),'original_driver_sha256':sha(main/'actual_driver.py'),'original_post_audit_sha256':sha(main/'post_audit.py'),'suffix_driver_sha256':sha(suffix/'run.py'),'combined_audit_sha256':sha(suffix/'combined_audit.py'),'corrected_graph_sha256':a['idea.grafeo'],'corrected_generation_sha256':json.loads((first/'BOOK-corrected.json').read_text())['logical_sha256'],'first_actual_files':{n:sha(first/n) for n in names},'first_actual_log_sha256':sha(work/'first.log'),'first_failed_stale_layout':check,'original_native_freeze_sha256':sha(work/'main-freeze.json'),'original_failure_retained':True,'main_heldout_rerun':False,'candidate_or_teacher_change':False,'no_suffix_actual_before_freeze':True}
out.write_text(json.dumps(freeze,indent=2,sort_keys=True)+'\n')
PY
python Idea-app/a12-raw-store-stale-layout-remediation/run.py "$binary" "$work/first" "$work/suffix" "$work/suffix-freeze.json"
python Idea-app/a12-raw-store-stale-layout-remediation/combined_audit.py "$work/first" "$work/suffix" "$work/combined" "$work/suffix-freeze.json" "$seed"
```

The final independent audit must return `whole_gate: true`, including all 120 initial and 60 extension queries, all 180 cold repeats, complete Book and proof-cell inventory closure, and all adverse controls. No score should be calculated from an incomplete run. The two audit scripts only combine the main logs and the explicitly isolated suffix; they do not rerun or tune the heldouts. Compare the seed hash before and after the entire run. This recipe describes source-only local reproduction, not publication of a private native binary, raw logs or graph writes.
