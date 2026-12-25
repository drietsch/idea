//! Source-only A9j scene bridge. No corpus loader, label parameter, target
//! quantifier semantics or gold program. A supplied bounded scene-language
//! contract proposes local attribute/containment membership only; actual EWT
//! lexical and dependency evidence must license the entire raw construction.
//! Membership is conditional and must be attested independently of labels.
use super::{Book,Record,Res,Store,rec,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SYNTAX:&str="source:ewt-syntax-a7";
const LEX:&str="source:ewt-lexicon-a7b";
const CONTRACT:&str="nlvr_scene_local_membership_v1";
const NLVR_TRAIN:&str="4232e234aa1a9765206c578e60b370230d9ec07517a2b0d8973acc0176c399e2";
const NLVR_LICENSE:&str="2cf54308df8230bd3e9f61c479416445c4775f26dd751906a29f0de170a95adf";
const NLVR_SOURCE_ID:&str="cornell-nlvr-v1-train";
const MAX_OBJECTS:usize=64;
fn digest(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class{upos:String,verb_form:Option<String>,number:Option<String>}
impl Class{
 fn from(v:&Value,key:&str)->Option<Self>{Some(Self{upos:v["upos"].as_str()?.into(),verb_form:v[key]["VerbForm"].as_str().map(str::to_owned),number:if v["upos"]=="NOUN"{v[key]["Number"].as_str().map(str::to_owned)}else{None}})}
}
#[derive(Clone,Debug)]
struct Reading{lemma:String,class:Class,evidence:Vec<Value>}
#[derive(Clone,Debug)]
struct Token{span:Span,readings:Vec<Reading>}
fn ids(v:&Value)->Option<BTreeSet<String>>{let a=v.as_array()?;let mut s=BTreeSet::new();for x in a{let x=x.as_str()?;if x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit())||!s.insert(x.into()){return None}}Some(s)}
fn reusable(v:&Value)->Option<Value>{let d=ids(&v["document_ids"])?;let s=ids(&v["sentence_ids"])?;let n=v["occurrences"].as_u64()?;if d.len()<2||s.len()<d.len()||n<s.len() as u64{return None}Some(json!({"document_count":d.len(),"sentence_count":s.len(),"occurrences":n,"support_sha256":sha(&(d,s)).ok()?}))}
fn tokenize(text:&str,lattice:&Value)->Res<Option<Vec<Token>>>{
 if lattice["text"]!=text||lattice["status"]!="lexical_proposals"||lattice["source_key"]!=LEX||lattice["selected_path"]!=Value::Null||lattice["world_commitment"]!=false{return Ok(None)}
 let spans=lattice["orthographic_spans"].as_array().ok_or("missing orthographic spans")?;
 let entries=lattice["span_lattice"].as_array().ok_or("missing lexical lattice")?;
 if !(4..=10).contains(&spans.len()){return Ok(None)}
 let mut out=vec![];let mut end=0;
 for v in spans{
  let s:Span=serde_json::from_value(v.clone())?;
  if s.start_byte<end||s.start_byte>=s.end_byte||text.get(s.start_byte..s.end_byte)!=Some(&s.surface)||!text.get(end..s.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("invalid exact input coverage".into())}
  end=s.end_byte;
  let matched:Vec<_>=entries.iter().filter(|e|e["start_byte"]==s.start_byte&&e["end_byte"]==s.end_byte).collect();
  if matched.len()!=1||!matched[0]["observed_wrapper_paths"].as_array().is_some_and(Vec::is_empty){return Ok(None)}
  // An attested merged spelling across the boundary is a competing tokenization.
  if entries.iter().any(|e|e["start_byte"]==s.start_byte&&e["end_byte"].as_u64().unwrap_or(0)>s.end_byte as u64){return Ok(None)}
  let mut readings=BTreeMap::<(String,Class),Vec<Value>>::new();
  for kind in ["exact_readings","case_variant_readings"]{for r in matched[0][kind].as_array().ok_or("missing reading bank")?{
   let Some(e)=reusable(&r["support"])else{continue};let lr=&r["reading"];
   let Some(lemma)=lr["lemma"].as_str()else{continue};let Some(c)=Class::from(lr,"feats")else{continue};
   readings.entry((lemma.into(),c)).or_default().push(json!({"kind":kind,"form":r["form"],"reading":lr,"support":e}));
  }}
  if readings.is_empty()||readings.len()>12{return Ok(None)}
  out.push(Token{span:s,readings:readings.into_iter().map(|((lemma,class),evidence)|Reading{lemma,class,evidence}).collect()});
 }
 if !text.get(end..).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("uncovered trailing text".into())}Ok(Some(out))
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Attribute{Color{value:String},Shape{value:String}}
fn shape(s:&str)->Option<Attribute>{matches!(s,"circle"|"square"|"triangle").then(||Attribute::Shape{value:s.into()})}
fn color(s:&str)->Option<Attribute>{Some(Attribute::Color{value:match s{"black"=>"Black","yellow"=>"Yellow","blue"=>"#0099ff",_=>return None}.into()})}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Program{BoxContains{local_filter:Vec<Attribute>},ObjectAttribute{restrictor:Vec<Attribute>,scope:Attribute}}
/// A grammar layout is not a learned semantic rule. It merely tests whether
/// a complete candidate has separately observed structural support. All
/// edges are projected from matching reusable dependency shapes below.
#[derive(Clone,Debug)]
struct Layout{program:Program,operator:usize,head:usize,verb:usize,scope:usize,edges:Vec<(usize,usize,&'static str)>,groups:Vec<(usize,&'static str)>}
fn layout(rs:&[&Reading])->Option<Layout>{
 let n=rs.len();let c=|i:usize,u:&str|rs.get(i).is_some_and(|r|r.class.upos==u);
 let l=|i:usize|rs.get(i).map(|r|r.lemma.as_str());
 if !c(0,"DET")||!matches!(l(0),Some("every"|"each"|"all"|"some"|"no")){return None}
 if c(1,"NOUN")&&l(1)==Some("box")&&matches!(rs[1].class.number.as_deref(),Some("Sing"|"Plur"))&&c(2,"VERB")&&rs[2].class.verb_form.as_deref()==Some("Fin")&&matches!(l(2),Some("contain"|"have"))&&matches!(n,5|6)&&c(3,"DET")&&l(3)==Some("a")&&c(n-1,"NOUN")&&rs[n-1].class.number.as_deref()==Some("Sing"){
  let mut local_filter=vec![shape(l(n-1)?)?];let mut edges=vec![(0,1,"det"),(1,2,"nsubj"),(n-1,2,"obj"),(3,n-1,"det")];
  if n==6{if !c(4,"ADJ"){return None}local_filter.push(color(l(4)?)?);edges.push((4,n-1,"amod"));}
  return Some(Layout{program:Program::BoxContains{local_filter},operator:0,head:1,verb:2,scope:n-1,edges,groups:vec![(1,"nominal_shape"),(2,"argument_shape"),(n-1,"nominal_shape")]})
 }
 if !matches!(n,4|5){return None}let h=n-3;let v=n-2;let s=n-1;
 if !c(h,"NOUN")||!matches!(rs[h].class.number.as_deref(),Some("Sing"|"Plur"))||!c(v,"AUX")||rs[v].class.verb_form.as_deref()!=Some("Fin")||l(v)!=Some("be")||!c(s,"ADJ"){return None}
 let mut restrictor=vec![shape(l(h)?)?];let scope=color(l(s)?)?;let mut edges=vec![(0,h,"det"),(h,s,"nsubj"),(v,s,"cop")];
 if n==5{if !c(1,"ADJ"){return None}restrictor.push(color(l(1)?)?);edges.push((1,h,"amod"));}
 Some(Layout{program:Program::ObjectAttribute{restrictor,scope},operator:0,head:h,verb:v,scope:s,edges,groups:vec![(h,"nominal_shape"),(s,"argument_shape")]})
}
fn syntax_support(rows:&[Value],rs:&[&Reading],layout:&Layout)->Res<Option<Vec<Value>>>{
 let mut receipts=vec![];
 for &(h,family) in &layout.groups{
  let mut child:Vec<_>=layout.edges.iter().filter(|e|e.1==h).collect();child.sort_by_key(|e|e.0);
  let mut support=vec![];
  for (i,row) in rows.iter().enumerate(){let p=&row["pattern"];
   if p["family"]!=family||Class::from(&p["head"],"morph").as_ref()!=Some(&rs[h].class){continue}
   let Some(slots)=p["children"].as_array()else{continue};
   if slots.len()!=child.len()||!slots.iter().zip(&child).all(|(s,e)|s["relation"]==e.2&&s["side"]==(if e.0<h{"before"}else{"after"})&&Class::from(&s["class"],"morph").as_ref()==Some(&rs[e.0].class)){continue}
   if let Some(r)=reusable(&row["support"]){support.push(json!({"ordinal":i,"pattern_sha256":sha(p)?,"support":r}));}
  }
  if support.is_empty(){return Ok(None)}receipts.push(json!({"head_index":h,"family":family,"matching_patterns":support}));
 }Ok(Some(receipts))
}
fn proposals(text:&str,lattice:&Value,rows:&[Value],pins:&Value)->Res<Value>{
 let mut result=json!({"schema":"idea-grounded-operator-proposals-v1","source_sha256":digest(text),"status":"abstain_unsupported_syntax","candidates":[],"candidate_count":0,"selected_candidate":null,"explicit_candidate_selection_required":true,"semantic_family_selected":false,"human_semantics_acquired":false,"interpretation_exhaustive":false,"raw_text_persisted":false,"world_commitment":false,"source_projection_origin":"supplied bounded scene layout + EWT train lexical/dependency support; no label or target operator formula"});
 if text.len()>1024||rows.is_empty(){return Ok(result)}
 let Some(mut tokens)=tokenize(text,lattice)?else{return Ok(result)};
 let terminal=if tokens.last().is_some_and(|t|t.span.surface=="."&&t.readings.iter().any(|r|r.class.upos=="PUNCT"&&r.lemma==".")){tokens.pop()}else{None};
 let mut count=1usize;for t in &tokens{count=count.saturating_mul(t.readings.len());}if count>512{result["status"]=json!("abstain_resource_limit");return Ok(result)}
 let mut candidates=BTreeMap::new();
 for mut i in 0..count{let mut rs=vec![];for t in &tokens{rs.push(&t.readings[i%t.readings.len()]);i/=t.readings.len();}
  let Some(l)=layout(&rs)else{continue};let Some(support)=syntax_support(rows,&rs,&l)?else{continue};
  let op=&rs[l.operator];let verb=&rs[l.verb];let head=&rs[l.head];let scope=&rs[l.scope];
  let construction=json!({"schema":"idea-grounded-operator-construction-v1","projection":"a9_structured_nlvr_syntax_only","operator_lemma":op.lemma,"operator_class":op.class,"head_class":head.class,"verb_lemma":verb.lemma,"verb_class":verb.class,"scope_class":scope.class,"layout":if matches!(l.program,Program::BoxContains{..}){"box_contains_local_existential"}else{"object_attribute"},"syntax_shape":l.edges,"acquired_source_pins":pins,"interpretation_exhaustive":false,"semantic_contract_supplied":false});
  let cid=format!("gop-{}",sha(&construction)?);
  let lexical=tokens.iter().zip(&rs).map(|(t,r)|json!({"span":t.span,"lemma":r.lemma,"class":r.class,"readings":r.evidence,"sense_resolved":false})).collect::<Vec<_>>();
  let projection=json!({"source_sha256":digest(text),"construction_id":cid,"lexical_evidence":lexical,"dependency_evidence":support,"edges":l.edges,"role_spans":{"operator":tokens[l.operator].span,"restrictor_head":tokens[l.head].span,"predicate":tokens[l.verb].span,"scope_head":tokens[l.scope].span},"terminal_punctuation":terminal.as_ref().map(|t|json!({"span":t.span,"reading_evidence":t.readings.iter().filter(|r|r.class.upos=="PUNCT"&&r.lemma==".").flat_map(|r|&r.evidence).collect::<Vec<_>>()})),"local_membership_program":l.program,"local_membership_contract":CONTRACT,"local_membership_contract_supplied":true,"joint_parse_verified":false,"sense_resolved":false});
  let id=format!("goc-{}",sha(&projection)?);
  candidates.insert(id.clone(),json!({"candidate_id":id,"construction_id":cid,"construction":construction,"projection":projection,"source_backed_syntax_only":true,"candidate_selected":false,"semantic_family":null,"world_commitment":false}));
 }
 if !candidates.is_empty(){result["status"]=json!("syntactic_candidates_require_attestation");result["candidate_count"]=json!(candidates.len());result["distinct_construction_count"]=json!(candidates.values().filter_map(|x|x["construction_id"].as_str()).collect::<BTreeSet<_>>().len());result["candidates"]=json!(candidates.into_values().collect::<Vec<_>>());}
 Ok(result)
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Object{#[serde(rename="type")]kind:String,color:String,size:i64,x_loc:i64,y_loc:i64}
fn matches(o:&Object,a:&Attribute)->bool{match a{Attribute::Color{value}=>&o.color==value,Attribute::Shape{value}=>&o.kind==value}}
fn project(p:&Program,scene:&[Vec<Object>])->Res<Option<Value>>{
 if scene.len()!=3||scene.iter().map(Vec::len).sum::<usize>()>MAX_OBJECTS{return Err("complete three-box scene required".into())}
 if scene.iter().flatten().any(|o|!matches!(o.kind.as_str(),"circle"|"triangle"|"square")||!matches!(o.color.as_str(),"Black"|"Yellow"|"#0099ff")||!matches!(o.size,10|20|30)||o.x_loc<0||o.y_loc<0||o.x_loc>100-o.size||o.y_loc>100-o.size){return Err("unknown source attribute or invalid coordinates".into())}
 let mut u=vec![];let mut r=vec![];let mut s=vec![];
 match p{
  Program::BoxContains{local_filter}=>for (i,b) in scene.iter().enumerate(){let id=format!("box-{i}");u.push(id.clone());r.push(id.clone());if b.iter().any(|o|local_filter.iter().all(|a|matches(o,a))){s.push(id);}},
  Program::ObjectAttribute{restrictor,scope}=>{
   let n=scene.iter().map(Vec::len).sum::<usize>();if !(1..=4).contains(&n){return Ok(None)}
   for(i,b)in scene.iter().enumerate(){for(j,o)in b.iter().enumerate(){let id=format!("box-{i}-object-{j}");u.push(id.clone());if restrictor.iter().all(|a|matches(o,a)){r.push(id.clone())}if matches(o,scope){s.push(id)}}}
  }
 }
 // Independent membership implementation: construct observed per-attribute
 // sets, intersect them, then project qualifying object identities to boxes.
 // This cross-check concerns only the declared scene contract, not English.
 let index:BTreeMap<_,_>=scene.iter().enumerate().flat_map(|(i,b)|b.iter().enumerate().map(move |(j,o)|((i,j),o))).collect();
 let filter=|as_:&[Attribute]|->BTreeSet<(usize,usize)>{let mut a=index.keys().copied().collect::<BTreeSet<_>>();for attr in as_{let next=index.iter().filter(|(_,o)|match attr{Attribute::Color{value}=>o.color==*value,Attribute::Shape{value}=>o.kind==*value}).map(|(k,_)|*k).collect::<BTreeSet<_>>();a=a.intersection(&next).copied().collect();}a};
 let name=|(i,j):(usize,usize)|format!("box-{i}-object-{j}");
 let (u2,r2,s2)=match p{
  Program::BoxContains{local_filter}=>{let boxes=(0..scene.len()).map(|i|format!("box-{i}")).collect::<BTreeSet<_>>();(boxes.clone(),boxes,filter(local_filter).into_iter().map(|(i,_)|format!("box-{i}")).collect())},
  Program::ObjectAttribute{restrictor,scope}=>(index.keys().copied().map(name).collect(),filter(restrictor).into_iter().map(name).collect(),filter(std::slice::from_ref(scope)).into_iter().map(name).collect())
 };
 if u.iter().cloned().collect::<BTreeSet<_>>()!=u2||r.iter().cloned().collect::<BTreeSet<_>>()!=r2||s.iter().cloned().collect::<BTreeSet<_>>()!=s2{return Err("independent scene membership disagreement".into())}
 Ok(Some(json!({"universe":u,"restrictor":r,"scope":s,"complete_membership":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectRequest{sentence:String,source:String,candidate_id:String,structured_rep:Vec<Vec<Object>>}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct Provenance{source_id:String,source_artifact_sha256:String,source_license_sha256:String,row_id_sha256:String,group_id_sha256:String,annotation_sha256:String}
fn is_hash(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
impl Provenance{
 fn validate(&self,att:&Value)->Res<()>{
  if att["source_id"]!=self.source_id||[&self.source_artifact_sha256,&self.source_license_sha256,&self.row_id_sha256,&self.group_id_sha256,&self.annotation_sha256].into_iter().any(|d|!is_hash(d)){return Err("source provenance digest/attestation mismatch".into())}
  if att["source_kind"]=="authored_development_control"{
   if self.source_id==NLVR_SOURCE_ID||self.source_artifact_sha256==NLVR_TRAIN{return Err("authored controls must not claim historical human collection".into())}
  }else if self.source_id!=NLVR_SOURCE_ID||self.source_artifact_sha256!=NLVR_TRAIN||self.source_license_sha256!=NLVR_LICENSE{return Err("only exact historical NLVR train source declaration accepted".into())}
  Ok(())
 }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LinkRequest{project_request:Value,projection_receipt:Value,grounded_request:Value,grounded_receipt:Value,source_provenance:Provenance,persist_attested_link:bool}
fn normalize_world(v:&Value)->Res<Value>{
 let mut w=v.clone();for key in ["universe","restrictor","scope"]{let a=w[key].as_array_mut().ok_or("invalid membership world")?;a.sort_by(|x,y|x.as_str().cmp(&y.as_str()));}Ok(w)
}
fn link_record(core:Value)->Res<(String,Record)>{
 let k=format!("structured-scene-link:{}",sha(&core)?);let e=core["grounded_record_key"].as_str().ok_or("missing stored evidence key")?;let c=format!("grounded-operator:{}",core["construction_id"].as_str().ok_or("missing construction")?);
 let r=rec("IdeaStructuredSceneEvidenceLink",json!({"link":core,"link_id":k,"raw_text_persisted":false,"raw_scene_persisted":false,"judgment_truth_verified":false,"source_identity_independently_verified":false,"world_commitment":false}),&[("GROUNDED_EVIDENCE",e),("GROUNDED_CONSTRUCTION",&c)]);Ok((k,r))
}
impl Store{
 pub fn structured_scene_propose(&self,sentence:&str,source:&str)->Res<Value>{
  if source!="nlvr_v1"{return Ok(json!({"status":"abstain_unsupported_source_or_polar_question_syntax","candidates":[],"source_sha256":digest(sentence),"world_commitment":false}))}
  if sentence.len()>1024{return Ok(json!({"status":"abstain_resource_limit","candidates":[],"source_sha256":digest(sentence),"world_commitment":false}))}
  let rows=self.syntax_patterns()?;let lattice=self.ewt_lexicon_lookup(sentence)?;
  let pins=json!({"syntax":{"source":SYNTAX,"prior":self.book.get(SYNTAX).map(|r|&r.value["prior"])},"lexical":{"source":LEX,"artifact_sha256":lattice["source_artifact_sha256"]}});
  proposals(sentence,&lattice,&rows,&pins)
 }
 pub fn structured_scene_project(&self,request:Value)->Res<Value>{
  let req:ProjectRequest=serde_json::from_value(request)?;let p=self.structured_scene_propose(&req.sentence,&req.source)?;
  let mut out=json!({"schema":"idea-structured-scene-projection-v1","status":"abstain_unresolved_construction","source_sha256":digest(&req.sentence),"candidate_id":req.candidate_id,"scene_sha256":sha(&req.structured_rep)?,"source":req.source,"contract":CONTRACT,"world":null,"label_seen":false,"target_operator_selected":false,"independent_attestation_required":true,"world_commitment":false});
  let Some(cs)=p["candidates"].as_array()else{return Ok(out)};
  // No choosing a reading on the basis of the scene or final judgment.
  if cs.len()!=1||cs[0]["candidate_id"]!=req.candidate_id{return Ok(out)}
  let pr=&cs[0]["projection"];let program:Program=serde_json::from_value(pr["local_membership_program"].clone())?;
  out["projection_sha256"]=json!(sha(pr)?);out["construction_id"]=cs[0]["construction_id"].clone();
  if let Some(w)=project(&program,&req.structured_rep)?{out["status"]=json!("conditional_complete_membership_requires_attestation");out["world"]=w;out["independent_set_membership_replay"]=json!(true);}else{out["status"]=json!("abstain_outside_complete_domain")}
  Ok(out)
 }
 fn structured_scene_link_replay(&self,req:&LinkRequest)->Res<(String,Record)> {
  let exact=self.structured_scene_project(req.project_request.clone())?;
  if exact!=req.projection_receipt||exact["status"]!="conditional_complete_membership_requires_attestation"||exact["independent_set_membership_replay"]!=true{return Err("scene projection exact replay failed or withheld".into())}
  // Verify a *stored* grounded receipt against the original exact request.
  // Grounded receipt verifies syntax and declared source/world, not truth.
  if req.grounded_receipt["status"]!="caller_attested_evidence_recorded"{return Err("persisted grounded evidence required".into())}
  let verified=self.grounded_operator_verify(req.grounded_request.clone(),req.grounded_receipt.clone())?;
  if verified["persisted_record_replayed"]!=true{return Err("grounded evidence was not replayed".into())}
  let e=&req.grounded_receipt["evidence"];let att=&e["attestation"];
  req.source_provenance.validate(att)?;
  if req.project_request["sentence"]!=req.grounded_request["sentence"]||exact["source_sha256"]!=e["source_sha256"]||exact["candidate_id"]!=e["candidate_id"]||exact["construction_id"]!=e["construction_id"]||exact["projection_sha256"]!=e["projection_sha256"]||normalize_world(&exact["world"])?!=e["world"]{return Err("grounded evidence and scene projection disagree".into())}
  let core=json!({"schema":"idea-structured-scene-evidence-link-v1","source":req.source_provenance,"source_kind":att["source_kind"],"source_sentence_sha256":exact["source_sha256"],"scene_sha256":exact["scene_sha256"],"candidate_id":e["candidate_id"],"construction_id":e["construction_id"],"syntax_projection_sha256":exact["projection_sha256"],"scene_projection_receipt_sha256":sha(&exact)?,"world_sha256":sha(&e["world"])?,"grounded_record_key":req.grounded_receipt["stored_record_key"],"grounded_evidence_sha256":req.grounded_receipt["evidence_sha256"],"measurement_id":att["measurement_id"],"supersedes_measurement_id":e["supersedes_measurement_id"],"local_membership_contract":CONTRACT,"independent_set_membership_replay":true,"source_provenance_caller_declared":true,"human_semantics_acquired":false});
  link_record(core)
 }
 pub fn structured_scene_link(&mut self,request:Value)->Res<Value>{
  let req:LinkRequest=serde_json::from_value(request)?;if !req.persist_attested_link{return Err("explicit scene provenance persistence permission required".into())}
  let (key,record)=self.structured_scene_link_replay(&req)?;
  let core=&record.value["link"];
  if let Some(old)=self.book.get(&key){if old!=&record{return Err("scene link content-address conflict".into())}return Ok(json!({"schema":"idea-structured-scene-link-receipt-v1","status":"caller_attested_scene_link_recorded","record_key":key,"record":record.value,"judgment_truth_verified":false,"world_commitment":false}))}
  let mut same_row=BTreeMap::<String,Value>::new();
  let mut superseded=BTreeSet::<String>::new();
  for (k,r) in self.book.iter().filter(|(k,_)|k.starts_with("structured-scene-link:")){
   if r.kind!="IdeaStructuredSceneEvidenceLink"||link_record(r.value["link"].clone())?!=(k.clone(),r.clone()){return Err("stored scene link integrity mismatch".into())}
   let old=&r.value["link"];
   if old["grounded_record_key"]==core["grounded_record_key"]{return Err("one immutable scene provenance link per grounded measurement".into())}
   if old["source"]["source_artifact_sha256"]==core["source"]["source_artifact_sha256"]&&old["source"]["row_id_sha256"]==core["source"]["row_id_sha256"]{
    for field in ["source_sentence_sha256","scene_sha256","candidate_id","construction_id","syntax_projection_sha256","world_sha256"]{if old[field]!=core[field]{return Err("same source row cannot silently change interpretation or scene".into())}}
    for field in ["source_id","source_license_sha256","group_id_sha256"]{if old["source"][field]!=core["source"][field]{return Err("same source row cannot change collection provenance".into())}}
    let mid=old["measurement_id"].as_str().ok_or("invalid stored source row measurement")?.to_owned();
    if same_row.insert(mid,old.clone()).is_some(){return Err("duplicate stored source row measurement".into())}
    if let Some(previous)=old["supersedes_measurement_id"].as_str(){if !superseded.insert(previous.into()){return Err("branched stored source row correction".into())}}
   }
  }
  if same_row.is_empty(){if !core["supersedes_measurement_id"].is_null(){return Err("source row correction requires prior linked provenance".into())}}
  else{
   if superseded.iter().any(|id|!same_row.contains_key(id)){return Err("incomplete source row correction history".into())}
   let latest:Vec<_>=same_row.keys().filter(|id|!superseded.contains(*id)).collect();
   if latest.len()!=1||core["supersedes_measurement_id"].as_str()!=latest.first().map(|x|x.as_str()){return Err("same source row already measured; only explicit latest linked correction allowed".into())}
  }
  self.append(Book::from([(key.clone(),record.clone())]))?;
  Ok(json!({"schema":"idea-structured-scene-link-receipt-v1","status":"caller_attested_scene_link_recorded","record_key":key,"record":record.value,"judgment_truth_verified":false,"world_commitment":false}))
 }
 pub fn structured_scene_verify_link(&self,request:Value,receipt:Value)->Res<Value>{
  let req:LinkRequest=serde_json::from_value(request)?;if !req.persist_attested_link{return Err("expected recorded link request".into())}
  let (key,record)=self.structured_scene_link_replay(&req)?;
  let expected=json!({"schema":"idea-structured-scene-link-receipt-v1","status":"caller_attested_scene_link_recorded","record_key":key,"record":record.value,"judgment_truth_verified":false,"world_commitment":false});
  if expected!=receipt||self.book.get(&key)!=Some(&record){return Err("stored scene link exact replay mismatch".into())}
  Ok(json!({"status":"verified_exact_stored_scene_link_replay","record_key":key,"independent_set_membership_replay":true,"judgment_truth_verified":false,"human_semantics_acquired":false,"world_commitment":false}))
 }
 /// Read-only integrity gate for an already stored scene link. Exact original
 /// scene/source is replayed at link creation and by verify_link, not available
 /// here; this is immutable evidence-link replay, never human truth checking.
 pub(super) fn structured_scene_evidence_link_present(&self,evidence_key:&str,evidence_sha256:&str)->Res<bool>{
  if !is_hash(evidence_sha256){return Err("invalid grounded evidence SHA".into())}
  let mut matches=vec![];
  let mut all=vec![];
  for (key,r) in self.book.iter().filter(|(k,_)|k.starts_with("structured-scene-link:")){
   let core=&r.value["link"];
   if r.kind!="IdeaStructuredSceneEvidenceLink"||link_record(core.clone())?!=(key.clone(),r.clone()){return Err("scene link record integrity mismatch".into())}
   if core["grounded_record_key"]==evidence_key{matches.push(core)}all.push(core);
  }
  if matches.is_empty(){return Ok(false)}if matches.len()!=1{return Err("multiple links for grounded evidence".into())}
  let core=matches[0];if core["grounded_evidence_sha256"]!=evidence_sha256{return Err("scene link grounded digest mismatch".into())}
  let r=self.book.get(evidence_key).ok_or("missing linked grounded evidence")?;let e=&r.value["evidence"];
  // Grounded digest is serialized from its exact typed Evidence struct,
  // not a re-ordered generic JSON object. Use its independent typed replay.
  let g=self.grounded_operator_status(core["construction_id"].as_str().ok_or("missing scene construction")?)?;
  if !g["evidence"].as_array().is_some_and(|xs|xs.iter().any(|x|x["record_key"]==evidence_key&&x["evidence_sha256"]==evidence_sha256&&x["evidence"]==*e))||r.kind!="IdeaGroundedOperatorEvidence"||r.value["evidence_sha256"]!=evidence_sha256||core["source_sentence_sha256"]!=e["source_sha256"]||core["candidate_id"]!=e["candidate_id"]||core["construction_id"]!=e["construction_id"]||core["syntax_projection_sha256"]!=e["projection_sha256"]||core["world_sha256"]!=sha(&e["world"])?||core["measurement_id"]!=e["attestation"]["measurement_id"]||core["source_kind"]!=e["attestation"]["source_kind"]||core["supersedes_measurement_id"]!=e["supersedes_measurement_id"]{return Err("stored scene evidence binding mismatch".into())}
  let provenance:Provenance=serde_json::from_value(core["source"].clone())?;provenance.validate(&e["attestation"])?;
  let mut lineage=BTreeMap::new();let mut superseded=BTreeSet::new();
  for old in all.into_iter().filter(|x|x["source"]["source_artifact_sha256"]==core["source"]["source_artifact_sha256"]&&x["source"]["row_id_sha256"]==core["source"]["row_id_sha256"]){
   for field in ["source_sentence_sha256","scene_sha256","candidate_id","construction_id","syntax_projection_sha256","world_sha256"]{if old[field]!=core[field]{return Err("stored source row changed scene or reading".into())}}
   for field in ["source_id","source_license_sha256","group_id_sha256"]{if old["source"][field]!=core["source"][field]{return Err("stored source row changed collection provenance".into())}}
   let mid=old["measurement_id"].as_str().ok_or("invalid source row measurement")?;
   let previous=old["supersedes_measurement_id"].as_str();
   if lineage.insert(mid,previous).is_some()||previous.is_some_and(|id|!superseded.insert(id)){return Err("duplicate or branched source row lineage".into())}
  }
  if superseded.iter().any(|id|!lineage.contains_key(id))||lineage.values().filter(|v|v.is_none()).count()!=1{return Err("incomplete source row lineage".into())}
  for mid in lineage.keys(){let mut cursor=*mid;let mut visited=BTreeSet::new();while let Some(Some(prev))=lineage.get(cursor){if !visited.insert(cursor){return Err("cyclic source row lineage".into())}cursor=prev;}}
  Ok(true)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 // Authored lexical and syntactic examples ONLY. Not sourced from NLVR,
 // actual human teacher labels, or the real EWT training prior.
 fn support()->Value{json!({"document_ids":["1".repeat(64),"2".repeat(64)],"sentence_ids":["3".repeat(64),"4".repeat(64)],"occurrences":2})}
 fn evidence(text:&str,spec:&[(&str,&str,&str,Option<&str>,Option<&str>)])->Value{
  let mut spans=vec![];let mut lattice=vec![];let mut cursor=0;
  for &(surface,lemma,upos,number,vf) in spec{let start=cursor+text[cursor..].find(surface).unwrap();let end=start+surface.len();cursor=end;
   let mut feats=json!({});if let Some(n)=number{feats["Number"]=json!(n)}if let Some(f)=vf{feats["VerbForm"]=json!(f)}
   let mut span=json!({"start_byte":start,"end_byte":end,"surface":surface});spans.push(span.clone());span["observed_wrapper_paths"]=json!([]);span["exact_readings"]=json!([{"form":surface,"reading":{"lemma":lemma,"upos":upos,"feats":feats},"support":support()}]);span["case_variant_readings"]=json!([]);lattice.push(span);
  }json!({"status":"lexical_proposals","text":text,"source_key":LEX,"selected_path":null,"world_commitment":false,"orthographic_spans":spans,"span_lattice":lattice})
 }
 fn class(u:&str,n:Option<&str>,v:Option<&str>)->Value{let mut m=json!({});if let Some(n)=n{m["Number"]=json!(n)}if let Some(v)=v{m["VerbForm"]=json!(v)}json!({"upos":u,"morph":m})}
 fn slot(relation:&str,side:&str,class:Value)->Value{json!({"relation":relation,"side":side,"class":class})}
 fn row(family:&str,head:Value,children:Vec<Value>)->Value{json!({"pattern":{"family":family,"head":head,"children":children},"support":support()})}
 fn box_fixture()->(&'static str,Value,Vec<Value>){
  let text="Every box contains a blue circle.";
  let lattice=evidence(text,&[("Every","every","DET",None,None),("box","box","NOUN",Some("Sing"),None),("contains","contain","VERB",None,Some("Fin")),("a","a","DET",None,None),("blue","blue","ADJ",None,None),("circle","circle","NOUN",Some("Sing"),None),(".",".","PUNCT",None,None)]);
  let noun=class("NOUN",Some("Sing"),None);let det=class("DET",None,None);
  let rows=vec![row("nominal_shape",noun.clone(),vec![slot("det","before",det.clone())]),row("argument_shape",class("VERB",None,Some("Fin")),vec![slot("nsubj","before",noun.clone()),slot("obj","after",noun.clone())]),row("nominal_shape",noun,vec![slot("det","before",det),slot("amod","before",class("ADJ",None,None))])];(text,lattice,rows)
 }
 fn object(kind:&str,color:&str)->Object{Object{kind:kind.into(),color:color.into(),size:10,x_loc:0,y_loc:0}}
 #[test]
 fn exact_box_construction_and_scene(){let (text,lattice,rows)=box_fixture();let p=proposals(text,&lattice,&rows,&json!({})).unwrap();assert_eq!(p["candidate_count"],1);let c=&p["candidates"][0];assert_eq!(c["semantic_family"],Value::Null);assert_eq!(c["projection"]["role_spans"]["operator"]["surface"],"Every");let program=serde_json::from_value(c["projection"]["local_membership_program"].clone()).unwrap();let world=project(&program,&[vec![object("circle","#0099ff")],vec![],vec![object("circle","Black"),object("square","#0099ff")]]).unwrap().unwrap();assert_eq!(world,json!({"universe":["box-0","box-1","box-2"],"restrictor":["box-0","box-1","box-2"],"scope":["box-0"],"complete_membership":true}));}
 #[test]
 fn incomplete_source_support_and_label_fields_refuse(){let (text,mut lattice,mut rows)=box_fixture();rows.remove(1);assert_eq!(proposals(text,&lattice,&rows,&json!({})).unwrap()["candidate_count"],0);let (_,_,rows)=box_fixture();lattice["span_lattice"][2]["exact_readings"][0]["support"]["document_ids"]=json!(["1".repeat(64)]);assert_eq!(proposals(text,&lattice,&rows,&json!({})).unwrap()["candidate_count"],0);let bad=json!({"sentence":text,"source":"nlvr_v1","candidate_id":"x","structured_rep":[[],[],[]],"label":true});assert!(serde_json::from_value::<ProjectRequest>(bad).is_err());}
 #[test]
 fn full_object_domain_and_unknown(){let p=Program::ObjectAttribute{restrictor:vec![shape("square").unwrap(),color("yellow").unwrap()],scope:color("blue").unwrap()};let w=project(&p,&[vec![object("square","Yellow"),object("square","#0099ff")],vec![],vec![object("circle","#0099ff")]]).unwrap().unwrap();assert_eq!(w["restrictor"],json!(["box-0-object-0"]));assert_eq!(w["scope"],json!(["box-0-object-1","box-2-object-0"]));assert!(project(&p,&[vec![],vec![],vec![]]).unwrap().is_none());assert!(project(&p,&[vec![object("square","Black"),object("circle","Black"),object("triangle","Black")],vec![object("circle","Black"),object("square","Black")],vec![]]).unwrap().is_none());assert!(project(&p,&[vec![object("square","red")],vec![],vec![]]).is_err());}
 #[test]
 fn caller_source_provenance_cannot_masquerade(){let mut p=Provenance{source_id:NLVR_SOURCE_ID.into(),source_artifact_sha256:NLVR_TRAIN.into(),source_license_sha256:NLVR_LICENSE.into(),row_id_sha256:"a".repeat(64),group_id_sha256:"b".repeat(64),annotation_sha256:"c".repeat(64)};assert!(p.validate(&json!({"source_id":NLVR_SOURCE_ID,"source_kind":"caller_attested_human_language_judgment"})).is_ok());assert!(p.validate(&json!({"source_id":NLVR_SOURCE_ID,"source_kind":"authored_development_control"})).is_err());p.source_artifact_sha256="d".repeat(64);assert!(p.validate(&json!({"source_id":NLVR_SOURCE_ID,"source_kind":"caller_attested_human_language_judgment"})).is_err());}
}
