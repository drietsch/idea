//! A9r private, exact source-fragment catalogue. Original EWT TRAIN was
//! validated by the source custodian; this module never opens that corpus.
//! The complete derived catalogue is private (literal hashes may be
//! reversible), and all nonadmitting alternatives remain available to search.
//! Registration is an immutable Grafeo pointer to an exact checked sidecar;
//! neither lexical admission nor a complete syntax/semantic/world claim follows.
use super::{Book, Record, Res, Store, rec};
use serde::{Deserialize, Serialize, de::{self, MapAccess, Visitor, DeserializeSeed}};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{
    collections::{BTreeMap,BTreeSet}, fmt, fs::{self,File,OpenOptions},
    io::{self,BufReader,Read,Write}, path::{Path,PathBuf}
};
#[cfg(unix)] use std::os::unix::fs::{DirBuilderExt,OpenOptionsExt,PermissionsExt};

const KEY:&str="a9r-fragment-catalog:ewt-r2.18-train-v1";
const SCHEMA:&str="idea-a9r-ewt-train-fragments-v1";
const REGISTER_SCHEMA:&str="idea-a9r-private-fragment-catalog-registration-v1";
const SOURCE_TRAIN:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const SOURCE_LICENSE:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
const SOURCE_COMMIT:&str="b7711cce01cdd4f5fcc0a8199b8a50d951b16c0c";
pub(crate) const CATALOG_SHA:&str="005630f2cfdff85870973236e3accc928cb046b4a90edb14813f5f58f8aebab9";
pub(crate) const AGGREGATE_SHA:&str="2bc34e2c62ff0c1996b36948c8a8008973028e608c4d81958acd3a396941f449";
pub(crate) const RECEIPT_SHA:&str="ba4ad35b4906dcfd73ca6b57596f008e855b8803eebf757396ab7d3e37993d63";
const COMPACT_SHA:&str="43b7dba23d796019e9837b851fe0706f5cce1f261331385203ec883f2e6a6f78";
const COMPACT_REVIEW_SHA:&str="bcdab58b2bc972b99c7505ced5331617295d272da1a5cb696c2624d79a76c16c";
const AUTH_SHA:&str="92267d4f8b75511ac34ead9f1793735dcb0952c733d1805f5dec4a2684d99cb7";
const SCANNER_SHA:&str="8517228104b28ab4f393057764556f47b42f69e758b6cbeed00408f2303a7eed";
const PREREG_SHA:&str="6fb80f41a0876f475e3e2f1d85269ab8a012e67f3810c3248589e7b59c7705bd";
const FULL_BODIES:usize=43_352;
const FULL_WITNESSES:usize=46_558;
const REUSABLE_BODIES:usize=233;
const REUSABLE_WITNESSES:usize=673;
const UNQUALIFIED:usize=43_119;
const FILES:[(&str,&str,u64);6]=[
 ("PRIVATE-FRAGMENTS.json",CATALOG_SHA,347_251_743),
 ("AGGREGATE.json",AGGREGATE_SHA,144_270),
 ("RECEIPT.json",RECEIPT_SHA,1_244),
 ("PRIVATE-REUSABLE-FRAGMENTS.json",COMPACT_SHA,2_464_488),
 ("PRIVATE-REUSABLE-REVIEW.json",COMPACT_REVIEW_SHA,444),
 ("EWT-LICENSE.txt",SOURCE_LICENSE,20_014)
];

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Shape {
    pub(crate) upos:String,
    pub(crate) xpos:String,
    pub(crate) feats:BTreeMap<String,String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(untagged,deny_unknown_fields)]
pub(crate) enum Lexical {
    Literal {lemma_sha256:String},
    Slot {slot:usize},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="state",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Incoming {
    Consumed {head_vertex:usize,relation:String},
    Root {relation:String},
    Open {relation:String,endpoint_shape:Shape,child_before_head:bool,adjacent:bool},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenPort {
    pub(crate) state:String,
    pub(crate) relation:String,
    pub(crate) endpoint_shape:Shape,
    pub(crate) child_before_head:bool,
    pub(crate) adjacent:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Vertex {
    pub(crate) vertex:usize,
    pub(crate) shape:Shape,
    pub(crate) lexical:Lexical,
    pub(crate) protected:bool,
    pub(crate) incoming:Incoming,
    pub(crate) outbound_open:Vec<OpenPort>,
    pub(crate) outbound_state:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edge {
    pub(crate) child:usize,
    pub(crate) head:usize,
    pub(crate) relation:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrderPair {
    pub(crate) before:usize,
    pub(crate) after:usize,
    pub(crate) adjacent:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct FragmentBody {
    pub(crate) kind:String,
    pub(crate) vertices:Vec<Vertex>,
    pub(crate) edges:Vec<Edge>,
    pub(crate) order_pairs:Vec<OrderPair>,
    pub(crate) abstraction:String,
    pub(crate) scope:String,
    pub(crate) semantic_claim:bool,
    pub(crate) complete_basic_stars_only:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotSupport {
    pub(crate) doc_count:usize,
    pub(crate) lemma_count:usize,
    pub(crate) cross_doc_distinct:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Support {
    pub(crate) document_count:usize,
    pub(crate) witness_count:usize,
    pub(crate) slots:BTreeMap<String,SlotSupport>,
    pub(crate) reusable:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct CatalogEntry {
    pub(crate) body:FragmentBody,
    pub(crate) support:Support,
    pub(crate) witness_sha256:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct FragmentCatalog {
    pub(crate) catalog_sha256:String,
    pub(crate) aggregate_sha256:String,
    pub(crate) receipt_sha256:String,
    pub(crate) entries:BTreeMap<String,CatalogEntry>,
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct OriginalToken {
    token:usize,row_sha256:String,shape:Shape,span:[usize;2],
    surface_sha256:String,lemma_sha256:String,head:usize,relation:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Star {
    center:OriginalToken,
    governor:Option<OriginalToken>,
    all_basic_children:Vec<OriginalToken>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Witness {
    fragment_sha256:String,document_sha256:String,sentence_id_sha256:String,
    source_block_sha256:String,annotation_sha256:String,source_text_sha256:String,
    original_mapping:Vec<usize>, slot_lemma_sha256:BTreeMap<String,String>,
    complete_star_receipts:Vec<Star>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct SourceRecord {body:FragmentBody,witnesses:Vec<Witness>,support:Support}

fn check(cond:bool,msg:&str)->Res<()> {if cond {Ok(())} else {Err(msg.to_owned().into())}}
fn hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn raw(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
// The custodian uses sorted-key canonical JSON, UTF-8, no insignificant
// whitespace. Serialize recursively in BTreeMap order independently of the
// serde_json Map's feature-dependent insertion order.
fn canon(v:&Value,out:&mut Vec<u8>)->Res<()>{
 match v {
    Value::Object(m)=>{
      out.push(b'{');
      let mut pairs=m.iter().collect::<Vec<_>>();pairs.sort_by(|a,b|a.0.cmp(b.0));
      for (i,(k,v)) in pairs.into_iter().enumerate(){if i>0 {out.push(b',')}serde_json::to_writer(&mut *out,k)?;out.push(b':');canon(v,out)?;}
      out.push(b'}');
    }
    Value::Array(a)=>{out.push(b'[');for (i,v) in a.iter().enumerate(){if i>0{out.push(b',')}canon(v,out)?;}out.push(b']');}
    _=>serde_json::to_writer(out,v)?,
 }
 Ok(())
}
fn canonical_digest(v:&Value)->Res<String>{let mut b=Vec::new();canon(v,&mut b)?;Ok(raw(&b))}
pub(crate) fn fragment_body_sha(body:&FragmentBody)->Res<String>{canonical_digest(&serde_json::to_value(body)?)}
fn canonical<T:Serialize>(v:&T)->Res<String>{canonical_digest(&serde_json::to_value(v)?)}

fn shape_valid(s:&Shape)->bool{
 matches!(s.upos.as_str(),"ADJ"|"ADP"|"ADV"|"AUX"|"CCONJ"|"DET"|"INTJ"|"NOUN"|"NUM"|"PART"|"PRON"|"PROPN"|"PUNCT"|"SCONJ"|"SYM"|"VERB"|"X") &&
 !s.xpos.is_empty() && s.xpos!="_" && s.feats.iter().all(|(k,v)|!k.is_empty()&&!v.is_empty())
}
fn rel_valid(s:&str)->bool{
 !s.is_empty()&&s.split(':').all(|part|{
   let mut b=part.bytes();b.next().is_some_and(|x|x.is_ascii_lowercase())&&b.all(|x|x.is_ascii_lowercase()||x.is_ascii_digit())
 })
}
fn relation_protected(s:&str)->bool{
 matches!(s.split(':').next().unwrap_or(""),"neg"|"mark"|"case"|"ref"|"acl"|"advcl"|"ccomp"|"xcomp"|"conj"|"cc"|"det"|"nummod"|"obl"|"vocative"|"discourse"|"expl")
}
fn protected_literal_digest(d:&str)->bool{
 // Only exact lower-case lexical digest representatives are checkable here.
 // The source custodian evaluated casefold of original raw lemmas; those
 // raw strings are not retained, hence no reverse reconstruction.
 static P:std::sync::OnceLock<BTreeSet<String>>=std::sync::OnceLock::new();
 P.get_or_init(||"how many much few all any each every both neither either some no none not never here there where inside outside above below left right behind front near far between within visible invisible hidden see seen box boxes whose which who whom what this that these those another same other only except before after unless without under over n't"
       .split_whitespace().map(|s|raw(s.as_bytes())).collect()).contains(d)
}
fn token_valid(t:&OriginalToken)->bool{
 (1..=64).contains(&t.token)&&t.head<=64&&t.head!=t.token&&(t.head==0)==(t.relation=="root")&&rel_valid(&t.relation)&&shape_valid(&t.shape)&&
 t.span[0]<t.span[1]&&t.span[1]<=8192&&[&t.row_sha256,&t.surface_sha256,&t.lemma_sha256].into_iter().all(|s|hash(s))
}
fn compare_open(child:&OriginalToken,head:&OriginalToken)->OpenPort{
 OpenPort{state:"open".into(),relation:child.relation.clone(),endpoint_shape:child.shape.clone(),child_before_head:child.token<head.token,adjacent:child.token.abs_diff(head.token)==1}
}

/// Reconstruct all locally encoded constraints from the pinned source-star
/// receipts, independently of the source Python constructor. The custodian
/// attests the actual external complete basic star and UTF-8 source spans;
/// this runtime verifies consistency and exact bytes, not original EWT itself.
fn validate_witness(id:&str,body:&FragmentBody,w:&Witness)->Res<()>{
 check(w.fragment_sha256==id &&
   [&w.document_sha256,&w.sentence_id_sha256,&w.source_block_sha256,&w.annotation_sha256,&w.source_text_sha256].into_iter().all(|s|hash(s)),
   "fragment witness source fingerprint invalid")?;
 let ids=&w.original_mapping;let n=body.vertices.len();
 check(n==ids.len()&&n==w.complete_star_receipts.len()&&(1..=4).contains(&n)&&
       ids.windows(2).all(|p|p[0]<p[1])&&ids.iter().all(|i|(1..=64).contains(i)),
       "fragment witness mapping invalid")?;
 check(body.scope=="unresolved"&&!body.semantic_claim&&body.complete_basic_stars_only&&
       matches!(body.abstraction.as_str(),"literal"|"abstract"),"fragment has illegal semantic or abstraction claim")?;
 let index=ids.iter().enumerate().map(|(i,id)|(*id,i)).collect::<BTreeMap<_,_>>();
 // Repeated token identities across stars must have exactly the same digest,
 // source byte span, lexical shape, lemma and dependency fields.
 let mut tokens:BTreeMap<usize,&OriginalToken>=BTreeMap::new();
 for star in &w.complete_star_receipts{
  for t in std::iter::once(&star.center).chain(star.governor.iter()).chain(star.all_basic_children.iter()){
    check(token_valid(t),"invalid original basic token receipt")?;
    if let Some(old)=tokens.insert(t.token,t){check(old==t,"conflicting repeated original token receipt")?}
  }
 }
 check(tokens.values().collect::<Vec<_>>().windows(2).all(|p|p[0].span[1]<=p[1].span[0]),
       "overlapping original source spans")?;
 let mut expected_edges=Vec::new();let mut expected_slots=BTreeMap::new();
 for (i,(v,star)) in body.vertices.iter().zip(&w.complete_star_receipts).enumerate(){
    let t=&star.center;
    check(v.vertex==i&&t.token==ids[i]&&v.shape==t.shape,"fragment source vertex mismatch")?;
    let role_protected=!matches!(t.shape.upos.as_str(),"NOUN"|"ADJ")||relation_protected(&t.relation)||protected_literal_digest(&t.lemma_sha256);
    check(!role_protected||v.protected,"protected dependency shape was abstracted")?;
    match &v.lexical {
      Lexical::Literal{lemma_sha256}=>{
        check(lemma_sha256==&t.lemma_sha256&&hash(lemma_sha256),"literal lemma has no exact witness")?;
        check(body.abstraction=="literal"||v.protected,"unprotected literal in full abstraction variant")?;
      }
      Lexical::Slot{slot}=>{
        check(*slot==i&&!v.protected&&!role_protected&&body.abstraction=="abstract","invalid lexical abstraction slot")?;
        expected_slots.insert(i.to_string(),t.lemma_sha256.clone());
      }
    }
    // Incoming edge consumed internally, observed root, or concrete open
    // external head. No root inferred from lack of an internal parent.
    let incoming=if t.head==0 {
      check(star.governor.is_none()&&t.relation=="root","root receipt has an external head")?;
      Incoming::Root{relation:"root".into()}
    } else {
      let head=star.governor.as_ref().ok_or("missing original governor receipt")?;
      check(head.token==t.head&&t.relation!="root","original governor mismatch")?;
      if let Some(h)=index.get(&head.token){
        expected_edges.push(Edge{child:i,head:*h,relation:t.relation.clone()});
        Incoming::Consumed{head_vertex:*h,relation:t.relation.clone()}
      } else {
        Incoming::Open{relation:t.relation.clone(),endpoint_shape:head.shape.clone(),
          child_before_head:t.token<head.token,adjacent:t.token.abs_diff(head.token)==1}
      }
    };
    check(v.incoming==incoming,"incoming port differs from source star receipt")?;
    // Complete basic star supplied by custodian: every omitted observed child
    // is an open typed port (not a forbidden attachment); closure only when
    // the entire observed child multiset is consumed.
    let children=&star.all_basic_children;
    check(children.windows(2).all(|p|p[0].token<p[1].token)&&children.iter().all(|c|c.head==t.token&&c.relation!="root"),
      "malformed complete basic child star")?;
    // All selected children whose receipts declare this parent must occur
    // in the actual supplied star, with exact original token identity.
    for child in &w.complete_star_receipts {
      if child.center.head==t.token{
        check(children.iter().any(|c|c==&child.center),"internal child is missing from complete star")?;
      }
    }
    let mut outbound:Vec<_>=children.iter().filter(|c|!index.contains_key(&c.token)).map(|c|compare_open(c,t)).collect();
    // Source canonical list order is sorted canonical JSON bytes. Equality
    // of multiplicities is checked independently by sorted typed values.
    let mut observed=v.outbound_open.clone();
    outbound.sort();observed.sort();
    check(outbound==observed&&v.outbound_state==if outbound.is_empty(){"closed_complete_basic_star"}else{"open"},
          "outgoing port multiplicity or closed star mismatch")?;
 }
 check(expected_slots==w.slot_lemma_sha256&&
       (body.abstraction!="abstract"||!expected_slots.is_empty()),"slot lemma witness mismatch")?;
 check(expected_edges==body.edges&&expected_edges.len()==n-1,"fragment internal tree edge mismatch")?;
 let mut parents=BTreeMap::new();
 for e in &expected_edges{check(e.head<n&&e.child<n&&e.head!=e.child&&parents.insert(e.child,e.head).is_none(),"fragment internal parent conflict")?;}
 for i in 0..n{let mut seen=BTreeSet::new();let mut x=i;while let Some(h)=parents.get(&x){check(seen.insert(x),"fragment internal cycle")?;x=*h;}}
 let mut order=Vec::new();for i in 0..n{for j in i+1..n{order.push(OrderPair{before:i,after:j,adjacent:ids[j]-ids[i]==1});}}
 check(body.order_pairs==order,"source relative order/adjacency mismatch")?;
 let max_children=(0..n).map(|i|expected_edges.iter().filter(|e|e.head==i).count()).max().unwrap_or(0);
 let kind=match n {
    1 if matches!(&body.vertices[0].incoming,Incoming::Root{relation} if relation=="root")=>"root_singleton",
    2=>"edge",
    3 if max_children==2=>"star2",
    3 if max_children==1=>"chain2",
    4 if max_children==3=>"star3",
    _=>return Err("fragment outside frozen projection family".into()),
 };
 check(body.kind==kind,"fragment projection family mismatch")?;
 Ok(())
}
fn support_from(body:&FragmentBody,witnesses:&[Witness])->Res<Support>{
 let mut docs=BTreeSet::new();let slots=body.vertices.iter().filter_map(|v|match &v.lexical{Lexical::Slot{slot}=>Some(slot.to_string()),_=>None}).collect::<BTreeSet<_>>();
 let mut pairs:BTreeMap<String,BTreeSet<(&str,&str)>>=BTreeMap::new();
 for w in witnesses{
   docs.insert(w.document_sha256.as_str());
   check(w.slot_lemma_sha256.keys().cloned().collect::<BTreeSet<_>>()==slots,"slot evidence set mismatch")?;
   for (k,v) in &w.slot_lemma_sha256{check(hash(v),"invalid witnessed lemma fingerprint")?;pairs.entry(k.clone()).or_default().insert((&w.document_sha256,v));}
 }
 let mut slot_support=BTreeMap::new();
 for slot in slots {
    let p=pairs.get(&slot).ok_or("missing complete slot witnesses")?;
    let d=p.iter().map(|(d,_)|*d).collect::<BTreeSet<_>>();
    let l=p.iter().map(|(_,l)|*l).collect::<BTreeSet<_>>();
    // With at least two document IDs and at least two lemma IDs in a
    // nonempty relation, some two pairs differ in both coordinates.
    slot_support.insert(slot,SlotSupport{doc_count:d.len(),lemma_count:l.len(),cross_doc_distinct:d.len()>=2&&l.len()>=2});
 }
 let reusable=docs.len()>=2&&slot_support.values().all(|v|v.cross_doc_distinct);
 Ok(Support{document_count:docs.len(),witness_count:witnesses.len(),slots:slot_support,reusable})
}

type GroupKey=(String,String,String);
type InterfaceKey=(String,String,usize,usize,usize,usize);
struct Accumulator {
    entries:BTreeMap<String,CatalogEntry>,
    admitted_record_digest:BTreeMap<String,String>,
    source:Option<Value>,schema:Option<String>,
    witness_ids:BTreeSet<String>,
    groups:BTreeMap<GroupKey,usize>,
    interfaces:BTreeMap<InterfaceKey,usize>,
    docs_bad:usize,slot_bad:usize,admitted_witnesses:usize
}
impl Accumulator {
 fn new()->Self{Self{entries:BTreeMap::new(),admitted_record_digest:BTreeMap::new(),source:None,schema:None,
    witness_ids:BTreeSet::new(),groups:BTreeMap::new(),interfaces:BTreeMap::new(),docs_bad:0,slot_bad:0,admitted_witnesses:0}}
 fn insert(&mut self,id:String,value:Value)->Res<()>{
    check(hash(&id)&&!self.entries.contains_key(&id)&&self.entries.len()<FULL_BODIES,"duplicate or unexpected fragment identity")?;
    let record_digest=canonical_digest(&value)?;
    let row:SourceRecord=serde_json::from_value(value).map_err(|_|"typed source record schema mismatch")?;
    check(!row.witnesses.is_empty()&&fragment_body_sha(&row.body)?==id,"fragment body fingerprint mismatch")?;
    let mut ids=Vec::with_capacity(row.witnesses.len());
    for w in &row.witnesses {
       validate_witness(&id,&row.body,w)?;
       let wid=canonical(w)?;
       check(self.witness_ids.len()<FULL_WITNESSES&&self.witness_ids.insert(wid.clone()),"duplicate or unexpected fragment source witness")?;
       ids.push(wid);
    }
    check(ids.windows(2).all(|p|p[0]<p[1]),"noncanonical source witness ordering")?;
    let support=support_from(&row.body,&row.witnesses)?;
    check(row.support==support,"source fragment support replay mismatch")?;
    let admission=if support.reusable{"reusable"}else{"not_admitting"};
    *self.groups.entry((row.body.kind.clone(),row.body.abstraction.clone(),admission.into())).or_default()+=1;
    let v=&row.body.vertices;
    *self.interfaces.entry((row.body.kind.clone(),admission.into(),
       v.iter().filter(|v|matches!(&v.incoming,Incoming::Open{..})).count(),
       v.iter().map(|v|v.outbound_open.len()).sum(),
       v.iter().filter(|v|v.outbound_state=="closed_complete_basic_star").count(),
       support.slots.len())).or_default()+=1;
    self.docs_bad+=usize::from(support.document_count<2);
    self.slot_bad+=usize::from(support.slots.values().any(|v|!v.cross_doc_distinct));
    if support.reusable {self.admitted_witnesses+=ids.len();self.admitted_record_digest.insert(id.clone(),record_digest);}
    self.entries.insert(id,CatalogEntry{body:row.body,support,witness_sha256:ids});
    Ok(())
 }
}
/// Stream one body/witness record at a time; the pinned catalogue is 347 MB.
/// Never deserialize the entire file into a temporary JSON Value or retain
/// source witness payloads unnecessarily. Only typed templates, audited
/// support, and content-addressed witness IDs survive loading.
struct CatalogMapSeed<'a>(&'a mut Accumulator);
impl<'de> DeserializeSeed<'de> for CatalogMapSeed<'_> {
 type Value=();
 fn deserialize<D:serde::Deserializer<'de>>(self,d:D)->Result<(),D::Error>{
  struct V<'a>(&'a mut Accumulator);
  impl<'de> Visitor<'de> for V<'_>{
   type Value=();
   fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("frozen fragment catalogue mapping")}
   fn visit_map<M:MapAccess<'de>>(self,mut map:M)->Result<(),M::Error>{
     while let Some(k)=map.next_key::<String>()?{
       let v=map.next_value::<Value>()?;
       self.0.insert(k,v).map_err(|e|de::Error::custom(format!("fragment record replay: {e}")))?;
     }
     Ok(())
   }
  }
  d.deserialize_map(V(self.0))
 }
}
struct CatalogSeed<'a>(&'a mut Accumulator);
impl<'de> DeserializeSeed<'de> for CatalogSeed<'_>{
 type Value=();
 fn deserialize<D:serde::Deserializer<'de>>(self,d:D)->Result<(),D::Error>{
  struct V<'a>(&'a mut Accumulator);
  impl<'de> Visitor<'de> for V<'_>{
   type Value=();
   fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str("pinned frozen fragment source artefact")}
   fn visit_map<M:MapAccess<'de>>(self,mut map:M)->Result<(),M::Error>{
    let mut seen=BTreeSet::new();
    while let Some(k)=map.next_key::<String>()?{
      if !seen.insert(k.clone()){return Err(de::Error::custom("duplicate catalogue root field"))}
      match k.as_str(){
        "catalog"=>map.next_value_seed(CatalogMapSeed(&mut *self.0))?,
        "source"=>self.0.source=Some(map.next_value()?),
        "schema"=>self.0.schema=Some(map.next_value()?),
        _=>return Err(de::Error::custom("unknown frozen catalogue root field")),
      }
    }
    if seen.len()!=3{return Err(de::Error::custom("incomplete frozen catalogue root fields"))}
    Ok(())
   }
  }
  d.deserialize_map(V(self.0))
 }
}
struct HashReader<R>{inner:R,hasher:Sha256,n:u64}
impl<R:Read> Read for HashReader<R>{
 fn read(&mut self,b:&mut [u8])->io::Result<usize>{let n=self.inner.read(b)?;self.hasher.update(&b[..n]);self.n+=n as u64;Ok(n)}
}
fn regular_file(path:&Path,len:u64)->Res<File>{
 let m=fs::symlink_metadata(path)?;
 check(m.file_type().is_file()&&m.len()==len,"private sidecar file size/type mismatch")?;
 let f=File::open(path)?;
 let fm=f.metadata()?;
 check(fm.is_file()&&fm.len()==len,"private sidecar file descriptor mismatch")?;
 Ok(f)
}
fn stream_pinned_catalog(path:&Path)->Res<Accumulator>{
 // Hash the *actual* deserialized bytes on the same descriptor, including
 // trailing JSON whitespace. A separate path hash alone would permit TOCTOU.
 check(file_sha(path,FILES[0].2)?==CATALOG_SHA,"unapproved full source catalogue bytes")?;
 let f=regular_file(path,FILES[0].2)?;
 let mut reader=HashReader{inner:f,hasher:Sha256::new(),n:0};
 let mut accum=Accumulator::new();
 {
   let mut d=serde_json::Deserializer::from_reader(BufReader::new(&mut reader));
   CatalogSeed(&mut accum).deserialize(&mut d)?;
   d.end()?;
 }
 check(reader.n==FILES[0].2&&format!("{:x}",reader.hasher.finalize())==CATALOG_SHA,"exact complete catalogue bytes changed")?;
 check(accum.schema.as_deref()==Some(SCHEMA)&&accum.entries.len()==FULL_BODIES&&accum.witness_ids.len()==FULL_WITNESSES&&
       accum.admitted_record_digest.len()==REUSABLE_BODIES&&accum.admitted_witnesses==REUSABLE_WITNESSES,
       "full catalogue or support denominator differs from frozen source")?;
 Ok(accum)
}
fn file_sha(path:&Path,len:u64)->Res<String>{
 let f=regular_file(path,len)?;
 let mut r=HashReader{inner:BufReader::new(f),hasher:Sha256::new(),n:0};
 let n=io::copy(&mut r,&mut io::sink())?;
 check(n==len&&r.n==len,"private sidecar length changed")?;
 Ok(format!("{:x}",r.hasher.finalize()))
}
fn small_pinned(path:&Path,i:usize)->Res<Vec<u8>>{
 let (_,digest,len)=FILES[i];let mut f=regular_file(path,len)?;
 let mut bytes=Vec::with_capacity(len as usize);f.read_to_end(&mut bytes)?;
 check(bytes.len()==len as usize&&raw(&bytes)==digest,"exact private companion bytes changed")?;
 Ok(bytes)
}
fn exact_authorization(source:&Value)->Res<()>{
 // The prior custodian wrote canonical JSON without a trailing newline.
 let mut b=Vec::new();canon(source,&mut b)?;
 check(raw(&b)==AUTH_SHA&&source["schema"]=="idea-a9r-root-fragment-acquisition-authorization-v1"&&
       source["root_authorized_exact_train_content_access"]==true&&source["root_authorized_private_fragment_witnesses"]==true&&
       source["train_sha256"]==SOURCE_TRAIN&&source["license_sha256"]==SOURCE_LICENSE&&
       source["scanner_sha256"]==SCANNER_SHA&&source["preregistration_sha256"]==PREREG_SHA,
       "exact source custodian authorization receipt mismatch")
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GroupCount{kind:String,abstraction:String,admission:String,count:usize}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InterfaceCount{kind:String,admission:String,open_incoming_count:usize,open_outgoing_count:usize,closed_basic_star_count:usize,slot_arity:usize,count:usize}
fn validate_aggregate(a:&Value,acc:&Accumulator)->Res<()>{
 check(a["schema"]==SCHEMA&&a["source"]["commit"]==SOURCE_COMMIT&&a["source"]["artifact_sha256"]==SOURCE_TRAIN&&
       a["source"]["license_sha256"]==SOURCE_LICENSE&&a["source"]["split"]=="prior-exposed TRAIN development only"&&
       a["private_catalog_sha256"]==CATALOG_SHA&&a["scanner_sha256"]==SCANNER_SHA&&a["preregistration_sha256"]==PREREG_SHA&&
       a["catalog_count"]==FULL_BODIES&&a["witness_count"]==FULL_WITNESSES,"source aggregate fingerprint or denominator mismatch")?;
 let denominator=json!({"basic_tokens":204578,"documents":540,"eligible_documents":189,"empty_nodes":37,
    "multiword_wrappers":2614,"selected_documents":199,"selected_eligible":652,"selected_missing_lexical_field":2,
    "selected_sentences":761,"selected_wrapper_or_empty":107,"sentences":12544,"strict_subset_projections":32171});
 check(a["denominator"]==denominator,"source denominator mismatch")?;
 let groups:Vec<GroupCount>=serde_json::from_value(a["counts"]["by_kind_abstraction_admission"].clone())?;
 let mut registered_groups=BTreeMap::new();
 for g in groups {check(registered_groups.insert((g.kind,g.abstraction,g.admission),g.count).is_none(),"duplicate aggregate group")?}
 let interfaces:Vec<InterfaceCount>=serde_json::from_value(a["counts"]["by_interface_and_slot_arity"].clone())?;
 let mut registered_interfaces=BTreeMap::new();
 for i in interfaces {check(registered_interfaces.insert((i.kind,i.admission,i.open_incoming_count,i.open_outgoing_count,i.closed_basic_star_count,i.slot_arity),i.count).is_none(),"duplicate aggregate interface")?}
 check(registered_groups==acc.groups&&registered_interfaces==acc.interfaces&&
       a["counts"]["support_failure_counts_nonexclusive"]==json!({"fewer_than_two_documents":acc.docs_bad,"insufficient_cross_doc_slot_diversity":acc.slot_bad})&&
       acc.docs_bad==43_118&&acc.slot_bad==12_997,"independent aggregate support/interface reaggregation mismatch")?;
 Ok(())
}
fn validate_compact(v:&Value,review:&Value,acc:&Accumulator)->Res<()>{
 check(v["schema"]=="idea-a9r-private-reusable-fragment-subset-v1"&&v["source_schema"]==SCHEMA&&
       v["full_catalog_sha256"]==CATALOG_SHA&&v["full_aggregate_sha256"]==AGGREGATE_SHA&&
       v["full_body_count"]==FULL_BODIES&&v["full_witness_count"]==FULL_WITNESSES&&v["nonadmitting_body_count"]==UNQUALIFIED&&
       v["reusable_body_count"]==REUSABLE_BODIES&&v["reusable_witness_count"]==REUSABLE_WITNESSES&&
       acc.source.as_ref()==Some(&v["source"]),
       "compact private subset lineage mismatch")?;
 check(review==&json!({"status":"passed","full_catalog_sha256":CATALOG_SHA,"full_aggregate_sha256":AGGREGATE_SHA,
       "full_body_count":FULL_BODIES,"full_witness_count":FULL_WITNESSES,"reusable_body_count":REUSABLE_BODIES,
       "reusable_witness_count":REUSABLE_WITNESSES,"nonadmitting_body_count":UNQUALIFIED,
       "subset_sha256":COMPACT_SHA,"subset_bytes":FILES[3].2}),"compact independent review receipt mismatch")?;
 let sub=v["catalog"].as_object().ok_or("compact fragment mapping missing")?;
 check(sub.len()==REUSABLE_BODIES&&sub.len()==acc.admitted_record_digest.len(),"compact admitted denominator mismatch")?;
 for (id,record) in sub{
    check(acc.admitted_record_digest.get(id)==Some(&canonical_digest(record)?)&&
          acc.entries.get(id).is_some_and(|e|e.support.reusable),"compact fragment differs from exact full source record")?;
 }
 Ok(())
}

fn private_dir(path:&Path)->Res<()>{
 let metadata=fs::symlink_metadata(path)?;
 check(metadata.file_type().is_dir(),"private fragment companion must be a regular directory")?;
 #[cfg(unix)] {check(metadata.permissions().mode()&0o077==0,"private fragment companion is not owner-only")?;}
 let expected=FILES.iter().map(|x|x.0).collect::<BTreeSet<_>>();
 let mut actual=BTreeSet::new();
 for e in fs::read_dir(path)?{
   let e=e?;let k=e.file_name().into_string().map_err(|_|"invalid private sidecar filename")?;
   check(actual.insert(k),"duplicate private companion filename")?;
   #[cfg(unix)] {check(fs::symlink_metadata(e.path())?.permissions().mode()&0o077==0,"private fragment member is not owner-only")?;}
 }
 check(actual.iter().map(String::as_str).collect::<BTreeSet<_>>()==expected,"unexpected private companion member")?;
 Ok(())
}
fn checked_catalog(path:&Path)->Res<FragmentCatalog>{
 private_dir(path)?;
 let a:Value=serde_json::from_slice(&small_pinned(&path.join(FILES[1].0),1)?)?;
 let r:Value=serde_json::from_slice(&small_pinned(&path.join(FILES[2].0),2)?)?;
 let compact:Value=serde_json::from_slice(&small_pinned(&path.join(FILES[3].0),3)?)?;
 let review:Value=serde_json::from_slice(&small_pinned(&path.join(FILES[4].0),4)?)?;
 let _license=small_pinned(&path.join(FILES[5].0),5)?;
 check(r["aggregate_sha256"]==AGGREGATE_SHA&&r["private_catalog_sha256"]==CATALOG_SHA&&r["status"]=="passed"&&r["support_replay"]=="passed",
       "source custodian source-scan receipt mismatch")?;
 exact_authorization(&r["authorization"])?;
 let acc=stream_pinned_catalog(&path.join(FILES[0].0))?;
 check(acc.source.as_ref()==Some(&r["authorization"]),"complete catalogue source receipt mismatch")?;
 validate_aggregate(&a,&acc)?;validate_compact(&compact,&review,&acc)?;
 Ok(FragmentCatalog{catalog_sha256:CATALOG_SHA.into(),aggregate_sha256:AGGREGATE_SHA.into(),receipt_sha256:RECEIPT_SHA.into(),entries:acc.entries})
}
fn checked_current_files(path:&Path)->Res<()>{
 private_dir(path)?;
 for (name,expected,len) in FILES{check(file_sha(&path.join(name),len)?==expected,"registered exact fragment companion is stale or changed")?;}
 Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterRequest {
 catalog_path:PathBuf,aggregate_path:PathBuf,receipt_path:PathBuf,
 compact_path:PathBuf,compact_review_path:PathBuf,license_path:PathBuf,
 persist_catalog:bool,
}
impl RegisterRequest{
 fn paths(&self)->[&Path;6]{[&self.catalog_path,&self.aggregate_path,&self.receipt_path,&self.compact_path,&self.compact_review_path,&self.license_path]}
}
fn source_record()->Record{
 rec("IdeaA9rPrivateFragmentCatalogue",json!({
    "schema":REGISTER_SCHEMA,"source":"ud-english-ewt-r2.18-train",
    "source_commit":SOURCE_COMMIT,"source_train_sha256":SOURCE_TRAIN,"source_license_sha256":SOURCE_LICENSE,
    "catalog_sha256":CATALOG_SHA,"aggregate_sha256":AGGREGATE_SHA,"source_receipt_sha256":RECEIPT_SHA,
    "source_authorization_sha256":AUTH_SHA,"scanner_sha256":SCANNER_SHA,"preregistration_sha256":PREREG_SHA,
    "compact_sha256":COMPACT_SHA,"compact_review_sha256":COMPACT_REVIEW_SHA,
    "full_body_count":FULL_BODIES,"full_witness_count":FULL_WITNESSES,"reusable_body_count":REUSABLE_BODIES,
    "reusable_witness_count":REUSABLE_WITNESSES,"nonadmitting_body_count":UNQUALIFIED,
    "private_sidecar_required":true,"private_derived_hashes_persisted":true,
    "raw_source_text_persisted":false,"raw_human_ids_persisted":false,
    "source_custodian_verified_actual_annotation_bytes":true,"runtime_original_source_authentication":false,
    "complete_layout_verified":false,"semantic_scope_verified":false,"human_semantics_acquired":false,"world_commitment":false
 }),&[])
}
pub(crate) struct CatalogCache { catalog:FragmentCatalog }

/// Non-deserializable trusted A9s capability. Only this validator module can
/// mint it after actual full R1 source/witness/support replay. A generic
/// FragmentCatalog, caller request, or typed index cannot manufacture it.
pub(crate) struct A9sFullReplay {
    source_record_sha256:String,
    catalogue:FragmentCatalog,
}
impl A9sFullReplay {
    pub(crate) fn into_verified_parts(self)->(String,FragmentCatalog){
        (self.source_record_sha256,self.catalogue)
    }
}

fn create_private_dir(path:&Path)->Res<()>{
 let mut b=fs::DirBuilder::new();
 #[cfg(unix)] {b.mode(0o700);}
 b.create(path)?;
 Ok(())
}
fn copy_private(src:&Path,dst:&Path,len:u64)->Res<()>{
 let mut f=regular_file(src,len)?;
 let mut options=OpenOptions::new();options.create_new(true).write(true);
 #[cfg(unix)] {options.mode(0o600);}
 let mut g=options.open(dst)?;
 // Bound reading to expected length + 1 in case source grows.
 let n=io::copy(&mut (&mut f).take(len+1),&mut g)?;
 check(n==len,"private registration source file length changed during copy")?;
 g.flush()?;g.sync_all()?;Ok(())
}
impl Store{
 fn a9r_catalog_dir(&self)->PathBuf{
   let mut p=self.db_path.as_os_str().to_os_string();p.push(".a9r-fragments-private");PathBuf::from(p)
 }
 /// Private source-registry binding for A9s; it supplies no admission by
 /// itself. The indexed loader must verify all six current byte identities.
 pub(crate) fn a9r_catalog_index_context(&self)->Res<Option<(String,PathBuf)>>{
    let Some(record)=self.book.get(KEY)else{return Ok(None)};
    check(record==&source_record(),"stored immutable fragment source registry mismatch")?;
    Ok(Some((canonical(record)?,self.a9r_catalog_dir())))
 }
 /// Separate actual full replay, never reuses a cached or indexed catalogue.
 /// The original source corpus remains outside the application.
 pub(crate) fn a9r_catalog_full_replay_for_index(&self)->Res<Option<A9sFullReplay>>{
    let Some((source_record_sha256,dir))=self.a9r_catalog_index_context()? else{return Ok(None)};
    let catalogue=checked_catalog(&dir)?;
    Ok(Some(A9sFullReplay{source_record_sha256,catalogue}))
 }

 /// Register only the immutable, exact source-custodian artefacts. A
 /// caller-created catalogue, even if internally consistent, is not EWT.
 /// No recorded sidecar paths or witness IDs are returned from this route.
 pub fn a9r_catalog_register(&mut self,request:Value)->Res<Value>{
    let req:RegisterRequest=serde_json::from_value(request)?;
    check(req.persist_catalog,"explicit private fragment catalogue persistence required")?;
    if let Some(old)=self.book.get(KEY){check(old==&source_record(),"conflicting immutable fragment source registry")?;}
    let dest=self.a9r_catalog_dir();
    let catalog=if dest.exists(){
       // An existing (possibly orphaned) sidecar never bypasses verification
       // of the exact supplied registration artefacts.
       for ((_,digest,len),path) in FILES.into_iter().zip(req.paths()){
           check(file_sha(path,len)?==digest,"registration source fingerprint mismatch")?;
       }
       checked_catalog(&dest)?
    }else{
       // Copy into a fresh private sibling; source hashes are verified on
       // copies, then the directory is moved atomically before commit.
       // An interruption before the Grafeo append leaves no registered
       // source; an orphan is adopted only after full exact replay.
       let mut tmp=dest.as_os_str().to_os_string();tmp.push(format!(".build-{}",std::process::id()));let tmp=PathBuf::from(tmp);
       create_private_dir(&tmp)?;
       let build=(||->Res<FragmentCatalog>{
          for ((name,_,len),src) in FILES.into_iter().zip(req.paths()){copy_private(src,&tmp.join(name),len)?;}
          let verified=checked_catalog(&tmp)?;
          check(fs::symlink_metadata(&dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),"fragment sidecar destination changed during registration")?;
          #[cfg(unix)] {File::open(&tmp)?.sync_all()?;}
          fs::rename(&tmp,&dest)?;
          #[cfg(unix)] {if let Some(parent)=dest.parent().filter(|p|!p.as_os_str().is_empty()){File::open(parent)?.sync_all()?;}}
          Ok(verified)
       })();
       if build.is_err()&&tmp.exists(){let _=fs::remove_dir_all(&tmp);}
       build?
    };
    let inserted=self.append(Book::from([(KEY.into(),source_record())]))?;
    // Cache is never set before the verified immutable registry exists.
    if self.a9r_catalog_cache.get().is_none(){let _=self.a9r_catalog_cache.set(CatalogCache{catalog});}
    let mut status=self.a9r_catalog_status()?;status["inserted"]=json!(inserted);Ok(status)
 }
 pub(crate) fn a9r_catalog_load(&self)->Res<Option<&FragmentCatalog>>{
    let Some(record)=self.book.get(KEY)else{return Ok(None)};
    check(record==&source_record(),"stored immutable fragment source registry mismatch")?;
    let dir=self.a9r_catalog_dir();
    if self.a9r_catalog_cache.get().is_none(){
       let catalog=checked_catalog(&dir)?;
       let _=self.a9r_catalog_cache.set(CatalogCache{catalog});
    }else{
       // Exact content, not a mutable metadata timestamp, binds subsequent
       // requests and proof replay in the same Store to the current source.
       checked_current_files(&dir)?;
    }
    Ok(Some(&self.a9r_catalog_cache.get().ok_or("verified catalogue cache missing")?.catalog))
 }
 pub fn a9r_catalog_status(&self)->Res<Value>{
    let Some(c)=self.a9r_catalog_load()?else{return Ok(json!({"status":"a9r_catalog_not_registered","complete_layout_verified":false,"human_semantics_acquired":false,"world_commitment":false}))};
    check(c.entries.len()==FULL_BODIES,"verified cached catalogue denominator mismatch")?;
    let mut status=source_record().value;
    status["status"]=json!("registered_reviewed_private_fragment_catalog");
    status["source_key"]=json!(KEY);
    status["runtime_exact_catalogue_replay_verified"]=json!(true);
    status["runtime_support_reaggregation_verified"]=json!(true);
    status["compact_matches_full_catalogue_verified"]=json!(true);
    status["nonadmitting_alternatives_retained"]=json!(true);
    Ok(status)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn digest(s:&str)->String{raw(s.as_bytes())}
 fn shape(upos:&str,xpos:&str)->Shape{Shape{upos:upos.into(),xpos:xpos.into(),feats:BTreeMap::new()}}
 fn token(id:usize,lemma:&str,head:usize,relation:&str,shape:Shape,span:[usize;2])->OriginalToken{
   OriginalToken{token:id,row_sha256:digest(&format!("authored-row-{id}-{lemma}-{head}-{relation}")),
      shape,span,surface_sha256:digest(lemma),lemma_sha256:digest(lemma),head,relation:relation.into()}
 }
 fn fixture(doc:&str,a:&str,b:&str)->(FragmentBody,Witness){
   let child=token(1,a,2,"amod",shape("ADJ","JJ"),[0,4]);
   let head=token(2,b,0,"root",shape("NOUN","NN"),[5,9]);
   let punct=token(3,"?",2,"punct",shape("PUNCT","."),[9,10]);
   let body=FragmentBody{kind:"edge".into(),vertices:vec![
      Vertex{vertex:0,shape:child.shape.clone(),lexical:Lexical::Slot{slot:0},protected:false,
        incoming:Incoming::Consumed{head_vertex:1,relation:"amod".into()},outbound_open:vec![],outbound_state:"closed_complete_basic_star".into()},
      Vertex{vertex:1,shape:head.shape.clone(),lexical:Lexical::Slot{slot:1},protected:false,
        incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![OpenPort{state:"open".into(),relation:"punct".into(),
          endpoint_shape:punct.shape.clone(),child_before_head:false,adjacent:true}],outbound_state:"open".into()}
   ],edges:vec![Edge{child:0,head:1,relation:"amod".into()}],
   order_pairs:vec![OrderPair{before:0,after:1,adjacent:true}],abstraction:"abstract".into(),
   scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true};
   let w=Witness{fragment_sha256:fragment_body_sha(&body).unwrap(),document_sha256:digest(doc),sentence_id_sha256:digest(&format!("authored-{doc}")),
      source_block_sha256:digest(&format!("authored-block-{doc}")),annotation_sha256:digest(&format!("authored-annotation-{doc}")),
      source_text_sha256:digest(&format!("authored-text-{doc}")),original_mapping:vec![1,2],
      slot_lemma_sha256:BTreeMap::from([("0".into(),child.lemma_sha256.clone()),("1".into(),head.lemma_sha256.clone())]),
      complete_star_receipts:vec![Star{center:child.clone(),governor:Some(head.clone()),all_basic_children:vec![]},
        Star{center:head,governor:None,all_basic_children:vec![child,punct]}]};
   (body,w)
 }
 #[test] fn a9r_catalog_authored_exact_star_support_and_independent_digest(){
   let (body,w1)=fixture("invented-doc-alpha","zofi","murn");
   let (b2,w2)=fixture("invented-doc-beta","neli","vask");
   assert_eq!(body,b2);
   let id=fragment_body_sha(&body).unwrap();
   validate_witness(&id,&body,&w1).unwrap();validate_witness(&id,&body,&w2).unwrap();
   let support=support_from(&body,&[w1.clone(),w2.clone()]).unwrap();assert!(support.reusable);
   assert_eq!(support.document_count,2);assert_eq!(support.slots["0"].lemma_count,2);
   let mut duplicate=w2.clone();duplicate.document_sha256=w1.document_sha256.clone();
   assert!(!support_from(&body,&[w1.clone(),duplicate]).unwrap().reusable);
   let (_,same)=fixture("invented-doc-beta","zofi","vask");
   assert!(!support_from(&body,&[w1.clone(),same]).unwrap().reusable);
   let mut witnesses=vec![w1,w2];witnesses.sort_by_key(|w|canonical(w).unwrap());
   let row=SourceRecord{body,witnesses,support};
   let mut acc=Accumulator::new();acc.insert(id.clone(),serde_json::to_value(&row).unwrap()).unwrap();
   assert_eq!(acc.entries.len(),1);assert_eq!(acc.admitted_record_digest.len(),1);
   assert!(acc.insert(id,serde_json::to_value(&row).unwrap()).is_err());
 }
 #[test] fn a9r_catalog_authored_tampered_ports_mapping_and_stars_fail(){
   let (body,w)=fixture("invented-doc-alpha","zofi","murn");
   let id=fragment_body_sha(&body).unwrap();
   let mut bad=w.clone();bad.complete_star_receipts[1].all_basic_children.pop();
   assert!(validate_witness(&id,&body,&bad).is_err());
   let mut bad_body=body.clone();bad_body.vertices[1].outbound_open.clear();bad_body.vertices[1].outbound_state="closed_complete_basic_star".into();
   let mut badw=w.clone();badw.fragment_sha256=fragment_body_sha(&bad_body).unwrap();
   assert!(validate_witness(&badw.fragment_sha256,&bad_body,&badw).is_err());
   let mut bad_body=body.clone();bad_body.vertices[1].outbound_open[0].endpoint_shape=shape("NOUN","NN");
   let mut badw=w.clone();badw.fragment_sha256=fragment_body_sha(&bad_body).unwrap();
   assert!(validate_witness(&badw.fragment_sha256,&bad_body,&badw).is_err());
   let mut bad=w.clone();bad.complete_star_receipts[0].center.span=[5,9];
   assert!(validate_witness(&id,&body,&bad).is_err());
   let mut bad=w.clone();bad.slot_lemma_sha256.insert("1".into(),digest("misbound"));
   assert!(validate_witness(&id,&body,&bad).is_err());
   let mut bad_body=body.clone();bad_body.scope="whole_scene".into();
   let mut badw=w.clone();badw.fragment_sha256=fragment_body_sha(&bad_body).unwrap();
   assert!(validate_witness(&badw.fragment_sha256,&bad_body,&badw).is_err());
   assert!(serde_json::from_value::<Lexical>(json!({"slot":0,"lemma_sha256":digest("invalid double")})).is_err());
 }
 #[test] fn a9r_catalog_exact_authorization_without_trailing_newline(){
   // Source-custody pin metadata only; no fixture reads or source rows.
   let authorization=json!({
       "authored_mechanics_sha256":"3ddac56c14775831fff9aafe6dcb582280dd3ff3a5d1c92f898dd8bd347f33fb",
       "authored_tests_sha256":"dc98ec8d3d794d969fa62c1764d1fb9c15ff233a37cba04ec5fff5800fce2eb5",
       "license_member":"Idea-app/a7-staging/EWT-LICENSE.txt",
       "license_sha256":SOURCE_LICENSE,
       "preregistration_sha256":PREREG_SHA,
       "reference_parser_sha256":"d7165504c83a7bc73e5562a847e06916c1c3550f86df13af51d083b82aefc6bd",
       "root_authorized_exact_train_content_access":true,
       "root_authorized_private_fragment_witnesses":true,
       "scanner_sha256":SCANNER_SHA,
       "schema":"idea-a9r-root-fragment-acquisition-authorization-v1",
       "source_archive_sha256":"88e912ebf91f5b7c9e3cbc041387546d7b129d709c376804b1284e3f07495a9f",
       "train_member":"Idea-app/a7-staging/private/ewt/en_ewt-ud-train.conllu",
       "train_sha256":SOURCE_TRAIN
   });
   let mut b=Vec::new();canon(&authorization,&mut b).unwrap();
   assert_eq!(b.len(),1003);
   assert_eq!(raw(&b),AUTH_SHA);
   assert_eq!(canonical_digest(&authorization).unwrap(),AUTH_SHA);
   assert!(exact_authorization(&authorization).is_ok());
   b.push(b'\n');assert_eq!(raw(&b),"8bf454ed81bbd0e3955a5f90a43122eb329fe519e5d8c3da96702795abec081b");
   let mut tampered=authorization.clone();
   tampered["reference_parser_sha256"]=json!("0".repeat(64));
   assert!(exact_authorization(&tampered).is_err());
   tampered=authorization;tampered["root_authorized_private_fragment_witnesses"]=json!(false);
   assert!(exact_authorization(&tampered).is_err());
 }
 #[test] fn a9r_catalog_canonical_json_and_source_attestation_pin(){
   assert_eq!(canonical_digest(&json!({"z":[1,true],"a":"mérun"})).unwrap(),digest("{\"a\":\"mérun\",\"z\":[1,true]}"));
   assert!(exact_authorization(&json!({"root_authorized_exact_train_content_access":true,"train_sha256":SOURCE_TRAIN})).is_err());
   let mut c=source_record();c.value["runtime_original_source_authentication"]=json!(true);
   assert_ne!(c,source_record());
 }
}
