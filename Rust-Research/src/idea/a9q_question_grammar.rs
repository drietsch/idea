//! A9q learned bounded interrogative syntax layouts from explicitly annotated
//! typed trees. No universal English question template, dependency guess from
//! spelling, source labels, world semantics, weights, or raw corpus loader.
//! Source-backed EWT annotations are caller-attested exact TRAIN rows checked
//! by a separate custodian; runtime validates tree, exact bytes and source pins,
//! not preexistence of their dependencies in the old derived syntax prior.
use super::{Book,Record,Res,Store,rec,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const ROOT_SCHEMA:&str="idea-a9q-question-grammar-inquiry-v1";
const OBS_SCHEMA:&str="idea-a9q-question-syntax-observation-v1";
const STATUS_SCHEMA:&str="idea-a9q-question-grammar-status-v1";
const PROPOSE_SCHEMA:&str="idea-a9q-question-grammar-proposal-v1";
const EWT_SOURCE:&str="ud-english-ewt-r2.18-train";
const EWT_TRAIN:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const EWT_LICENSE:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
const EWT_LEX_ARTIFACT:&str="e0609918743f9bfa7ef50a0e45afa95cd59290fa74d6ea9ec34df8b98cd4d199";
const EWT_SYNTAX_ARTIFACT:&str="2065276ffed1710174a61fc002bd4b6039a353e00698a0509b8441715942acb2";
const AUTHORED:&str="authored_syntax_teaching";
const EWT_ANNOTATION:&str="caller_attested_ewt_train_syntax_annotation";
const MAX_TOKENS:usize=24;
const MAX_BYTES:usize=2048;
const MAX_REQUEST:usize=128*1024;
const MAX_OBS:usize=96;
const MAX_GROUPS:usize=36;
const MAX_MATCHES:usize=512;

fn digest(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(x:&str)->bool{x.len()==64&&x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn id_ok(x:&str)->bool{!x.is_empty()&&x.len()<=80&&x.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'-'|b'_'|b'.'))}
fn root_key(id:&str)->String{format!("question-grammar:{id}")}
fn obs_key(id:&str,n:usize)->String{format!("{}:observation:{n:03}",root_key(id))}
fn mode_ok(x:&str)->bool{matches!(x,"authored_teaching"|"prior_backed_teaching")}
fn role_ok(x:&str)->bool{matches!(x,"operator"|"restrictor_head"|"attribute_modifier"|"predicate"|"auxiliary"|"expletive"|"punctuation"|"literal_syntactic"|"scope_marker"|"location"|"visibility"|"negation"|"reference"|"other")}
fn protected_role(x:&str)->bool{matches!(x,"scope_marker"|"location"|"visibility"|"negation"|"reference"|"other")}
fn flag_ok(x:&str)->bool{matches!(x,"none"|"explicit"|"unresolved")}
fn lexical_ok(x:&str)->bool{!x.is_empty()&&x.len()<=128&&!x.chars().any(|c|c.is_control())}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Class{upos:String,xpos:String,feats:BTreeMap<String,String>}
impl Class{fn valid(&self)->bool{
 matches!(self.upos.as_str(),"ADJ"|"ADP"|"ADV"|"AUX"|"CCONJ"|"DET"|"INTJ"|"NOUN"|"NUM"|"PART"|"PRON"|"PROPN"|"PUNCT"|"SCONJ"|"SYM"|"VERB"|"X")&&lexical_ok(&self.xpos)&&self.feats.len()<=32&&self.feats.iter().all(|(k,v)|lexical_ok(k)&&lexical_ok(v))
}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct SpanDigest{start_byte:usize,end_byte:usize,surface_sha256:String}
impl Span{fn hashed(&self)->SpanDigest{SpanDigest{start_byte:self.start_byte,end_byte:self.end_byte,surface_sha256:digest(&self.surface)}}}
fn check_spans(text:&str,spans:&[Span])->Res<()>{
 if text.is_empty()||text.len()>MAX_BYTES||spans.is_empty()||spans.len()>MAX_TOKENS{return Err("question grammar byte/token budget".into())}let mut end=0;
 for s in spans{if s.start_byte<end||s.start_byte>=s.end_byte||text.get(s.start_byte..s.end_byte)!=Some(s.surface.as_str())||!text.get(end..s.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("exact UTF-8 token coverage required".into())}end=s.end_byte;}
 if !text.get(end..).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("uncovered trailing question source".into())}Ok(())
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct TokenInput{start_byte:usize,end_byte:usize,surface:String,lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>,role:String}
impl TokenInput{fn span(&self)->Span{Span{start_byte:self.start_byte,end_byte:self.end_byte,surface:self.surface.clone()}}fn class(&self)->Class{Class{upos:self.upos.clone(),xpos:self.xpos.clone(),feats:self.feats.clone()}}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Edge{child:usize,head:Option<usize>,relation:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Flags{scope:String,visibility:String,negation:String,reference:String}
impl Flags{fn valid(&self)->bool{matches!(self.scope.as_str(),"whole_scene"|"box_relative"|"unresolved"|"other")&&flag_ok(&self.visibility)&&flag_ok(&self.negation)&&flag_ok(&self.reference)}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Source{source_id:String,source_kind:String,artifact_sha256:String,license_sha256:String,row_sha256:String,group_sha256:String,annotation_sha256:String,source_receipt_sha256:String,typed_parse_attested:bool}
impl Source{
 fn check(&self,mode:&str)->Res<()>{
  if !id_ok(&self.source_id)||!self.typed_parse_attested||[&self.artifact_sha256,&self.license_sha256,&self.row_sha256,&self.group_sha256,&self.annotation_sha256,&self.source_receipt_sha256].iter().any(|s|!hash_ok(s)){return Err("exact syntax teaching provenance/attestation required".into())}
  let ewt_pins=self.source_id==EWT_SOURCE||matches!(self.artifact_sha256.as_str(),EWT_TRAIN|EWT_LEX_ARTIFACT|EWT_SYNTAX_ARTIFACT)||self.license_sha256==EWT_LICENSE;
  let scene_pins=self.source_id==super::a9n_count_grounded::NLVR_SOURCE||self.artifact_sha256==super::a9n_count_grounded::NLVR_ARTIFACT||self.license_sha256==super::a9n_count_grounded::NLVR_LICENSE;
  match mode{
   "authored_teaching" if self.source_kind==AUTHORED&&!ewt_pins&&!scene_pins=>Ok(()),
   "prior_backed_teaching" if self.source_kind==EWT_ANNOTATION&&self.source_id==EWT_SOURCE&&self.artifact_sha256==EWT_TRAIN&&self.license_sha256==EWT_LICENSE=>Ok(()),
   _=>Err("syntax source kind or reserved source pins do not match inquiry mode".into()),
  }
 }
 fn group(&self)->(&str,&str){(&self.artifact_sha256,&self.group_sha256)}
 fn same_row(&self,o:&Self)->bool{self.source_id==o.source_id&&self.source_kind==o.source_kind&&self.artifact_sha256==o.artifact_sha256&&self.license_sha256==o.license_sha256&&self.row_sha256==o.row_sha256&&self.group_sha256==o.group_sha256}
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start{mode:String,persist_inquiry:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Root{schema:String,id:String,mode:String,question_mode:String}
impl Root{
 fn start(id:&str,s:Start)->Res<Self>{if !id_ok(id)||!mode_ok(&s.mode)||!s.persist_inquiry{return Err("explicit bounded syntax inquiry persistence required".into())}Ok(Self{schema:ROOT_SCHEMA.into(),id:id.into(),mode:s.mode,question_mode:"count".into()})}
 fn check(&self,id:&str)->Res<()>{if self.schema!=ROOT_SCHEMA||self.id!=id||!id_ok(id)||!mode_ok(&self.mode)||self.question_mode!="count"{return Err("stored question grammar inquiry mismatch".into())}Ok(())}
 fn record(&self)->Res<Record>{Ok(rec("IdeaQuestionGrammarInquiry",json!({"root":self,"root_sha256":sha(self)?,"source_identity_independently_verified":false,"human_semantics_acquired":false,"world_commitment":false}),&[]))}
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Observe{observation_id:String,sentence:String,tokens:Vec<TokenInput>,edges:Vec<Edge>,scope:String,visibility:String,negation:String,reference:String,source:Source,persist_observation:bool,#[serde(default)] supersedes_observation_id:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct TokenStored{span:SpanDigest,lemma_sha256:String,class:Class,role:String,authored_lemma:Option<String>,protected_lexical_cue:bool}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Observation{schema:String,ordinal:usize,observation_id:String,root_sha256:String,previous_history_sha256:String,sentence_sha256:String,sentence_byte_len:usize,tokens:Vec<TokenStored>,edges:Vec<Edge>,flags:Flags,source:Source,parse_sha256:String,supersedes_observation_id:Option<String>,supersedes_ordinal:Option<usize>}
fn lexical_guard(lemma:&str,role:&str)->bool{
 // Supplied conservative refusal cues, not a learned universal question
 // grammar or an English meaning. Exact whole-scene interpretation still
 // externally attested; unknown dependencies and protected roles also block.
 if role=="expletive"&&lemma=="there"{return false}
 matches!(lemma.to_lowercase().as_str(),"box"|"boxes"|"in"|"on"|"inside"|"outside"|"within"|"under"|"over"|"left"|"right"|"behind"|"above"|"below"|"between"|"near"|"around"|"here"|"there"|"see"|"visible"|"visibility"|"seen"|"show"|"display"|"view"|"not"|"n't"|"never"|"no"|"none"|"nothing"|"neither"|"each"|"every"|"this"|"that"|"these"|"those"|"it"|"they"|"them"|"their")
}
fn guard_reasons(tokens:&[TokenStored],edges:&[Edge],flags:&Flags)->Vec<String>{
 let mut r=BTreeSet::new();if flags.scope!="whole_scene"{r.insert("scope_not_attested_whole_scene");}if flags.visibility!="none"{r.insert("visibility_explicit_or_unresolved");}if flags.negation!="none"{r.insert("negation_explicit_or_unresolved");}if flags.reference!="none"{r.insert("reference_explicit_or_unresolved");}
 if tokens.iter().any(|t|protected_role(&t.role)){r.insert("protected_scope_or_other_role");}
 if tokens.iter().any(|t|t.protected_lexical_cue){r.insert("protected_lexical_cue");}
 if tokens.iter().any(|t|matches!(t.class.upos.as_str(),"ADP"|"SCONJ"|"CCONJ")||t.class.upos=="PRON"&&!matches!(t.role.as_str(),"expletive"|"operator")||t.class.upos=="ADV"&&t.role!="operator"){r.insert("potential_scope_or_reference_syntax");}
 if edges.iter().any(|e|{let base=e.relation.split(':').next().unwrap_or("");matches!(base,"obl"|"nmod"|"case"|"acl"|"advcl"|"ccomp"|"xcomp"|"conj"|"parataxis"|"neg"|"dislocated")||base=="advmod"&&tokens[e.child].role!="operator"}){r.insert("protected_dependency_relation");}
 r.into_iter().map(str::to_owned).collect()
}
fn validate_tree(tokens:&[TokenStored],edges:&[Edge],flags:&Flags)->Res<()>{
 let n=tokens.len();if !(2..=MAX_TOKENS).contains(&n)||edges.len()!=n||!flags.valid(){return Err("complete typed question tree/flags required".into())}
 if tokens.iter().any(|t|!t.class.valid()||!role_ok(&t.role)||!hash_ok(&t.span.surface_sha256)||!hash_ok(&t.lemma_sha256)||t.span.start_byte>=t.span.end_byte||t.authored_lemma.as_ref().is_some_and(|l|!lexical_ok(l)||digest(l)!=t.lemma_sha256)){return Err("invalid typed question token".into())}
 let head:Vec<_>=tokens.iter().enumerate().filter(|(_,t)|t.role=="restrictor_head").collect();let attrs:Vec<_>=tokens.iter().enumerate().filter(|(_,t)|t.role=="attribute_modifier").collect();
 if head.len()!=1||head[0].1.class.upos!="NOUN"||attrs.len()>1||!tokens.iter().any(|t|t.role=="operator")||tokens.iter().any(|t|(t.role=="punctuation")!=(t.class.upos=="PUNCT")) {return Err("one generic noun head, bounded ADJ slot and operator tokens required".into())}
 if tokens.iter().any(|t|t.role=="visibility")&&flags.visibility=="none"||tokens.iter().any(|t|t.role=="negation")&&flags.negation=="none"||tokens.iter().any(|t|t.role=="reference")&&flags.reference=="none"{return Err("protected role contradicts explicit flag".into())}
 if edges.iter().map(|e|e.child).ne(0..n){return Err("exact ordered single dependency edge per token required".into())}
 let mut roots=0;for e in edges{if !lexical_ok(&e.relation)||!e.relation.bytes().all(|c|c.is_ascii_alphanumeric()||matches!(c,b':'|b'_'|b'-')){return Err("invalid dependency label".into())}
  if let Some(h)=e.head{if h>=n||h==e.child||e.relation=="root"{return Err("invalid dependency head".into())}}else{if e.relation!="root"{return Err("root relation mismatch".into())}roots+=1;}}
 if roots!=1{return Err("exact one dependency root required".into())}for i in 0..n{let mut p=Some(i);let mut seen=BTreeSet::new();while let Some(j)=p{if !seen.insert(j){return Err("cyclic syntax tree".into())}p=edges[j].head;}}
 for (i,t) in attrs{if t.class.upos!="ADJ"||edges[i].head!=Some(head[0].0)||edges[i].relation!="amod"{return Err("attribute slot must be exact ADJ amod of taught noun head".into())}}
 for (i,t) in tokens.iter().enumerate(){if t.role=="expletive"&&(t.class.upos!="PRON"||edges[i].relation!="expl"){return Err("expletive role requires supplied PRON expl edge".into())}}
 Ok(())
}
impl Observation{
 fn build(root:&Root,prior:&[Observation],request:Observe)->Res<Self>{
  if !request.persist_observation||!id_ok(&request.observation_id){return Err("explicit syntax observation persistence/identity required".into())}request.source.check(&root.mode)?;
  let spans=request.tokens.iter().map(TokenInput::span).collect::<Vec<_>>();check_spans(&request.sentence,&spans)?;
  let flags=Flags{scope:request.scope,visibility:request.visibility,negation:request.negation,reference:request.reference};
  let mut tokens=vec![];for t in request.tokens{if !lexical_ok(&t.lemma){return Err("invalid exact lexical lemma".into())}let cue=lexical_guard(&t.lemma,&t.role);let class=t.class();tokens.push(TokenStored{span:t.span().hashed(),lemma_sha256:digest(&t.lemma),class,role:t.role,authored_lemma:(root.mode=="authored_teaching").then_some(t.lemma),protected_lexical_cue:cue});}
  let mut edges=request.edges;edges.sort_by_key(|e|e.child);validate_tree(&tokens,&edges,&flags)?;
  let ordinal=prior.len();let supersedes_ordinal=request.supersedes_observation_id.as_ref().and_then(|id|prior.iter().find(|e|&e.observation_id==id).map(|e|e.ordinal));
  let parse_sha256=sha(&(&tokens,&edges,&flags))?;
  let e=Self{schema:OBS_SCHEMA.into(),ordinal,observation_id:request.observation_id,root_sha256:sha(root)?,previous_history_sha256:sha(&prior)?,sentence_sha256:digest(&request.sentence),sentence_byte_len:request.sentence.len(),tokens,edges,flags,source:request.source,parse_sha256,supersedes_observation_id:request.supersedes_observation_id,supersedes_ordinal};e.check(root,prior)?;Ok(e)
 }
 fn check(&self,root:&Root,prior:&[Observation])->Res<()>{
  if self.schema!=OBS_SCHEMA||self.ordinal!=prior.len()||self.root_sha256!=sha(root)?||self.previous_history_sha256!=sha(&prior)?||!hash_ok(&self.sentence_sha256)||self.sentence_byte_len==0||self.sentence_byte_len>MAX_BYTES||!id_ok(&self.observation_id)||prior.len()>=MAX_OBS||prior.iter().any(|x|x.observation_id==self.observation_id)||self.parse_sha256!=sha(&(&self.tokens,&self.edges,&self.flags))?{return Err("stored syntax teaching history mismatch".into())}
  self.source.check(&root.mode)?;validate_tree(&self.tokens,&self.edges,&self.flags)?;
  let mut end=0;for t in &self.tokens{if t.span.start_byte<end||t.span.end_byte>self.sentence_byte_len||(root.mode=="authored_teaching")!=t.authored_lemma.is_some(){return Err("stored token span/provenance mismatch".into())}if let Some(l)=&t.authored_lemma{if lexical_guard(l,&t.role)!=t.protected_lexical_cue{return Err("authored lexical guard replay mismatch".into())}}end=t.span.end_byte;}
  if let Some(old)=&self.supersedes_observation_id{let p=active(prior).into_iter().find(|x|&x.observation_id==old).ok_or("revision must supersede latest active teaching observation")?;if self.supersedes_ordinal!=Some(p.ordinal)||self.sentence_sha256!=p.sentence_sha256||!self.source.same_row(&p.source)||(root.mode=="prior_backed_teaching"&&self.source.annotation_sha256!=p.source.annotation_sha256){return Err("revision changed exact source row/sentence/official annotation".into())}}
  else{if self.supersedes_ordinal.is_some(){return Err("orphan syntax correction ordinal".into())}let groups=prior.iter().map(|x|x.source.group()).collect::<BTreeSet<_>>();if groups.len()>=MAX_GROUPS||groups.contains(&self.source.group())||prior.iter().any(|p|p.source.artifact_sha256==self.source.artifact_sha256&&p.source.row_sha256==self.source.row_sha256){return Err("syntax source row/group already taught or source group budget exhausted".into())}}
  Ok(())
 }
 fn record(&self,id:&str)->Res<Record>{let root=root_key(id);let previous=(self.ordinal>0).then(||obs_key(id,self.ordinal-1));let prior=self.supersedes_ordinal.map(|n|obs_key(id,n));let mut links=vec![("QUESTION_GRAMMAR_INQUIRY",root.as_str())];if let Some(p)=previous.as_ref(){links.push(("PREVIOUS_QUESTION_SYNTAX_OBSERVATION",p.as_str()));}if let Some(p)=prior.as_ref(){links.push(("SUPERSEDES_QUESTION_SYNTAX_OBSERVATION",p.as_str()));}Ok(rec("IdeaQuestionSyntaxObservation",json!({"observation":self,"observation_sha256":sha(self)?,"raw_sentence_persisted":false,"official_source_identity_independently_verified":false,"human_semantics_acquired":false,"world_commitment":false}),&links))}
}
fn active(es:&[Observation])->Vec<&Observation>{let superseded=es.iter().filter_map(|x|x.supersedes_observation_id.as_deref()).collect::<BTreeSet<_>>();es.iter().filter(|x|!superseded.contains(x.observation_id.as_str())).collect()}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case")]
enum Form{Literal{surface_sha256:String,lemma_sha256:String},NounSlot,AttributeSlot}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Term{class:Class,role:String,form:Form}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Template{question_mode:String,terms:Vec<Term>,edges:Vec<Edge>,flags:Flags,blocked_reasons:Vec<String>}
#[derive(Clone,Debug,Serialize)]
struct Layout{layout_id:String,layout:Template,support_group_count:usize,support_group_set_sha256:String,support_observation_sha256s:Vec<String>,slot_diversity:BTreeMap<usize,usize>,reusable:bool}
fn layouts(es:&[Observation])->Res<Vec<Layout>>{
 let mut candidates=BTreeMap::<Template,Vec<&Observation>>::new();for o in active(es){let slots=o.tokens.iter().enumerate().filter(|(_,t)|matches!(t.role.as_str(),"restrictor_head"|"attribute_modifier")).map(|(i,_)|i).collect::<Vec<_>>();
  for bits in 0..(1<<slots.len()){let terms=o.tokens.iter().enumerate().map(|(i,t)|Term{class:t.class.clone(),role:t.role.clone(),form:if slots.iter().position(|k|*k==i).is_some_and(|k|bits&(1<<k)!=0){if t.role=="restrictor_head"{Form::NounSlot}else{Form::AttributeSlot}}else{Form::Literal{surface_sha256:t.span.surface_sha256.clone(),lemma_sha256:t.lemma_sha256.clone()}}}).collect();let t=Template{question_mode:"count".into(),terms,edges:o.edges.clone(),flags:o.flags.clone(),blocked_reasons:guard_reasons(&o.tokens,&o.edges,&o.flags)};candidates.entry(t).or_default().push(o);}
 }
 let mut out=vec![];for(t,os)in candidates{let groups=os.iter().map(|o|o.source.group()).collect::<BTreeSet<_>>();let slot_diversity:BTreeMap<_,_>=t.terms.iter().enumerate().filter(|(_,x)|!matches!(&x.form,Form::Literal{..})).map(|(i,_)|(i,os.iter().map(|o|o.tokens[i].lemma_sha256.as_str()).collect::<BTreeSet<_>>().len())).collect();let reusable=groups.len()>=2&&slot_diversity.values().all(|n|*n>=2);let support_observation_sha256s=os.iter().map(|o|sha(*o)).collect::<Res<Vec<_>>>()?;out.push(Layout{layout_id:format!("qgl-{}",sha(&t)?),layout:t,support_group_count:groups.len(),support_group_set_sha256:sha(&groups)?,support_observation_sha256s,slot_diversity,reusable});}out.sort_by(|a,b|a.layout_id.cmp(&b.layout_id));Ok(out)
}
// Reusable local source syntax evidence is a diagnostic only. It is not a
// chart completion rule, full-tree synthesis, or scope/semantic assertion.
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct LocalFragment{head:Term,child:Term,relation:String,child_side:String}
#[derive(Clone,Debug,Serialize)]
struct FragmentEvidence{fragment_id:String,fragment:LocalFragment,support_group_count:usize,support_group_set_sha256:String,support_observation_sha256s:Vec<String>,slot_diversity:BTreeMap<String,usize>,reusable:bool,diagnostic_only:bool,full_tree_synthesis_authorized:bool}
fn term_for(t:&TokenStored,abstracted:bool)->Term{Term{class:t.class.clone(),role:t.role.clone(),form:if abstracted&&t.role=="restrictor_head"{Form::NounSlot}else if abstracted&&t.role=="attribute_modifier"{Form::AttributeSlot}else{Form::Literal{surface_sha256:t.span.surface_sha256.clone(),lemma_sha256:t.lemma_sha256.clone()}}}}
fn fragments(es:&[Observation])->Res<Vec<FragmentEvidence>>{
 let mut bank=BTreeMap::<LocalFragment,Vec<(&Observation,usize,usize)>>::new();
 for o in active(es){for e in &o.edges{let Some(h)=e.head else{continue};let c=e.child;let a=&o.tokens[h];let b=&o.tokens[c];let aslot=matches!(a.role.as_str(),"restrictor_head"|"attribute_modifier");let bslot=matches!(b.role.as_str(),"restrictor_head"|"attribute_modifier");for aa in [false,true]{if aa&&!aslot{continue}for bb in [false,true]{if bb&&!bslot{continue}let f=LocalFragment{head:term_for(a,aa),child:term_for(b,bb),relation:e.relation.clone(),child_side:if c<h{"before".into()}else{"after".into()}};bank.entry(f).or_default().push((o,h,c));}}}}
 let mut out=vec![];for(f,items)in bank{let groups=items.iter().map(|(o,_,_)|o.source.group()).collect::<BTreeSet<_>>();let mut diversity=BTreeMap::new();if !matches!(&f.head.form,Form::Literal{..}){diversity.insert("head".into(),items.iter().map(|(o,h,_)|o.tokens[*h].lemma_sha256.as_str()).collect::<BTreeSet<_>>().len());}if !matches!(&f.child.form,Form::Literal{..}){diversity.insert("child".into(),items.iter().map(|(o,_,c)|o.tokens[*c].lemma_sha256.as_str()).collect::<BTreeSet<_>>().len());}let reusable=groups.len()>=2&&diversity.values().all(|n|*n>=2);let support_observation_sha256s=items.iter().map(|(o,_,_)|sha(*o)).collect::<Res<BTreeSet<_>>>()?.into_iter().collect();out.push(FragmentEvidence{fragment_id:format!("qgf-{}",sha(&f)?),fragment:f,support_group_count:groups.len(),support_group_set_sha256:sha(&groups)?,support_observation_sha256s,slot_diversity:diversity,reusable,diagnostic_only:true,full_tree_synthesis_authorized:false});}out.sort_by(|a,b|a.fragment_id.cmp(&b.fragment_id));Ok(out)
}
fn conflicts(es:&[Observation])->Vec<String>{let mut a=BTreeMap::<String,BTreeSet<String>>::new();for o in active(es){a.entry(o.sentence_sha256.clone()).or_default().insert(o.parse_sha256.clone());}a.into_iter().filter(|(_,x)|x.len()>1).map(|(s,_)|s).collect()}
struct State{root:Root,entries:Vec<Observation>,layouts:Vec<Layout>,conflicts:Vec<String>,history_sha256:String,grammar_sha256:String}
fn observation_receipt(id:&str,e:&Observation,prior:&[Observation])->Res<Value>{let mut history=prior.to_vec();history.push(e.clone());let mut r=json!({"schema":"idea-a9q-question-syntax-observation-receipt-v1","status":"syntax_observation_recorded","id":id,"record_key":obs_key(id,e.ordinal),"observation_sha256":sha(e)?,"historical_history_sha256":sha(&history)?,"sentence_sha256":e.sentence_sha256,"parse_sha256":e.parse_sha256,"source_kind":e.source.source_kind,"source_identity_independently_verified":false,"human_semantics_acquired":false,"raw_sentence_persisted":false,"world_commitment":false});r["receipt_sha256"]=json!(sha(&r)?);Ok(r)}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Reading{lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>,evidence:Value}
impl Reading{fn class(&self)->Class{Class{upos:self.upos.clone(),xpos:self.xpos.clone(),feats:self.feats.clone()}}fn valid(&self)->bool{lexical_ok(&self.lemma)&&self.class().valid()&&!self.evidence.is_null()}}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct RawToken{span:Span,readings:Vec<Reading>}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lattice{tokens:Vec<RawToken>}
fn orthographic(text:&str)->Vec<Span>{
 let cs:Vec<_>=text.char_indices().collect();let mut out=vec![];let mut i=0;
 while i<cs.len(){let (start,c)=cs[i];if c.is_whitespace(){i+=1;continue}i+=1;if c.is_alphanumeric(){while i<cs.len(){let x=cs[i].1;if x.is_alphanumeric()||(matches!(x,'\''|'’'|'-')&&i+1<cs.len()&&cs[i+1].1.is_alphanumeric()){i+=1}else{break}}}let end=cs.get(i).map_or(text.len(),|x|x.0);out.push(Span{start_byte:start,end_byte:end,surface:text[start..end].into()});}
 out
}
fn authored_lattice(s:&State,text:&str)->Res<Vec<RawToken>>{
 let spans=orthographic(text);check_spans(text,&spans)?;let mut out=vec![];
 for span in spans{let mut bank=BTreeMap::<(String,Class),Vec<Value>>::new();let h=digest(&span.surface);
  for o in active(&s.entries){for (i,t) in o.tokens.iter().enumerate().filter(|(_,t)|t.span.surface_sha256==h){let lemma=t.authored_lemma.as_ref().ok_or("missing authored lexical teaching")?;bank.entry((lemma.clone(),t.class.clone())).or_default().push(json!({"source":"authored_typed_teaching","observation_sha256":sha(o)?,"token_index":i,"group_sha256":o.source.group_sha256,"artifact_sha256":o.source.artifact_sha256}));}}
  let readings=bank.into_iter().map(|((lemma,c),evidence)|Reading{lemma,upos:c.upos,xpos:c.xpos,feats:c.feats,evidence:json!({"kind":"authored_observed_lexical_readings","observations":evidence,"source_identity_independently_verified":false})}).collect();out.push(RawToken{span,readings});
 }Ok(out)
}
fn support_receipt(v:&Value)->Option<Value>{let d=v["document_ids"].as_array()?.iter().map(|x|x.as_str().filter(|s|hash_ok(s))).collect::<Option<BTreeSet<_>>>()?;let s=v["sentence_ids"].as_array()?.iter().map(|x|x.as_str().filter(|s|hash_ok(s))).collect::<Option<BTreeSet<_>>>()?;let n=v["occurrences"].as_u64()?;if d.is_empty()||d.len()!=v["document_ids"].as_array()?.len()||s.len()!=v["sentence_ids"].as_array()?.len()||s.len()<d.len()||n<s.len() as u64{return None}Some(json!({"document_count":d.len(),"sentence_count":s.len(),"occurrences":n,"support_sha256":sha(&(d,s)).ok()?}))}
fn reusable(v:&Value)->Option<Value>{support_receipt(v).filter(|x|x["document_count"].as_u64().unwrap_or(0)>=2)}
fn prior_lattice(store:&Store,text:&str)->Res<Result<Vec<RawToken>,&'static str>>{
 let l=store.ewt_lexicon_lookup(text)?;if l["status"]!="lexical_proposals"||l["text"]!=text||l["source_key"]!="source:ewt-lexicon-a7b"||!l["source_artifact_sha256"].as_str().is_some_and(hash_ok)||l["selected_path"]!=Value::Null||l["world_commitment"]!=false{return Ok(Err("registered_lexical_prior_unavailable"))}
 let spans:Vec<Span>=serde_json::from_value(l["orthographic_spans"].clone())?;if spans.len()>MAX_TOKENS||spans.is_empty(){return Ok(Err("prior_token_budget"))}check_spans(text,&spans)?;let entries=l["span_lattice"].as_array().ok_or("missing prior lexical spans")?;let mut out=vec![];
 for span in spans{let matches:Vec<_>=entries.iter().filter(|x|x["start_byte"]==span.start_byte&&x["end_byte"]==span.end_byte).collect();if matches.len()!=1{return Ok(Err("unresolved_prior_span"))}let e=matches[0];if entries.iter().any(|x|x["start_byte"]==span.start_byte&&x["end_byte"].as_u64().unwrap_or(0)>span.end_byte as u64){return Ok(Err("competing_merged_tokenization"))}
  let wrappers=e["observed_wrapper_paths"].as_array().ok_or("missing prior wrapper path bank")?;let mut unadmitted=vec![];for w in wrappers{let support=support_receipt(&w["support"]).ok_or("malformed prior wrapper support")?;if support["document_count"].as_u64().unwrap_or(0)>=2{return Ok(Err("competing_reusable_wrapper_path"))}unadmitted.push(json!({"path":w,"admitted":false,"reason":"below_reusable_two_document_threshold","support":support}));}let mut bank=BTreeMap::<(String,Class),Vec<Value>>::new();
  for kind in ["exact_readings","case_variant_readings"]{for r in e[kind].as_array().ok_or("missing prior reading bank")?{let Some(support)=reusable(&r["support"])else{continue};let lr=&r["reading"];let Some(lemma)=lr["lemma"].as_str()else{continue};let Some(upos)=lr["upos"].as_str()else{continue};let Some(xpos)=lr["xpos"].as_str()else{continue};let c=Class{upos:upos.into(),xpos:xpos.into(),feats:serde_json::from_value(lr["feats"].clone())?};if !c.valid()||!lexical_ok(lemma){continue}bank.entry((lemma.into(),c)).or_default().push(json!({"kind":kind,"form":r["form"],"support":support,"source_artifact_sha256":l["source_artifact_sha256"]}));}}
  let readings=bank.into_iter().map(|((lemma,c),support)|Reading{lemma,upos:c.upos,xpos:c.xpos,feats:c.feats,evidence:json!({"kind":"registered_ewt_lexical_candidate","support":support,"unadmitted_wrapper_paths":unadmitted,"source_identity_independently_verified":false})}).collect();out.push(RawToken{span,readings});
 }Ok(Ok(out))
}
fn validate_lattice(text:&str,tokens:&[RawToken])->Res<()>{check_spans(text,&tokens.iter().map(|t|t.span.clone()).collect::<Vec<_>>())?;if tokens.iter().any(|t|t.readings.len()>24||t.readings.iter().any(|r|!r.valid())){return Err("invalid lexical candidate lattice or resource bound".into())}Ok(())}
fn matches_term(t:&Term,r:&Reading,span:&Span)->bool{if t.class!=r.class(){return false}match &t.form{Form::Literal{surface_sha256,lemma_sha256}=>*surface_sha256==digest(&span.surface)&&*lemma_sha256==digest(&r.lemma),Form::NounSlot=>r.upos=="NOUN",Form::AttributeSlot=>r.upos=="ADJ"}}
struct Match{interpretation:Value,all_ids:BTreeSet<String>,reusable_ids:BTreeSet<String>}
fn proposal_base(s:&State,text:&str,origin:&str)->Value{json!({"schema":PROPOSE_SCHEMA,"id":s.root.id,"source_sha256":digest(text),"history_sha256":s.history_sha256,"grammar_sha256":s.grammar_sha256,"status":"abstain_no_learned_layout","candidate_count":0,"reusable_interpretation_count":0,"candidates":[],"blocked_alternatives":[],"selected_candidate":null,"explicit_candidate_selection_required":true,"lexical_evidence_origin":origin,"source_identity_independently_verified":false,"interpretation_exhaustive":false,"scope_requires_attestation":true,"numeric_value_assigned":false,"program_selected":false,"human_semantics_acquired":false,"world_commitment":false})}
fn finish(mut v:Value)->Res<Value>{v["proposal_sha256"]=json!(sha(&v)?);Ok(v)}
fn propose_from(s:&State,text:&str,tokens:Vec<RawToken>,origin:&str)->Res<Value>{
 let mut out=proposal_base(s,text,origin);validate_lattice(text,&tokens)?;if tokens.iter().any(|t|t.readings.is_empty()){out["status"]=json!("abstain_missing_lexical_evidence");return finish(out)}
 let mut matched=BTreeMap::<String,Match>::new();let mut combinations=0usize;
 for l in &s.layouts{if l.layout.terms.len()!=tokens.len(){continue}let opts=l.layout.terms.iter().zip(&tokens).map(|(t,x)|x.readings.iter().filter(|r|matches_term(t,r,&x.span)).collect::<Vec<_>>()).collect::<Vec<_>>();if opts.iter().any(Vec::is_empty){continue}let n=opts.iter().fold(1usize,|a,x|a.saturating_mul(x.len()));combinations=combinations.saturating_add(n);if combinations>MAX_MATCHES{out["status"]=json!("abstain_resource_limit");return finish(out)}
  for mut i in 0..n{let mut rs=vec![];for x in &opts{rs.push(x[i%x.len()]);i/=x.len();}
   let ts=tokens.iter().zip(&rs).zip(&l.layout.terms).map(|((x,r),t)|TokenStored{span:x.span.hashed(),lemma_sha256:digest(&r.lemma),class:r.class(),role:t.role.clone(),authored_lemma:None,protected_lexical_cue:lexical_guard(&r.lemma,&t.role)}).collect::<Vec<_>>();
   let mut reasons=l.layout.blocked_reasons.iter().cloned().collect::<BTreeSet<_>>();reasons.extend(guard_reasons(&ts,&l.layout.edges,&l.layout.flags));
   let typed=tokens.iter().zip(&rs).zip(&l.layout.terms).enumerate().map(|(i,((x,r),t))|json!({"index":i,"span":x.span,"class":t.class,"role":t.role,"selected_lexical_reading":r})).collect::<Vec<_>>();
   let bindings=typed.iter().filter(|x|matches!(x["role"].as_str(),Some("restrictor_head"|"attribute_modifier"))).map(|x|json!({"token_index":x["index"],"role":x["role"],"slot_kind":if x["role"]=="restrictor_head"{"noun_slot"}else{"attribute_slot"},"span":x["span"],"class":x["class"],"selected_lexical_reading":x["selected_lexical_reading"],"semantic_membership_assigned":false})).collect::<Vec<_>>();
   let interpretation=json!({"question_mode":"count","scope":l.layout.flags.scope,"visibility":l.layout.flags.visibility,"negation":l.layout.flags.negation,"reference":l.layout.flags.reference,"tokens":typed,"edges":l.layout.edges,"role_order":l.layout.terms.iter().map(|t|&t.role).collect::<Vec<_>>(),"slot_bindings":bindings,"blocked_reasons":reasons,"scope_requires_attestation":true,"syntactic_tree_observed_from_teaching":true,"semantic_membership_assigned":false});
   let key=sha(&interpretation)?;let m=matched.entry(key).or_insert(Match{interpretation,all_ids:BTreeSet::new(),reusable_ids:BTreeSet::new()});m.all_ids.insert(l.layout_id.clone());if l.reusable{m.reusable_ids.insert(l.layout_id.clone());}
  }
 }
 let mut candidates=vec![];let mut blocked=vec![];let mut reusable_count=0;for m in matched.into_values(){let reusable=!m.reusable_ids.is_empty();if reusable{reusable_count+=1}let is_blocked=m.interpretation["blocked_reasons"].as_array().is_none_or(|x|!x.is_empty());let core=json!({"grammar_sha256":s.grammar_sha256,"source_sha256":digest(text),"interpretation":m.interpretation,"supporting_layout_ids":m.all_ids,"reusable_layout_ids":m.reusable_ids});let id=format!("qgc-{}",sha(&core)?);let c=json!({"candidate_id":id,"candidate_core":core,"interpretation":core["interpretation"],"supporting_layout_ids":core["supporting_layout_ids"],"reusable_layout_ids":core["reusable_layout_ids"],"reusable":reusable,"blocked_for_whole_scene":is_blocked,"syntax_only":true,"scope_requires_attestation":true,"source_kind":s.root.mode,"human_semantics_acquired":false,"numeric_value_assigned":false,"program_selected":false,"world_commitment":false});if is_blocked{blocked.push(c.clone());}candidates.push(c);}
 candidates.sort_by_key(|c|c["candidate_id"].as_str().unwrap_or("").to_owned());blocked.sort_by_key(|c|c["candidate_id"].as_str().unwrap_or("").to_owned());
 let exact_conflict=s.conflicts.contains(&digest(text));let status=if exact_conflict{"abstain_conflicting_teaching"}else if candidates.len()>1{"abstain_ambiguous_learned_layout"}else if candidates.is_empty(){"abstain_no_learned_layout"}else if reusable_count==0{"abstain_insufficient_reusable_evidence"}else if !blocked.is_empty(){"abstain_scope_visibility_negation_or_reference"}else{"syntax_candidate_requires_attestation"};
 out["status"]=json!(status);out["candidate_count"]=json!(candidates.len());out["reusable_interpretation_count"]=json!(reusable_count);out["candidates"]=json!(candidates);out["blocked_alternatives"]=json!(blocked);out["matched_lexical_layout_combinations"]=json!(combinations);finish(out)
}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
enum Replay{Observation{observation:Value},Proposal{sentence:String}}
impl Store{
 pub fn question_grammar_start(&mut self,id:&str,spec:Value)->Res<Value>{let root=Root::start(id,serde_json::from_value(spec)?)?;self.append(Book::from([(root_key(id),root.record()?)]))?;self.question_grammar_status(id)}
 fn question_grammar_load(&self,id:&str)->Res<State>{if !id_ok(id){return Err("invalid syntax inquiry ID".into())}let r=self.book.get(&root_key(id)).ok_or("unknown question grammar inquiry")?;let root:Root=serde_json::from_value(r.value["root"].clone())?;root.check(id)?;if *r!=root.record()?{return Err("stored question grammar root record mismatch".into())}let prefix=format!("{}:observation:",root_key(id));let mut entries=vec![];for (k,r) in self.book.iter().filter(|(k,_)|k.starts_with(&prefix)){let o:Observation=serde_json::from_value(r.value["observation"].clone())?;o.check(&root,&entries)?;if *k!=obs_key(id,o.ordinal)||*r!=o.record(id)?{return Err("stored syntax observation receipt mismatch".into())}entries.push(o);}let history_sha256=sha(&entries)?;let layouts=layouts(&entries)?;let conflicts=conflicts(&entries);let grammar_sha256=sha(&(sha(&root)?,&history_sha256,&layouts,&conflicts))?;Ok(State{root,entries,layouts,conflicts,history_sha256,grammar_sha256})}
 pub fn question_grammar_observe(&mut self,id:&str,request:Value)->Res<Value>{if serde_json::to_vec(&request)?.len()>MAX_REQUEST{return Err("syntax teaching request budget".into())}let s=self.question_grammar_load(id)?;let e=Observation::build(&s.root,&s.entries,serde_json::from_value(request)?)?;let receipt=observation_receipt(id,&e,&s.entries)?;self.append(Book::from([(obs_key(id,e.ordinal),e.record(id)?)]))?;Ok(receipt)}
 pub fn question_grammar_status(&self,id:&str)->Res<Value>{let s=self.question_grammar_load(id)?;let fragments=fragments(&s.entries)?;let mut v=json!({"schema":STATUS_SCHEMA,"id":id,"mode":s.root.mode,"root_sha256":sha(&s.root)?,"history_sha256":s.history_sha256,"grammar_sha256":s.grammar_sha256,"observation_count":s.entries.len(),"active_observation_count":active(&s.entries).len(),"competing_layout_count":s.layouts.len(),"reusable_layout_count":s.layouts.iter().filter(|l|l.reusable).count(),"layouts":s.layouts,"conflicting_sentence_sha256s":s.conflicts,"independent_reuse_group_threshold":2,"independent_slot_value_threshold":2,"source_identity_independently_verified":false,"human_semantics_acquired":false,"world_commitment":false});v["observed_local_fragment_count"]=json!(fragments.len());v["local_fragment_set_sha256"]=json!(sha(&fragments)?);v["reusable_local_fragment_count"]=json!(fragments.iter().filter(|f|f.reusable).count());v["reusable_local_fragments"]=json!(fragments.iter().filter(|f|f.reusable).collect::<Vec<_>>());v["local_fragments_used_to_synthesize_full_layout"]=json!(false);Ok(v)}
 pub fn question_grammar_propose(&self,id:&str,sentence:&str)->Res<Value>{let s=self.question_grammar_load(id)?;let origin=if s.root.mode=="authored_teaching"{"authored_observed_lexical_readings"}else{"registered_ewt_lexical_candidates"};if sentence.is_empty()||sentence.len()>MAX_BYTES||orthographic(sentence).len()>MAX_TOKENS||orthographic(sentence).is_empty(){let mut v=proposal_base(&s,sentence,origin);v["status"]=json!("abstain_resource_limit");return finish(v)}let tokens=if s.root.mode=="authored_teaching"{authored_lattice(&s,sentence)?}else{match prior_lattice(self,sentence)?{Ok(x)=>x,Err(reason)=>{let mut v=proposal_base(&s,sentence,origin);v["status"]=json!("abstain_missing_or_ambiguous_prior_lexical_evidence");v["reason"]=json!(reason);return finish(v)}}};propose_from(&s,sentence,tokens,origin)}
 /// Internal composition seam only. Upstream morphology/lexical bridge owns
 /// the independent verification of its exact source candidates; this module
 /// verifies raw spans and learned template application, not upstream proof.
 pub(super) fn question_grammar_propose_with_lexical_lattice(&self,id:&str,sentence:&str,lattice:&Value)->Res<Value>{if serde_json::to_vec(lattice)?.len()>MAX_REQUEST{return Err("external lexical lattice budget".into())}let s=self.question_grammar_load(id)?;let l:Lattice=serde_json::from_value(lattice.clone())?;propose_from(&s,sentence,l.tokens,"conditional_external_lexical_evidence")}
 pub fn question_grammar_replay(&self,id:&str,request:Value,receipt:Value)->Res<Value>{if serde_json::to_vec(&request)?.len()>MAX_REQUEST{return Err("question grammar replay budget".into())}match serde_json::from_value::<Replay>(request)?{Replay::Observation{observation}=>{let s=self.question_grammar_load(id)?;let o:Observe=serde_json::from_value(observation)?;let i=s.entries.iter().position(|e|e.observation_id==o.observation_id).ok_or("unknown recorded syntax teaching observation")?;let e=Observation::build(&s.root,&s.entries[..i],o)?;if e!=s.entries[i]||receipt!=observation_receipt(id,&e,&s.entries[..i])?{return Err("historical exact syntax observation receipt mismatch".into())}Ok(json!({"status":"verified_exact_historical_syntax_observation_receipt","observation_sha256":sha(&e)?,"source_identity_independently_verified":false,"human_semantics_acquired":false,"world_commitment":false}))},Replay::Proposal{sentence}=>{let expected=self.question_grammar_propose(id,&sentence)?;if expected!=receipt{return Err("current exact question grammar proposal receipt mismatch".into())}Ok(json!({"status":"verified_exact_current_question_grammar_proposal","proposal_sha256":expected["proposal_sha256"],"human_semantics_acquired":false,"world_commitment":false}))}}}
}

#[cfg(test)]
mod tests{
 use super::*;
 use std::{fs,path::PathBuf,time::{SystemTime,UNIX_EPOCH}};
 struct Temp(PathBuf);impl Temp{fn new()->Self{let p=std::env::temp_dir().join(format!("idea-a9q-grammar-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));fs::create_dir(&p).unwrap();Self(p)}}impl Drop for Temp{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
 fn source(group:&str)->Value{json!({"source_id":"a9q-authored-source","source_kind":AUTHORED,"artifact_sha256":digest("a9q-authored-artifact"),"license_sha256":digest("a9q-authored-license"),"row_sha256":digest(&format!("row-{group}")),"group_sha256":digest(group),"annotation_sha256":digest(&format!("annotation-{group}")),"source_receipt_sha256":digest(&format!("receipt-{group}")),"typed_parse_attested":true})}
 fn typed(text:&str,attribute:&str,noun:&str,observation_id:&str,group:&str,scope:&str)->Value{
  let spans=orthographic(text);assert_eq!(spans.len(),7);let roles=["operator","operator","attribute_modifier","restrictor_head","predicate","expletive","punctuation"];
  let spec=vec![("how","ADV","WRB",json!({"PronType":"Int"})),("many","ADJ","JJ",json!({"Degree":"Pos"})),(attribute,"ADJ","JJ",json!({"Degree":"Pos"})),(noun,"NOUN","NNS",json!({"Number":"Plur"})),("be","VERB","VBP",json!({"Mood":"Ind","Number":"Plur","Person":"3","Tense":"Pres","VerbForm":"Fin"})),("there","PRON","EX",json!({"PronType":"Dem"})),("?","PUNCT",".",json!({}))];
  let tokens=spans.into_iter().zip(spec).zip(roles).map(|((s,(lemma,upos,xpos,feats)),role)|json!({"start_byte":s.start_byte,"end_byte":s.end_byte,"surface":s.surface,"lemma":lemma,"upos":upos,"xpos":xpos,"feats":feats,"role":role})).collect::<Vec<_>>();
  let edges=json!([{"child":0,"head":1,"relation":"advmod"},{"child":1,"head":3,"relation":"amod"},{"child":2,"head":3,"relation":"amod"},{"child":3,"head":4,"relation":"nsubj"},{"child":4,"head":null,"relation":"root"},{"child":5,"head":4,"relation":"expl"},{"child":6,"head":4,"relation":"punct"}]);
  json!({"observation_id":observation_id,"sentence":text,"tokens":tokens,"edges":edges,"scope":scope,"visibility":"none","negation":"none","reference":"none","source":source(group),"persist_observation":true})
 }
 fn start(s:&mut Store,id:&str){s.question_grammar_start(id,json!({"mode":"authored_teaching","persist_inquiry":true})).unwrap();}
 #[test]
 fn actual_store_two_teaching_groups_learn_recombined_layout(){
  let t=Temp::new();let path=t.0.join("questions.grafeo");let receipt;let proposal;let a=typed("How many blue circles are there?","blue","circle","a9q-obs-blue","a9q-group-blue","whole_scene");let b=typed("How many yellow triangles are there?","yellow","triangle","a9q-obs-yellow","a9q-group-yellow","whole_scene");
  {let mut s=Store::open(&path).unwrap();start(&mut s,"a9q-authored");receipt=s.question_grammar_observe("a9q-authored",a.clone()).unwrap();assert_eq!(s.question_grammar_status("a9q-authored").unwrap()["reusable_layout_count"],0);assert_eq!(s.question_grammar_propose("a9q-authored","How many blue circles are there?").unwrap()["status"],"abstain_insufficient_reusable_evidence");s.question_grammar_observe("a9q-authored",b).unwrap();let st=s.question_grammar_status("a9q-authored").unwrap();assert_eq!(st["reusable_layout_count"],1);assert_eq!(st["active_observation_count"],2);let l=st["layouts"].as_array().unwrap().iter().find(|x|x["reusable"]==true).unwrap();assert_eq!(l["slot_diversity"]["2"],2);assert_eq!(l["slot_diversity"]["3"],2);
   proposal=s.question_grammar_propose("a9q-authored","How many blue triangles are there?").unwrap();assert_eq!(proposal["status"],"syntax_candidate_requires_attestation","{proposal}");assert_eq!(proposal["candidate_count"],1);let c=&proposal["candidates"][0];assert_eq!(c["candidate_id"],format!("qgc-{}",sha(&c["candidate_core"]).unwrap()));assert_eq!(c["interpretation"]["slot_bindings"][0]["slot_kind"],"attribute_slot");assert_eq!(c["interpretation"]["slot_bindings"][1]["slot_kind"],"noun_slot");assert_eq!(c["interpretation"]["slot_bindings"][1]["selected_lexical_reading"]["lemma"],"triangle");assert_eq!(c["interpretation"]["semantic_membership_assigned"],false);assert_eq!(c["scope_requires_attestation"],true);
   for q in ["How many red cubes are there?","How many blue triangles are visible?","How many blue triangles are there in a box?","How many blue triangles are not there?"]{assert!(s.question_grammar_propose("a9q-authored",q).unwrap()["status"].as_str().unwrap().starts_with("abstain_"));}
   assert_eq!(s.question_grammar_replay("a9q-authored",json!({"kind":"observation","observation":a.clone()}),receipt.clone()).unwrap()["status"],"verified_exact_historical_syntax_observation_receipt");}
  let physical=fs::read(&path).unwrap();{let s=Store::open(&path).unwrap();assert_eq!(s.question_grammar_propose("a9q-authored","How many blue triangles are there?").unwrap(),proposal);assert!(s.question_grammar_replay("a9q-authored",json!({"kind":"proposal","sentence":"How many blue triangles are there?"}),proposal).is_ok());assert!(s.question_grammar_replay("a9q-authored",json!({"kind":"observation","observation":a}),receipt).is_ok());}assert_eq!(fs::read(&path).unwrap(),physical);
 }
 #[test]
 fn generic_noun_slots_and_unresolved_source_scope_remain_blocked(){let t=Temp::new();let mut s=Store::open(&t.0.join("questions.grafeo")).unwrap();start(&mut s,"a9q-generic");s.question_grammar_observe("a9q-generic",typed("How many careful people are there?","careful","person","a9q-obs-people","a9q-group-people","unresolved")).unwrap();s.question_grammar_observe("a9q-generic",typed("How many old trains are there?","old","train","a9q-obs-trains","a9q-group-trains","unresolved")).unwrap();let p=s.question_grammar_propose("a9q-generic","How many careful trains are there?").unwrap();assert_eq!(p["reusable_interpretation_count"],1);assert_eq!(p["status"],"abstain_scope_visibility_negation_or_reference");assert_eq!(p["blocked_alternatives"][0]["interpretation"]["scope"],"unresolved");assert_eq!(p["blocked_alternatives"][0]["interpretation"]["slot_bindings"][1]["slot_kind"],"noun_slot");assert_eq!(p["blocked_alternatives"][0]["interpretation"]["semantic_membership_assigned"],false);}
 #[test]
 fn conflicting_teaching_revision_and_stale_proposal(){let t=Temp::new();let mut s=Store::open(&t.0.join("questions.grafeo")).unwrap();start(&mut s,"a9q-conflict");let a=typed("How many blue circles are there?","blue","circle","a9q-obs-blue","a9q-group-blue","whole_scene");let b=typed("How many yellow triangles are there?","yellow","triangle","a9q-obs-yellow","a9q-group-yellow","whole_scene");s.question_grammar_observe("a9q-conflict",a.clone()).unwrap();s.question_grammar_observe("a9q-conflict",b).unwrap();let original=s.question_grammar_propose("a9q-conflict","How many blue circles are there?").unwrap();assert_eq!(original["status"],"syntax_candidate_requires_attestation");let mut c=typed("How many blue circles are there?","blue","circle","a9q-conflicting-scope","a9q-group-conflict","box_relative");s.question_grammar_observe("a9q-conflict",c.clone()).unwrap();assert_eq!(s.question_grammar_propose("a9q-conflict","How many blue circles are there?").unwrap()["status"],"abstain_conflicting_teaching");let mut duplicate=a.clone();duplicate["observation_id"]=json!("a9q-duplicate");duplicate["source"]["source_id"]=json!("a9q-laundered-source");assert!(s.question_grammar_observe("a9q-conflict",duplicate).is_err());c["supersedes_observation_id"]=json!("a9q-conflicting-scope");c["observation_id"]=json!("a9q-correction");c["scope"]=json!("whole_scene");c["source"]["annotation_sha256"]=json!(digest("corrected-authored-scope"));s.question_grammar_observe("a9q-conflict",c).unwrap();let revised=s.question_grammar_propose("a9q-conflict","How many blue circles are there?").unwrap();assert_eq!(revised["status"],"syntax_candidate_requires_attestation");assert_ne!(original["grammar_sha256"],revised["grammar_sha256"]);assert!(s.question_grammar_replay("a9q-conflict",json!({"kind":"proposal","sentence":"How many blue circles are there?"}),original).is_err());}
 #[test]
 fn source_pins_tree_and_label_rejected(){let t=Temp::new();let mut s=Store::open(&t.0.join("questions.grafeo")).unwrap();start(&mut s,"a9q-source-guard");let original=typed("How many blue circles are there?","blue","circle","a9q-obs-blue","a9q-group-blue","whole_scene");let mut bad=original.clone();bad["source"]["artifact_sha256"]=json!(EWT_TRAIN);assert!(s.question_grammar_observe("a9q-source-guard",bad).is_err());let mut bad=original.clone();bad["edges"][0]["head"]=json!(0);assert!(s.question_grammar_observe("a9q-source-guard",bad).is_err());let mut bad=original.clone();bad["tokens"][0]["end_byte"]=json!(2);assert!(s.question_grammar_observe("a9q-source-guard",bad).is_err());let mut bad=original.clone();bad["truth"]=json!(true);assert!(s.question_grammar_observe("a9q-source-guard",bad).is_err());s.question_grammar_start("a9q-prior-guard",json!({"mode":"prior_backed_teaching","persist_inquiry":true})).unwrap();assert!(s.question_grammar_observe("a9q-prior-guard",original).is_err());}
 #[test]
 fn external_lattice_is_conditional_not_semantic_membership(){let t=Temp::new();let mut s=Store::open(&t.0.join("questions.grafeo")).unwrap();start(&mut s,"a9q-lattice");s.question_grammar_observe("a9q-lattice",typed("How many blue circles are there?","blue","circle","a9q-obs-blue","a9q-group-blue","whole_scene")).unwrap();s.question_grammar_observe("a9q-lattice",typed("How many yellow triangles are there?","yellow","triangle","a9q-obs-yellow","a9q-group-yellow","whole_scene")).unwrap();let text="How many green cubes are there?";let teaching=typed(text,"green","cube","a9q-external-hypothesis","a9q-external-group","whole_scene");let lattice=json!({"tokens":teaching["tokens"].as_array().unwrap().iter().map(|t|json!({"span":{"start_byte":t["start_byte"],"end_byte":t["end_byte"],"surface":t["surface"]},"readings":[{"lemma":t["lemma"],"upos":t["upos"],"xpos":t["xpos"],"feats":t["feats"],"evidence":{"kind":"authored_external_lexical_fixture_not_independent_proof"}}]})).collect::<Vec<_>>()});assert_eq!(s.question_grammar_propose("a9q-lattice",text).unwrap()["status"],"abstain_missing_lexical_evidence");let p=s.question_grammar_propose_with_lexical_lattice("a9q-lattice",text,&lattice).unwrap();assert_eq!(p["status"],"syntax_candidate_requires_attestation");assert_eq!(p["lexical_evidence_origin"],"conditional_external_lexical_evidence");assert_eq!(p["candidates"][0]["interpretation"]["semantic_membership_assigned"],false);}
 #[test]
 fn reusable_local_fragments_do_not_invent_full_tree(){let t=Temp::new();let mut s=Store::open(&t.0.join("questions.grafeo")).unwrap();start(&mut s,"a9q-local-fragments");s.question_grammar_observe("a9q-local-fragments",typed("How many blue circles are there?","blue","circle","a9q-obs-blue","a9q-group-blue","whole_scene")).unwrap();let mut short=typed("How many yellow triangles are there?","yellow","triangle","a9q-short-tree","a9q-short-group","whole_scene");let text="How many yellow triangles?";short["sentence"]=json!(text);let ts=short["tokens"].as_array_mut().unwrap();ts.remove(5);ts.remove(4);let spans=orthographic(text);for (t,span) in ts.iter_mut().zip(spans){t["start_byte"]=json!(span.start_byte);t["end_byte"]=json!(span.end_byte);t["surface"]=json!(span.surface);}short["edges"]=json!([{"child":0,"head":1,"relation":"advmod"},{"child":1,"head":3,"relation":"amod"},{"child":2,"head":3,"relation":"amod"},{"child":3,"head":null,"relation":"root"},{"child":4,"head":3,"relation":"punct"}]);s.question_grammar_observe("a9q-local-fragments",short).unwrap();let st=s.question_grammar_status("a9q-local-fragments").unwrap();assert_eq!(st["reusable_layout_count"],0);assert!(st["reusable_local_fragment_count"].as_u64().unwrap()>=2);assert_eq!(st["local_fragments_used_to_synthesize_full_layout"],false);assert!(st["reusable_local_fragments"].as_array().unwrap().iter().all(|f|f["diagnostic_only"]==true&&f["full_tree_synthesis_authorized"]==false));let p=s.question_grammar_propose("a9q-local-fragments","How many blue triangles are there?").unwrap();assert_eq!(p["status"],"abstain_insufficient_reusable_evidence");}
}
