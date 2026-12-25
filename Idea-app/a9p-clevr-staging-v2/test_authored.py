import collections,gzip,io,json,pathlib,struct,tempfile,unittest,zipfile
from unittest.mock import patch
import range_transport as r, train_scan as s

class TestRange(unittest.TestCase):
 def archive(self,method=zipfile.ZIP_DEFLATED):
  file=io.BytesIO()
  with zipfile.ZipFile(file,'w',compression=method) as z:
   z.writestr('fixture/validation.json',b'AUTHORED_VALIDATION_DO_NOT_READ'*41)
   z.writestr('fixture/train.json',b'AUTHORED_TRAIN_EXACT_MEMBER'*115)
   z.writestr('fixture/test.json',b'AUTHORED_TEST_DO_NOT_READ'*53)
  return file.getvalue()
 def test_only_train_range(self):
  for method in (zipfile.ZIP_STORED,zipfile.ZIP_DEFLATED):
   b=self.archive(method);log=[]
   def read(start,n,purpose):log.append((start,start+n,purpose));return b[start:start+n]
   raw,proof=r.extract_member(read,len(b),['fixture/train.json'],1<<20)
   self.assertEqual(raw,b'AUTHORED_TRAIN_EXACT_MEMBER'*115);self.assertTrue(proof['crc32_verified']);self.assertFalse(proof['other_member_data_read'])
   with zipfile.ZipFile(io.BytesIO(b)) as z:
    for name in ('fixture/validation.json','fixture/test.json'):
     i=z.getinfo(name);header=r.LOCAL.unpack_from(b,i.header_offset);start=i.header_offset+r.LOCAL.size+header[-2]+header[-1];end=start+i.compress_size
     self.assertTrue(all(y<=start or x>=end for x,y,_ in log))
   self.assertEqual(sum(purpose=='authorized-train-compressed-member-only' for _,_,purpose in log),1)
 def test_exact_central_inventory_pin(self):
  b=self.archive();calls=[]
  def read(x,n,p):calls.append(p);return b[x:x+n]
  rows,off,eh,ch=r.entries(read,len(b));row=next(x for x in rows if x["name"]=="fixture/train.json")
  expected={"expected_eocd_sha256":eh,"expected_central_directory_sha256":ch,"expected_train_central_entry":row};calls.clear()
  raw,receipt=r.extract_member(read,len(b),["fixture/train.json"],1<<20,expected);self.assertEqual(raw,b"AUTHORED_TRAIN_EXACT_MEMBER"*115)
  calls.clear();expected["expected_central_directory_sha256"]="0"*64
  with self.assertRaises(ValueError):r.extract_member(read,len(b),["fixture/train.json"],1<<20,expected)
  self.assertEqual(calls,["ZIP-EOCD-metadata","ZIP-central-directory-metadata"])
 def test_crc_and_missing_member(self):
  b=bytearray(self.archive(zipfile.ZIP_STORED))
  with zipfile.ZipFile(io.BytesIO(b)) as z:
   i=z.getinfo('fixture/train.json');hd=r.LOCAL.unpack_from(b,i.header_offset);start=i.header_offset+r.LOCAL.size+hd[-2]+hd[-1]
  b[start]^=1
  with self.assertRaises(ValueError):r.extract_member(lambda x,n,_:bytes(b[x:x+n]),len(b),['fixture/train.json'],1<<20)
  with self.assertRaises(ValueError):r.extract_member(lambda x,n,_:bytes(b[x:x+n]),len(b),['fixture/absent.json'],1<<20)
 def test_no_full_body_fallback(self):
  class Reply:
   def __init__(self,status,headers,url):self.status=status;self.headers=headers;self.url=url;self.read_called=False
   def __enter__(self):return self
   def __exit__(self,*args):pass
   def read(self,*args):self.read_called=True;raise AssertionError('unsafe full body read')
  m={'url':'https://example.invalid/authored.zip','content_length':500,'etag':'"fixture-etag"','last_modified':'fixture-date'}
  head=Reply(200,{'Content-Length':'500','ETag':'"fixture-etag"','Last-Modified':'fixture-date','Accept-Ranges':'bytes'},m['url']); get=Reply(200,{},m['url'])
  def opener(req,timeout):return head if req.get_method()=='HEAD' else get
  remote=r.RemoteRange(m,opener=opener)
  with self.assertRaises(ValueError):remote.read(478,22,'metadata')
  self.assertFalse(get.read_called)
 def test_zip_comment_fail_before_member(self):
  file=io.BytesIO()
  with zipfile.ZipFile(file,'w') as z:z.writestr('fixture/train.json','fixture');z.comment=b'comment'
  b=file.getvalue();log=[]
  def read(x,n,p):log.append(p);return b[x:x+n]
  with self.assertRaises(ValueError):r.extract_member(read,len(b),['fixture/train.json'],1<<20)
  self.assertEqual(log,['ZIP-EOCD-metadata'])

class TestScanner(unittest.TestCase):
 def test_answer_program_opaque(self):
  b=b'{"question":"How many cyan spheres are there?","image_index":12,"answer":"AUTHORED_SECRET_ANSWER","program":[{"func":"AUTHORED_SECRET_PROGRAM"}],"question_family_index":[17]}'
  orig=s.dec;calls=[]
  def guarded(data):
   calls.append(data)
   if b'AUTHORED_SECRET_' in data:raise AssertionError('protected payload decoded')
   return orig(data)
  with patch.object(s,'dec',side_effect=guarded):q=s.question(b,0,len(b),0,'0'*64)
  self.assertEqual(q['question'],'How many cyan spheres are there?');self.assertEqual(q['image_index'],12);self.assertTrue(q['program_field_present']);self.assertNotIn('answer',q);self.assertNotIn('program',q);self.assertGreater(len(calls),0)
  x=b'{"question":"Authored count probe","image_index":12,"answer":"opaque","split":"test"}'
  with self.assertRaises(ValueError):s.question(x,0,len(x),0,'0'*64)
  x=b'{"question":"Authored count probe","image_index":12,"answer":"opaque","answer":"duplicate"}'
  with self.assertRaises(ValueError):s.question(x,0,len(x),0,'0'*64)
 def scene(self):
  objs=[{'shape':'cube','color':'cyan','material':'metal','size':'large','3d_coords':[i,0,1.0],'pixel_coords':[1,2,3.0],'rotation':10.0} for i in range(3)]
  objs[1]['color']='yellow';objs[2]['shape']='sphere'
  return {'split':'train','image_index':12,'image_filename':'CLEVR_train_000012.png','objects':objs,'directions':{k:[0.0,1.0,0.0] for k in s.DIRS},'relationships':{k:[[],[],[]] for k in s.RELS}}
 def test_scene_strict_and_membership(self):
  x=self.scene();b=r.C(x);i,name,objs=s.validate_scene(b,0,len(b));self.assertEqual(i,12);self.assertEqual(len(objs),3)
  self.assertEqual(s.members(objs,{'shape':'cube','color':'cyan'}),[0]);self.assertEqual(s.members(objs,{'color':'cyan'}),[0,2]);self.assertEqual(s.members(objs,{'shape':'cylinder'}),[])
  x['relationships']['left'][0]=[1];b=r.C(x)
  with self.assertRaises(ValueError):s.validate_scene(b,0,len(b))
 def test_lexical_scope(self):
  for text,expected in [('How many cyan spheres are there?',{'color':'cyan','shape':'sphere'}),(' How many small metal cubes? ',{'size':'small','material':'metal','shape':'cube'}),('How many objects are in the scene?',{}),('HOW MANY LARGE BLUE RUBBER CYLINDERS',{'size':'large','color':'blue','material':'rubber','shape':'cylinder'})]:
   self.assertEqual(s.lexical(text)['attributes'],expected)
  for text in ('How many things?','How many cyan objects are left of a sphere?','How many objects can you see?','How many cyan red cubes?','How many objects are visible?','How many objects? Why?','How many objects are not metal?'):
   self.assertIsNone(s.lexical(text))
 def test_image_group_and_bins(self):
  self.assertEqual(s.partition(s.group_id(12)),s.partition(s.group_id(12)))
  rows=[{'form':'authored-cohort','group_id':f'authored-image-{i}','partition':'acquisition' if i<4 else 'reserved_confirmation','count':c} for i,c in enumerate([0,1,2,2,1,3])]
  rows.append(dict(rows[0]));f=s.feasibility(rows,'form')[0]
  self.assertEqual(f['acquisition_groups'],4);self.assertEqual(f['reserved_groups'],2);self.assertTrue(f['zero_and_multi_bin_feasible']);self.assertFalse(f['full_declared_answer_domain_available'])
  with self.assertRaises(ValueError):s.feasibility(rows+[dict(rows[0],count=9)],'form')
 def test_ledger_chunk_boundaries(self):
  vals=[r.H(str(i).encode()) for i in range(20000)];ids=[r.H(b'authored-id')]
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td)/'ledger.json.gz'
   with gzip.open(p,'wb') as f:f.write(r.C({'count':len(vals),'id_count':1,'text_sha256':vals,'id_sha256':ids}))
   hit,count=s.ledger_matches(p,{vals[0],vals[18000],vals[-1]},set(ids),(len(vals),1))
   self.assertEqual(hit['text'],{vals[0],vals[18000],vals[-1]});self.assertEqual(hit['id'],set(ids))
if __name__=='__main__':unittest.main()
