#!/usr/bin/env python3
"""Strict range-only extraction of exact authorized CLEVR TRAIN ZIP members.
No whole archive download; no validation/test member bytes; no question decoding.
"""
import hashlib,json,os,pathlib,re,struct,urllib.request,zlib,sys
HERE=pathlib.Path(__file__).resolve().parent
META=HERE/'SOURCE-METADATA.json'
H=lambda b:hashlib.sha256(b).hexdigest()
C=lambda x:json.dumps(x,sort_keys=True,ensure_ascii=False,separators=(',',':'),allow_nan=False).encode()
EOCD=struct.Struct('<4s4H2IH'); CENTRAL=struct.Struct('<4s6H3I5H2I'); LOCAL=struct.Struct('<4s5H3I2H')
CAPS={'human_train':32*1024*1024,'scene_train':256*1024*1024}

def sha_file(p):
 h=hashlib.sha256()
 with p.open('rb') as f:
  for b in iter(lambda:f.read(1024*1024),b''):h.update(b)
 return h.hexdigest()
def write_once(path,data):
 fd=os.open(path,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
 with os.fdopen(fd,'wb') as f:f.write(data)
def json_once(path,x):write_once(path,C(x)+b'\n')
def require(c,reason):
 if not c:raise ValueError(reason)

class RemoteRange:
 def __init__(self,m,opener=urllib.request.urlopen):
  self.m=m;self.n=m['content_length'];self.log=[];self.opener=opener
  self.head()
 def head(self):
  m=self.m;req=urllib.request.Request(m['url'],method='HEAD',headers={'User-Agent':'IDEA A9p exact train-only range transport','Accept-Encoding':'identity'})
  with self.opener(req,timeout=60) as r:
   require(r.status==200 and r.url==m['url'],'HEAD exact official URL/status changed')
   for k,v in [('Content-Length',str(self.n)),('ETag',m['etag']),('Last-Modified',m['last_modified']),('Accept-Ranges','bytes')]:require(r.headers.get(k)==v,'HEAD frozen metadata changed: '+k)
   require(r.headers.get('Content-Encoding','identity')=='identity','encoded transport refused')
 def read(self,start,length,purpose):
  require(type(start)==int and type(length)==int and length>0 and 0<=start<self.n and start+length<=self.n,'range outside frozen transport')
  m=self.m;last=start+length-1
  req=urllib.request.Request(m['url'],headers={'User-Agent':'IDEA A9p exact train-only range transport','Accept-Encoding':'identity','Range':f'bytes={start}-{last}','If-Range':m['etag'],'If-Match':m['etag']})
  with self.opener(req,timeout=120) as r:
   # Never consume a 200 full-body fallback, wrong range, redirected source or encoded body.
   require(r.status==206 and r.url==m['url'],'server did not honor exact byte range; full body not read')
   require(r.headers.get('Content-Range')==f'bytes {start}-{last}/{self.n}','wrong Content-Range')
   require(r.headers.get('Content-Length')==str(length),'wrong range byte length')
   require(r.headers.get('Content-Encoding','identity')=='identity','encoded range refused')
   require(r.headers.get('ETag',m['etag'])==m['etag'] and r.headers.get('Last-Modified',m['last_modified'])==m['last_modified'],'range identity changed')
   b=r.read(length+1);require(len(b)==length,'range byte count mismatch')
  self.log.append({'purpose':purpose,'start':start,'length':length,'range_sha256':H(b)});return b

def entries(read,n):
 # Exactly 22-byte standard EOCD. No archive comment/ZIP64/multidisk fallback.
 end=read(n-EOCD.size,EOCD.size,'ZIP-EOCD-metadata');sig,disk,cd_disk,on_disk,total,size,off,comment=EOCD.unpack(end)
 require(sig==b'PK\x05\x06' and disk==cd_disk==0 and on_disk==total and 0<total<65535 and comment==0,'unsupported ZIP footer; no raw member access')
 require(0<size<=1024*1024 and off+size==n-EOCD.size,'nonstandard central directory; no raw member access')
 cd=read(off,size,'ZIP-central-directory-metadata');rows=[];i=0;names=set()
 for _ in range(total):
  require(i+CENTRAL.size<=len(cd),'truncated central directory')
  sig,vm,vn,flags,method,tm,dt,crc,comp,uncomp,nlen,xlen,clen,disk,intattr,extattr,local= CENTRAL.unpack_from(cd,i)
  require(sig==b'PK\x01\x02' and disk==0 and comp!=0xffffffff and uncomp!=0xffffffff and local!=0xffffffff,'unsupported central header')
  i+=CENTRAL.size;require(i+nlen+xlen+clen<=len(cd),'central field bounds')
  try:name=cd[i:i+nlen].decode('utf-8' if flags&0x800 else 'cp437')
  except UnicodeError:raise ValueError('invalid central filename') from None
  require(name and name not in names and '\\' not in name and not name.startswith('/') and '..' not in name.split('/') and '\x00' not in name,'unsafe or duplicate central member name')
  names.add(name);i+=nlen+xlen+clen
  require(0<=local<off and local+LOCAL.size<=off,'local header outside central directory')
  rows.append({'name':name,'flags':flags,'method':method,'crc32':crc,'compressed_bytes':comp,'uncompressed_bytes':uncomp,'local_header_offset':local,'name_length':nlen})
 require(i==len(cd),'unparsed central-directory metadata')
 require(len({x['local_header_offset'] for x in rows})==len(rows),'duplicate local header offsets')
 return rows,off,H(end),H(cd)

def extract_member(read,n,allowed,cap,expected=None):
 rows,cd_off,end_sha,cd_sha=entries(read,n)
 matches=[r for r in rows if r['name'] in allowed];require(len(matches)==1,'exactly one predeclared train member path required')
 r=matches[0]
 if expected is not None:
  require(end_sha==expected['expected_eocd_sha256'] and cd_sha==expected['expected_central_directory_sha256'] and r==expected['expected_train_central_entry'],'frozen exact central inventory changed before local header read')
 off=r['local_header_offset']; flags=r['flags']; method=r['method']; comp=r['compressed_bytes'];uncomp=r['uncompressed_bytes']
 require(not flags&1 and method in (0,8) and 0<comp<=n and 0<uncomp<=cap,'unsupported/encrypted or oversized authorized member')
 # No local header or data reads for any other member.
 local=read(off,LOCAL.size,'authorized-train-local-header-metadata');sig,v,lf,lm,tm,dt,crc,cs,us,nlen,xlen=LOCAL.unpack(local)
 require(sig==b'PK\x03\x04' and lf==flags and lm==method and nlen==r['name_length'],'local/central header mismatch')
 if not flags&8:require((crc,cs,us)==(r['crc32'],comp,uncomp),'local/central CRC or sizes mismatch')
 else:require(crc in (0,r['crc32']) and cs in (0,comp) and us in (0,uncomp),'local deferred descriptor inconsistency')
 meta_end=off+LOCAL.size+nlen+xlen; next_local=min((x['local_header_offset'] for x in rows if x['local_header_offset']>off),default=cd_off)
 require(meta_end+comp<=next_local<=cd_off,'authorized member range overlaps another member')
 lmdata=read(off+LOCAL.size,nlen+xlen,'authorized-train-local-name-extra-metadata');require(lmdata[:nlen].decode('utf-8' if flags&0x800 else 'cp437')==r['name'],'local filename mismatch')
 compressed=read(meta_end,comp,'authorized-train-compressed-member-only')
 if method==0:raw=compressed
 else:
  z=zlib.decompressobj(-15);raw=z.decompress(compressed,uncomp+1)
  require(z.eof and not z.unused_data and not z.unconsumed_tail,'deflate stream incomplete or expanded beyond cap')
 require(len(raw)==uncomp and zlib.crc32(raw)&0xffffffff==r['crc32'],'authorized member size/CRC mismatch')
 receipt={'selected_member':r,'compressed_sha256':H(compressed),'raw_member_sha256':H(raw),'raw_bytes':len(raw),'crc32_verified':True,'eocd_sha256':end_sha,'central_directory_sha256':cd_sha,'central_member_count':len(rows),'other_member_data_read':False,'whole_archive_fetched':False,'raw_member_decoded_as_json':False}
 return raw,receipt

def extract(auth_path,out):
 a=json.loads(auth_path.read_bytes());m=json.loads(META.read_bytes())
 require(a.get('schema')=='idea-a9p-train-only-range-fetch-authorization-v1' and a.get('root_authorized_raw_train_member_fetch') is True and a.get('validation_test_member_access_authorized') is False and a.get('answer_decode_authorized') is False and a.get('functional_program_decode_authorized') is False and a.get('a9k_population_access_authorized') is False,'missing exact root train-only raw authorization')
 require(a.get('source_metadata_sha256')==sha_file(META) and a.get('transport_source_sha256')==sha_file(pathlib.Path(__file__).resolve()) and a.get('scanner_source_sha256')==sha_file(HERE/'train_scan.py') and a.get('protocol_sha256')==sha_file(HERE/'PROTOCOL.md'),'source-only freeze pin mismatch')
 for k in ('source_only_freeze_archive_sha256','a9k_independent_population_durable_receipt_sha256'):require(bool(re.fullmatch('[0-9a-f]{64}',a.get(k,''))),'missing durable freeze receipt pin')
 require(m['raw_dataset_body_fetched'] is False and m.get('path_remediation_metadata_only') is True,'source metadata is not preflight only')
 require(a.get('central_metadata_inventory_sha256')==m['central_metadata_inventory_sha256']==sha_file(HERE/'CENTRAL-METADATA-INVENTORY-private.json'),'wrong separately approved metadata inventory pin')
 require(a.get('initial_transport_blocker_sha256')==m['initial_transport_blocker_sha256'],'initial failed transport pin missing')
 out.mkdir(mode=0o700,parents=True,exist_ok=False);receipts={}
 for role in ('human_train','scene_train'):
  t=m['transport'][role];remote=RemoteRange(t);raw,r=extract_member(remote.read,remote.n,t['allowed_train_member_paths'],CAPS[role],t);remote.head()
  filename=role+'.json';write_once(out/filename,raw);require(sha_file(out/filename)==r['raw_member_sha256'],'source write verification failed');r.update({'file':filename,'official_url':t['url'],'transport_metadata':t,'ranges':remote.log,'post_head_exact':True});receipts[role]=r
  # Separate per-member receipt survives interruption; no raw JSON parsed here.
  json_once(out/(role+'-RECEIPT.json'),r)
 receipt={'schema':'idea-a9p-train-only-exact-member-receipt-v1','source_metadata_sha256':sha_file(META),'authorization_sha256':sha_file(auth_path),'members':receipts,'source_only_freeze_archive_sha256':a['source_only_freeze_archive_sha256'],'raw_bodies_only_exact_train_members':True,'validation_test_member_data_read':False,'synthetic_question_member_data_read':False,'answer_functional_program_decoded':False,'a9k_population_accessed':False}
 json_once(out/'TRAIN-MEMBER-TRANSPORT-RECEIPT.json',receipt)
 print(json.dumps({'exact_train_members':len(receipts),'member_hashes':{k:v['raw_member_sha256'] for k,v in receipts.items()},'raw_bytes':{k:v['raw_bytes'] for k,v in receipts.items()},'receipt_sha256':sha_file(out/'TRAIN-MEMBER-TRANSPORT-RECEIPT.json'),'other_member_data_read':False,'answers_decoded':False},sort_keys=True))
if __name__=='__main__':
 if len(sys.argv)!=3:raise SystemExit('range_transport.py ROOT_AUTH PRIVATE_OUT')
 extract(pathlib.Path(sys.argv[1]).resolve(),pathlib.Path(sys.argv[2]).resolve())
