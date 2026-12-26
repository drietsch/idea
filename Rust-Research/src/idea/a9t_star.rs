//! Exact private contextual edge-star evidence acquired from previously exposed
//! TRAIN only. The runtime verifies pinned custodian evidence, not the corpus.
//! Open ports constrain complete joins but never introduce edges or roots.
use super::{Book, Record, Res, Store, rec};
use super::a9r_catalog::{FragmentBody,Support,Shape,Lexical,Incoming,OpenPort,Edge,OrderPair,SlotSupport};
use super::a9t_wrapper::{WrapperCatalog,Alignment,SOURCE_SHA,LICENSE_SHA,PAYLOAD_SHA as WRAPPER_SHA,SCANNER_SHA as WRAPPER_SCANNER};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet}, fs::{self,File,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf}};
#[cfg(unix)] use std::os::unix::fs::{MetadataExt,PermissionsExt,OpenOptionsExt,DirBuilderExt};

pub(crate) const CATALOG_SHA:&str="63d732723729057de9bf1202a28aec00c4144673e99b5561cab5ca79ca61bd21";
pub(crate) const SCANNER_SHA:&str="d77ba3a3cc1e96a2d787f1bfca3d94a55a692797fbb049d8e43e14e42718fda8";
pub(crate) const PREREG_SHA:&str="c9e41f326ea8d5e07dc163ee36147247e44c401680fc35335b95325d0e7c71a8";
const SCHEMA:&str="idea-a9t-typed-star-catalog-v1";
const KEY:&str="a9t:private-star-catalog:ewt-r2.18-train-v1";
const WRAPPER_KEY:&str="a9t:private-wrapper-catalog:ewt-r2.18-train-v1";
const KIND:&str="IdeaA9tPrivateStarCatalog";
const PAYLOAD_LEN:u64=63_149_129;
const LICENSE_LEN:u64=20_014;
const JSON_NAME:&str="PRIVATE-STARS.json";
const LICENSE_NAME:&str="EWT-LICENSE.txt";
const SIDECAR:&str=".a9t-star-private";
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Context {
 Plain,
 Wrapper{variant_id:String,ordinal:usize,arity:usize,virtual_component:bool},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct StarEntry {
 pub(crate) body:FragmentBody,
 pub(crate) contexts:Vec<Context>,
 pub(crate) incoming_contexts:Vec<Option<Context>>,
 pub(crate) outbound_contexts:Vec<Vec<Context>>,
 pub(crate) support:Support,
 pub(crate) witness_sha256:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
pub(crate) struct StarCatalog{
 pub(crate) catalog_sha256:String,
 pub(crate) entries:BTreeMap<String,StarEntry>,
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Span {start:usize,end:usize}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Owner{
 id:String,span:Span,parent_row_sha256:String,complete_tree_sha256:String,
 alignment:String,component_span:Option<[usize;2]>,
}
#[derive(Clone,Debug,Deserialize,Serialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Token{
 id:usize,row_sha256:String,shape:Shape,lemma_sha256:String,form_sha256:String,
 head:usize,relation:String,context:Context,owner:Owner,
}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Star{center:Token,governor:Option<Token>,all_basic_children:Vec<Token>}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Witness{
 fragment_sha256:String,group:String,sentence_id_sha256:String,source_text_sha256:String,
 block_sha256:String,complete_tree_sha256:String,original_mapping:Vec<usize>,
 slot_lemma_sha256:BTreeMap<String,String>,complete_star_receipts:Vec<Star>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEntry{
 body:FragmentBody,contexts:Vec<Context>,incoming_contexts:Vec<Option<Context>>,outbound_contexts:Vec<Vec<Context>>,
 support:Support,witness_sha256:Vec<String>,witnesses:BTreeMap<String,Witness>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog{
 schema:String,source_sha256:String,license_sha256:String,scanner_sha256:String,prereg_sha256:String,
 wrapper_scanner_sha256:String, entries:BTreeMap<String,RawEntry>,
}
fn raw(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn hash(v:&impl Serialize)->Res<String>{Ok(raw(&serde_json::to_vec(&serde_json::to_value(v)?)?))}
fn valid_hash(s:&str)->bool{s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f'))}
fn req(x:bool,m:&str)->Res<()>{if x{Ok(())}else{Err(m.into())}}
impl StarEntry{
 pub(crate) fn fragment_id(&self)->Res<String>{
   hash(&json!({"body":self.body,"contexts":self.contexts,"incoming_contexts":self.incoming_contexts,"outbound_contexts":self.outbound_contexts}))
 }
}
type WrapperMap<'a>=BTreeMap<&'a str,&'a super::a9t_wrapper::WrapperVariant>;
fn verify_token(t:&Token,w:&Witness,wm:&WrapperMap<'_>)->Res<()>{
 req((1..=16).contains(&t.id)&&t.head<=16&&t.head!=t.id&&((t.head==0)==(t.relation=="root"))&&!t.relation.is_empty(),"source basic token structure mismatch")?;
 req([&t.row_sha256,&t.lemma_sha256,&t.form_sha256,&t.owner.id,&t.owner.parent_row_sha256].into_iter().all(|s|valid_hash(s)),"source token hash malformed")?;
 req(t.owner.complete_tree_sha256==w.complete_tree_sha256&&t.owner.span.start<t.owner.span.end&&t.owner.span.end<=1024,"parent span or complete tree mismatch")?;
 match &t.context{
  Context::Plain=>req(t.owner.alignment=="exact_partition"&&t.owner.component_span==Some([t.owner.span.start,t.owner.span.end])&&t.owner.parent_row_sha256==t.row_sha256,"plain source span ownership mismatch")?,
  Context::Wrapper{variant_id,ordinal,arity,virtual_component}=>{
   let v=wm.get(variant_id.as_str()).ok_or("star context absent from exact wrapper inventory")?;
   req(v.kind=="wrapper"&&*arity==v.components.len()&&*ordinal<*arity,"wrapper arity/context mismatch")?;
   let c=&v.components[*ordinal];let mut fs=BTreeMap::new();if c.feats!="_"{for p in c.feats.split('|'){let (k,z)=p.split_once('=').ok_or("malformed feature")?;req(fs.insert(k.into(),z.into()).is_none(),"duplicate feature")?;}}
   req((t.shape.upos.as_str(),t.shape.xpos.as_str(),&t.shape.feats)==(c.upos.as_str(),c.xpos.as_str(),&fs)&&raw(c.form.as_bytes())==t.form_sha256&&raw(c.lemma.as_bytes())==t.lemma_sha256,"typed wrapper component mismatch")?;
   let vw=v.witnesses.iter().find(|x|x.id==t.owner.id).ok_or("wrapper occurrence witness missing")?;
   req(vw.group==w.group&&vw.sentence_id_sha256==w.sentence_id_sha256&&vw.sentence_sha256==w.source_text_sha256&&vw.block_sha256==w.block_sha256&&vw.complete_tree_sha256==w.complete_tree_sha256&&vw.parent_row_sha256==t.owner.parent_row_sha256&&vw.span.start==t.owner.span.start&&vw.span.end==t.owner.span.end&&vw.component_ids.get(*ordinal).copied()==Some(t.id as u32)&&vw.component_rows.get(*ordinal)==Some(&t.row_sha256),"wrapper source occurrence/row not exact")?;
   match &v.alignment{
    Alignment::ExactPartition{ranges}=>{let r=&ranges[*ordinal];req(!virtual_component&&t.owner.alignment=="exact_partition"&&t.owner.component_span==Some([vw.span.start+r.start,vw.span.start+r.end]),"wrapper exact byte ownership mismatch")?;}
    Alignment::VirtualReplaceWhole=>req(*virtual_component&&t.owner.alignment=="virtual_replace_whole"&&t.owner.component_span.is_none(),"virtual component fake offset")?,
   }
  }
 }
 Ok(())
}
fn verify_witness(id:&str,e:&StarEntry,w:&Witness,wm:&WrapperMap<'_>)->Res<()>{
 req(w.fragment_sha256==id&&[&w.group,&w.sentence_id_sha256,&w.source_text_sha256,&w.block_sha256,&w.complete_tree_sha256].into_iter().all(|s|valid_hash(s)),"malformed source witness")?;
 let n=e.body.vertices.len();let ids=&w.original_mapping;
 req(ids.len()==n&&w.complete_star_receipts.len()==n&&ids.windows(2).all(|p|p[0]<p[1]),"invalid source projection")?;
 let mut seen=BTreeMap::<usize,&Token>::new();let mut edges=Vec::new();let mut slots=BTreeMap::new();
 for (i,s) in w.complete_star_receipts.iter().enumerate(){
  let t=&s.center;let v=&e.body.vertices[i];
  req(t.id==ids[i]&&v.vertex==i&&v.shape==t.shape&&e.contexts[i]==t.context,"source center/type mapping mismatch")?;
  for tok in std::iter::once(t).chain(s.governor.iter()).chain(s.all_basic_children.iter()){
    verify_token(tok,w,wm)?;
    if let Some(old)=seen.insert(tok.id,tok){req(old==tok,"contradictory source token in complete stars")?;}
  }
  req(s.governor.as_ref().map(|g|g.id).unwrap_or(0)==t.head&&s.all_basic_children.windows(2).all(|p|p[0].id<p[1].id)&&s.all_basic_children.iter().all(|c|c.head==t.id),"source head/child completeness shape mismatch")?;
  match (&v.lexical,e.body.abstraction.as_str()){
   (Lexical::Literal{lemma_sha256},_)=>req(lemma_sha256==&t.lemma_sha256,"literal source lemma mismatch")?,
   (Lexical::Slot{slot},"abstract")=>{
    req(*slot==i&&!v.protected&&t.context==Context::Plain&&matches!(t.shape.upos.as_str(),"NOUN"|"ADJ"),"unsupported abstract lexical slot")?;
    slots.insert(i.to_string(),t.lemma_sha256.clone());
   },
   _=>return Err("invalid fragment abstraction".into())
  }
  let (expected,ic)=if let Some(h)=ids.iter().position(|k|*k==t.head){
   edges.push(Edge{child:i,head:h,relation:t.relation.clone()});
   (Incoming::Consumed{head_vertex:h,relation:t.relation.clone()},None)
  }else if let Some(g)=&s.governor{
   (Incoming::Open{relation:t.relation.clone(),endpoint_shape:g.shape.clone(),child_before_head:t.id<g.id,adjacent:t.id.abs_diff(g.id)==1},Some(g.context.clone()))
  }else{(Incoming::Root{relation:"root".into()},None)};
  req(v.incoming==expected&&e.incoming_contexts[i]==ic,"source incoming contract mismatch")?;
  let cp:Vec<_>=s.all_basic_children.iter().filter(|c|!ids.contains(&c.id)).map(|c|(OpenPort{state:"open".into(),relation:c.relation.clone(),endpoint_shape:c.shape.clone(),child_before_head:c.id<t.id,adjacent:c.id.abs_diff(t.id)==1},c.context.clone())).collect();
  let tally=|pairs:Vec<(OpenPort,Context)>|{let mut b=BTreeMap::new();for p in pairs{*b.entry(p).or_insert(0usize)+=1;}b};
  req(v.outbound_open.len()==e.outbound_contexts[i].len()&&tally(cp)==tally(v.outbound_open.iter().cloned().zip(e.outbound_contexts[i].iter().cloned()).collect())&&v.outbound_state==if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"},"source outbound complete contextual multiset mismatch")?;
 }
 req(edges==e.body.edges&&edges.len()==n-1&&slots==w.slot_lemma_sha256,"source explicit edge or slot projection mismatch")?;
 let order=if n==2{vec![OrderPair{before:0,after:1,adjacent:ids[1].abs_diff(ids[0])==1}]}else{vec![]};
 req(order==e.body.order_pairs,"basic index order/adjacency mismatch")
}
fn supports(e:&StarEntry,w:&BTreeMap<String,Witness>)->Res<Support>{
 let groups=w.values().map(|w|w.group.as_str()).collect::<BTreeSet<_>>();
 let slots=e.body.vertices.iter().filter_map(|v|match v.lexical{Lexical::Slot{slot}=>Some(slot.to_string()),_=>None}).collect::<BTreeSet<_>>();
 let mut ss=BTreeMap::new();
 for k in slots{
  let mut gs=BTreeSet::new();let mut ls=BTreeSet::new();
  for v in w.values(){gs.insert(v.group.as_str());ls.insert(v.slot_lemma_sha256.get(&k).ok_or("slot evidence missing")?.as_str());}
  ss.insert(k,SlotSupport{doc_count:gs.len(),lemma_count:ls.len(),cross_doc_distinct:gs.len()>=2&&ls.len()>=2});
 }
 Ok(Support{document_count:groups.len(),witness_count:w.len(),reusable:groups.len()>=2&&ss.values().all(|x|x.cross_doc_distinct),slots:ss})
}
impl StarCatalog{
 fn from_pinned_bytes(bytes:&[u8],wrapper:&WrapperCatalog)->Res<Self>{
  req(bytes.len() as u64==PAYLOAD_LEN&&raw(bytes)==CATALOG_SHA,"star source payload SHA/length mismatch")?;
  let p:RawCatalog=serde_json::from_slice(bytes)?;
  req(p.schema==SCHEMA&&p.source_sha256==SOURCE_SHA&&p.license_sha256==LICENSE_SHA&&p.scanner_sha256==SCANNER_SHA&&p.prereg_sha256==PREREG_SHA&&p.wrapper_scanner_sha256==WRAPPER_SCANNER,"star source pin disagreement")?;
  let wm:WrapperMap<'_>=wrapper.variants.iter().map(|v|(v.id.as_str(),v)).collect();
  let mut entries=BTreeMap::new();let mut all_w=BTreeSet::new();let mut n_reuse=0;let mut w_reuse=0;
  for (id,v) in p.entries{
   let e=StarEntry{body:v.body,contexts:v.contexts,incoming_contexts:v.incoming_contexts,outbound_contexts:v.outbound_contexts,support:v.support,witness_sha256:v.witness_sha256};
   let n=e.body.vertices.len();
   req((n==1||n==2)&&e.body.kind==if n==1{"root_singleton"}else{"edge"},"invalid contextual projection family")?;
   req(e.contexts.len()==n&&e.incoming_contexts.len()==n&&e.outbound_contexts.len()==n&&e.body.complete_basic_stars_only&&!e.body.semantic_claim&&e.body.scope=="unresolved"&&matches!(e.body.abstraction.as_str(),"literal"|"abstract"),"invalid contextual star domain")?;
   req(e.contexts.iter().chain(e.incoming_contexts.iter().flatten()).chain(e.outbound_contexts.iter().flatten()).any(|x|x!=&Context::Plain),"plain-only projection")?;
   req(e.fragment_id()?==id&&!v.witnesses.is_empty()&&e.witness_sha256.iter().eq(v.witnesses.keys()),"star ID or witness inventory mismatch")?;
   for (k,w) in &v.witnesses{
    req(hash(w)?==*k&&all_w.insert(k.clone()),"duplicate or substituted source witness")?;
    verify_witness(&id,&e,w,&wm)?;
   }
   req(supports(&e,&v.witnesses)?==e.support,"contextual star group support mismatch")?;
   if e.support.reusable{n_reuse+=1;w_reuse+=e.witness_sha256.len();}
   entries.insert(id,e);
  }
  req(entries.len()==6464&&all_w.len()==6714&&n_reuse==49&&w_reuse==126,"frozen source denominator mismatch")?;
  Ok(Self{catalog_sha256:CATALOG_SHA.into(),entries})
 }
}
fn private_meta(m:&fs::Metadata,dir:bool)->bool{
 #[cfg(unix)] {if m.permissions().mode()&0o777!=(if dir{0o700}else{0o600}){return false;}}
 if dir{m.is_dir()}else{m.is_file()}
}
fn same_file(a:&fs::Metadata,b:&fs::Metadata)->bool{
 #[cfg(unix)] {if a.dev()!=b.dev()||a.ino()!=b.ino(){return false;}}
 a.len()==b.len()
}
fn read_exact(path:&Path,len:u64,digest:&str)->Res<Vec<u8>>{
 let pre=fs::symlink_metadata(path)?;req(private_meta(&pre,false)&&pre.len()==len,"star private file mode/type/length")?;
 let f=File::open(path)?;req(private_meta(&f.metadata()?,false)&&same_file(&pre,&f.metadata()?),"star opened identity changed")?;
 let mut bytes=Vec::with_capacity(len as usize);f.take(len+1).read_to_end(&mut bytes)?;
 let after=fs::symlink_metadata(path)?;req(private_meta(&after,false)&&same_file(&pre,&after)&&bytes.len() as u64==len&&raw(&bytes)==digest,"star current bytes/identity changed")?;
 Ok(bytes)
}
fn checked_sidecar(dir:&Path,wrapper:&WrapperCatalog)->Res<StarCatalog>{
 let pre=fs::symlink_metadata(dir)?;req(private_meta(&pre,true),"star directory mode/type")?;
 let names=fs::read_dir(dir)?.map(|e|e.map(|e|e.file_name())).collect::<io::Result<BTreeSet<_>>>()?;
 req(names==BTreeSet::from([JSON_NAME.into(),LICENSE_NAME.into()]),"exact star sidecar member set")?;
 let cat=StarCatalog::from_pinned_bytes(&read_exact(&dir.join(JSON_NAME),PAYLOAD_LEN,CATALOG_SHA)?,wrapper)?;
 read_exact(&dir.join(LICENSE_NAME),LICENSE_LEN,LICENSE_SHA)?;
 let after=fs::symlink_metadata(dir)?;req(private_meta(&after,true)&&same_file(&pre,&after),"star sidecar directory identity changed")?;
 Ok(cat)
}
fn source_record()->Record{
 rec(KIND,json!({"schema":SCHEMA,"source_sha256":SOURCE_SHA,"license_sha256":LICENSE_SHA,"wrapper_catalog_sha256":WRAPPER_SHA,"scanner_sha256":SCANNER_SHA,"prereg_sha256":PREREG_SHA,"catalog_sha256":CATALOG_SHA,"payload_bytes":PAYLOAD_LEN,
  "source_blocks":12544,"source_documents":540,"eligible_complete_wrapper_blocks":808,"eligible_basic_tokens":9047,"all_bodies":6464,"all_witnesses":6714,"reusable_bodies":49,"reusable_witnesses":126,"nonadmitting_bodies":6415,"source_private":true,"semantic_claim":false,"human_semantics_acquired":false,"world_commitment":false}),&[("wrapper-source",WRAPPER_KEY)])
}
fn create_private_file(path:&Path,b:&[u8])->Res<()>{
 let mut o=OpenOptions::new();o.write(true).create_new(true);
 #[cfg(unix)] {o.mode(0o600);}
 let mut f=o.open(path)?;f.write_all(b)?;f.sync_all()?;Ok(())
}
impl Store{
 fn a9t_star_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(SIDECAR);PathBuf::from(p)}
 pub(crate) fn a9t_star_load(&self)->Res<Option<StarCatalog>>{
  let Some(record)=self.book.get(KEY)else{return Ok(None)};
  req(record==&source_record(),"star immutable registry mismatch")?;
  let wrapper=self.a9t_wrapper_load()?.ok_or("star lacks exact wrapper registry")?;
  Ok(Some(checked_sidecar(&self.a9t_star_dir(),&wrapper)?))
 }
 pub fn a9t_star_register(&mut self,input:&Path,license:&Path)->Res<Value>{
  if let Some(old)=self.book.get(KEY){req(old==&source_record(),"conflicting star registry")?;}
  let wrapper=self.a9t_wrapper_load()?.ok_or("register exact wrapper catalog before contextual stars")?;
  let bytes=read_exact(input,PAYLOAD_LEN,CATALOG_SHA)?;
  StarCatalog::from_pinned_bytes(&bytes,&wrapper)?;
  let l=read_exact(license,LICENSE_LEN,LICENSE_SHA)?;
  let dest=self.a9t_star_dir();
  match fs::symlink_metadata(&dest){
   Ok(_)=>{checked_sidecar(&dest,&wrapper)?;}
   Err(e) if e.kind()==io::ErrorKind::NotFound=>{
    let mut nonce=[0u8;16];getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
    let mut p=dest.as_os_str().to_os_string();p.push(format!(".build-{}",raw(&nonce)));let temp=PathBuf::from(p);
    let mut b=fs::DirBuilder::new();#[cfg(unix)]{b.mode(0o700);}b.create(&temp)?;
    let result=(||->Res<()>{create_private_file(&temp.join(JSON_NAME),&bytes)?;create_private_file(&temp.join(LICENSE_NAME),&l)?;
     checked_sidecar(&temp,&wrapper)?;
     req(fs::symlink_metadata(&dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),"star destination changed")?;
     #[cfg(unix)] {File::open(&temp)?.sync_all()?;}
     fs::rename(&temp,&dest)?;
     #[cfg(unix)] {if let Some(parent)=dest.parent().filter(|p|!p.as_os_str().is_empty()){File::open(parent)?.sync_all()?;}}
     Ok(())
    })();if result.is_err()&&temp.exists(){let _=fs::remove_dir_all(&temp);}result?;
   },
   Err(e)=>return Err(e.into())
  }
  let inserted=self.append(Book::from([(KEY.into(),source_record())]))?;
  let mut v=self.a9t_star_status()?;v["inserted"]=json!(inserted);Ok(v)
 }
 pub fn a9t_star_status(&self)->Res<Value>{
  let Some(_)=self.a9t_star_load()?else{return Ok(json!({"status":"a9t_star_not_registered","source_replay_verified":false,"human_semantics_acquired":false,"world_commitment":false}))};
  let mut v=source_record().value;v["status"]=json!("registered_private_star_catalog");v["runtime_exact_payload_and_witness_layout_verified"]=json!(true);v["runtime_original_corpus_replayed"]=json!(false);Ok(v)
 }
}

// A9v diagnostic: transform every previously pinned A9t witness into an
// occurrence-partitioned class. Keep all old predicates, including weak
// witnesses, and re-derive support separately for each exact partition.
// Does not create or register a catalog or certify the broader TRAIN universe.
impl Store {
 pub fn a9v_legacy_owner_audit(&self)->Res<Value>{
  use super::a9v_owner_partition::{OwnerRole,OwnerObservation,expected_wrapper_roles,canonical_partition};
  let Some(stars)=self.a9t_star_load()? else{return Ok(json!({"status":"abstain_no_registered_legacy_star_catalog","new_catalog_admitted":false,"human_semantics_acquired":false,"world_commitment":false}))};
  let Some((base,_))=self.a9s_catalog_load_with_evidence()? else{return Ok(json!({"status":"abstain_no_registered_base_catalog","new_catalog_admitted":false,"human_semantics_acquired":false,"world_commitment":false}))};
  // a9t_star_load independently validated all original witness receipts on
  // exactly these pinned bytes. Re-read and authenticate the same payload.
  let p:RawCatalog=serde_json::from_slice(&read_exact(&self.a9t_star_dir().join(JSON_NAME),PAYLOAD_LEN,CATALOG_SHA)?)?;
  let mut exact=BTreeMap::<String,BTreeMap<String,Value>>::new();
  let(mut witness_count,mut class_count,mut split_bodies,mut reusable_classes,mut reusable_witnesses,mut legacy_reusable_bodies)=(0usize,0usize,0usize,0usize,0usize,0usize);
  let mut all_witnesses=BTreeSet::new();
  for(id,entry)in p.entries{
   let e=stars.entries.get(&id).ok_or("legacy star entry absent from validated catalog")?;
   if e.support.reusable{legacy_reusable_bodies+=1}
   let expected=expected_wrapper_roles(e)?;
   let mut partitioned=BTreeMap::<String,(super::a9v_owner_partition::OwnerPartition,BTreeMap<String,Witness>)>::new();
   for(wid,w)in entry.witnesses{
    req(all_witnesses.insert(wid.clone()),"duplicate legacy witness during partition audit")?;
    let mut obs=Vec::<OwnerObservation>::new();
    for(i,s)in w.complete_star_receipts.iter().enumerate(){
     let t=&s.center;
     let mut push=|role:OwnerRole,token:&Token|{
      if token.context!=Context::Plain{
       obs.push(OwnerObservation{role,owner_id:token.owner.id.clone(),component_id:token.id.to_string()});
      }
     };
     push(OwnerRole::Vertex{center:i,shape:t.shape.clone(),context:t.context.clone()},t);
     if let Some(g)=&s.governor{
      if !w.original_mapping.contains(&g.id){
       push(OwnerRole::Incoming{center:i,relation:t.relation.clone(),endpoint_shape:g.shape.clone(),child_before_head:t.id<g.id,adjacent:t.id.abs_diff(g.id)==1,context:g.context.clone()},g);
      }
     }
     for c in s.all_basic_children.iter().filter(|c|!w.original_mapping.contains(&c.id)){
      push(OwnerRole::Outbound{center:i,relation:c.relation.clone(),endpoint_shape:c.shape.clone(),child_before_head:c.id<t.id,adjacent:c.id.abs_diff(t.id)==1,context:c.context.clone()},c);
     }
    }
    let partition=canonical_partition(&expected,&obs)?;
    let partition_sha=hash(&partition)?;
    witness_count+=1;
    let (prior,witnesses)=partitioned.entry(partition_sha).or_insert_with(||(partition.clone(),BTreeMap::new()));
    req(prior==&partition,"occurrence partition digest collision")?;
    req(witnesses.insert(wid,w).is_none(),"duplicate partition witness")?;
   }
   if partitioned.len()>1{split_bodies+=1}
   let mut body_map=BTreeMap::new();
   for (part,(_,ws)) in partitioned{
    class_count+=1;
    let support=supports(e,&ws)?;
    if support.reusable{reusable_classes+=1;reusable_witnesses+=ws.len()}
    body_map.insert(part,json!({"witness_sha256":ws.keys().collect::<Vec<_>>(),"reusable":support.reusable}));
   }
   exact.insert(id,body_map);
  }
  req(exact.len()==stars.entries.len()&&witness_count==6714&&legacy_reusable_bodies==49,"legacy occurrence audit denominator mismatch")?;
  let total=base.entries.len().checked_add(class_count).ok_or("catalog size overflow")?;
  let mut value=json!({"schema":"idea-a9v-legacy-owner-diagnostic-v1","status":"exact_legacy_occurrence_classes_audited_not_registered",
    "base_catalog_sha256":base.catalog_sha256,"legacy_star_catalog_sha256":stars.catalog_sha256,
    "legacy_bodies":exact.len(),"legacy_witnesses":witness_count,"legacy_reusable_bodies":legacy_reusable_bodies,
    "owner_partition_classes":class_count,"split_legacy_bodies":split_bodies,"owner_reusable_classes":reusable_classes,
    "owner_reusable_witnesses":reusable_witnesses,"base_bodies":base.entries.len(),"legacy_only_combined_logical_bodies":total,
    "logical_body_limit":50000,"witness_limit":100000,"legacy_only_within_body_limit":total<=50000,
    "partition_member_inventory_sha256":hash(&exact)?,"legacy_source_payload_verified":true,
    "complete_broader_source_universe_verified":false,"original_corpus_replayed_this_request":false,
    "new_catalog_admitted":false,"syntax_candidate_admitted":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false});
  value["receipt_sha256"]=json!(hash(&value)?);Ok(value)
 }
 pub fn a9v_legacy_owner_replay(&self,receipt:Value)->Res<Value>{
  let current=self.a9v_legacy_owner_audit()?;
  req(current["status"]=="exact_legacy_occurrence_classes_audited_not_registered"&&current["receipt_sha256"].as_str().is_some_and(valid_hash),"A9v legacy occurrence diagnostic not available for verified replay")?;
  req(current==receipt,"A9v exact current legacy owner receipt mismatch")?;
  Ok(json!({"status":"verified_exact_current_legacy_occurrence_diagnostic","receipt_sha256":current["receipt_sha256"],"new_catalog_admitted":false,"syntax_candidate_admitted":false,"human_semantics_acquired":false,"world_commitment":false,"measurement_written":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->(String,StarEntry,BTreeMap<String,Witness>,Vec<super::super::a9t_wrapper::WrapperVariant>){
  let j:Value=serde_json::from_str(include_str!("../../../Idea-app/a9t-star-staging/AUTHORED-FIXTURE.json")).unwrap();
  let id=j["fragment_id"].as_str().unwrap().to_owned();
  let r:RawEntry=serde_json::from_value(j["entry"].clone()).unwrap();
  let e=StarEntry{body:r.body,contexts:r.contexts,incoming_contexts:r.incoming_contexts,outbound_contexts:r.outbound_contexts,support:r.support,witness_sha256:r.witness_sha256};
  (id,e,r.witnesses,serde_json::from_value(j["variants"].clone()).unwrap())
 }
 #[test]
 fn authored_exact_contextual_stars_and_support(){
  let (id,e,ws,variants)=fixture();
  let wm=variants.iter().map(|v|(v.id.as_str(),v)).collect();
  assert_eq!(e.fragment_id().unwrap(),id);
  for (k,w) in &ws{assert_eq!(hash(w).unwrap(),*k);verify_witness(&id,&e,w,&wm).unwrap();}
  assert!(e.support.reusable);assert_eq!(e.support,supports(&e,&ws).unwrap());
 }
 #[test]
 fn authored_reject_open_endpoint_context_and_weak_support(){
  let (id,mut e,ws,variants)=fixture();
  let wm=variants.iter().map(|v|(v.id.as_str(),v)).collect();
  let w=ws.values().next().unwrap();
  let weak=BTreeMap::from([("one".into(),w.clone())]);
  assert!(!supports(&e,&weak).unwrap().reusable);
  e.outbound_contexts[1].iter_mut().for_each(|c|*c=Context::Plain);
  assert!(verify_witness(&id,&e,w,&wm).is_err());
 }
 #[test]
 fn authored_reject_false_wrapper_ownership(){
  let (id,e,ws,variants)=fixture();
  let wm=variants.iter().map(|v|(v.id.as_str(),v)).collect();
  let mut w=ws.values().next().unwrap().clone();
  w.complete_star_receipts[0].center.owner.component_span=Some([0,5]);
  assert!(verify_witness(&id,&e,&w,&wm).is_err());
 }
}
