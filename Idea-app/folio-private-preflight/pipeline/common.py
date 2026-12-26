"""Private source-only diagnostic mechanics. No raw-data access at import."""
import gzip,hashlib,json,os,re,stat,unicodedata
from pathlib import Path
BASE=Path(__file__).resolve().parents[1]
ROOT=BASE.parents[1]
RAW_BLOB="06244bd10b37eac73cba7aca6c336e96011ace58"
RAW_BYTES=173456
LABELS={"true":"entailed","false":"refuted","unknown":"underdetermined"}
ANSWER={"conditional_entailed":"entailed","conditional_refuted":"refuted","conditional_underdetermined":"underdetermined","conditional_inconsistent_premises":"inconsistent_premises"}
def require(ok,reason):
    if not ok:raise ValueError(reason)
def sha(p):
    with Path(p).open("rb")as f:return hashlib.file_digest(f,"sha256").hexdigest()
def canon(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode()
def digest(v):return hashlib.sha256(canon(v)).hexdigest()
def hash_text(v):return hashlib.sha256(v.encode()).hexdigest()
def strict_json(s):
    def pairs(xs):
        d={}
        for k,v in xs:
            require(k not in d,"duplicate_json_key");d[k]=v
        return d
    def invalid(_):raise ValueError("nonfinite_json_number")
    return json.loads(s,object_pairs_hook=pairs,parse_constant=invalid)
def read(p):return strict_json(Path(p).read_bytes())
def put(p,v):
    p=Path(p);fd=os.open(p,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    with os.fdopen(fd,"wb")as f:f.write(canon(v))
def private_dir(p):
    p=Path(p);p.mkdir(mode=0o700,parents=False,exist_ok=False)
def file_manifest(path):
    path=Path(path);out={}
    for p in path.rglob("*"):
        require(not p.is_symlink(),"symlink_in_graph")
        if p.is_file()and p.name!="idea.grafeo.idea.lock":
            out[p.relative_to(path).as_posix()]=[sha(p),stat.S_IMODE(p.stat().st_mode)]
    return out
def actual_source():
    paths=[BASE/x for x in ("PROSPECTIVE-PLAN.md","SOURCE-ONLY-PIN.json","monadic_oracle.py")]
    paths+=sorted((BASE/"pipeline").glob("*.py"))+sorted((BASE/"pipeline").glob("*.md"))
    return {p.relative_to(ROOT).as_posix():sha(p)for p in paths}
def verify_candidate(pin,binary,graph):
    require(sha(binary)==pin["candidate_binary_sha256"],"candidate_binary_changed")
    require(file_manifest(graph)==pin["graph_nonlock_physical"],"candidate_graph_changed")
    require(all(sha(ROOT/p)==v for p,v in pin["candidate_source_manifest"].items()),"candidate_source_changed")
def check_blob(path):
    b=Path(path).read_bytes()
    require(len(b)==RAW_BYTES,"validation_blob_size_mismatch")
    h=hashlib.sha1(b"blob "+str(len(b)).encode()+b"\x00"+b).hexdigest()
    require(h==RAW_BLOB,"validation_git_blob_mismatch")
    return b
def fingerprints(s):
    forms={s}
    for base in (s,unicodedata.normalize("NFC",s),unicodedata.normalize("NFKC",s)):
        c=base.casefold()
        for v in (c,unicodedata.normalize("NFC",c),unicodedata.normalize("NFKC",c)):
            forms.update((v," ".join(v.split()),"".join(v.split()),"".join(x for x in v if x.isalnum())))
    return {hash_text(t)for t in forms if t}
def normalized(s):return "".join(c for c in unicodedata.normalize("NFKC",s).casefold()if c.isalnum())
def phrase_fingerprints(s):
    spans=list(re.finditer(r"\S+",s));out=set()
    for i in range(len(spans)):
        for j in range(i+3,min(len(spans),i+24)):
            phrase=s[spans[i].start():spans[j].end()]
            if len(normalized(phrase))>=24:out.update(fingerprints(phrase))
    return out
def ledger_matches(ledger, targets):
    """Streaming exact digest membership over committed sorted ledger arrays.
    Small target set, no entire 800MB decoded JSON string, no approximate hash.
    All SHA fields in manifest are conservatively included, including meta pins.
    """
    targets=set(targets);seen=set();pattern=re.compile(rb'"([0-9a-f]{64})"')
    tail=b""
    with gzip.open(ledger,"rb")as f:
        while chunk:=f.read(4*1024*1024):
            buf=tail+chunk
            for m in pattern.finditer(buf):
                s=m[1].decode()
                if s in targets:seen.add(s)
            tail=buf[-66:]
    return seen
def verify_f0(f0,ledger=None):
    f=read(f0)
    require(f["schema"]=="folio-private-f0-v1"and f["source"]==actual_source(),"pipeline_source_changed")
    if ledger is not None:require(sha(ledger)==f["cumulative_ledger_sha256"],"ledger_changed")
    require(f["data_acquisition_authorized"]is True and f["no_raw_access_before_freeze"]is True,"data_access_not_frozen")
    require(f["right_review"]["hyblogic_qualified"]is True,"hyblogic_rights_not_qualified")
    require(f["right_review"]["wikilogic_qualified"]is False,"wikilogic_must_be_withheld")
    require(f["right_review"]["known_exposed_topics"]==["wild turkey"],"known_metadata_topic_pin")
    return f
