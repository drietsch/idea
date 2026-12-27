#!/usr/bin/env python3
"""V2-only checkpoint controller for the *unchanged* independent V2 oracle.
Actual acquisition/authorization intentionally not implemented in this entrypoint.
Separate prospective freeze and custody orchestration required for real asset.
"""
import argparse, collections, hashlib, importlib.util, json, os, shutil, sqlite3, struct, sys, time, resource, stat
from pathlib import Path
import hold_diag_v2 as hd
p=Path(__file__).parent/'oracle_v2.py'
if hashlib.sha256(p.read_bytes()).hexdigest()!='4de3c2be3bc18942d9ecbec357b0f4f5a29fb361890fc11013f1ce4a11373723':raise RuntimeError('independent oracle hash mismatch')
spec=importlib.util.spec_from_file_location('independent_oracle',p)
o=importlib.util.module_from_spec(spec);sys.modules[spec.name]=o;spec.loader.exec_module(o)
if o.sha(p.read_bytes())!='4de3c2be3bc18942d9ecbec357b0f4f5a29fb361890fc11013f1ce4a11373723':raise RuntimeError('independent oracle hash changed')
V2_CAPS={**o.CAPS,"holds_bytes":1_500_000_000,"full_ndjson_bytes":2_100_000_000}
def req(b, code):
    if not b: raise o.Refusal(code)
def fh(path):
    req(path.is_file() and not path.is_symlink() and path.stat().st_nlink==1,'not_regular')
    h=hashlib.sha256()
    with path.open('rb') as f:
        for b in iter(lambda:f.read(1024**2),b''): h.update(b)
    return h.hexdigest()
def live_budget(root):
    # All in-custody files including logs, SQLite database + journal, temp
    # and spool/archive are counted under one old total/quota. Reject symlinks,
    # hardlinks and nonregular objects; never print filenames or data.
    total=index_total=logs=0
    for p in root.glob('**/*'):
        st=p.lstat()
        req(not stat.S_ISLNK(st.st_mode),'custody_symlink')
        if stat.S_ISDIR(st.st_mode):continue
        req(stat.S_ISREG(st.st_mode) and st.st_nlink==1,'custody_nonregular')
        total+=st.st_size
        rel=p.relative_to(root)
        if rel.parts[0]=='private-tmp' or '.index.tmp' in p.name:index_total+=st.st_size
        if p.suffix in ('.log','.stdout','.stderr'):logs+=st.st_size
    req(total<=V2_CAPS['total_bytes'] and index_total<=V2_CAPS['index_bytes'] and logs<=V2_CAPS['logs_bytes'],'custody_resource_cap')
    req(shutil.disk_usage(root).free>=V2_CAPS['reserve_bytes'],'live_free_space_reserve')
def canon(v):return o.canon(v)
def fsdir(path):
    fd=os.open(path,os.O_RDONLY|os.O_DIRECTORY)
    try:os.fsync(fd)
    finally:os.close(fd)
def write_new(path,b):
    with path.open('xb') as f: f.write(b);f.flush();os.fsync(f.fileno())
def readj(path):
    req(path.is_file() and not path.is_symlink() and path.stat().st_nlink==1 and path.stat().st_size<=65536,'json_file_bound')
    b=path.read_bytes();v=o.strict_load(b);req(canon(v)==b,'not_canonical');return v

def valid_seal(s,shard):
    req(type(s) is dict and set(s)=={'sha256','descriptor'} and isinstance(s['sha256'],str) and bool(o.HEX64.fullmatch(s['sha256'])),'seal_schema')
    d=s['descriptor'];req(type(d) is dict and set(d)=={'freeze','seq','parent','phase','begin','end','metadata','payload_sha256','payload_bytes'},'descriptor_schema')
    for key in ('freeze','parent','payload_sha256'):
        req(isinstance(d[key],str) and bool(o.HEX64.fullmatch(d[key])),'descriptor_hash')
    for key in ('seq','begin','end','payload_bytes'):
        req(type(d[key]) is int and d[key]>=0,'descriptor_integer')
    req(d['seq']<1000 and d['begin']<=d['end']<=V2_CAPS['max_records'] and type(d['metadata']) is dict,'descriptor_range')
    phase=d['phase'];meta=d['metadata'];req(phase in ('census','global','projection','complete'),'descriptor_phase')
    if phase in ('census','projection'):
        req(0<d['end']-d['begin']<=shard,'range_size')
    if phase=='census':
        req(set(meta)=={'rows'} and type(meta['rows']) is int and meta['rows']==d['end']-d['begin'] and d['payload_bytes']==81*meta['rows'],'census_metadata')
    else:
        req(d['payload_bytes']==0,'unexpected_payload')
    if phase=='projection':
        req(set(meta)=={'receipt_sha256','statuses','languages','hold_reasons','projection_bytes','receipt_bytes','hold_diagnostic'},'projection_metadata')
        req(isinstance(meta['receipt_sha256'],str) and bool(o.HEX64.fullmatch(meta['receipt_sha256'])),'projection_digest')
        for k in ('statuses','languages','hold_reasons'):
            req(type(meta[k]) is dict and all(type(v) is int and 0<=v<=1000000000 for v in meta[k].values()),'projection_counters')
        for k in ('projection_bytes','receipt_bytes'):
            req(type(meta[k]) is int and 0<=meta[k]<=V2_CAPS['projection_bytes' if k=='projection_bytes' else 'holds_bytes'],'projection_byte_bound')
        hd.validate(meta['hold_diagnostic'])
    if phase in ('global','complete'):
        base={'records','stream_sha256','stream_bytes','census_sha256','valid_ids','duplicate_distinct_ids','duplicate_source_occurrences','duplicate_index_sha256'}
        extra={'receipts_sha256','statuses','languages','hold_reasons','projection_bytes','receipt_bytes','qualifies_actual_source','authored_complete','actual_exact_independent_comparison','hold_diagnostic','hold_diagnostic_native_match'} if phase=='complete' else set()
        req(set(meta)==base|extra and d['begin']==0 and type(meta['records']) is int and meta['records']==d['end'],'global_metadata')
        for k in ('stream_sha256','census_sha256','duplicate_index_sha256'):
            req(isinstance(meta[k],str) and bool(o.HEX64.fullmatch(meta[k])),'global_hash')
        for k in ('valid_ids','duplicate_distinct_ids','duplicate_source_occurrences'):
            req(type(meta[k]) is int and 0<=meta[k]<=meta['records'],'global_counter')
        req(type(meta['stream_bytes']) is int and 0<=meta['stream_bytes']<=V2_CAPS['decoded_bytes'],'global_stream_bytes')
        if phase=='complete':
            req(meta['qualifies_actual_source'] is False and type(meta['authored_complete']) is bool and type(meta['actual_exact_independent_comparison']) is bool and meta['authored_complete']!=meta['actual_exact_independent_comparison'],'complete_authority')
            req(isinstance(meta['receipts_sha256'],str) and bool(o.HEX64.fullmatch(meta['receipts_sha256'])),'complete_digest')
            for k in ('statuses','languages','hold_reasons'):
                req(type(meta[k]) is dict and all(type(v) is int and 0<=v<=1000000000 for v in meta[k].values()),'complete_counter')
            for k in ('projection_bytes','receipt_bytes'):
                req(type(meta[k]) is int and 0<=meta[k]<=V2_CAPS['projection_bytes' if k=='projection_bytes' else 'holds_bytes'],'complete_byte_bound')
            req(meta['hold_diagnostic_native_match'] is True,'diagnostic_native_match')
            hd.validate(meta['hold_diagnostic']['counts']);req(meta['hold_diagnostic']==hd.report(meta['hold_diagnostic']['counts']),'diagnostic_enum')
    return d

class Stop(Exception):pass
class Ledger:
    def __init__(self,out,freeze, trusted):
        self.out=out;self.freeze=freeze;self.root=o.sha(canon(freeze))
        out.mkdir(exist_ok=True)
        req(not out.is_symlink(),'symlink_ledger')
        self.rows=[]
        seq=sorted(x for x in out.iterdir() if x.name.startswith('seal-'))
        for i,x in enumerate(seq):
            req(x.name==f'seal-{i:06d}' and x.is_dir() and not x.is_symlink(),'seal_gap_or_duplicate')
            s=readj(x/'seal.json'); d=valid_seal(s,freeze['shard_size']); b=x/'payload.bin'
            req(set(y.name for y in x.iterdir())=={'seal.json','payload.bin'},'seal_files')
            req(s['sha256']==o.sha(canon(d)) and d['freeze']==self.root and d['seq']==i and d['parent']==self.head and d['payload_sha256']==fh(b) and d['payload_bytes']==b.stat().st_size,'seal_integrity')
            self.rows.append((d,s['sha256'],b))
        # External trusted head is necessary for restoring completed checkpoints.
        req((not self.rows and trusted is None) or (bool(self.rows) and trusted==self.head),'untrusted_checkpoint_head')
        for x in out.iterdir():
            req(x.name.startswith('seal-') or x.name=='.pending','unexpected_checkpoint_entry')
        pending=out/'.pending'
        if pending.exists():
            req(pending.is_dir() and not pending.is_symlink(),'pending_directory')
            # Only known unsealed staging files may be discarded, not arbitrary paths.
            req(all(x.name in {'seal.json','payload.bin'} and x.is_file() and not x.is_symlink() for x in pending.iterdir()),'pending_files')
            shutil.rmtree(pending)
        self.pos=0;self.crash=None;self.on_seal=None
    @property
    def head(self):return self.rows[-1][1] if self.rows else self.root
    def take(self, phase,begin,end,metadata=None,payload=None):
        """For existing checkpoints compare expected identity; for new, atomically seal."""
        if self.pos<len(self.rows):
            d,h,b=self.rows[self.pos]
            req((d['phase'],d['begin'],d['end'])==(phase,begin,end),'seal_phase_or_range')
            if metadata is not None:req(d['metadata']==metadata,'seal_metadata')
            if payload is not None:req(b.read_bytes()==payload,'seal_payload')
        else:
            req(metadata is not None and payload is not None,'missing_new_seal')
            d={'freeze':self.root,'seq':self.pos,'parent':self.head,'phase':phase,'begin':begin,'end':end,'metadata':metadata,'payload_sha256':o.sha(payload),'payload_bytes':len(payload)}
            h=o.sha(canon(d));staging=self.out/'.pending';staging.mkdir()
            write_new(staging/'payload.bin',payload)
            if self.crash==('pre',phase,self.pos):raise Stop
            write_new(staging/'seal.json',canon({'descriptor':d,'sha256':h}))
            fsdir(staging);dest=self.out/f'seal-{self.pos:06d}';staging.rename(dest);fsdir(self.out)
            b=dest/'payload.bin';self.rows.append((d,h,b))
            if self.on_seal is not None:self.on_seal(dest,h)
            if self.crash==('post',phase,self.pos):raise Stop
        self.pos+=1
        return d,b
    def existing(self,phase):
        if self.pos>=len(self.rows):return None
        d,h,b=self.rows[self.pos]
        return (d,b) if d['phase']==phase else None
def chunks(it,size):
    it=iter(it)
    while True:
        import itertools
        chunk=list(itertools.islice(it,size))
        if not chunk:return
        yield chunk
def frame_meta(f):
    return struct.pack('>QQ',f.ordinal,f.byte_length)+bytes.fromhex(f.raw_sha256)
def run(asset,census,receipts,out,source_sha,reference_census_sha,reference_receipt_sha,shard=2,trusted=None,crash=None,actual_contract=None,on_seal=None):
    req(0<shard<=50000,'bad_shard')
    # Authored-only input bound; real input explicitly refused. Stream framing via
    # original independent parser; no raw corpus checkpoint stored.
    if actual_contract is None:
        req(asset.stat().st_size<=1000000 and census.stat().st_size<=81*10000 and receipts.stat().st_size<=10000000,'authored_only_bound')
    else:
        req(actual_contract['source_sha256']==source_sha and actual_contract['census_sha256']==reference_census_sha and actual_contract['receipt_sha256']==reference_receipt_sha and shard==actual_contract['shard_size'],'actual_contract_mismatch')
        req(o.exact_asset(asset)==source_sha,'actual_publisher_hash')
        req(asset.parent.resolve()==census.parent.resolve()==receipts.parent.resolve()==out.parent.resolve(),'one_custody_root')
        req(census.stat().st_size==actual_contract['census_bytes'] and receipts.stat().st_size==actual_contract['receipt_bytes'] and receipts.stat().st_size<=V2_CAPS['full_ndjson_bytes'],'native_reference_size')
        live_budget(out.parent)
    req(fh(asset)==source_sha and fh(census)==reference_census_sha and fh(receipts)==reference_receipt_sha,'input_hash')
    freeze={'schema':'idea-wikidata-resume-v2','source_sha256':source_sha,'native_census_sha256':reference_census_sha,'native_receipts_sha256':reference_receipt_sha,'oracle_sha256':fh(p),'controller_sha256':fh(Path(__file__)),'shard_size':shard,'caps':V2_CAPS}
    if actual_contract is not None:freeze['actual_contract_sha256']=o.sha(canon(actual_contract))
    freeze['hold_diagnostic_sha256']=fh(Path(hd.__file__))
    ledger=Ledger(out,freeze,trusted);ledger.crash=crash;ledger.on_seal=on_seal
    # Bound raw frame retention to one record: generator slices records, stores only
    # census metadata or independent projection counters. Hash every prefix record.
    n=0;hcen=hashlib.sha256();census_paths=[]
    with o.frame_stream(asset,V2_CAPS) as frames,census.open('rb') as ref:
        it=iter(frames)
        done=False
        while not done:
            begin=n;old=ledger.existing('census');rows=bytearray()
            oldbytes=old[1].read_bytes() if old else None
            if old:req(old[0]['begin']==n,'census_start')
            for i in range(shard):
                f=next(it,None)
                if f is None:done=True;break
                req(f.ordinal==n,'ordinal')
                if oldbytes is not None:
                    row=oldbytes[i*81:(i+1)*81]
                    req(len(row)==81 and row[:48]==frame_meta(f) and row[80]==1,'restored_census_frame')
                else:
                    lid=o.indexable_id(f)
                    row=frame_meta(f)+(lid.encode('ascii') if lid else b'').ljust(32,b'\0')+b'\1'
                req(len(row)==81 and ref.read(81)==row,'native_census_mismatch')
                rows.extend(row);hcen.update(row);n+=1
                if actual_contract is not None and n%2048==0:live_budget(out.parent)
            if n>begin:
                if actual_contract is not None:live_budget(out.parent)
                d,b=ledger.take('census',begin,n,{'rows':n-begin},bytes(rows));census_paths.append(b)
            elif old:raise o.Refusal('extra_census_checkpoint')
        req(frames.done and not ref.read(1),'census_eof')
        stream=frames.stream_digest.hexdigest();stream_bytes=frames.total
    req(hcen.hexdigest()==reference_census_sha,'census_digest')
    # Rebuild global sorted index solely from complete exact first-pass census.
    # SQLite on disk for predictable memory; no semantic processing until global seal.
    index=out.parent/(out.name+'.index.tmp')
    if index.exists():req(index.is_file() and not index.is_symlink(),'index_tmp');index.unlink()
    conn=sqlite3.connect(index)
    try:
        conn.execute('PRAGMA journal_mode=DELETE');conn.execute('PRAGMA temp_store=FILE')
        conn.execute('PRAGMA max_page_count='+str(V2_CAPS['index_bytes']//2//conn.execute('PRAGMA page_size').fetchone()[0]))
        conn.execute('CREATE TABLE ids(id BLOB PRIMARY KEY,n INTEGER NOT NULL)')
        valid=0
        scanned=0
        for path in census_paths:
            with path.open('rb') as f:
                while row:=f.read(81):
                    req(len(row)==81,'census_file_shape')
                    lid=row[48:80].rstrip(b'\0')
                    if lid:
                        req(o.source_id(lid.decode('ascii')),'census_id')
                        valid+=1;conn.execute('INSERT INTO ids VALUES(?,1) ON CONFLICT(id) DO UPDATE SET n=n+1',(lid,))
                    scanned+=1
                    if actual_contract is not None and scanned%2048==0:live_budget(out.parent)
            conn.commit();req(index.stat().st_size<=V2_CAPS['index_bytes']//2,'index_cap')
        dh=hashlib.sha256();distinct=occ=0
        for lid,count in conn.execute('SELECT id,n FROM ids WHERE n>1 ORDER BY id'):
            dh.update(lid.ljust(32,b'\0'));distinct+=1;occ+=count
        glob={'records':n,'stream_sha256':stream,'stream_bytes':stream_bytes,'census_sha256':hcen.hexdigest(),'valid_ids':valid,'duplicate_distinct_ids':distinct,'duplicate_source_occurrences':occ,'duplicate_index_sha256':dh.hexdigest()}
        if actual_contract is not None:
            req(all(glob[k]==actual_contract['expected_global'][k] for k in glob),'actual_v2_global_native_pin_mismatch')
            live_budget(out.parent)
        ledger.take('global',0,n,glob,b'')
        # Native receipt bytes are compared on every frame (new) or re-hashed against
        # an authenticated old exact-comparison shard (resumed). No raw/receipt payload
        # stored, just exact digest plus independently computed categorical counts.
        diagnostics=hd.blank();seen=0;allh=hashlib.sha256();counts=collections.Counter();languages=collections.Counter({'Q1860':0,'other_valid_QID':0,'unknown':0});reasons=collections.Counter();pb=hb=0
        with o.frame_stream(asset,V2_CAPS) as frames,receipts.open('rb') as ref,census.open('rb') as cref:
            it=iter(frames);done=False
            while not done:
                begin=seen;old=ledger.existing('projection');h=hashlib.sha256();sc=collections.Counter();sl=collections.Counter();sr=collections.Counter();sp=sh=0;sd=hd.blank()
                for i in range(shard):
                    f=next(it,None)
                    if f is None:done=True;break
                    row=cref.read(81)
                    req(len(row)==81 and row[:48]==frame_meta(f) and row[80]==1 and f.ordinal==seen,'projection_census_frame')
                    y=ref.readline(V2_CAPS['record_bytes']*8+1);req(y.endswith(b'\n') and len(y)<=V2_CAPS['record_bytes']*8,'receipt_shape')
                    if old is None:
                        lid=o.indexable_id(f);req(row[48:80]==(lid.encode('ascii') if lid else b'').ljust(32,b'\0'),'projection_id')
                        q=conn.execute('SELECT n FROM ids WHERE id=?',(lid.encode('ascii'),)).fetchone() if lid else None
                        if lid:req(q is not None,'projection_id_missing')
                        rec=o.inspect(f,frozenset({lid}) if q and q[0]>1 else frozenset())
                        b=canon(rec)+b'\n';req(b==y,'native_receipt_mismatch')
                        size=len(canon(rec['projection']));sp+=size;sh+=len(b)-size
                        sc[rec['disposition']]+=1;lang=rec['language'];sl['unknown' if lang is None else 'Q1860' if lang=='Q1860' else 'other_valid_QID']+=1
                        for z in rec['holds']:sr[z['reason']]+=1
                        hd.add(sd,rec)
                    h.update(y);allh.update(y);seen+=1
                    if actual_contract is not None and seen%2048==0:live_budget(out.parent)
                    if crash==('mid','projection',ledger.pos):raise Stop
                if seen>begin:
                    if actual_contract is not None:live_budget(out.parent)
                    if old:
                        meta=old[0]['metadata'];req(meta['receipt_sha256']==h.hexdigest(),'resumed_receipt_hash')
                    else:meta={'receipt_sha256':h.hexdigest(),'statuses':dict(sc),'languages':dict(sl),'hold_reasons':dict(sr),'hold_diagnostic':sd,'projection_bytes':sp,'receipt_bytes':sh}
                    req(sum(meta['statuses'].values())==seen-begin and sum(meta['languages'].values())==seen-begin,'projection_count')
                    ledger.take('projection',begin,seen,meta,b'')
                    hd.merge(diagnostics,meta['hold_diagnostic']);counts.update(meta['statuses']);languages.update(meta['languages']);reasons.update(meta['hold_reasons']);pb+=meta['projection_bytes'];hb+=meta['receipt_bytes']
                    req(pb<=V2_CAPS['projection_bytes'] and hb<=V2_CAPS['holds_bytes'] and pb+hb<=V2_CAPS['full_ndjson_bytes'],'projection_budget')
                elif old:raise o.Refusal('extra_projection_checkpoint')
            req(frames.done and seen==n and frames.stream_digest.hexdigest()==stream and frames.total==stream_bytes and not ref.read(1) and not cref.read(1),'projection_eof')
        req(allh.hexdigest()==reference_receipt_sha and pb+hb==receipts.stat().st_size and fh(asset)==source_sha and fh(census)==reference_census_sha and fh(receipts)==reference_receipt_sha,'final_input_hash')
        if actual_contract is not None:
            req(o.exact_asset(asset)==source_sha,'actual_final_publisher_hash')
            live_budget(out.parent)
        diag_report=hd.report(diagnostics);native_diag=hd.audit_native(receipts,reference_receipt_sha,n,canon,o.strict_load,V2_CAPS['record_bytes']*8,budget=(lambda:live_budget(out.parent)) if actual_contract is not None else (lambda:None))
        req(native_diag==diag_report,'independent_native_diagnostic_mismatch')
        req(sum(diagnostics['all']['occurrences'])==sum(reasons.values()) and all(diagnostics['all']['occurrences'][i]==reasons.get(x,0) for i,x in enumerate(hd.REASONS)),'diagnostic_reason_crosscheck')
        result={**glob,'receipts_sha256':allh.hexdigest(),'statuses':dict(counts),'languages':dict(languages),'hold_reasons':dict(reasons),'projection_bytes':pb,'receipt_bytes':hb,'qualifies_actual_source':False,'authored_complete':actual_contract is None,'actual_exact_independent_comparison':actual_contract is not None,'hold_diagnostic':diag_report,'hold_diagnostic_native_match':True}
        if actual_contract is not None:
            req(pb==actual_contract['expected_projection_bytes'] and hb==actual_contract['expected_nonprojection_bytes'],'actual_v2_projection_native_pin_mismatch')
            req(dict(counts)==actual_contract['expected_statuses'] and sum(reasons.values())==actual_contract['expected_hold_rows'],'actual_v2_native_aggregate_pin_mismatch')
            req(ledger.pos==73,'actual_v2_seal_count')
        ledger.take('complete',0,n,result,b'');req(ledger.pos==len(ledger.rows),'extra_seals')
        return {'result':result,'head':ledger.head}
    finally:
        conn.close()
        if index.exists():index.unlink()
def main():
    a=argparse.ArgumentParser()
    for arg in ('asset','census','receipts','out'):a.add_argument('--'+arg,type=Path,required=True)
    for arg in ('source-sha','census-sha','receipts-sha'):a.add_argument('--'+arg,required=True)
    a.add_argument('--trusted-head');a.add_argument('--shard',type=int,default=2);a.add_argument('--authored-only',action='store_true')
    x=a.parse_args();req(x.authored_only,'authored_only_flag')
    print(canon(run(x.asset,x.census,x.receipts,x.out,x.source_sha,x.census_sha,x.receipts_sha,x.shard,x.trusted_head)).decode())
if __name__=='__main__':main()
