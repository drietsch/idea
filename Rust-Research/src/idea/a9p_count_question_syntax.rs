//! A9p bounded interrogative cardinality *syntax* proposals, independent of
//! A9n existential truth acquisition. Whole-scene interpretation and literal
//! CLEVR attribute membership are supplied conditional contracts, not human
//! meanings established by EWT. No scene, answer, numeric lookup or label.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SYNTAX:&str="source:ewt-syntax-a7";
const LEX:&str="source:ewt-lexicon-a7b";
const SCHEMA:&str="idea-a9p-count-question-syntax-proposals-v1";
const FRAME:&str="a9p_how_many_whole_scene_v1";
const CONTRACT:&str="clevr_literal_shape_color_v1";
const MAX_COMBINATIONS:usize=512;
const MORPH:[&str;13]=["Case","Definite","Number","Person","Gender","Poss","PronType","Reflex","Polarity","VerbForm","Voice","Tense","Mood"];
fn raw_sha(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class{upos:String,morph:BTreeMap<String,String>}
impl Class{
 fn from(v:&Value,key:&str)->Option<Self>{let m=v[key].as_object()?;Some(Self{upos:v["upos"].as_str()?.into(),morph:m.iter().filter(|(k,_)|MORPH.contains(&k.as_str())).map(|(k,v)|Some((k.clone(),v.as_str()?.to_owned()))).collect::<Option<_>>()?})}
 fn feat(&self,k:&str)->Option<&str>{self.morph.get(k).map(String::as_str)}
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Lexical{lemma:String,xpos:String,upos:String,feats:BTreeMap<String,String>}
#[derive(Clone,Debug)]
struct Reading{key:Lexical,class:Class,evidence:Vec<Value>}
#[derive(Clone,Debug)]
struct Token{span:Span,readings:Vec<Reading>,unadmitted_readings:Vec<Value>,wrapper_paths:Vec<Value>,merged_paths:Vec<Value>}
impl Token{
 fn receipt(&self)->Value{json!({"span":self.span,"source":LEX,
  "reusable_readings":self.readings.iter().map(|r|json!({"reading":r.key,"class":r.class,"evidence":r.evidence})).collect::<Vec<_>>(),
  "unadmitted_readings":self.unadmitted_readings,"wrapper_paths":self.wrapper_paths,"competing_merged_spans":self.merged_paths,
  "sense_resolved":false})}
}
fn ids(v:&Value)->Option<BTreeSet<String>>{
 let a=v.as_array()?;let mut s=BTreeSet::new();
 for x in a{let x=x.as_str()?;if x.len()!=64||!x.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))||!s.insert(x.into()){return None}}Some(s)
}
fn support(v:&Value)->Option<Value>{
 let d=ids(&v["document_ids"])?;let s=ids(&v["sentence_ids"])?;let n=v["occurrences"].as_u64()?;
 if d.is_empty()||s.len()<d.len()||n<s.len() as u64{return None}
 Some(json!({"document_count":d.len(),"sentence_count":s.len(),"occurrences":n,
  "document_ids_sha256":sha(&d).ok()?,"sentence_ids_sha256":sha(&s).ok()?,"support_sha256":sha(&(d,s)).ok()?}))
}
fn two_docs(v:&Value)->bool{v["document_count"].as_u64().unwrap_or(0)>=2}
fn tokenize(text:&str,lattice:&Value)->Res<Result<(Vec<Token>,Vec<Value>),&'static str>>{
 if lattice["text"]!=text||lattice["status"]!="lexical_proposals"||lattice["source_key"]!=LEX||lattice["selected_path"]!=Value::Null||lattice["world_commitment"]!=false{return Ok(Err("lexical_prior_missing_or_unverified"))}
 let spans=lattice["orthographic_spans"].as_array().ok_or("missing orthographic spans")?;
 let entries=lattice["span_lattice"].as_array().ok_or("missing lexical lattice")?;
 if !(6..=7).contains(&spans.len()){return Ok(Err("unsupported_question_scope_or_token_shape"))}
 let mut out=vec![];let mut issues=vec![];let mut end=0;
 for v in spans{
  let s:Span=serde_json::from_value(v.clone())?;
  if s.start_byte<end||s.start_byte>=s.end_byte||text.get(s.start_byte..s.end_byte)!=Some(&s.surface)||!text.get(end..s.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("invalid exact question input coverage".into())}
  end=s.end_byte;
  let matching:Vec<_>=entries.iter().filter(|e|e["start_byte"]==s.start_byte&&e["end_byte"]==s.end_byte).collect();
  if matching.len()!=1{return Ok(Err("unresolved_exact_token_span"))}
  let e=matching[0];
  let mut wrappers=vec![];
  for w in e["observed_wrapper_paths"].as_array().ok_or("missing wrapper candidate bank")?{
   let r=support(&w["support"]).ok_or("malformed wrapper support")?;
   let form=w["form"].as_str().ok_or("malformed wrapper form")?;
   let components=w["components"].as_array().ok_or("malformed wrapper components")?;
   if form.is_empty()||components.len()<2||components.iter().any(|c|c["form"].as_str().is_none_or(str::is_empty)||c["reading"].as_object().is_none()){return Err("malformed wrapper path".into())}
   let competing=two_docs(&r);
   if competing{issues.push(json!({"reason":"competing_reusable_wrapper_path","span":s}));}
   wrappers.push(json!({"form":form,"components":components,"support":r,"admitted":false,
    "reason":if competing{"competing_reusable_wrapper_path"}else{"below_reusable_two_document_threshold"}}));
  }
  let merged=entries.iter().filter(|x|x["start_byte"]==s.start_byte&&x["end_byte"].as_u64().unwrap_or(0)>s.end_byte as u64)
   .map(|x|json!({"start_byte":x["start_byte"],"end_byte":x["end_byte"],"surface":x["surface"],"admitted":false})).collect::<Vec<_>>();
  if !merged.is_empty(){issues.push(json!({"reason":"competing_merged_tokenization","span":s}));}
  let mut readings=BTreeMap::<Lexical,(Class,Vec<Value>)>::new();let mut unadmitted=vec![];
  for kind in ["exact_readings","case_variant_readings"]{
   for r in e[kind].as_array().ok_or("missing lexical reading bank")?{
    let ev=support(&r["support"]).ok_or("malformed lexical support")?;
    let lr=&r["reading"];let lemma=lr["lemma"].as_str().ok_or("missing reading lemma")?;
    let xpos=lr["xpos"].as_str().ok_or("missing reading xpos")?;
    let class=Class::from(lr,"feats").ok_or("malformed lexical class")?;
    let feats:BTreeMap<String,String>=serde_json::from_value(lr["feats"].clone())?;
    let key=Lexical{lemma:lemma.into(),xpos:xpos.into(),upos:class.upos.clone(),feats};
    let evidence=json!({"kind":kind,"form":r["form"],"reading":lr,"support":ev});
    if two_docs(&ev){readings.entry(key).or_insert((class,vec![])).1.push(evidence);}
    else{unadmitted.push(json!({"evidence":evidence,"admitted":false,"reason":"below_reusable_two_document_threshold"}));}
   }
  }
  if readings.is_empty(){issues.push(json!({"reason":"no_reusable_exact_lexical_reading","span":s}));}
  if readings.len()>16{issues.push(json!({"reason":"lexical_reading_budget","span":s}));}
  out.push(Token{span:s,readings:readings.into_iter().map(|(key,(class,evidence))|Reading{key,class,evidence}).collect(),
   unadmitted_readings:unadmitted,wrapper_paths:wrappers,merged_paths:merged});
 }
 if !text.get(end..).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("uncovered trailing question text".into())}
 Ok(Ok((out,issues)))
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case")]
enum Attribute{Shape{value:String},Color{value:String}}
fn restrictor(s:&str)->Option<Vec<Attribute>>{
 // Literal supplied interface, not a lexical fallback. Every token must have
 // a reusable exact source-backed reading and all local edges below.
 if matches!(s,"object"|"thing"|"item"){return Some(vec![])}
 matches!(s,"cube"|"sphere"|"cylinder").then(||vec![Attribute::Shape{value:s.into()}])
}
fn color(s:&str)->Option<Attribute>{
 matches!(s,"gray"|"red"|"blue"|"green"|"brown"|"purple"|"cyan"|"yellow")
  .then(||Attribute::Color{value:s.into()})
}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Frame{VerbalExistential,NominalCopular}
#[derive(Clone,Debug)]
struct Layout{
 frame:Frame,locative:bool,literal_contract_supported:bool,attributes:Vec<Attribute>,head:usize,verb:usize,there:usize,
 attribute_modifier:Option<usize>,edges:Vec<(usize,usize,&'static str)>,groups:Vec<(usize,&'static str)>
}
fn layout(rs:&[&Reading],locative:bool)->Option<Layout>{
 if !matches!(rs.len(),5|6){return None}
 let head=rs.len()-3;let verb=head+1;let there=head+2;
 let how=&rs[0].key;if how.lemma!="how"||how.upos!="ADV"||how.xpos!="WRB"||how.feats.get("PronType").map(String::as_str)!=Some("Int"){return None}
 let many=&rs[1].key;
 // In EWT many is normally ADJ/JJ; DET/PDT remains a candidate only if
 // reusable lexical and exact dependency evidence exists.
 let many_relation=match (many.lemma.as_str(),many.upos.as_str(),many.xpos.as_str()){
  ("many","ADJ","JJ") if many.feats.get("Degree").map(String::as_str)==Some("Pos")=>"amod",
  ("many","DET","PDT") if many.feats.get("PronType").map(String::as_str)==Some("Ind")=>"det",
  _=>return None};
 let noun=rs[head];if noun.key.upos!="NOUN"||noun.key.xpos!="NNS"||noun.class.feat("Number")!=Some("Plur"){return None}
 let supplied=restrictor(&noun.key.lemma);
 let mut literal_contract_supported=supplied.is_some();let mut attributes=supplied.unwrap_or_default();
 let attribute_modifier=(head==3).then_some(2);
 let mut edges=vec![(0,1,"advmod"),(1,head,many_relation)];
 if let Some(i)=attribute_modifier{
  if rs[i].key.upos!="ADJ"||rs[i].key.xpos!="JJ"||rs[i].key.feats.get("Degree").map(String::as_str)!=Some("Pos"){return None}
  if let Some(c)=color(&rs[i].key.lemma){attributes.push(c);}else{literal_contract_supported=false;}
  edges.push((i,head,"amod"));
 }
 let v=rs[verb];if v.key.lemma!="be"||v.key.xpos!="VBP"||!matches!(v.key.upos.as_str(),"VERB"|"AUX")||
  v.class.feat("VerbForm")!=Some("Fin")||v.class.feat("Mood")!=Some("Ind")||v.class.feat("Tense")!=Some("Pres")||
  v.class.feat("Person")!=Some("3")||v.class.feat("Number")!=Some("Plur"){return None}
 let t=&rs[there].key;if t.lemma!="there"||if locative{t.upos!="ADV"||t.xpos!="RB"}else{t.upos!="PRON"||t.xpos!="EX"}{return None}
 let tr=if locative{"advmod"}else{"expl"};
 let (frame,root)=if v.key.upos=="VERB"{edges.extend([(head,verb,"nsubj"),(there,verb,tr)]);(Frame::VerbalExistential,verb)}
 else{edges.extend([(verb,head,"cop"),(there,head,tr)]);(Frame::NominalCopular,head)};
 Some(Layout{frame,locative,literal_contract_supported,attributes,head,verb,there,attribute_modifier,edges,groups:vec![(1,"argument_shape"),(head,"nominal_shape"),(root,"argument_shape")]})
}
fn group_signature(rs:&[&Reading],l:&Layout,h:usize,family:&str)->Value{
 let mut children:Vec<_>=l.edges.iter().filter(|e|e.1==h&&if family=="nominal_shape"{matches!(e.2,"amod"|"det")}else{!matches!(e.2,"amod"|"det")}).collect();
 children.sort_by_key(|e|e.0);
 json!({"head_index":h,"family":family,"head":rs[h].class,"children":children.iter().map(|e|json!({"relation":e.2,"side":if e.0<h{"before"}else{"after"},"class":rs[e.0].class})).collect::<Vec<_>>()})
}
fn syntax_support(rows:&[Value],rs:&[&Reading],l:&Layout)->Res<(Vec<Value>,Vec<Value>)>{
 let mut receipts=vec![];let mut missing=vec![];
 for &(h,family) in &l.groups{
  let sig=group_signature(rs,l,h,family);
  let desired=sig["children"].as_array().ok_or("question desired dependency slots")?;
  let mut matching=vec![];let mut weak=vec![];
  for (ordinal,row) in rows.iter().enumerate(){
   let p=&row["pattern"];if p["family"]!=family||Class::from(&p["head"],"morph").as_ref()!=Some(&rs[h].class){continue}
   let Some(slots)=p["children"].as_array()else{continue};
   if slots.len()!=desired.len()||!slots.iter().zip(desired).all(|(s,d)|s["relation"]==d["relation"]&&s["side"]==d["side"]&&Class::from(&s["class"],"morph")==Class::from(&d["class"],"morph")){continue}
   let Some(r)=support(&row["support"])else{return Err("malformed acquired dependency evidence".into())};
   let receipt=json!({"source":SYNTAX,"ordinal":ordinal,"pattern":p,"pattern_sha256":sha(p)?,"support":r});
   if two_docs(&r){matching.push(receipt);}else{weak.push(receipt);}
  }
  if matching.is_empty(){
   let mut m=sig;m["reason"]=json!(if weak.is_empty(){"no_exact_observed_dependency_shape"}else{"exact_dependency_shape_below_reusable_two_document_threshold"});
   m["exact_below_threshold_patterns"]=json!(weak);missing.push(m);
  }
  else{receipts.push(json!({"group":sig,"matching_patterns":matching,"exact_below_threshold_patterns":weak,"joint_sentence_verified":false}));}
 }
 Ok((receipts,missing))
}
fn base(text:&str)->Value{json!({"schema":SCHEMA,"source_sha256":raw_sha(text),"status":"abstain_unresolved_or_unsupported_question",
 "candidate_count":0,"candidates":[],"competing_locative_candidates":[],"selected_candidate":null,"explicit_candidate_selection_required":true,
 "supplied_query_kind":"cardinality_question","query_kind_supplied_not_grounded":true,"answer":null,"numeric_value_assigned":false,"answer_token_parse":false,"label_seen":false,
 "whole_scene_scope_verified":false,"human_semantics_acquired":false,"interpretation_exhaustive":false,"raw_text_persisted":false,"world_commitment":false,
 "source_projection_origin":"supplied bounded how-many question layout and literal CLEVR restrictor contract; reusable EWT TRAIN lexical/dependency evidence only"})}
fn proposals(text:&str,lattice:&Value,rows:&[Value],pins:&Value)->Res<Value>{
 let mut out=base(text);
 let (mut tokens,issues)=match tokenize(text,lattice)?{Ok(x)=>x,Err(reason)=>{out["reason"]=json!(reason);return Ok(out)}};
 out["exact_token_evidence"]=json!(tokens.iter().map(Token::receipt).collect::<Vec<_>>());
 if !issues.is_empty(){
  out["token_issues"]=json!(issues);
  if issues.iter().any(|i|i["reason"]=="lexical_reading_budget"){out["status"]=json!("abstain_resource_limit");}
  else if issues.iter().any(|i|matches!(i["reason"].as_str(),Some("competing_reusable_wrapper_path"|"competing_merged_tokenization"))){out["status"]=json!("abstain_ambiguous_source_backed_syntax");}
  out["reason"]=issues[0]["reason"].clone();return Ok(out)
 }
 let terminal=tokens.pop().ok_or("question must have terminal punctuation")?;
 if terminal.span.surface!="?"||!terminal.readings.iter().any(|r|r.key.lemma=="?"&&r.key.upos=="PUNCT"&&r.key.xpos=="."){
  out["reason"]=json!("missing_reusable_question_mark");return Ok(out)
 }
 let mut count=1usize;for t in &tokens{count=count.saturating_mul(t.readings.len());}
 if count>MAX_COMBINATIONS{out["status"]=json!("abstain_resource_limit");out["reason"]=json!("lexical_cartesian_budget");return Ok(out)}
 if rows.is_empty(){out["reason"]=json!("syntax_prior_missing");return Ok(out)}
 let op_start=tokens[0].span.start_byte;let op_end=tokens[1].span.end_byte;
 let operator=Span{start_byte:op_start,end_byte:op_end,surface:text.get(op_start..op_end).ok_or("invalid exact operator span")?.into()};
 let opaque=raw_sha(&operator.surface);
 let mut candidates=BTreeMap::new();let mut rivals=BTreeMap::new();let mut missing=BTreeMap::new();let mut layouts=0;let mut contract_layouts=0;let mut unadmitted=0;
 for mut x in 0..count{
  let mut rs=vec![];for t in &tokens{rs.push(&t.readings[x%t.readings.len()]);x/=t.readings.len();}
  for locative in [false,true]{
   let Some(l)=layout(&rs,locative)else{continue};layouts+=1;if l.literal_contract_supported{contract_layouts+=1;}
   let (dep,absent)=syntax_support(rows,&rs,&l)?;
   if !absent.is_empty(){for m in absent{missing.insert(sha(&m)?,m);}continue}
   // Syntax diagnostics may inspect a reusable noun outside the supplied
   // literal scene contract, but cannot emit a count/world candidate for it.
   if !l.literal_contract_supported{unadmitted+=1;continue}
   let scope=if l.locative{"unresolved_locative"}else{"whole_scene"};
   let construction=json!({"schema":"idea-a9p-opaque-count-question-construction-v1","frame_version":FRAME,"frame":l.frame,
    "scope":scope,"scope_requires_attestation":true,"opaque_symbol_sha256":opaque,"operator_lexical_shapes":[rs[0].class.clone(),rs[1].class.clone()],
    "operator_lexical_xpos":[rs[0].key.xpos.clone(),rs[1].key.xpos.clone()],"head_class":rs[l.head].class,"verb_class":rs[l.verb].class,
    "verb_lemma":rs[l.verb].key.lemma,"attribute_modifier_present":l.attribute_modifier.is_some(),"syntax_edges":l.edges,
    "membership_contract":CONTRACT,"acquired_source_pins":pins,"interpretation_exhaustive":false,"outer_numeric_semantics_supplied":false});
   let cid=format!("natq-scope-{}",sha(&construction)?);
   let lex=tokens.iter().zip(&rs).map(|(t,r)|json!({"span":t.span,"source":LEX,"selected_syntactic_reading":r.key,"class":r.class,
    "readings":r.evidence,"other_reusable_lexical_readings":t.readings.iter().filter(|a|a.key!=r.key).map(|a|json!({"reading":a.key,"class":a.class,"evidence":a.evidence})).collect::<Vec<_>>(),
    "unadmitted_readings":t.unadmitted_readings,"unadmitted_wrapper_paths":t.wrapper_paths,"sense_resolved":false})).collect::<Vec<_>>();
   let projection=json!({"source_sha256":raw_sha(text),"construction_id":cid,"scope":scope,"scope_requires_attestation":true,
    "lexical_evidence":lex,"dependency_evidence":dep,"edges":l.edges,
    "role_spans":{"operator_span":operator,"interrogative":tokens[0].span,"quantity_modifier":tokens[1].span,
     "restrictor_head":tokens[l.head].span,"predicate":tokens[l.verb].span,"expletive_or_locative":tokens[l.there].span,
     "attribute_modifier":l.attribute_modifier.map(|i|&tokens[i].span)},
    "terminal_punctuation":terminal.receipt(),"restrictor_attributes":l.attributes,"membership_contract":CONTRACT,
    "local_membership_contract_supplied":true,"literal_restrictor_lemma":rs[l.head].key.lemma,"generic_all_present_objects_contract":matches!(rs[l.head].key.lemma.as_str(),"object"|"thing"|"item"),"whole_scope_independently_verified":false,"joint_parse_verified":false,"sense_resolved":false,
    "supplied_query_kind":"cardinality_question","query_kind_supplied_not_grounded":true,"answer":null,"numeric_value_assigned":false,"answer_token_parse":false});
   let id=format!("natq-{}",sha(&projection)?);
   let c=json!({"candidate_id":id,"construction_id":cid,"scope":scope,"opaque_symbol_sha256":opaque,
    "construction":construction,"projection":projection,"source_backed_syntax_only":true,"candidate_selected":false,"answer":null,
    "human_semantics_acquired":false,"world_commitment":false});
   if locative{rivals.insert(id,c);}else{candidates.insert(id,c);}
  }
 }
 let n=candidates.len();let nr=rivals.len();
 out["diagnostic"]=json!({"lexical_combinations":count,"bounded_layout_matches":layouts,"literal_contract_supported_layouts":contract_layouts,"dependency_supported_outside_literal_contract":unadmitted,"source_backed_locative_alternatives":nr,
  "missing_reusable_dependency_groups":missing.into_values().collect::<Vec<_>>(),"joint_parse_verified":false});
 out["candidate_count"]=json!(n);out["candidates"]=json!(candidates.into_values().collect::<Vec<_>>());
 out["competing_locative_candidates"]=json!(rivals.into_values().collect::<Vec<_>>());
 if nr>0||n>1{out["status"]=json!("abstain_ambiguous_source_backed_syntax");out["reason"]=json!("competing_supported_readings_or_scope")}
 else if n==1{out["status"]=json!("syntax_candidates_require_attestation");out["reason"]=json!("unique_bounded_supported_question_layout_not_resolved_human_scope")}
 else{out["reason"]=json!(if layouts==0{"unsupported_how_many_question_layout"}else if contract_layouts==0{"unsupported_literal_restrictor_contract"}else{"missing_reusable_dependency_support"})}
 Ok(out)
}
impl Store{
 pub fn nat_count_question_syntax_propose(&self,question:&str)->Res<Value>{
  if question.len()>1024{let mut out=base(question);out["status"]=json!("abstain_resource_limit");out["reason"]=json!("input_byte_budget");return Ok(out)}
  let lattice=self.ewt_lexicon_lookup(question)?;
  // A verified lexical refusal never needs to open/clone the large acquired
  // dependency graph. Any candidate still requires the actual cold-verified
  // syntax prior. This is only a fail-closed performance preflight.
  let lexical_ready=match tokenize(question,&lattice)?{
   Ok((tokens,issues))=>issues.is_empty()&&tokens.last().is_some_and(|t|
    t.span.surface=="?"&&t.readings.iter().any(|r|r.key.lemma=="?"&&r.key.upos=="PUNCT"&&r.key.xpos=="."))
    &&tokens.iter().take(tokens.len().saturating_sub(1)).fold(1usize,|n,t|n.saturating_mul(t.readings.len()))<=MAX_COMBINATIONS,
   Err(_)=>false,
  };
  let rows=if lexical_ready{self.syntax_patterns()?}else{Vec::new()};
  let pins=json!({"syntax":{"source":SYNTAX,"prior":self.book.get(SYNTAX).map(|r|&r.value["prior"])},
   "lexical":{"source":LEX,"artifact_sha256":lattice["source_artifact_sha256"]}});
  proposals(question,&lattice,&rows,&pins)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn evid(d:usize)->Value{let docs=(0..d).map(|i|format!("{:064x}",i+1)).collect::<Vec<_>>();let sent=(0..d).map(|i|format!("{:064x}",i+10)).collect::<Vec<_>>();json!({"document_ids":docs,"sentence_ids":sent,"occurrences":d})}
 fn rd(lemma:&str,upos:&str,xpos:&str,feats:Value,docs:usize)->Value{json!({"reading":{"lemma":lemma,"upos":upos,"xpos":xpos,"feats":feats},"support":evid(docs)})}
 fn vf()->Value{json!({"Mood":"Ind","Number":"Plur","Person":"3","Tense":"Pres","VerbForm":"Fin"})}
 fn spec<'a>(noun_surface:&'a str,noun_lemma:&str,color_surface:Option<&'a str>,docs:usize)->Vec<(&'a str,Vec<Value>)>{
  let mut v=vec![
   ("How",vec![rd("how","ADV","WRB",json!({"PronType":"Int"}),2),rd("how","ADV","WRB",json!({"PronType":"Rel"}),2)]),
   ("many",vec![rd("many","ADJ","JJ",json!({"Degree":"Pos"}),2),rd("many","DET","PDT",json!({"PronType":"Ind"}),1)])];
  if let Some(c)=color_surface{v.push((c,vec![rd(c,"ADJ","JJ",json!({"Degree":"Pos"}),2)]));}
  v.extend([(noun_surface,vec![rd(noun_lemma,"NOUN","NNS",json!({"Number":"Plur"}),docs)]),
   ("are",vec![rd("be","VERB","VBP",vf(),2)]),
   ("there",vec![rd("there","PRON","EX",json!({"PronType":"Dem"}),2),rd("there","ADV","RB",json!({"PronType":"Dem"}),2)]),
   ("?",vec![rd("?","PUNCT",".",json!({}),2)])]);v
 }
 fn fixture(text:&str,spec:Vec<(&str,Vec<Value>)>)->Value{
  let mut spans=vec![];let mut entries=vec![];let mut i=0;
  for (surface,rr) in spec{let start=i+text[i..].find(surface).unwrap();let end=start+surface.len();i=end;
   let mut span=json!({"start_byte":start,"end_byte":end,"surface":surface});spans.push(span.clone());
   span["observed_wrapper_paths"]=json!([]);span["exact_readings"]=json!(rr.into_iter().map(|mut r|{r["form"]=json!(surface);r}).collect::<Vec<_>>());
   span["case_variant_readings"]=json!([]);entries.push(span);
  }json!({"text":text,"status":"lexical_proposals","source_key":LEX,"selected_path":null,"world_commitment":false,"orthographic_spans":spans,"span_lattice":entries})
 }
 fn class(upos:&str,morph:Value)->Value{json!({"upos":upos,"morph":morph})}
 fn slot(r:&str,side:&str,c:Value)->Value{json!({"relation":r,"side":side,"class":c})}
 fn row(f:&str,h:Value,c:Vec<Value>,docs:usize)->Value{json!({"pattern":{"family":f,"head":h,"children":c},"support":evid(docs)})}
 fn rows(with_color:bool,rival:bool)->Vec<Value>{
  let noun=class("NOUN",json!({"Number":"Plur"}));let adj=class("ADJ",json!({}));let verb=class("VERB",vf());
  let mut mods=vec![slot("amod","before",adj.clone())];if with_color{mods.push(slot("amod","before",adj.clone()));}
  let mut a=vec![row("argument_shape",adj,vec![slot("advmod","before",class("ADV",json!({"PronType":"Int"})))],2),
   row("nominal_shape",noun.clone(),mods,2),
   row("argument_shape",verb.clone(),vec![slot("nsubj","before",noun.clone()),slot("expl","after",class("PRON",json!({"PronType":"Dem"})))],2)];
  if rival{a.push(row("argument_shape",verb,vec![slot("nsubj","before",noun),slot("advmod","after",class("ADV",json!({"PronType":"Dem"})))],2));}a
 }
 #[test]
 fn authored_synthetic_layout_exact_spans_and_no_answer(){
  // Unicode whitespace proves offsets are bytes, not character counts.
  let q="How\u{2003}many red cubes are there?";
  let p=proposals(q,&fixture(q,spec("cubes","cube",Some("red"),2)),&rows(true,false),&json!({"synthetic":true})).unwrap();
  assert_eq!(p["status"],"syntax_candidates_require_attestation","{p}");
  let c=&p["candidates"][0];let pr=&c["projection"];
  assert_eq!(c["candidate_id"],format!("natq-{}",sha(pr).unwrap()));
  assert_eq!(c["construction_id"],format!("natq-scope-{}",sha(&c["construction"]).unwrap()));
  let op=&pr["role_spans"]["operator_span"];
  assert_eq!(op["surface"],"How\u{2003}many");assert_eq!(op["start_byte"],0);assert_eq!(op["end_byte"],10);
  assert_eq!(&q[op["start_byte"].as_u64().unwrap() as usize..op["end_byte"].as_u64().unwrap() as usize],op["surface"].as_str().unwrap());
  assert_eq!(pr["restrictor_attributes"],json!([{"kind":"shape","value":"cube"},{"kind":"color","value":"red"}]));
  assert_eq!(pr["scope"],"whole_scene");assert_eq!(pr["scope_requires_attestation"],true);
  assert_eq!(pr["membership_contract"],CONTRACT);assert_eq!(pr["numeric_value_assigned"],false);assert!(pr["answer"].is_null());
  assert_eq!(pr["dependency_evidence"].as_array().unwrap().len(),3);
  assert_eq!(pr["lexical_evidence"][0]["other_reusable_lexical_readings"].as_array().unwrap().len(),1);
  assert_eq!(pr["lexical_evidence"][1]["unadmitted_readings"].as_array().unwrap().len(),1);
  assert_eq!(pr["lexical_evidence"][5]["other_reusable_lexical_readings"].as_array().unwrap().len(),1);
 }
 #[test]
 fn literal_object_contract_and_unknown_lexical_fail_closed(){
  let q="How many objects are there?";
  let p=proposals(q,&fixture(q,spec("objects","object",None,2)),&rows(false,false),&json!({})).unwrap();
  assert_eq!(p["status"],"syntax_candidates_require_attestation");
  assert_eq!(p["candidates"][0]["projection"]["restrictor_attributes"],json!([]));
  for (surface,lemma) in [("things","thing"),("items","item")]{
   let text=format!("How many {surface} are there?");
   let p=proposals(&text,&fixture(&text,spec(surface,lemma,None,2)),&rows(false,false),&json!({})).unwrap();
   assert_eq!(p["status"],"syntax_candidates_require_attestation");let pr=&p["candidates"][0]["projection"];
   assert_eq!(pr["restrictor_attributes"],json!([]));assert_eq!(pr["literal_restrictor_lemma"],lemma);
   assert_eq!(pr["generic_all_present_objects_contract"],true);
  }
  let p=proposals(q,&fixture(q,spec("objects","object",None,1)),&[],&json!({})).unwrap();
  assert_eq!(p["candidate_count"],0);assert_eq!(p["reason"],"no_reusable_exact_lexical_reading");
  assert_eq!(p["token_issues"][0]["span"]["surface"],"objects");
  assert_eq!(p["exact_token_evidence"][2]["unadmitted_readings"].as_array().unwrap().len(),1);
  let outside="How many books are there?";
  let p=proposals(outside,&fixture(outside,spec("books","book",None,2)),&rows(false,false),&json!({})).unwrap();
  assert_eq!(p["candidate_count"],0);assert_eq!(p["reason"],"unsupported_literal_restrictor_contract");
  assert_eq!(p["diagnostic"]["dependency_supported_outside_literal_contract"],1);
 }
 #[test]
 fn exact_dependency_and_source_backed_locative_rival(){
  let q="How many red cubes are there?";let f=fixture(q,spec("cubes","cube",Some("red"),2));let mut r=rows(true,false);
  r.remove(0);let p=proposals(q,&f,&r,&json!({})).unwrap();assert_eq!(p["candidate_count"],0);
  assert_eq!(p["reason"],"missing_reusable_dependency_support");
  assert!(p["diagnostic"]["missing_reusable_dependency_groups"].as_array().unwrap().iter().any(|g|g["head_index"]==1));
  let mut r=rows(true,false);r[0]["support"]=evid(1);let p=proposals(q,&f,&r,&json!({})).unwrap();assert_eq!(p["candidate_count"],0);
  assert!(p["diagnostic"]["missing_reusable_dependency_groups"].as_array().unwrap().iter().any(|g|g["head_index"]==1&&g["reason"]=="exact_dependency_shape_below_reusable_two_document_threshold"&&g["exact_below_threshold_patterns"][0]["support"]["document_count"]==1));
  let p=proposals(q,&f,&rows(true,true),&json!({})).unwrap();
  assert_eq!(p["status"],"abstain_ambiguous_source_backed_syntax");
  assert_eq!(p["candidate_count"],1);assert_eq!(p["competing_locative_candidates"][0]["scope"],"unresolved_locative");
 }
 #[test]
 fn scope_punctuation_and_wrapper_alternatives_fail_closed(){
  let q="How many objects are there?";let mut f=fixture(q,spec("objects","object",None,2));
  let mut w=json!({"form":"there","components":[{"form":"the","reading":{"lemma":"they"}},{"form":"re","reading":{"lemma":"be"}}],"support":evid(1)});
  f["span_lattice"][4]["observed_wrapper_paths"]=json!([w.clone()]);
  let p=proposals(q,&f,&rows(false,false),&json!({})).unwrap();
  assert_eq!(p["status"],"syntax_candidates_require_attestation");assert_eq!(p["exact_token_evidence"][4]["wrapper_paths"][0]["admitted"],false);
  w["support"]=evid(2);f["span_lattice"][4]["observed_wrapper_paths"]=json!([w]);
  let p=proposals(q,&f,&rows(false,false),&json!({})).unwrap();assert_eq!(p["status"],"abstain_ambiguous_source_backed_syntax");assert_eq!(p["candidate_count"],0);
  let unpunct="How many objects are there";let mut s=spec("objects","object",None,2);s.pop();
  assert_eq!(proposals(unpunct,&fixture(unpunct,s),&rows(false,false),&json!({})).unwrap()["candidate_count"],0);
  let scoped="How many objects are there in a box?";let mut s=spec("objects","object",None,2);s.pop();
  s.extend([("in",vec![rd("in","ADP","IN",json!({}),2)]),("a",vec![rd("a","DET","DT",json!({}),2)]),
   ("box",vec![rd("box","NOUN","NN",json!({"Number":"Sing"}),2)]),("?",vec![rd("?","PUNCT",".",json!({}),2)])]);
  assert_eq!(proposals(scoped,&fixture(scoped,s),&rows(false,false),&json!({})).unwrap()["candidate_count"],0);
 }
 #[test]
 fn actual_registered_prior_authored_diagnostics(){
  let Some(p)=std::env::var_os("IDEA_A9P_QUESTION_SMOKE_DB")else{eprintln!("actual disposable registered development DB not provided");return};
  let s=Store::open(&std::path::PathBuf::from(p)).unwrap();
  for question in ["How many objects are there?","How many red cubes are there?","How many blue spheres are there?",
   "How many green cylinders are there?","How many red circles are there?","How many books are there?","How many things are there?","How many items are there?","How many blue things are there?","How many red items are there?"]{
   let p=s.nat_count_question_syntax_propose(question).unwrap();
   eprintln!("AUTHORED {} {}",question,json!({"status":p["status"],"reason":p["reason"],"candidate_count":p["candidate_count"],"token_issues":p["token_issues"],"diagnostic":p["diagnostic"]}));
   assert_eq!(p["world_commitment"],false);assert!(p["answer"].is_null());assert_eq!(p["label_seen"],false);
   if p["status"]=="syntax_candidates_require_attestation"{assert_eq!(p["candidate_count"],1);assert_eq!(p["candidates"][0]["projection"]["scope_requires_attestation"],true);}
  }s.close().unwrap();
 }
}
