//! A9n raw existential/cardinality construction proposal. Only an explicitly
//! supplied bounded syntax/layout and local literal attribute contract are
//! tested against actual immutable EWT TRAIN lexical/dependency evidence.
//! No numeral-to-Nat table, semantic comparison, scene, feedback, or corpus
//! loader. Whole-scene interpretation remains a caller-attested hypothesis.
use super::{Res,Store,sha};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SYNTAX:&str="source:ewt-syntax-a7";
const LEX:&str="source:ewt-lexicon-a7b";
const FRAME:&str="a9n_existential_cardinality_whole_scene_v1";
const CONTRACT:&str="nlvr_literal_shape_color_v1";
const MAX_COMBINATIONS:usize=512;
// Match the exact previously acquired syntax projection. NumForm, NumType,
// Degree etc. are retained in full lexical receipts, not invented in shapes.
const MORPH:[&str;13]=["Case","Definite","Number","Person","Gender","Poss","PronType","Reflex","Polarity","VerbForm","Voice","Tense","Mood"];
fn digest(x:&str)->String{format!("{:x}",Sha256::digest(x.as_bytes()))}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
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
struct Token{span:Span,readings:Vec<Reading>,unadmitted_wrapper_paths:Vec<Value>}
fn ids(v:&Value)->Option<BTreeSet<String>>{let a=v.as_array()?;let mut s=BTreeSet::new();for x in a{let x=x.as_str()?;if x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit())||!s.insert(x.into()){return None}}Some(s)}
fn support_receipt(v:&Value)->Option<Value>{let d=ids(&v["document_ids"])?;let s=ids(&v["sentence_ids"])?;let n=v["occurrences"].as_u64()?;if d.is_empty()||s.len()<d.len()||n<s.len() as u64{return None}Some(json!({"document_count":d.len(),"sentence_count":s.len(),"occurrences":n,"document_ids_sha256":sha(&d).ok()?,"sentence_ids_sha256":sha(&s).ok()?,"support_sha256":sha(&(d,s)).ok()?}))}
fn reusable(v:&Value)->Option<Value>{support_receipt(v).filter(|r|r["document_count"].as_u64().unwrap_or(0)>=2)}
fn tokenize(text:&str,lattice:&Value)->Res<Result<Vec<Token>,&'static str>>{
 if lattice["text"]!=text||lattice["status"]!="lexical_proposals"||lattice["source_key"]!=LEX||lattice["selected_path"]!=Value::Null||lattice["world_commitment"]!=false{return Ok(Err("lexical_prior_missing_or_unverified"))}
 let spans=lattice["orthographic_spans"].as_array().ok_or("missing orthographic spans")?;
 let entries=lattice["span_lattice"].as_array().ok_or("missing lexical lattice")?;
 if !(4..=6).contains(&spans.len()){return Ok(Err("unsupported_scope_or_token_shape"))}
 let mut out=vec![];let mut end=0;
 for v in spans{
  let s:Span=serde_json::from_value(v.clone())?;
  if s.start_byte<end||s.start_byte>=s.end_byte||text.get(s.start_byte..s.end_byte)!=Some(&s.surface)||!text.get(end..s.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("invalid exact input coverage".into())}end=s.end_byte;
  let matching:Vec<_>=entries.iter().filter(|e|e["start_byte"]==s.start_byte&&e["end_byte"]==s.end_byte).collect();
  if matching.len()!=1{return Ok(Err("unresolved_token_span"))}
  // Apply the same >=2-document evidence criterion to learned segmentation
  // paths as lexical readings and syntax shapes. One-document wrapper paths
  // remain explicit unadmitted alternatives, not silently deleted. Never
  // select one or coerce its components into the candidate. A reusable or
  // malformed competing wrapper blocks the bounded whole-scene proposal.
  let mut unadmitted=vec![];
  let wrappers=matching[0]["observed_wrapper_paths"].as_array().ok_or("missing wrapper candidate bank")?;
  for w in wrappers{
   let r=support_receipt(&w["support"]).ok_or("malformed wrapper support")?;
   let Some(form)=w["form"].as_str()else{return Err("malformed wrapper form".into())};
   let Some(components)=w["components"].as_array()else{return Err("malformed wrapper components".into())};
   if form.is_empty()||components.len()<2||components.iter().any(|c|c["form"].as_str().is_none_or(str::is_empty)||c["reading"].as_object().is_none()){return Err("malformed wrapper path".into())}
   if r["document_count"].as_u64().unwrap_or(0)>=2{return Ok(Err("competing_reusable_wrapper_path"))}
   unadmitted.push(json!({"form":form,"components":components,"support":r,"admitted":false,"reason":"below_reusable_two_document_threshold"}));
  }
  if entries.iter().any(|e|e["start_byte"]==s.start_byte&&e["end_byte"].as_u64().unwrap_or(0)>s.end_byte as u64){return Ok(Err("competing_merged_tokenization"))}
  let mut readings=BTreeMap::<Lexical,(Class,Vec<Value>)>::new();
  for kind in ["exact_readings","case_variant_readings"]{for r in matching[0][kind].as_array().ok_or("missing reading bank")?{
   let Some(e)=reusable(&r["support"])else{continue};let lr=&r["reading"];
   let Some(lemma)=lr["lemma"].as_str()else{continue};let Some(xpos)=lr["xpos"].as_str()else{continue};let Some(c)=Class::from(lr,"feats")else{continue};
   let feats:BTreeMap<String,String>=serde_json::from_value(lr["feats"].clone())?;
   let key=Lexical{lemma:lemma.into(),xpos:xpos.into(),upos:c.upos.clone(),feats};
   readings.entry(key).or_insert((c,vec![])).1.push(json!({"kind":kind,"form":r["form"],"reading":lr,"support":e}));
  }}
  if readings.is_empty(){return Ok(Err("no_reusable_exact_lexical_reading"))}if readings.len()>16{return Ok(Err("lexical_reading_budget"))}
  out.push(Token{span:s,readings:readings.into_iter().map(|(key,(class,evidence))|Reading{key,class,evidence}).collect(),unadmitted_wrapper_paths:unadmitted});
 }
 if !text.get(end..).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("uncovered trailing text".into())}Ok(Ok(out))
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="snake_case")]
enum Attribute{Shape{value:String},Color{value:String}}
fn shape(s:&str)->Option<Attribute>{matches!(s,"circle"|"square"|"triangle").then(||Attribute::Shape{value:s.into()})}
fn color(s:&str)->Option<Attribute>{Some(Attribute::Color{value:match s{"black"=>"Black","yellow"=>"Yellow","blue"=>"#0099ff",_=>return None}.into()})}
#[derive(Clone,Copy,Debug,Serialize,PartialEq,Eq)]
#[serde(rename_all="snake_case")]
enum Frame{VerbalExistential,NominalCopular}
#[derive(Clone,Debug)]
struct Layout{frame:Frame,attributes:Vec<Attribute>,head:usize,edges:Vec<(usize,usize,&'static str)>,groups:Vec<(usize,&'static str)>}
fn layout(rs:&[&Reading],tokens:&[Token],locative:bool)->Option<Layout>{
 let n=rs.len();if !matches!(n,4|5){return None}let h=n-1;
 // Surface "there" has separately attested EX and locative ADV analyses.
 // The EX candidate cannot be selected merely from spelling. A reusable
 // source-backed competing locative layout is diagnosed and blocks admission.
 let there=&rs[0].key;if there.lemma!="there"||if locative{there.upos!="ADV"||there.xpos!="RB"}else{there.upos!="PRON"||there.xpos!="EX"}{return None}
 let v=&rs[1];if v.key.lemma!="be"||!matches!(v.class.upos.as_str(),"VERB"|"AUX")||v.class.feat("VerbForm")!=Some("Fin")||v.class.feat("Tense")!=Some("Pres")||v.class.feat("Mood")!=Some("Ind")||v.class.feat("Person")!=Some("3"){return None}
 let num=&rs[2].key;
 if num.upos!="NUM"||num.xpos!="CD"||num.feats.get("NumType").map(String::as_str)!=Some("Card")||!tokens[2].span.surface.chars().all(char::is_alphanumeric){return None}
 let noun=rs[h];if noun.class.upos!="NOUN"||!matches!(noun.class.feat("Number"),Some("Sing"|"Plur"))||noun.class.feat("Number")!=v.class.feat("Number"){return None}
 let mut attributes=vec![shape(&noun.key.lemma)?];let mut edges=vec![(2,h,"nummod")];if n==5{if rs[3].class.upos!="ADJ"||rs[3].key.xpos!="JJ"{return None}attributes.push(color(&rs[3].key.lemma)?);edges.push((3,h,"amod"));}
 let relation=if locative{"advmod"}else{"expl"};
 let (frame,groups)=if v.class.upos=="VERB"{edges.extend([(0,1,relation),(h,1,"nsubj")]);(Frame::VerbalExistential,vec![(1,"argument_shape"),(h,"nominal_shape")])}else{edges.extend([(0,h,relation),(1,h,"cop")]);(Frame::NominalCopular,vec![(h,"argument_shape"),(h,"nominal_shape")])};
 Some(Layout{frame,attributes,head:h,edges,groups})
}
fn syntax_support(rows:&[Value],rs:&[&Reading],l:&Layout)->Res<Option<Vec<Value>>>{
 let mut receipts=vec![];
 for &(h,family) in &l.groups{
  // The acquired prior separates nominal local modifications from argument
  // shape. For a copular nominal root, preserve both exact projections.
  let mut children:Vec<_>=l.edges.iter().filter(|e|e.1==h&&if family=="nominal_shape"{matches!(e.2,"nummod"|"amod")}else{!matches!(e.2,"nummod"|"amod")}).collect();children.sort_by_key(|e|e.0);
  let mut support=vec![];
  for (i,row) in rows.iter().enumerate(){let p=&row["pattern"];
   if p["family"]!=family||Class::from(&p["head"],"morph").as_ref()!=Some(&rs[h].class){continue}
   let Some(slots)=p["children"].as_array()else{continue};
   if slots.len()!=children.len()||!slots.iter().zip(&children).all(|(s,e)|s["relation"]==e.2&&s["side"]==(if e.0<h{"before"}else{"after"})&&Class::from(&s["class"],"morph").as_ref()==Some(&rs[e.0].class)){continue}
   if let Some(r)=reusable(&row["support"]){support.push(json!({"source":SYNTAX,"ordinal":i,"pattern":p,"pattern_sha256":sha(p)?,"support":r}));}
  }
  if support.is_empty(){return Ok(None)}receipts.push(json!({"head_index":h,"family":family,"matching_patterns":support,"joint_sentence_verified":false}));
 }Ok(Some(receipts))
}
fn base(text:&str)->Value{json!({"schema":"idea-a9n-count-syntax-proposals-v1","source_sha256":digest(text),"status":"abstain_unresolved_or_unsupported_scope","candidate_count":0,"candidates":[],"selected_candidate":null,"explicit_candidate_selection_required":true,"whole_scene_scope_verified":false,"numeric_value_assigned":false,"semantic_family_selected":false,"human_semantics_acquired":false,"interpretation_exhaustive":false,"raw_text_persisted":false,"world_commitment":false,"source_projection_origin":"supplied whole-scene existential layout + reusable EWT TRAIN local lexical and dependency shapes; no scene or outcome supplied"})}
fn proposals(text:&str,lattice:&Value,rows:&[Value],pins:&Value)->Res<Value>{
 let mut out=base(text);
 if rows.is_empty(){out["reason"]=json!("syntax_prior_missing");return Ok(out)}
 let mut tokens=match tokenize(text,lattice)?{Ok(ts)=>ts,Err(reason)=>{out["reason"]=json!(reason);return Ok(out)}};
 let terminal=if tokens.last().is_some_and(|t|t.span.surface=="."&&t.readings.iter().any(|r|r.key.upos=="PUNCT"&&r.key.xpos=="."&&r.key.lemma==".")){tokens.pop()}else{None};
 let mut count=1usize;for t in &tokens{count=count.saturating_mul(t.readings.len());}if count>MAX_COMBINATIONS{out["status"]=json!("abstain_resource_limit");out["reason"]=json!("lexical_cartesian_budget");return Ok(out)}
 let mut candidates=BTreeMap::new();let mut locative_rivals=BTreeMap::new();let mut layout_count=0;let mut missing_support=0;
 for mut i in 0..count{let mut rs=vec![];for t in &tokens{rs.push(&t.readings[i%t.readings.len()]);i/=t.readings.len();}
  for locative in [false,true]{let Some(l)=layout(&rs,&tokens,locative)else{continue};layout_count+=1;let Some(support)=syntax_support(rows,&rs,&l)?else{missing_support+=1;continue};
   let operator=&tokens[2].span;let opaque=digest(&operator.surface);let verb=&rs[1];let noun=&rs[l.head];
   let construction=json!({"schema":"idea-a9n-opaque-cardinality-construction-v1","frame_version":FRAME,"frame":l.frame,"scope":if locative{"unresolved_locative"}else{"whole_scene"},"opaque_symbol_sha256":opaque,"operator_lexical_shape":rs[2].class,"operator_lexical_xpos":rs[2].key.xpos,"operator_num_type":"Card","head_class":noun.class,"verb_class":verb.class,"verb_lemma":verb.key.lemma,"restrictor_role":"numeral_modified_literal_shape_noun","attribute_modifier_present":l.attributes.len()>1,"syntax_edges":l.edges,"membership_contract":CONTRACT,"acquired_source_pins":pins,"interpretation_exhaustive":false,"scope_requires_attestation":true,"outer_numeric_semantics_supplied":false});
   let cid=format!("natc-scope-{}",sha(&construction)?);
   let lexical=tokens.iter().zip(&rs).map(|(t,r)|json!({"span":t.span,"source":LEX,"selected_syntactic_reading":r.key,"class":r.class,"readings":r.evidence,"other_reusable_lexical_readings":t.readings.iter().filter(|a|a.key!=r.key).map(|a|json!({"reading":a.key,"class":a.class,"evidence":a.evidence})).collect::<Vec<_>>(),"unadmitted_wrapper_paths":t.unadmitted_wrapper_paths,"sense_resolved":false})).collect::<Vec<_>>();
   let projection=json!({"source_sha256":digest(text),"construction_id":cid,"scope":construction["scope"],"scope_requires_attestation":true,"lexical_evidence":lexical,"dependency_evidence":support,"edges":l.edges,"role_spans":{"expletive":tokens[0].span,"predicate":tokens[1].span,"operator_span":operator,"restrictor_head":tokens[l.head].span,"attribute_modifier":if l.attributes.len()>1{json!(tokens[3].span)}else{Value::Null}},"terminal_punctuation":terminal.as_ref().map(|t|json!({"span":t.span,"reading_evidence":t.readings.iter().filter(|r|r.key.upos=="PUNCT"&&r.key.xpos=="."&&r.key.lemma==".").flat_map(|r|&r.evidence).collect::<Vec<_>>(),"unadmitted_wrapper_paths":t.unadmitted_wrapper_paths})),"restrictor_attributes":l.attributes,"membership_contract":CONTRACT,"local_membership_contract_supplied":true,"numeric_value_assigned":false,"joint_parse_verified":false,"sense_resolved":false,"whole_scope_independently_verified":false});
   let id=format!("natc-{}",sha(&projection)?);let c=json!({"candidate_id":id,"construction_id":cid,"scope":construction["scope"],"opaque_symbol_sha256":opaque,"construction":construction,"projection":projection,"source_backed_syntax_only":true,"candidate_selected":false,"semantic_family":null,"world_commitment":false});
   if locative{locative_rivals.insert(id,c);}else{candidates.insert(id,c);}
  }
 }
 let num_candidates=candidates.len();let num_rivals=locative_rivals.len();
 out["diagnostic"]=json!({"lexical_combinations":count,"bounded_layout_matches":layout_count,"missing_reusable_dependency_support":missing_support,"source_backed_locative_alternatives":num_rivals,"modifier_attachment_supported":false});
 out["candidate_count"]=json!(num_candidates);out["candidates"]=json!(candidates.into_values().collect::<Vec<_>>());out["competing_locative_candidates"]=json!(locative_rivals.into_values().collect::<Vec<_>>());
 if num_rivals>0||num_candidates>1{out["status"]=json!("abstain_ambiguous_source_backed_syntax");out["reason"]=json!("competing_supported_readings_or_scope")}
 else if num_candidates==1{out["status"]=json!("syntax_candidates_require_attestation");out["reason"]=json!("unique_bounded_supported_layout_not_resolved_human_scope")}
 else{out["reason"]=json!(if layout_count>0{"missing_reusable_dependency_support"}else{"unsupported_scope_numeral_layout_or_membership"})}
 Ok(out)
}
impl Store{
 pub fn nat_count_syntax_propose(&self,sentence:&str)->Res<Value>{
  if sentence.len()>1024{let mut out=base(sentence);out["status"]=json!("abstain_resource_limit");out["reason"]=json!("input_byte_budget");return Ok(out)}
  let rows=self.syntax_patterns()?;let lattice=self.ewt_lexicon_lookup(sentence)?;
  let pins=json!({"syntax":{"source":SYNTAX,"prior":self.book.get(SYNTAX).map(|r|&r.value["prior"])},"lexical":{"source":LEX,"artifact_sha256":lattice["source_artifact_sha256"]}});
  proposals(sentence,&lattice,&rows,&pins)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 // Invented miniature lexical and dependency receipts for unit tests only.
 // Actual registered-prior authored smoke is separately required.
 fn support()->Value{json!({"document_ids":["1".repeat(64),"2".repeat(64)],"sentence_ids":["3".repeat(64),"4".repeat(64)],"occurrences":2})}
 fn read(lemma:&str,upos:&str,xpos:&str,feats:Value)->Value{json!({"lemma":lemma,"upos":upos,"xpos":xpos,"feats":feats})}
 fn fixture(text:&str,spec:Vec<(&str,Vec<Value>)>)->Value{let mut spans=vec![];let mut lattice=vec![];let mut cursor=0;for (surface,readings) in spec{let start=cursor+text[cursor..].find(surface).unwrap();let end=start+surface.len();cursor=end;let mut span=json!({"start_byte":start,"end_byte":end,"surface":surface});spans.push(span.clone());span["observed_wrapper_paths"]=json!([]);span["exact_readings"]=json!(readings.into_iter().map(|r|json!({"form":surface,"reading":r,"support":support()})).collect::<Vec<_>>());span["case_variant_readings"]=json!([]);lattice.push(span);}json!({"status":"lexical_proposals","text":text,"source_key":LEX,"selected_path":null,"world_commitment":false,"orthographic_spans":spans,"span_lattice":lattice})}
 fn clazz(upos:&str,morph:Value)->Value{json!({"upos":upos,"morph":morph})}
 fn slot(relation:&str,side:&str,class:Value)->Value{json!({"relation":relation,"side":side,"class":class})}
 fn row(family:&str,head:Value,children:Vec<Value>)->Value{json!({"pattern":{"family":family,"head":head,"children":children},"support":support()})}
 fn vfeats()->Value{json!({"Mood":"Ind","Number":"Plur","Person":"3","Tense":"Pres","VerbForm":"Fin"})}
 fn base_rows()->Vec<Value>{let noun=clazz("NOUN",json!({"Number":"Plur"}));vec![row("argument_shape",clazz("VERB",vfeats()),vec![slot("expl","before",clazz("PRON",json!({"PronType":"Dem"}))),slot("nsubj","after",noun.clone())]),row("nominal_shape",noun,vec![slot("nummod","before",clazz("NUM",json!({}))),slot("amod","before",clazz("ADJ",json!({})))])]}
 fn spec<'a>(num:&'a str,locative:bool)->Vec<(&'a str,Vec<Value>)>{let mut there=vec![read("there","PRON","EX",json!({"PronType":"Dem"}))];if locative{there.push(read("there","ADV","RB",json!({"PronType":"Dem"})))}vec![("There",there),("are",vec![read("be","VERB","VBP",vfeats())]),(num,vec![read(num,"NUM","CD",json!({"NumForm":if num.chars().all(|c|c.is_ascii_digit()){"Digit"}else{"Word"},"NumType":"Card"}))]),("blue",vec![read("blue","ADJ","JJ",json!({"Degree":"Pos"}))]),("circles",vec![read("circle","NOUN","NNS",json!({"Number":"Plur"}))]),(".",vec![read(".","PUNCT",".",json!({}))])]}
 #[test]
 fn exact_whole_scene_opaque_surface_and_support(){let a="There are two blue circles.";let b="There are 2 blue circles.";let rows=base_rows();let pa=proposals(a,&fixture(a,spec("two",true)),&rows,&json!({})).unwrap();let pb=proposals(b,&fixture(b,spec("2",true)),&rows,&json!({})).unwrap();assert_eq!(pa["status"],"syntax_candidates_require_attestation");assert_eq!(pb["status"],"syntax_candidates_require_attestation");let ca=&pa["candidates"][0];let cb=&pb["candidates"][0];assert_ne!(ca["opaque_symbol_sha256"],cb["opaque_symbol_sha256"]);assert_ne!(ca["construction_id"],cb["construction_id"]);assert_eq!(ca["projection"]["role_spans"]["operator_span"]["surface"],"two");assert_eq!(ca["projection"]["restrictor_attributes"],json!([{"kind":"shape","value":"circle"},{"kind":"color","value":"#0099ff"}]));assert_eq!(ca["projection"]["numeric_value_assigned"],false);assert_eq!(ca["projection"]["scope_requires_attestation"],true);assert_eq!(ca["projection"]["scope"],"whole_scene");assert_eq!(ca["candidate_id"],format!("natc-{}",sha(&ca["projection"]).unwrap()));assert_eq!(ca["construction_id"],format!("natc-scope-{}",sha(&ca["construction"]).unwrap()));assert_eq!(ca["projection"]["lexical_evidence"][0]["other_reusable_lexical_readings"].as_array().unwrap().len(),1);}
 #[test]
 fn box_scope_or_unlicensed_roles_withheld(){let a="There are two blue circles.";let mut rows=base_rows();rows.remove(0);assert_eq!(proposals(a,&fixture(a,spec("two",false)),&rows,&json!({})).unwrap()["candidate_count"],0);let scoped="There are two blue circles in a box.";let mut s=spec("two",false);s.pop();s.extend([("in",vec![read("in","ADP","IN",json!({}))]),("a",vec![read("a","DET","DT",json!({"PronType":"Art"}))]),("box",vec![read("box","NOUN","NN",json!({"Number":"Sing"}))]),(".",vec![read(".","PUNCT",".",json!({}))])]);let p=proposals(scoped,&fixture(scoped,s),&base_rows(),&json!({})).unwrap();assert_eq!(p["candidate_count"],0);assert_eq!(p["status"],"abstain_unresolved_or_unsupported_scope");let mut l=fixture(a,spec("two",false));l["span_lattice"][1]["exact_readings"][0]["reading"]["feats"]["Number"]=json!("Sing");assert_eq!(proposals(a,&l,&base_rows(),&json!({})).unwrap()["candidate_count"],0);}
 #[test]
 fn supported_locative_rival_blocks_whole_scene(){let text="There are two blue circles.";let mut rows=base_rows();rows.push(row("argument_shape",clazz("VERB",vfeats()),vec![slot("advmod","before",clazz("ADV",json!({"PronType":"Dem"}))),slot("nsubj","after",clazz("NOUN",json!({"Number":"Plur"})))]));let p=proposals(text,&fixture(text,spec("two",true)),&rows,&json!({})).unwrap();assert_eq!(p["status"],"abstain_ambiguous_source_backed_syntax");assert_eq!(p["candidate_count"],1);assert_eq!(p["competing_locative_candidates"].as_array().unwrap().len(),1);assert_eq!(p["competing_locative_candidates"][0]["scope"],"unresolved_locative");}
 #[test]
 fn wrapper_evidence_threshold_retains_unadmitted_path(){let text="There are two blue circles.";let mut lattice=fixture(text,spec("two",false));let mut wrapper=json!({"form":"there","components":[{"form":"the","reading":read("they","PRON","PRP",json!({"Typo":"Yes"}))},{"form":"re","reading":read("be","AUX","VBP",json!({"Typo":"Yes"}))}],"support":{"document_ids":["1".repeat(64)],"sentence_ids":["3".repeat(64)],"occurrences":1}});lattice["span_lattice"][0]["observed_wrapper_paths"]=json!([wrapper]);let p=proposals(text,&lattice,&base_rows(),&json!({})).unwrap();assert_eq!(p["status"],"syntax_candidates_require_attestation");let w=&p["candidates"][0]["projection"]["lexical_evidence"][0]["unadmitted_wrapper_paths"][0];assert_eq!(w["admitted"],false);assert_eq!(w["support"]["document_count"],1);assert_eq!(w["components"].as_array().unwrap().len(),2);wrapper["support"]=support();lattice["span_lattice"][0]["observed_wrapper_paths"]=json!([wrapper]);let p=proposals(text,&lattice,&base_rows(),&json!({})).unwrap();assert_eq!(p["candidate_count"],0);assert_eq!(p["reason"],"competing_reusable_wrapper_path");lattice["span_lattice"][0]["observed_wrapper_paths"][0]["support"]["occurrences"]=json!(0);assert!(proposals(text,&lattice,&base_rows(),&json!({})).is_err());}
}
