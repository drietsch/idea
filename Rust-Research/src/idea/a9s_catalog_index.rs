//! A9s opt-in private complete fragment catalogue index. The existing A9r
//! full source replay remains an independently executable comparator/audit.
//! No original source text or witness payloads are added to the index.
//! Trusted sealed full-replay capability is minted only by A9r; the trusted
//! registry pin is minted only after exact committed Store link replay.
use super::{Book,Record,Res,Store,rec,a9r_catalog::{A9sFullReplay,FragmentCatalog,FragmentBody,Lexical,Incoming,Shape,CatalogEntry,fragment_body_sha}};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs::{self,File,OpenOptions},
  io::{self,Read,BufReader,BufWriter,Write},path::{Path,PathBuf}};
#[cfg(unix)]use std::os::unix::fs::{DirBuilderExt,OpenOptionsExt,PermissionsExt};

const SCHEMA:&str="idea-a9s-private-complete-fragment-index-v1";
const VALIDATOR_VERSION:&str="a9s-index-typed-integrity-v1";
const SOURCE_KEY:&str="a9r-fragment-catalog:ewt-r2.18-train-v1";
const INDEX_KEY:&str="a9s:private-fragment-index:ewt-r2.18-train-v1";
const GRAPH_ID_KEY:&str="a9s:private-fragment-index-graph-identity:v1";
const GRAPH_ID_SCHEMA:&str="idea-a9s-index-graph-identity-v1";
const INDEX_FILENAME:&str="PRIVATE-TYPED-INDEX.json";
const MAX_INDEX_BYTES:u64=256*1024*1024;
const IO_BUFFER:usize=1024*1024;
const FULL_BODIES:usize=43_352;const FULL_WITNESSES:usize=46_558;
const REUSABLE_BODIES:usize=233;const REUSABLE_WITNESSES:usize=673;
const FILES:[(&str,&str,u64);6]=[
 ("PRIVATE-FRAGMENTS.json","005630f2cfdff85870973236e3accc928cb046b4a90edb14813f5f58f8aebab9",347_251_743),
 ("AGGREGATE.json","2bc34e2c62ff0c1996b36948c8a8008973028e608c4d81958acd3a396941f449",144_270),
 ("RECEIPT.json","ba4ad35b4906dcfd73ca6b57596f008e855b8803eebf757396ab7d3e37993d63",1_244),
 ("PRIVATE-REUSABLE-FRAGMENTS.json","43b7dba23d796019e9837b851fe0706f5cce1f261331385203ec883f2e6a6f78",2_464_488),
 ("PRIVATE-REUSABLE-REVIEW.json","bcdab58b2bc972b99c7505ced5331617295d272da1a5cb696c2624d79a76c16c",444),
 ("EWT-LICENSE.txt","b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7",20_014)
];

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct ArtifactPin{sha256:String,bytes:u64}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Context{
    graph_identity_sha256:String,
    source_record_key:String,
    source_record_sha256:String,
    validator_version:String,
    validator_build_sha256:String,
    source_files:BTreeMap<String,ArtifactPin>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Counts{
    bodies:usize,witnesses:usize,reusable:usize,reusable_witnesses:usize,nonadmitting:usize,
    fewer_than_two_docs:usize,insufficient_slot_diversity:usize,
    group_counts:Vec<Group>,interface_counts:Vec<Interface>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Group{kind:String,abstraction:String,admission:String,count:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Interface{kind:String,admission:String,open_incoming_count:usize,open_outgoing_count:usize,closed_basic_star_count:usize,slot_arity:usize,count:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct FullReplayReceipt{
    // This committed receipt is derived by the actual full A9r validator.
    // It is not re-inferred or asserted by the index loader.
    context:Context,
    full_reaggregation_receipt_sha256:String,
    entry_set_sha256:String,
    counts:Counts,
}
// Non-deserializable, private. The production constructor below consumes
// a sealed A9r full-replay capability, never a generic FragmentCatalog.
struct FullReplayValidated{receipt:FullReplayReceipt,catalog:FragmentCatalog}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Index{
    schema:String,
    full_replay:FullReplayReceipt,
    entries:BTreeMap<String,CatalogEntry>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct RegistryPin{
    schema:String,
    full_replay:FullReplayReceipt,
    index_sha256:String,index_bytes:u64,
}
// Only exact committed Store lookup issues this capability, after graph
// identity, source registry and immutable index link replay. No Deserialize
// implementation or caller trust flag.
struct TrustedRegistryPin{pin:RegistryPin}

fn require(c:bool,e:&str)->Res<()>{if c{Ok(())}else{Err(e.to_owned().into())}}
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn raw(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn current_files()->BTreeMap<String,ArtifactPin>{
 FILES.into_iter().map(|(n,h,b)|(n.into(),ArtifactPin{sha256:h.into(),bytes:b})).collect()
}
fn frozen_context(c:&Context)->Res<()>{
 require(hash(&c.graph_identity_sha256)&&hash(&c.source_record_sha256)&&hash(&c.validator_build_sha256)&&
     c.source_record_key==SOURCE_KEY&&c.validator_version==VALIDATOR_VERSION&&c.source_files==current_files(),
     "wrong graph/source/index validator context")
}
fn canonical(v:&Value,out:&mut Vec<u8>)->Res<()>{
 match v {
 Value::Object(m)=>{out.push(b'{');let mut pairs=m.iter().collect::<Vec<_>>();pairs.sort_by(|a,b|a.0.cmp(b.0));
  for (i,(k,v)) in pairs.into_iter().enumerate(){if i>0{out.push(b',')}serde_json::to_writer(&mut *out,k)?;out.push(b':');canonical(v,out)?;}
  out.push(b'}');}
 Value::Array(a)=>{out.push(b'[');for(i,v)in a.iter().enumerate(){if i>0{out.push(b',')}canonical(v,out)?;}out.push(b']');}
 _=>serde_json::to_writer(out,v)?,
 }Ok(())
}
fn validator_build_sha()->String{
 // This is an exact algorithm/source+dependency-lock identity, not a
 // caller-supplied digest or self-reported version. Changed code invalidates
 // an old index, even if a semantic compatibility claim were plausible.
 let mut d=Sha256::new();d.update(b"idea-a9s-validator-source-lock-v1\0");
 for bytes in [include_bytes!("a9s_catalog_index.rs").as_slice(),include_bytes!("a9r_catalog.rs").as_slice(),
               include_bytes!("../../Cargo.lock").as_slice()]{
   d.update((bytes.len() as u64).to_be_bytes());d.update(bytes);
 }
 format!("{:x}",d.finalize())
}
fn audit_receipt_digest(c:&Context,entries_sha:&str,counts:&Counts)->Res<String>{
 let mut bytes=Vec::new();canonical(&json!({"schema":"idea-a9s-full-source-audit-v1","context":c,
   "entry_set_sha256":entries_sha,"counts":counts,"full_source_witness_reaggregation_performed":true,
   "source_custodian_authentication_not_performed_by_runtime":true}),&mut bytes)?;
 Ok(raw(&bytes))
}
fn capability_from_a9r(cap:A9sFullReplay,context:Context)->Res<FullReplayValidated>{
 let(source_record_sha256,catalog)=cap.into_verified_parts();
 frozen_context(&context)?;
 require(source_record_sha256==context.source_record_sha256,"full replay capability source registry mismatch")?;
 let(h,counts)=index_integrity(&catalog.entries)?;full_counts(&counts)?;
 let full_reaggregation_receipt_sha256=audit_receipt_digest(&context,&h,&counts)?;
 Ok(FullReplayValidated{receipt:FullReplayReceipt{context,full_reaggregation_receipt_sha256,entry_set_sha256:h,counts},catalog})
}
fn shape(s:&Shape)->bool{
 matches!(s.upos.as_str(),"ADJ"|"ADP"|"ADV"|"AUX"|"CCONJ"|"DET"|"INTJ"|"NOUN"|"NUM"|"PART"|"PRON"|"PROPN"|"PUNCT"|"SCONJ"|"SYM"|"VERB"|"X")&&
 !s.xpos.is_empty()&&s.xpos!="_"&&s.feats.iter().all(|(k,v)|!k.is_empty()&&!v.is_empty())
}
fn rel(s:&str)->bool{
 !s.is_empty()&&s.split(':').all(|part|{
 let mut b=part.bytes();b.next().is_some_and(|x|x.is_ascii_lowercase())&&b.all(|x|x.is_ascii_lowercase()||x.is_ascii_digit())})
}
// The typed index cannot reconstruct original complete source stars. It checks
// local structural consistency and pins the historical whole-source replay.
fn body_valid(b:&FragmentBody)->Res<BTreeSet<String>>{
 let n=b.vertices.len();
 require((1..=4).contains(&n)&&b.scope=="unresolved"&&!b.semantic_claim&&b.complete_basic_stars_only&&
     matches!(b.abstraction.as_str(),"literal"|"abstract")&&b.edges.len()==n-1,
     "bad indexed fragment domain or semantic claim")?;
 let mut parents=BTreeMap::new();let mut slots=BTreeSet::new();
 for e in &b.edges{require(e.child<n&&e.head<n&&e.child!=e.head&&rel(&e.relation)&&e.relation!="root"&&
     parents.insert(e.child,(e.head,e.relation.as_str())).is_none(),"bad indexed edge")?;}
 let mut roots=0usize;
 let protected_rel=|r:&str|matches!(r.split(':').next().unwrap_or(""),"neg"|"mark"|"case"|"ref"|"acl"|"advcl"|"ccomp"|"xcomp"|"conj"|"cc"|"det"|"nummod"|"obl"|"vocative"|"discourse"|"expl");
 for(i,v)in b.vertices.iter().enumerate(){
  require(v.vertex==i&&shape(&v.shape),"bad indexed vertex")?;
  let relation=match &v.incoming{Incoming::Consumed{relation,..}|Incoming::Root{relation}|Incoming::Open{relation,..}=>relation};
  require((matches!(v.shape.upos.as_str(),"NOUN"|"ADJ")&&!protected_rel(relation))||v.protected,"indexed protected shape marker missing")?;
  match &v.lexical {
   Lexical::Literal{lemma_sha256}=>require(hash(lemma_sha256)&&(b.abstraction=="literal"||v.protected),"bad indexed literal")?,
   Lexical::Slot{slot}=>{require(*slot==i&&!v.protected&&!protected_rel(relation)&&matches!(v.shape.upos.as_str(),"NOUN"|"ADJ")&&b.abstraction=="abstract"&&slots.insert(i.to_string()),"bad indexed lexical slot")?;}
  }
  match &v.incoming{
   Incoming::Consumed{head_vertex,relation}=>require(parents.get(&i)==Some(&(*head_vertex,relation.as_str())),"consumed indexed incoming mismatch")?,
   Incoming::Root{relation}=>{require(relation=="root"&&!parents.contains_key(&i),"bad indexed root")?;roots+=1;}
   Incoming::Open{relation,endpoint_shape,..}=>require(rel(relation)&&relation!="root"&&shape(endpoint_shape)&&!parents.contains_key(&i),"bad indexed open incoming")?,
  }
  require(v.outbound_open.len()+b.edges.iter().filter(|e|e.head==i).count()<=63&&v.outbound_open.iter().all(|p|p.state=="open"&&rel(&p.relation)&&p.relation!="root"&&shape(&p.endpoint_shape))&&
      v.outbound_state==if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"},"bad indexed outbound star")?;
  let mut seen=BTreeSet::new();let mut j=i;while let Some((head,_))=parents.get(&j){require(seen.insert(j),"indexed internal cycle")?;j=*head;}
 }
 require(roots<=1&&b.edges.windows(2).all(|p|p[0].child<p[1].child)&&
     (b.abstraction!="abstract"||!slots.is_empty()),"indexed root or abstraction contract")?;
 // Canonical source order lists every i<j, and non-neighboring local
 // vertices cannot be adjacent in the original sequence.
 let mut k=0;
 for i in 0..n{for j in i+1..n{
  let p=b.order_pairs.get(k).ok_or("missing indexed ordering pair")?;
  require(p.before==i&&p.after==j&&(!p.adjacent||j==i+1),"indexed relative order mismatch")?;k+=1;
 }}
 require(b.order_pairs.len()==k,"extra indexed ordering pair")?;
 let max=(0..n).map(|i|b.edges.iter().filter(|e|e.head==i).count()).max().unwrap_or(0);
 let kind=match n{1 if roots==1=>"root_singleton",2=>"edge",3 if max==1=>"chain2",3 if max==2=>"star2",4 if max==3=>"star3",_=>return Err("indexed projection family mismatch".into())};
 require(b.kind==kind,"indexed projection kind mismatch")?;
 Ok(slots)
}
fn index_integrity(entries:&BTreeMap<String,CatalogEntry>)->Res<(String,Counts)>{
 require(!entries.is_empty()&&entries.len()<=FULL_BODIES,"index body denominator out of domain")?;
 let mut all_witnesses=BTreeSet::new();let mut groups=BTreeMap::<(String,String,String),usize>::new();
 let mut interfaces=BTreeMap::<(String,String,usize,usize,usize,usize),usize>::new();
 let mut c=Counts{bodies:entries.len(),witnesses:0,reusable:0,reusable_witnesses:0,nonadmitting:0,
    fewer_than_two_docs:0,insufficient_slot_diversity:0,group_counts:vec![],interface_counts:vec![]};
 let mut dig=Sha256::new();dig.update(b"idea-a9s-entry-set-v1\0");
 for(id,e)in entries{
   require(hash(id)&&fragment_body_sha(&e.body)?==*id,"indexed body SHA mismatch")?;
   let slots=body_valid(&e.body)?;
   let s=&e.support;
   require(s.witness_count==e.witness_sha256.len()&&s.witness_count>0&&s.document_count>0&&s.document_count<=s.witness_count&&
       s.slots.keys().cloned().collect::<BTreeSet<_>>()==slots&&e.witness_sha256.windows(2).all(|p|p[0]<p[1]),"indexed support denominator/order mismatch")?;
   for w in &e.witness_sha256{require(hash(w)&&all_witnesses.insert(w),"duplicate or malformed indexed witness ID")?;}
   for v in s.slots.values(){require(v.doc_count==s.document_count&&v.lemma_count>0&&v.lemma_count<=s.witness_count&&
       v.cross_doc_distinct==(v.doc_count>=2&&v.lemma_count>=2),"indexed slot support inconsistency")?;}
   let reusable=s.document_count>=2&&s.slots.values().all(|v|v.cross_doc_distinct);
   require(reusable==s.reusable,"indexed reuse flag mismatch")?;
   c.witnesses+=s.witness_count;require(c.witnesses<=FULL_WITNESSES,"index witness bound")?;
   c.fewer_than_two_docs+=usize::from(s.document_count<2);
   c.insufficient_slot_diversity+=usize::from(s.slots.values().any(|v|!v.cross_doc_distinct));
   if reusable{c.reusable+=1;c.reusable_witnesses+=s.witness_count}else{c.nonadmitting+=1}
   let admission=if reusable{"reusable"}else{"not_admitting"};
   *groups.entry((e.body.kind.clone(),e.body.abstraction.clone(),admission.into())).or_default()+=1;
   let v=&e.body.vertices;
   *interfaces.entry((e.body.kind.clone(),admission.into(),
       v.iter().filter(|v|matches!(&v.incoming,Incoming::Open{..})).count(),
       v.iter().map(|v|v.outbound_open.len()).sum(),
       v.iter().filter(|v|v.outbound_state=="closed_complete_basic_star").count(),s.slots.len())).or_default()+=1;
   let mut b=Vec::new();canonical(&json!([id,id,&e.support,&e.witness_sha256]),&mut b)?;
   dig.update((b.len() as u64).to_be_bytes());dig.update(&b);
 }
 c.group_counts=groups.into_iter().map(|((kind,abstraction,admission),count)|Group{kind,abstraction,admission,count}).collect();
 c.interface_counts=interfaces.into_iter().map(|((kind,admission,open_incoming_count,open_outgoing_count,closed_basic_star_count,slot_arity),count)|
    Interface{kind,admission,open_incoming_count,open_outgoing_count,closed_basic_star_count,slot_arity,count}).collect();
 Ok((format!("{:x}",dig.finalize()),c))
}
fn full_counts(c:&Counts)->Res<()>{
 require((c.bodies,c.witnesses,c.reusable,c.reusable_witnesses,c.nonadmitting,c.fewer_than_two_docs,c.insufficient_slot_diversity)
 ==(FULL_BODIES,FULL_WITNESSES,REUSABLE_BODIES,REUSABLE_WITNESSES,FULL_BODIES-REUSABLE_BODIES,43_118,12_997),
 "indexed complete catalogue denominator mismatch")
}
fn compare_aggregate(a:&Value,c:&Counts)->Res<()>{
 require(a["catalog_count"]==c.bodies&&a["witness_count"]==c.witnesses&&
    a["counts"]["by_kind_abstraction_admission"]==serde_json::to_value(&c.group_counts)?&&
    a["counts"]["by_interface_and_slot_arity"]==serde_json::to_value(&c.interface_counts)?&&
    a["counts"]["support_failure_counts_nonexclusive"]==json!({"fewer_than_two_documents":c.fewer_than_two_docs,"insufficient_cross_doc_slot_diversity":c.insufficient_slot_diversity}),
    "indexed anonymous aggregate differs from frozen source")
}
fn check_receipt_and_index(index:&Index,pin:&RegistryPin,current:&Context)->Res<()>{
 require(index.schema==SCHEMA&&pin.schema==SCHEMA&&index.full_replay==pin.full_replay&&
     &pin.full_replay.context==current&&hash(&pin.full_replay.full_reaggregation_receipt_sha256)&&
     hash(&pin.full_replay.entry_set_sha256)&&hash(&pin.index_sha256)&&pin.index_bytes>0&&pin.index_bytes<=MAX_INDEX_BYTES,
     "stale or different graph/validator/source index pin")?;
 let(h,c)=index_integrity(&index.entries)?;
 require(h==pin.full_replay.entry_set_sha256&&c==pin.full_replay.counts&&
     audit_receipt_digest(current,&h,&c)?==pin.full_replay.full_reaggregation_receipt_sha256,
     "typed index integrity or full-audit binding mismatch")
}
fn create_from_full(cap:FullReplayValidated)->Res<Index>{
 frozen_context(&cap.receipt.context)?;
 let source=&cap.receipt.context.source_files;
 require(cap.catalog.catalog_sha256==source["PRIVATE-FRAGMENTS.json"].sha256&&
     cap.catalog.aggregate_sha256==source["AGGREGATE.json"].sha256&&
     cap.catalog.receipt_sha256==source["RECEIPT.json"].sha256&&hash(&cap.receipt.full_reaggregation_receipt_sha256),
     "full replay capability source mismatch")?;
 let(h,c)=index_integrity(&cap.catalog.entries)?;full_counts(&c)?;
 require(h==cap.receipt.entry_set_sha256&&c==cap.receipt.counts&&
         audit_receipt_digest(&cap.receipt.context,&h,&c)?==cap.receipt.full_reaggregation_receipt_sha256,
         "full replay capability entry binding mismatch")?;
 Ok(Index{schema:SCHEMA.into(),full_replay:cap.receipt,entries:cap.catalog.entries})
}

fn private_directory(path:&Path,names:&BTreeSet<String>)->Res<()>{
 let m=fs::symlink_metadata(path)?;require(m.file_type().is_dir(),"indexed directory not regular")?;
 #[cfg(unix)]{require(m.permissions().mode()&0o077==0,"indexed directory is not owner-private")?;}
 let mut actual=BTreeSet::new();
 for e in fs::read_dir(path)?{let e=e?;let n=e.file_name().into_string().map_err(|_|"invalid index companion filename")?;actual.insert(n);}
 require(&actual==names,"unexpected indexed companion membership")
}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Stamp{
 len:u64,modified:std::time::SystemTime,
 #[cfg(unix)] dev:u64,#[cfg(unix)] ino:u64,#[cfg(unix)] mode:u32,
 #[cfg(unix)] ctime:i64,#[cfg(unix)] ctime_nsec:i64,
}
fn stamp(m:&fs::Metadata)->Res<Stamp>{
 #[cfg(unix)]use std::os::unix::fs::MetadataExt;
 Ok(Stamp{len:m.len(),modified:m.modified()?,
  #[cfg(unix)]dev:m.dev(),#[cfg(unix)]ino:m.ino(),#[cfg(unix)]mode:m.permissions().mode(),
  #[cfg(unix)]ctime:m.ctime(),#[cfg(unix)]ctime_nsec:m.ctime_nsec()})
}
fn path_stamp(path:&Path)->Res<Stamp>{stamp(&fs::symlink_metadata(path)?)}
fn source_stamps(path:&Path,names:&BTreeSet<String>)->Res<BTreeMap<String,Stamp>>{
 private_directory(path,names)?;
 names.iter().map(|n|Ok((n.clone(),path_stamp(&path.join(n))?))).collect()
}
fn private_file(path:&Path,pin:&ArtifactPin)->Res<File>{
 let m=fs::symlink_metadata(path)?;
 require(m.file_type().is_file()&&m.len()==pin.bytes&&hash(&pin.sha256),"indexed artifact file type/size mismatch")?;
 #[cfg(unix)]{require(m.permissions().mode()&0o077==0,"indexed artifact not owner-private")?;}
 let f=File::open(path)?;let d=f.metadata()?;
 require(d.is_file()&&d.len()==pin.bytes,"indexed descriptor changed")?;
 #[cfg(unix)]{use std::os::unix::fs::MetadataExt;
   require(m.dev()==d.dev()&&m.ino()==d.ino()&&d.permissions().mode()&0o077==0,"indexed descriptor identity/mode changed")?;
 }
 Ok(f)
}
struct HashReader<R>{inner:R,hasher:Sha256,n:u64}
impl<R:Read> Read for HashReader<R>{
 fn read(&mut self,b:&mut [u8])->io::Result<usize>{let n=self.inner.read(b)?;self.hasher.update(&b[..n]);self.n+=n as u64;Ok(n)}
}
fn hash_file(path:&Path,pin:&ArtifactPin)->Res<()>{
 let f=private_file(path,pin)?;let before=stamp(&f.metadata()?)?;let mut r=HashReader{inner:BufReader::with_capacity(IO_BUFFER,f),hasher:Sha256::new(),n:0};
 let n=io::copy(&mut (&mut r).take(pin.bytes+1),&mut io::sink())?;
 require(before==stamp(&r.inner.get_ref().metadata()?)?&&before==path_stamp(path)?&&n==pin.bytes&&r.n==pin.bytes&&format!("{:x}",r.hasher.finalize())==pin.sha256,"indexed exact source/sidecar bytes or identity changed")
}
fn check_source_bytes(path:&Path,source:&BTreeMap<String,ArtifactPin>)->Res<(Value,BTreeMap<String,Stamp>)>{
 let names=source.keys().cloned().collect();let before=source_stamps(path,&names)?;
 // Current full catalogue is only byte-hashed on this path. Never parse
 // source witness JSON here, and never reconstruct original source text.
 for(name,pin)in source{hash_file(&path.join(name),pin)?;}
 let p=source.get("AGGREGATE.json").ok_or("missing index aggregate pin")?;
 require(p.bytes<=1024*1024,"indexed source aggregate byte bound")?;
 let f=private_file(&path.join("AGGREGATE.json"),p)?;let mut b=Vec::new();f.take(p.bytes+1).read_to_end(&mut b)?;
 require(b.len()==p.bytes as usize&&raw(&b)==p.sha256,"indexed aggregate changed while reading")?;
 require(before==source_stamps(path,&names)?,"source identity changed during exact byte check")?;
 Ok((serde_json::from_slice(&b)?,before))
}
fn read_index(path:&Path,pin:&ArtifactPin)->Res<Index>{
 require(pin.bytes<=MAX_INDEX_BYTES,"index byte bound")?;
 hash_file(path,pin)?;
 let f=private_file(path,pin)?;let before=stamp(&f.metadata()?)?;let mut r=HashReader{inner:f,hasher:Sha256::new(),n:0};
 let index={let mut d=serde_json::Deserializer::from_reader(BufReader::with_capacity(IO_BUFFER,(&mut r).take(pin.bytes+1)));let x=Index::deserialize(&mut d)?;d.end()?;x};
 require(before==stamp(&r.inner.metadata()?)?&&before==path_stamp(path)?&&r.n==pin.bytes&&format!("{:x}",r.hasher.finalize())==pin.sha256,"index bytes or identity changed during parse")?;
 Ok(index)
}
// Read-only cold path. The pin originates from exact committed Grafeo
// registry replay; current context, source directory and validator build
// arise from this Store, never caller input.
fn cold_load(source_dir:&Path,index_dir:&Path,trusted:&TrustedRegistryPin,current:&Context)->Res<(FragmentCatalog,Value)>{
 frozen_context(current)?;
 let p=&trusted.pin;
 require(&p.full_replay.context==current&&p.schema==SCHEMA,"index graph or validator context stale")?;
 let(aggregate,source_snapshot)=check_source_bytes(source_dir,&current.source_files)?;
 private_directory(index_dir,&BTreeSet::from([INDEX_FILENAME.into()]))?;
 let index_path=index_dir.join(INDEX_FILENAME);
 let index_snapshot=path_stamp(&index_path)?;
 let index=read_index(&index_path,&ArtifactPin{sha256:p.index_sha256.clone(),bytes:p.index_bytes})?;
 check_receipt_and_index(&index,p,current)?;full_counts(&p.full_replay.counts)?;
 compare_aggregate(&aggregate,&p.full_replay.counts)?;
 require(source_snapshot==source_stamps(source_dir,&current.source_files.keys().cloned().collect())?&&index_snapshot==path_stamp(&index_path)?,
     "source/index identity changed during indexed replay")?;
 private_directory(index_dir,&BTreeSet::from([INDEX_FILENAME.into()]))?;
 let files=&current.source_files;
 let catalogue=FragmentCatalog{catalog_sha256:files["PRIVATE-FRAGMENTS.json"].sha256.clone(),
    aggregate_sha256:files["AGGREGATE.json"].sha256.clone(),receipt_sha256:files["RECEIPT.json"].sha256.clone(),entries:index.entries};
 let status=status_from_pin(p,false);
 Ok((catalogue,status))
}
// Builder writes only owner-private uncommitted sidecar and returns a pin.
// Store commits the exact linked immutable pin only after this replay.
// Uncommitted sidecars cannot supply trusted registry evidence.
struct TempIndexDir<'a>{path:&'a Path,active:bool}
impl Drop for TempIndexDir<'_>{fn drop(&mut self){if self.active{let _=fs::remove_dir_all(self.path);}}}
fn write_uncommitted_index(cap:FullReplayValidated,source_dir:&Path,temp_dir:&Path,dest:&Path)->Res<RegistryPin>{
 let index=create_from_full(cap)?;
 let(aggregate,source_snapshot)=check_source_bytes(source_dir,&index.full_replay.context.source_files)?;
 compare_aggregate(&aggregate,&index.full_replay.counts)?;
 require(index.schema==SCHEMA&&fs::symlink_metadata(dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),"invalid or existing index destination")?;
 let mut dir=fs::DirBuilder::new();#[cfg(unix)]{dir.mode(0o700);}dir.create(temp_dir)?;
 let mut temp_guard=TempIndexDir{path:temp_dir,active:true};
 let mut options=OpenOptions::new();options.create_new(true).write(true);#[cfg(unix)]{options.mode(0o600);}
 let path=temp_dir.join(INDEX_FILENAME);let f=options.open(&path)?;
 let mut writer=BufWriter::with_capacity(IO_BUFFER,f);
 serde_json::to_writer(&mut writer,&index)?;writer.write_all(b"\n")?;writer.flush()?;writer.get_ref().sync_all()?;drop(writer);
 let size=fs::metadata(&path)?.len();require(size>0&&size<=MAX_INDEX_BYTES,"new index byte limit")?;
 // Only the just-created private file is hashed without an expected prior
 // pin; immediately bind the exact raw bytes and replay the typed index.
 let mut r=HashReader{inner:BufReader::with_capacity(IO_BUFFER,File::open(&path)?),hasher:Sha256::new(),n:0};io::copy(&mut r,&mut io::sink())?;
 require(r.n==size,"new index length changed")?;
 let p=RegistryPin{schema:SCHEMA.into(),full_replay:index.full_replay.clone(),index_sha256:format!("{:x}",r.hasher.finalize()),index_bytes:size};
 let replay=read_index(&path,&ArtifactPin{sha256:p.index_sha256.clone(),bytes:size})?;
 check_receipt_and_index(&replay,&p,&index.full_replay.context)?;
 require(index==replay,"index staged write not exact")?;
 require(source_snapshot==source_stamps(source_dir,&index.full_replay.context.source_files.keys().cloned().collect())?,"source identity changed during index build")?;
 #[cfg(unix)]{File::open(temp_dir)?.sync_all()?;}
 require(fs::symlink_metadata(dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),"index destination changed")?;
 fs::rename(temp_dir,dest)?;temp_guard.active=false;
 #[cfg(unix)]{File::open(dest.parent().filter(|x|!x.as_os_str().is_empty()).unwrap_or(Path::new(".")))?.sync_all()?;}
 Ok(p)
}

fn status_from_pin(pin:&RegistryPin,full_this_load:bool)->Value{
 let r=&pin.full_replay;let c=&r.counts;
 json!({
   "schema":"idea-a9s-private-index-status-v1",
   "status":"registered_reviewed_private_fragment_index",
   "runtime_current_source_byte_hashes_verified":true,
   "runtime_typed_index_integrity_verified":true,
   "historical_full_source_reaggregation_receipt_bound":true,
   "full_source_witness_reaggregation_performed_this_load":full_this_load,
   "runtime_original_source_authentication":false,
   "human_semantics_acquired":false,"world_commitment":false,
   "private_sidecar_required":true,"nonadmitting_alternatives_retained":true,
   "graph_identity_bound":true,"source_registry_bound":true,
   "source_record_sha256":r.context.source_record_sha256,
   "source_catalog_sha256":r.context.source_files["PRIVATE-FRAGMENTS.json"].sha256,
   "source_aggregate_sha256":r.context.source_files["AGGREGATE.json"].sha256,
   "source_receipt_sha256":r.context.source_files["RECEIPT.json"].sha256,
   "index_sha256":pin.index_sha256,"index_bytes":pin.index_bytes,
   "validator_version":r.context.validator_version,"validator_build_sha256":r.context.validator_build_sha256,
   "full_reaggregation_receipt_sha256":r.full_reaggregation_receipt_sha256,
   "entry_set_sha256":r.entry_set_sha256,
   "full_body_count":c.bodies,"full_witness_count":c.witnesses,
   "reusable_body_count":c.reusable,"reusable_witness_count":c.reusable_witnesses,
   "nonadmitting_body_count":c.nonadmitting
 })
}
fn identity_record(id:&str)->Record{
 rec("IdeaA9sGraphIdentity",json!({"schema":GRAPH_ID_SCHEMA,"graph_identity_sha256":id}),&[])
}
fn index_record(pin:&RegistryPin)->Res<Record>{
 Ok(rec("IdeaA9sPrivateCatalogueIndex",serde_json::to_value(pin)?,
    &[("DERIVED_FROM",SOURCE_KEY),("BOUND_TO_GRAPH_IDENTITY",GRAPH_ID_KEY)]))
}
fn context_for_graph(id:&str,source_record_sha256:String)->Context{
 Context{graph_identity_sha256:id.into(),source_record_key:SOURCE_KEY.into(),source_record_sha256,
     validator_version:VALIDATOR_VERSION.into(),validator_build_sha256:validator_build_sha(),source_files:current_files()}
}
fn current_identity()->Res<String>{
 // getrandom is the existing IDEA dependency used by its local web session.
 // Store only SHA of fresh entropy, never raw entropy or caller-selected IDs.
 let mut b=[0u8;32];getrandom::fill(&mut b).map_err(|e|format!("private index graph identity entropy: {e}"))?;Ok(raw(&b))
}
impl Store{
 fn a9s_catalog_dir(&self)->PathBuf{
    let mut path=self.db_path.as_os_str().to_os_string();path.push(".a9s-fragment-index-private");PathBuf::from(path)
 }
 fn a9s_registry_pin(&self)->Res<Option<(TrustedRegistryPin,Context,PathBuf)>>{
    match(self.book.get(GRAPH_ID_KEY),self.book.get(INDEX_KEY)){
      (None,None)=>Ok(None),
      (Some(identity),Some(registry))=>{
        let id=identity.value["graph_identity_sha256"].as_str().ok_or("missing committed private index graph identity")?;
        require(hash(id)&&identity==&identity_record(id),"committed private index graph identity mismatch")?;
        let pin:RegistryPin=serde_json::from_value(registry.value.clone()).map_err(|_|"committed private index registry schema mismatch")?;
        require(registry==&index_record(&pin)?,"committed private index graph links or registry record mismatch")?;
        let(source_record,source_dir)=self.a9r_catalog_index_context()?.ok_or("committed private index source registry missing")?;
        let current=context_for_graph(id,source_record);frozen_context(&current)?;
        require(pin.schema==SCHEMA&&pin.full_replay.context==current&&hash(&pin.index_sha256)&&
          pin.index_bytes>0&&pin.index_bytes<=MAX_INDEX_BYTES&&
          audit_receipt_digest(&current,&pin.full_replay.entry_set_sha256,&pin.full_replay.counts)?==pin.full_replay.full_reaggregation_receipt_sha256,
          "committed private index graph/source/validator/full-replay pin mismatch")?;
        full_counts(&pin.full_replay.counts)?;
        Ok(Some((TrustedRegistryPin{pin},current,source_dir)))
      }
      _=>Err("incomplete committed private index registry/graph identity".into()),
    }
 }
 /// Opt-in private index construction. No path, trust flag, source claim or
 /// caller-supplied catalogue is accepted. An existing exact index is an
 /// idempotent cold verification, not a new source acquisition.
 pub fn a9s_catalog_build(&mut self)->Res<Value>{
    if self.book.contains_key(INDEX_KEY)||self.book.contains_key(GRAPH_ID_KEY){
       let mut current=self.a9s_catalog_status()?;
       current["inserted"]=json!(0);current["new_index_created"]=json!(false);return Ok(current)
    }
    let dest=self.a9s_catalog_dir();
    require(fs::symlink_metadata(&dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),
       "unregistered private index companion already exists; explicit audited repair required")?;
    let(source_record,source_dir)=self.a9r_catalog_index_context()?.ok_or("exact private A9r source catalogue must first be registered")?;
    // This is the only production mint path. It intentionally does not read
    // A9r's in-memory cache or any compact-only artefact as authority.
    let cap=self.a9r_catalog_full_replay_for_index()?.ok_or("full private A9r source replay unavailable")?;
    let id=current_identity()?;let current=context_for_graph(&id,source_record);
    let sealed=capability_from_a9r(cap,current)?;
    let mut tmp=dest.as_os_str().to_os_string();tmp.push(format!(".build-{}",std::process::id()));let tmp=PathBuf::from(tmp);
    let pin=write_uncommitted_index(sealed,&source_dir,&tmp,&dest)?;
    // The source sidecar was independently verified before/while index
    // construction and checked again for replacement before atomic rename.
    // The committed index pointer and graph identity appear together.
    let inserted=self.append(Book::from([
       (GRAPH_ID_KEY.into(),identity_record(&id)),
       (INDEX_KEY.into(),index_record(&pin)?)
    ]))?;
    require(inserted==2,"private index registry insertion denominator mismatch")?;
    let mut status=status_from_pin(&pin,true);
    status["inserted"]=json!(inserted);status["new_index_created"]=json!(true);
    Ok(status)
 }
 pub(crate) fn a9s_catalog_load_with_evidence(&self)->Res<Option<(FragmentCatalog,Value)>>{
    let Some((trusted,current,source))=self.a9s_registry_pin()?else{return Ok(None)};
    let pair=cold_load(&source,&self.a9s_catalog_dir(),&trusted,&current)?;
    Ok(Some(pair))
 }
 pub(crate) fn a9s_catalog_load(&self)->Res<Option<FragmentCatalog>>{
    Ok(self.a9s_catalog_load_with_evidence()?.map(|(catalog,_)|catalog))
 }
 pub fn a9s_catalog_status(&self)->Res<Value>{
    if let Some((_,status))=self.a9s_catalog_load_with_evidence()?{return Ok(status)}
    Ok(json!({"schema":"idea-a9s-private-index-status-v1","status":"a9s_catalog_index_not_registered",
      "a9r_source_registered":self.a9r_catalog_index_context()?.is_some(),
      "uncommitted_sidecar_present":fs::symlink_metadata(self.a9s_catalog_dir()).is_ok(),
      "runtime_typed_index_integrity_verified":false,"full_source_witness_reaggregation_performed_this_load":false,
      "human_semantics_acquired":false,"world_commitment":false}))
 }
 /// Truly independent original full derived-witness replay even if an index
 /// exists or its companion is stale. Never writes or repairs a registry.
 /// If current A9s refuses, report that explicitly alongside the full source
 /// audit; do not pretend a current index was verified.
 pub fn a9s_catalog_full_audit(&self)->Res<Value>{
    let Some(cap)=self.a9r_catalog_full_replay_for_index()?else{return Ok(json!({
       "status":"a9s_full_source_audit_not_registered","full_source_witness_reaggregation_performed_this_load":false,
       "index_matches_full_replay":false,"human_semantics_acquired":false,"world_commitment":false
    }))};
    let(source_record_sha256,full)=cap.into_verified_parts();
    let(h,c)=index_integrity(&full.entries)?;full_counts(&c)?;
    let comparison=match self.a9s_catalog_load_with_evidence(){
      Ok(None)=>"index_not_registered",
      Ok(Some((indexed,_)))=>{require(indexed==full,"indexed typed catalogue differs from actual full replay")?;"exact_index_matches_full_replay"},
      Err(_)=>"current_index_refused",
    };
    Ok(json!({"schema":"idea-a9s-full-source-audit-v1",
      "status":"verified_full_private_source_catalogue_audit",
      "source_record_sha256":source_record_sha256,"source_catalog_sha256":full.catalog_sha256,
      "source_aggregate_sha256":full.aggregate_sha256,"source_receipt_sha256":full.receipt_sha256,
      "entry_set_sha256":h,"full_body_count":c.bodies,"full_witness_count":c.witnesses,
      "reusable_body_count":c.reusable,"reusable_witness_count":c.reusable_witnesses,"nonadmitting_body_count":c.nonadmitting,
      "full_source_witness_reaggregation_performed_this_load":true,
      "index_comparison_status":comparison,"index_matches_full_replay":comparison=="exact_index_matches_full_replay",
      "runtime_original_source_authentication":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
}

#[cfg(test)]
#[path="a9s_catalog_index_tests.rs"]
mod authored_tests;
