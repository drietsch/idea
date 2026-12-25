"""Read only selected member from official GQA ZIP using documented HTTP
byte ranges. Validation members prohibited until a separately frozen phase.
Checks exact range, host, ETag, size and member CRC; no full archive fetch."""
import argparse,pathlib,json,struct,urllib.request,zlib,hashlib
P=pathlib.Path(__file__).parent
URL='https://downloads.cs.stanford.edu/nlp/data/gqa/questions1.2.zip'
ETAG='"5c9a1875-59531234"';TOTAL=1498616372
def request(start,end):
 req=urllib.request.Request(URL,headers={'Range':f'bytes={start}-{end}','If-Match':ETAG})
 r=urllib.request.urlopen(req,timeout=60)
 assert r.status==206 and r.headers['Content-Range']==f'bytes {start}-{end}/{TOTAL}' and r.headers['ETag']==ETAG
 return r
def main():
 a=argparse.ArgumentParser();a.add_argument('member',choices=['readme.txt','train_balanced_questions.json']);a.add_argument('--out',required=True);a=a.parse_args()
 rows=json.loads((P/'question-members.json').read_text());m=next(x for x in rows if x['name']==a.member);o=m['offset']
 with request(o,o+4095)as r:header=r.read()
 h=struct.unpack_from('<4s5H3L2H',header,0);assert h[0]==b'PK\x03\x04' and h[3]==m['method']
 start=o+30+h[9]+h[10];assert header[30:30+h[9]].decode()==m['name']
 d=zlib.decompressobj(-15);crc=0;n=0;sha=hashlib.sha256();written=0;out=pathlib.Path(a.out)
 with request(start,start+m['compressed']-1)as r,out.open('wb')as f:
  while True:
   b=r.read(1024*1024)
   if not b:break
   n+=len(b);sha.update(b);f.write(b)
   x=d.decompress(b);crc=zlib.crc32(x,crc);written+=len(x)
  x=d.flush();crc=zlib.crc32(x,crc);written+=len(x)
 assert n==m['compressed'] and written==m['uncompressed'] and f'{crc:08x}'==m['crc32'] and d.eof
 print(json.dumps(dict(member=m['name'],compressed=n,uncompressed=written,crc32=f'{crc:08x}',compressed_sha256=sha.hexdigest(),etag=ETAG)))
if __name__=='__main__':main()
