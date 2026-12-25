"""Read only official validation balanced question member, after frozen
protocol and exact SHA checks. Never fetch test/all/challenge members."""
import pathlib,json,struct,zlib,hashlib,subprocess
from range_member import request,ETAG
P=pathlib.Path(__file__).parent
subprocess.run(['sha256sum','-c',str(P/'freeze.sha256')],check=True)
m=next(x for x in json.loads((P/'question-members.json').read_text()) if x['name']=='val_balanced_questions.json');o=m['offset']
with request(o,o+4095) as r:header=r.read()
h=struct.unpack_from('<4s5H3L2H',header,0);assert h[0]==b'PK\x03\x04' and h[3]==m['method']
start=o+30+h[9]+h[10];assert header[30:30+h[9]].decode()==m['name']
d=zlib.decompressobj(-15);crc=0;n=0;sha=hashlib.sha256();written=0
with request(start,start+m['compressed']-1)as r,(P/'val.deflate').open('wb')as f:
 while True:
  b=r.read(1024*1024)
  if not b:break
  n+=len(b);sha.update(b);f.write(b)
  x=d.decompress(b);crc=zlib.crc32(x,crc);written+=len(x)
 x=d.flush();crc=zlib.crc32(x,crc);written+=len(x)
assert n==m['compressed'] and written==m['uncompressed'] and f'{crc:08x}'==m['crc32'] and d.eof
print(json.dumps(dict(member=m['name'],compressed=n,uncompressed=written,crc32=f'{crc:08x}',compressed_sha256=sha.hexdigest(),etag=ETAG)))
