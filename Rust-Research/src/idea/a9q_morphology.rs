//! A9q read-only, weight-free noun-plural procedure acquisition. The exact
//! EWT TRAIN lexical companion supplies observed lemma→form pairs. Bounded
//! suffix edits and suffix guards are enumerated *from those pairs*, never
//! from a prescribed English plural rule table. WordNet is a separate exact
//! noun-sense prior queried only after inverse procedure application. A
//! resulting reading is a provisional derived form, not an EWT observation,
//! selected sense, human meaning, or asserted fact.
use super::{Res,Store,sha};
use grafeo::Value as V;
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet,HashMap};

const SCHEMA:&str="idea-a9q-noun-plural-morphology-proposals-v1";
const EWT:&str="source:ewt-lexicon-a7b";
const WN:&str="source:wordnet3.0-full";
const SPLIT:&str="a9q-ewt-train-lemma-development-v1";
const MAX_WORD:usize=40;
const MAX_REMOVE:usize=4;
const MAX_APPEND:usize=6;
const MAX_GUARD:usize=3;
const MIN_LEMMAS:usize=3;
const MIN_DOCS:usize=3;
const MAX_INVERSE_LEMMAS:usize=128;
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn word(s:&str)->bool{(2..=MAX_WORD).contains(&s.len())&&s.bytes().all(|b|b.is_ascii_lowercase())}
fn alpha(s:&str)->bool{(2..=MAX_WORD).contains(&s.len())&&s.bytes().all(|b|b.is_ascii_alphabetic())}
fn held(lemma:&str)->bool{Sha256::digest(format!("{SPLIT}:{lemma}").as_bytes())[0]%5==0}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Reading{lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>}
impl Reading{
 fn plural(&self)->bool{self.upos=="NOUN"&&self.xpos=="NNS"&&self.feats.get("Number").map(String::as_str)==Some("Plur")}
 fn clean(&self)->bool{self.plural()&&["Typo","Abbr","Foreign"].iter().all(|k|self.feats.get(*k).is_none_or(|v|v!="Yes"))}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Support{occurrences:usize,sentence_ids:BTreeSet<String>,document_ids:BTreeSet<String>}
impl Support{
 fn valid(&self)->bool{!self.document_ids.is_empty()&&self.occurrences>=self.sentence_ids.len()&&self.sentence_ids.len()>=self.document_ids.len()&&self.document_ids.iter().chain(&self.sentence_ids).all(|s|hash_ok(s))}
 fn receipt(&self)->Res<Value>{if !self.valid(){return Err("invalid actual lexical source support".into())}Ok(json!({
  "occurrences":self.occurrences,"document_count":self.document_ids.len(),"sentence_count":self.sentence_ids.len(),
  "document_ids_sha256":sha(&self.document_ids)?,"sentence_ids_sha256":sha(&self.sentence_ids)?,
  "support_sha256":sha(&(self.occurrences,&self.sentence_ids,&self.document_ids))?}))}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Entry{form:String,reading:Reading,support:Support}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
struct Observed{ordinal:usize,record_sha256:String,record:Entry}
impl Observed{
 fn receipt(&self)->Value{json!({"ordinal":self.ordinal,"record_sha256":self.record_sha256,
  "lemma":self.record.reading.lemma,"form":self.record.form})}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
struct Edit{remove_suffix:String,append_suffix:String}
impl Edit{
 /// Derive the minimal suffix edit from a shared prefix of the observed pair.
 /// This learns e.g. an insertion, replacement or ending change as data;
 /// there is no language-suffix constant in the algorithm.
 fn derive(lemma:&str,form:&str)->Option<Self>{
  if !word(lemma)||!word(form)||lemma==form{return None}
  let common=lemma.bytes().zip(form.bytes()).take_while(|(a,b)|a==b).count();
  if common<2{return None}
  let remove=&lemma[common..];let append=&form[common..];
  if remove.len()>MAX_REMOVE||append.is_empty()||append.len()>MAX_APPEND{return None}
  Some(Self{remove_suffix:remove.into(),append_suffix:append.into()})
 }
 fn apply(&self,lemma:&str)->Option<String>{
  let stem=lemma.strip_suffix(self.remove_suffix.as_str())?;
  if stem.len()<2{return None}
  let form=format!("{stem}{}",self.append_suffix);word(&form).then_some(form)
 }
 fn independent_apply(&self,lemma:&str)->Option<String>{
  let l=lemma.as_bytes();let r=self.remove_suffix.as_bytes();
  if l.len()<r.len()+2||&l[l.len()-r.len()..]!=r{return None}
  let mut v=l[..l.len()-r.len()].to_vec();v.extend(self.append_suffix.as_bytes());
  let x=String::from_utf8(v).ok()?;word(&x).then_some(x)
 }
 fn inverse(&self,form:&str)->Option<String>{
  let stem=form.strip_suffix(self.append_suffix.as_str())?;
  if stem.len()<2{return None}
  let lemma=format!("{stem}{}",self.remove_suffix);
  if !word(&lemma)||self.apply(&lemma).as_deref()!=Some(form){return None}Some(lemma)
 }
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct RuleKey{edit:Edit,guard_suffix:String}
impl RuleKey{
 fn apply(&self,lemma:&str)->Option<String>{
  if !word(lemma)||!lemma.ends_with(self.guard_suffix.as_str()){return None}
  self.edit.apply(lemma)
 }
 fn inverse(&self,form:&str)->Option<String>{let l=self.edit.inverse(form)?;self.apply(&l).filter(|x|x==form)?;Some(l)}
 fn specificity(&self)->usize{self.guard_suffix.len().max(self.edit.remove_suffix.len())}
}
type Paradigms=BTreeMap<String,BTreeMap<String,Vec<usize>>>;
#[derive(Clone,Debug,Serialize,PartialEq,Eq)]
struct Exception{lemma:String,observed_forms:Vec<String>,observed_ordinals:Vec<usize>,
 observed_record_sha256:Vec<String>,predicted_form:String}
#[derive(Clone,Debug,Serialize)]
struct Rule{
 rule_id:String,key:RuleKey,specificity:usize,
 distinct_training_lemmas:usize,distinct_training_documents:usize,distinct_training_sentences:usize,
 training_lemmas:Vec<String>,training_records:Vec<Value>,training_records_sha256:String,
 training_document_ids_sha256:String,training_sentence_ids_sha256:String,
 exceptions:Vec<Exception>,exceptions_sha256:String,
}
impl Rule{
 fn receipt(&self)->Value{json!({"procedure_id":self.rule_id,"operation":{"kind":"bounded_suffix_edit","remove_suffix":self.key.edit.remove_suffix,"append_suffix":self.key.edit.append_suffix},
  "guard_suffix":self.key.guard_suffix,"structural_specificity":self.specificity,
  "support":{"distinct_training_lemmas":self.distinct_training_lemmas,"distinct_training_documents":self.distinct_training_documents,
   "distinct_training_sentences":self.distinct_training_sentences,"lemmas":self.training_lemmas,"exact_source_records":self.training_records,
   "source_records_sha256":self.training_records_sha256,"document_ids_sha256":self.training_document_ids_sha256,"sentence_ids_sha256":self.training_sentence_ids_sha256},
  "known_training_exceptions":self.exceptions,"known_training_exceptions_sha256":self.exceptions_sha256,
  "deterministic_support_application_replay_verified":true,"universal_inflection_proven":false})}
}
#[derive(Clone,Debug)]
struct Catalog{rows:BTreeMap<usize,Observed>,full:Paradigms,rules:Vec<Rule>,receipt:Value}
fn forms(p:&Paradigms,lemma:&str)->Vec<String>{p.get(lemma).map(|m|m.keys().cloned().collect()).unwrap_or_default()}
fn known_records(cat:&Catalog,lemma:&str)->Vec<Value>{
 cat.full.get(lemma).into_iter().flat_map(|m|m.values().flatten()).filter_map(|i|cat.rows.get(i)).map(Observed::receipt).collect()
}
fn add_form(p:&mut Paradigms,lemma:&str,form:&str,ordinal:usize){
 p.entry(lemma.into()).or_default().entry(form.into()).or_default().push(ordinal)
}
fn observed_exception(_rule:&RuleKey,lemma:&str,predicted:&str,p:&Paradigms,rows:&BTreeMap<usize,Observed>)->Option<Exception>{
 let known=p.get(lemma)?;if known.contains_key(predicted){return None}
 let ordinals=known.values().flatten().copied().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
 let digests=ordinals.iter().filter_map(|i|rows.get(i)).map(|r|r.record_sha256.clone()).collect();
 Some(Exception{lemma:lemma.into(),observed_forms:known.keys().cloned().collect(),observed_ordinals:ordinals,observed_record_sha256:digests,predicted_form:predicted.into()})
}
struct Forward<'a>{forms:BTreeMap<String,Vec<&'a Rule>>,weaker:Vec<Value>,withheld:Vec<Value>,specificity:Option<usize>}
fn forward<'a>(lemma:&str,rules:&'a[Rule],known:&Paradigms,rows:&BTreeMap<usize,Observed>)->Res<Forward<'a>>{
 let mut admitted:Vec<(String,&Rule)>=vec![];let mut withheld=vec![];
 for r in rules{
  let Some(f)=r.key.apply(lemma)else{continue};
  if r.key.edit.independent_apply(lemma).as_deref()!=Some(f.as_str()){return Err("independent suffix edit application mismatch".into())}
  if let Some(ex)=observed_exception(&r.key,lemma,&f,known,rows){
   withheld.push(json!({"procedure_id":r.rule_id,"predicted_form":f,"guard_suffix":r.key.guard_suffix,"reason":"known_observed_paradigm_exception","exception":ex}));continue
  }
  // Development prediction receives only the training known paradigms, so
  // a held lemma's observations cannot constrain its own prediction.
  if let Some(ex)=r.exceptions.iter().find(|e|e.lemma==lemma){
   withheld.push(json!({"procedure_id":r.rule_id,"predicted_form":f,"guard_suffix":r.key.guard_suffix,"reason":"known_training_exception","exception":ex}));continue
  }
  admitted.push((f,r));
 }
 let specificity=admitted.iter().map(|(_,r)|r.specificity).max();
 let mut forms=BTreeMap::<String,Vec<&Rule>>::new();let mut weaker=vec![];
 for (f,r) in admitted{
  if Some(r.specificity)==specificity{forms.entry(f).or_default().push(r);}
  else{weaker.push(json!({"procedure_id":r.rule_id,"predicted_form":f,"guard_suffix":r.key.guard_suffix,
   "structural_specificity":r.specificity,"reason":"less_specific_learned_structural_guard"}));}
 }
 Ok(Forward{forms,weaker,withheld,specificity})
}
fn catalog(meta:&Value,raw:&[Value])->Res<Catalog>{
 if meta["source_key"]!=EWT||meta["split"]!="train"||meta["canonical_sha256"].as_str().is_none_or(|s|!hash_ok(s))||
  meta["source_sha256"].as_str().is_none_or(|s|!hash_ok(s)){return Err("invalid verified EWT TRAIN source metadata".into())}
 let mut rows=BTreeMap::new();let mut full=Paradigms::new();let mut train=Paradigms::new();let mut dev=Paradigms::new();
 let mut support_by_rule=BTreeMap::<RuleKey,BTreeSet<usize>>::new();
 let mut clean_rows=0usize;let mut bounded_edit_rows=0usize;let mut excluded=0usize;let mut source_occurrences=0usize;
 let mut train_docs=BTreeSet::new();let mut dev_docs=BTreeSet::new();let mut all_source_docs=BTreeSet::new();
 let mut supporting_rule_docs=BTreeSet::new();let mut supporting_rule_lemmas=BTreeSet::new();let mut supporting_rule_ordinals=BTreeSet::new();
 let mut previous=None;
 for v in raw{
  let o:Observed=serde_json::from_value(v.clone())?;
  if previous.is_some_and(|p|p>=o.ordinal)||o.record_sha256!=sha(&v["record"])?||!o.record.reading.plural()||!o.record.support.valid(){return Err("exact source plural ordinal/record/support mismatch".into())}previous=Some(o.ordinal);
  let lemma=&o.record.reading.lemma;let form=&o.record.form;source_occurrences=source_occurrences.checked_add(o.record.support.occurrences).ok_or("source plural occurrence overflow")?;all_source_docs.extend(o.record.support.document_ids.iter().cloned());
  // Known observed case forms can veto a conflicting derived paradigm;
  // they do not train a lowercase edit unless the exact pair is lowercase.
  if word(lemma)&&alpha(form){add_form(&mut full,lemma,&form.to_ascii_lowercase(),o.ordinal);}
  if word(lemma)&&word(form)&&o.record.reading.clean(){
   clean_rows+=1;
   let p=if held(lemma){dev_docs.extend(o.record.support.document_ids.iter().cloned());&mut dev}else{train_docs.extend(o.record.support.document_ids.iter().cloned());&mut train};add_form(p,lemma,form,o.ordinal);
   if let Some(edit)=Edit::derive(lemma,form){
    bounded_edit_rows+=1;
    if edit.apply(lemma).as_deref()!=Some(form.as_str())||edit.independent_apply(lemma).as_deref()!=Some(form.as_str()){return Err("source edit derivation/application mismatch".into())}
    if !held(lemma){
     for n in 0..=MAX_GUARD.min(lemma.len().saturating_sub(1)){
      let key=RuleKey{edit:edit.clone(),guard_suffix:lemma[lemma.len()-n..].into()};
      support_by_rule.entry(key).or_default().insert(o.ordinal);
     }
    }
   }
  }else{excluded+=1;}
  rows.insert(o.ordinal,o);
 }
 let generated_rule_count=support_by_rule.len();
 let mut rules=vec![];
 for (key,ordinals) in support_by_rule{
  let mut lemmas=BTreeSet::new();let mut docs=BTreeSet::new();let mut sentences=BTreeSet::new();let mut records=vec![];
  for i in ordinals{let o=rows.get(&i).ok_or("missing source rule record")?;
   if held(&o.record.reading.lemma)||key.apply(&o.record.reading.lemma).as_deref()!=Some(o.record.form.as_str())||key.edit.independent_apply(&o.record.reading.lemma).as_deref()!=Some(o.record.form.as_str()){return Err("training source rule replay mismatch".into())}
   lemmas.insert(o.record.reading.lemma.clone());docs.extend(o.record.support.document_ids.iter().cloned());sentences.extend(o.record.support.sentence_ids.iter().cloned());
   records.push(o.receipt());
  }
  if lemmas.len()<MIN_LEMMAS||docs.len()<MIN_DOCS{continue}
  let mut exceptions=vec![];
  for lemma in train.keys(){if let Some(pred)=key.apply(lemma){if let Some(e)=observed_exception(&key,lemma,&pred,&train,&rows){exceptions.push(e);}}}
  supporting_rule_docs.extend(docs.iter().cloned());supporting_rule_lemmas.extend(lemmas.iter().cloned());
  supporting_rule_ordinals.extend(records.iter().filter_map(|r|r["ordinal"].as_u64()).map(|x|x as usize));
  let rule_id=format!("morphq-rule-{}",sha(&(SCHEMA,SPLIT,&meta["canonical_sha256"],&key,&records,&exceptions))?);
  let specificity=key.specificity();
  rules.push(Rule{rule_id,key,specificity,distinct_training_lemmas:lemmas.len(),distinct_training_documents:docs.len(),distinct_training_sentences:sentences.len(),
   training_lemmas:lemmas.into_iter().collect(),training_records_sha256:sha(&records)?,training_records:records,
   training_document_ids_sha256:sha(&docs)?,training_sentence_ids_sha256:sha(&sentences)?,
   exceptions_sha256:sha(&exceptions)?,exceptions});
 }
 rules.sort_by(|a,b|a.key.cmp(&b.key));let mut dev_results=vec![];let mut unique=0;let mut correct=0;let mut wrong=0;let mut ambiguous=0;let mut unsupported=0;
 for (lemma,observed) in &dev{
  // Whole-lemma holdback in already available TRAIN; no observed dev form
  // is passed to the predictor, and no rule is tuned by this evaluation.
  let f=forward(lemma,&rules,&train,&rows)?;let predicted=f.forms.keys().cloned().collect::<Vec<_>>();
  let status=match predicted.len(){0=>{unsupported+=1;"unsupported"},1=>{unique+=1;if observed.contains_key(&predicted[0]){correct+=1;"correct_unique"}else{wrong+=1;"wrong_unique"}},_=>{ambiguous+=1;"ambiguous"}};
  dev_results.push(json!({"lemma":lemma,"observed_forms":observed.keys().collect::<Vec<_>>(),"predicted_forms":predicted,"status":status,
   "specificity":f.specificity,"selected_rule_ids":f.forms.values().flatten().map(|r|&r.rule_id).collect::<Vec<_>>(),
   "exact_held_source_records":observed.values().flatten().filter_map(|i|rows.get(i)).map(Observed::receipt).collect::<Vec<_>>() }));
 }
 let mut receipt=json!({"schema":"idea-a9q-morphology-catalog-receipt-v1","source_key":EWT,
  "source_artifact_sha256":meta["canonical_sha256"],"source_sha256":meta["source_sha256"],"source_commit":meta["commit"],
  "source_split":"train","source_plural_rows":raw.len(),"source_plural_rows_sha256":sha(&raw)?,
  "clean_exact_lowercase_rows":clean_rows,"excluded_from_edit_training_rows":excluded,"bounded_nonidentity_edit_rows":bounded_edit_rows,
  "source_distinct_documents":all_source_docs.len(),"training_lemmas":train.len(),
  "development_held_lemmas":dev.len(),"generated_rule_keys":generated_rule_count,"reusable_rules":rules.len(),
  "rule_catalog_sha256":sha(&rules)?});
 receipt["source_plural_occurrences"]=json!(source_occurrences);
 receipt["training_distinct_pairs"]=json!(train.values().map(BTreeMap::len).sum::<usize>());
 receipt["training_distinct_documents"]=json!(train_docs.len());
 receipt["development_distinct_pairs"]=json!(dev.values().map(BTreeMap::len).sum::<usize>());
 receipt["development_distinct_documents"]=json!(dev_docs.len());
 receipt["training_lemma_partition_sha256"]=json!(sha(&train.keys().collect::<Vec<_>>())?);
 receipt["development_lemma_partition_sha256"]=json!(sha(&dev.keys().collect::<Vec<_>>())?);
 receipt["admitted_rule_support_distinct_lemmas"]=json!(supporting_rule_lemmas.len());
 receipt["admitted_rule_support_distinct_documents"]=json!(supporting_rule_docs.len());
 receipt["admitted_rule_support_distinct_source_records"]=json!(supporting_rule_ordinals.len());
 receipt["rules_with_training_exceptions"]=json!(rules.iter().filter(|r|!r.exceptions.is_empty()).count());
 receipt["admission"]=json!({"minimum_distinct_training_lemmas":MIN_LEMMAS,"minimum_distinct_training_documents":MIN_DOCS,
   "maximum_removed_suffix_bytes":MAX_REMOVE,"maximum_appended_suffix_bytes":MAX_APPEND,"maximum_learned_guard_suffix_bytes":MAX_GUARD,
   "shared_prefix_minimum_bytes":2,"whole_lemma_partition":SPLIT,"identity_and_nonbounded_edits_not_invented":true,
   "selection":"maximal learned structural suffix specificity; all equally specific outputs retained; known paradigm conflicts veto; no frequency ranking"});
 receipt["development_diagnostic"]=json!({"scope":"deterministic held lemma partition of already exposed EWT TRAIN, not an independent corpus gate",
   "held_lemmas":dev.len(),"held_observed_distinct_pairs":dev.values().map(BTreeMap::len).sum::<usize>(),
   "unique":unique,"correct_unique":correct,"correct_unique_observed_pairs":correct,"wrong_unique":wrong,
   "ambiguous":ambiguous,"unsupported":unsupported,"abstained_lemmas":ambiguous+unsupported,
   "observed_dev_forms_used_for_rule_induction":false,"observed_dev_forms_used_for_rule_selection":false,"rule_tuned_on_dev":false,
   "exact_result_sha256":sha(&dev_results)?});
 receipt["source_support_application_replay_verified"]=json!(true);receipt["classic_weights"]=json!(false);
 receipt["universal_inflection_proven"]=json!(false);receipt["world_commitment"]=json!(false);
 Ok(Catalog{rows,full,rules,receipt})
}
fn exact_ewt(surface:&str,lattice:&Value)->Res<Value>{
 if lattice["status"]!="lexical_proposals"||lattice["source_key"]!=EWT||lattice["text"]!=surface||!lattice["selected_path"].is_null()||lattice["world_commitment"]!=false{return Err("unverified EWT lexical lookup".into())}
 let spans=lattice["orthographic_spans"].as_array().ok_or("lexical span bank")?;
 if spans.len()!=1||spans[0]["start_byte"]!=0||spans[0]["end_byte"]!=surface.len()||spans[0]["surface"]!=surface{return Err("exact single lexical surface mismatch".into())}
 let matches=lattice["span_lattice"].as_array().ok_or("lexical lattice")?.iter().filter(|x|x["start_byte"]==0&&x["end_byte"]==surface.len()).collect::<Vec<_>>();
 if matches.len()!=1{return Err("ambiguous exact orthographic span".into())}
 let e=matches[0];let mut records=vec![];let mut competing=vec![];let mut plural_lemmas=BTreeSet::new();let mut reusable_noun=false;
 for kind in ["exact_readings","case_variant_readings"]{for r in e[kind].as_array().ok_or("missing lexical readings")?{
  let entry:Entry=serde_json::from_value(r.clone())?;
  let support=entry.support.receipt()?;
  let x=json!({"kind":kind,"form":entry.form,"reading":entry.reading,"support":support,"record_sha256":sha(r)?,"source":EWT});
  if entry.reading.clean(){plural_lemmas.insert(entry.reading.lemma.clone());if entry.support.document_ids.len()>=2{reusable_noun=true;}}
  else{competing.push(x.clone());}
  records.push(x);
 }}
 let mut wrappers=vec![];
 for w in e["observed_wrapper_paths"].as_array().ok_or("missing wrapper bank")?{
  let s:Support=serde_json::from_value(w["support"].clone())?;
  wrappers.push(json!({"form":w["form"],"components":w["components"],"support":s.receipt()?,"record_sha256":sha(w)?}));
 }
 Ok(json!({"source":EWT,"artifact_sha256":lattice["source_artifact_sha256"],"lattice_sha256":sha(lattice)?,
  "readings":records,"competing_nonplural_readings":competing,"observed_plural_lemmas":plural_lemmas,
  "reusable_exact_or_case_variant_plural_present":reusable_noun,"wrapper_paths":wrappers,"sense_resolved":false}))
}
/// WordNet noun exceptions can independently *veto* a learned candidate.
/// They never enter Edit::derive, catalog induction, or inverse generation.
/// A listed irregular alternative is not proof of an exhaustive paradigm;
/// it is a reason to abstain rather than silently overgeneralize.
#[derive(Clone,Debug)]
struct WordNetExceptions{by_surface:BTreeMap<String,Vec<String>>,by_lemma:BTreeMap<String,Vec<String>>,inventory_sha256:String}
impl WordNetExceptions{
 fn from_rows(rows:BTreeMap<String,Vec<String>>)->Res<Self>{
  let mut by_lemma=BTreeMap::<String,Vec<String>>::new();
  for (surface,bases) in &rows{
   if surface.is_empty()||bases.is_empty()||bases.iter().any(String::is_empty)||bases.windows(2).any(|p|p[0]>=p[1]){return Err("invalid WordNet noun exception record".into())}
   for lemma in bases{by_lemma.entry(lemma.clone()).or_default().push(surface.clone());}
  }
  if rows.is_empty(){return Err("empty verified WordNet noun exception inventory".into())}
  let inventory_sha256=sha(&rows)?;Ok(Self{by_surface:rows,by_lemma,inventory_sha256})
 }
 fn load(db:&grafeo::GrafeoDB)->Res<Self>{
  let s=db.session();let mut rows=BTreeMap::new();
  for row in s.execute_with_params("MATCH (n:WN3Morph {pos:$pos}) RETURN n.word,n.base",HashMap::from([("pos".into(),V::from("n"))]))?.into_rows(){
   let surface=row[0].as_str().ok_or("WordNet exception surface")?.to_owned();
   let bases:Vec<String>=serde_json::from_str(row[1].as_str().ok_or("WordNet exception bases")?)?;
   if rows.insert(surface,bases).is_some(){return Err("duplicate WordNet noun exception surface".into())}
  }
  Self::from_rows(rows)
 }
 fn evidence(&self,lemma:&str,surface:&str,pin:&Value)->Res<Value>{
  let bases=self.by_surface.get(surface).cloned().unwrap_or_default();
  let forms=self.by_lemma.get(lemma).cloned().unwrap_or_default();
  let different_base=bases.iter().any(|b|b!=lemma);
  let different_form=!forms.is_empty()&&!forms.iter().any(|f|f==surface);
  let keys=forms.iter().cloned().chain((!bases.is_empty()).then_some(surface.to_owned())).collect::<BTreeSet<_>>();
  let mut exact=vec![];
  for f in keys{let row=json!({"pos":"n","surface":f,"bases":self.by_surface[&f]});exact.push(json!({"record":row,"record_sha256":sha(&row)?}));}
  Ok(json!({"source":WN,"source_file":"noun.exc","source_pin":pin,"noun_exception_inventory_rows":self.by_surface.len(),"noun_exception_inventory_sha256":self.inventory_sha256,"surface_exact_exception_bases":bases,
   "lemma_exact_exception_forms":forms,"exact_records":exact,"conflict":different_base||different_form,
   "different_exact_surface_base":different_base,"known_exception_form_alternative":different_form,
   "veto_only":true,"positive_derivation_used":false,"source_truth_claimed":false}))
 }
}
fn exact_wordnet_noun(db:&grafeo::GrafeoDB,lemma:&str,pin:&Value)->Res<Vec<Value>>{
 let s=db.session();let mut found=BTreeMap::new();
 for row in s.execute_with_params("MATCH (w:WN3Word {word:$word})-[:HAS_SENSE]->(n:WN3Sense) RETURN n.record",
  HashMap::from([("word".into(),V::from(lemma))]))?.into_rows(){
  let rec:Value=serde_json::from_str(row[0].as_str().ok_or("WordNet sense record")?)?;
  if rec["pos"]!="n"{continue}
  let sid=rec["sid"].as_str().ok_or("WordNet sense id")?;
  if !sid.starts_with("n:")||!rec["lemmas"].as_array().is_some_and(|xs|xs.iter().any(|x|x[0].as_str().is_some_and(|w|w.to_ascii_lowercase()==lemma))){return Err("WordNet exact noun lemma/sense mismatch".into())}
  let v=json!({"sense_id":sid,"part_of_speech":"noun","matched_lemma":lemma,"lemmas":rec["lemmas"],"lexical_file":rec["lex_file"],
   "record_sha256":sha(&rec)?,"source":WN,"source_pin":pin,"sense_resolved":false,"grounded":false});
  if found.insert(sid.to_string(),v).is_some(){return Err("duplicate exact WordNet noun sense".into())}
 }Ok(found.into_values().collect())
}
fn base(surface:&str)->Value{json!({"schema":SCHEMA,"surface_sha256":raw_sha(surface),"surface":if surface.len()<=MAX_WORD{json!(surface)}else{Value::Null},"input_bytes":surface.len(),
 "status":"abstain_unsupported_morphology","candidate_count":0,"candidates":[],"withheld_candidates":[],"selected_candidate":null,
 "source_attested_exact_form":false,"human_semantics_acquired":false,"sense_resolved":false,"world_commitment":false,
 "raw_external_source_persisted":false,"classic_weights":false,"source_projection_origin":"learned bounded EWT TRAIN suffix edits + exact WordNet noun lemma candidates; not a dictionary inflection fallback"})}
fn seal(mut v:Value)->Res<Value>{v["receipt_id"]=json!(format!("morphq-receipt-{}",sha(&v)?));Ok(v)}
impl Store{
 pub fn a9q_morphology_catalog(&self)->Res<Value>{
  let Some((meta,raw))=self.ewt_noun_plural_evidence()?else{return Ok(json!({"status":"ewt_plural_source_missing","world_commitment":false,"human_semantics_acquired":false}))};
  let cat=catalog(&meta,&raw)?;
  let mut v=json!({"status":"learned_morphology_catalog","catalog_receipt":cat.receipt,
   "source_attested_exact_form":false,"human_semantics_acquired":false,"world_commitment":false,"classic_weights":false});
  v["receipt_id"]=json!(format!("morphq-catalog-{}",sha(&v)?));Ok(v)
 }
 pub fn a9q_morphology_propose(&self,surface:&str)->Res<Value>{
  let mut out=base(surface);
  if !word(surface){out["reason"]=json!("unsupported_single_lowercase_ascii_surface");return seal(out)}
  let lattice=self.ewt_lexicon_lookup(surface)?;
  if lattice["status"]!="lexical_proposals"{out["reason"]=json!("ewt_lexical_prior_missing");return seal(out)}
  let exact=exact_ewt(surface,&lattice)?;
  let competing=!exact["competing_nonplural_readings"].as_array().ok_or("missing exact conflicting lexical bank")?.is_empty()||
   exact["wrapper_paths"].as_array().ok_or("missing wrapper alternatives")?.iter().any(|w|w["support"]["document_count"].as_u64().unwrap_or(0)>=2);
  let lemmas:Vec<String>=serde_json::from_value(exact["observed_plural_lemmas"].clone())?;
  out["exact_ewt_evidence"]=exact.clone();
  if competing||lemmas.len()>1{
   out["status"]=json!("abstain_competing_exact_lexical_reading");
  }
  if !competing&&lemmas.len()==1&&exact["reusable_exact_or_case_variant_plural_present"]==true{
   out["status"]=json!("exact_noun_plural_prior_available");out["reason"]=json!("reusable_observed_plural_reading_already_available_no_derived_claim");return seal(out)
  }
  let Some((meta,raw))=self.ewt_noun_plural_evidence()?else{out["reason"]=json!("ewt_plural_source_missing");return seal(out)};
  if meta["canonical_sha256"]!=exact["artifact_sha256"]{return Err("plural and lexical lookup source pin mismatch".into())}
  let cat=catalog(&meta,&raw)?;out["catalog_receipt"]=cat.receipt.clone();
  let inverses=cat.rules.iter().filter_map(|r|r.key.inverse(surface)).collect::<BTreeSet<_>>();
  if inverses.len()>MAX_INVERSE_LEMMAS{out["status"]=json!("abstain_resource_limit");out["reason"]=json!("inverse_lemma_budget");return seal(out)}
  let Some(wn_record)=self.book.get(WN)else{out["reason"]=json!("wordnet_exact_noun_prior_missing");return seal(out)};
  let wn_pin=json!({"source_key":WN,"graph_file_sha":wn_record.value["graph_file_sha"],"license_sha":wn_record.value["license_sha"],
   "noun_exception_source_file_sha256":wn_record.value["source_files"]["noun.exc"]});
  if wn_pin["noun_exception_source_file_sha256"].as_str().is_none_or(|x|!hash_ok(x)){return Err("WordNet noun exception source file fingerprint missing".into())}
  let Some(db)=self.lexical_db()?else{out["reason"]=json!("wordnet_exact_noun_prior_missing");return seal(out)};
  let wn_exceptions=WordNetExceptions::load(&db)?;
  let mut candidates=vec![];let mut withheld=vec![];let mut divergent_forms=false;let mut exact_lemma_conflict=false;let mut wordnet_exception_conflict=false;let inverse_count=inverses.len();
  for lemma in inverses{
   let f=forward(&lemma,&cat.rules,&cat.full,&cat.rows)?;
   let possible=f.forms.keys().cloned().collect::<Vec<_>>();
   let known=known_records(&cat,&lemma);
   if possible.len()!=1||possible[0]!=surface{
    let wn=if possible.iter().any(|x|x==surface)&&possible.len()>1{exact_wordnet_noun(&db,&lemma,&wn_pin)?}else{vec![]};
    let wex=if !wn.is_empty(){wn_exceptions.evidence(&lemma,surface,&wn_pin)?}else{Value::Null};
    if !wn.is_empty(){
     if wex["conflict"]==true{wordnet_exception_conflict=true;}else{divergent_forms=true;}
     if !lemmas.is_empty()&&(lemmas.len()!=1||lemmas[0]!=lemma){exact_lemma_conflict=true;}
    }
    withheld.push(json!({"lemma":lemma,"derived_forms":possible,"known_source_paradigm":known,"wordnet_noun_candidates":wn,"wordnet_exception_veto_evidence":wex,"withheld_rule_alternatives":f.withheld,
     "weaker_rule_alternatives":f.weaker,"reason":if possible.len()>1{"conflicting_equally_specific_procedures"}else if possible.is_empty(){"known_paradigm_exception_or_no_admissible_procedure"}else{"different_more_specific_learned_form"}}));continue
   }
   let wn=exact_wordnet_noun(&db,&lemma,&wn_pin)?;
   if wn.is_empty(){withheld.push(json!({"lemma":lemma,"derived_forms":possible,"reason":"no_exact_wordnet_noun_lemma_candidate","known_source_paradigm":known}));continue}
   let wex=wn_exceptions.evidence(&lemma,surface,&wn_pin)?;
   let mut c=json!({"span":{"start_byte":0,"end_byte":surface.len(),"surface":surface},
    "reading":{"lemma":lemma,"upos":"NOUN","xpos":"NNS","feats":{"Number":"Plur"}},
    "provenance_kind":"derived_ewt_train_inflection_procedure","source_attested_exact_form":false,
    "procedure_evidence":f.forms[surface].iter().map(|r|r.receipt()).collect::<Vec<_>>(),
    "structural_specificity":f.specificity,"weaker_rule_alternatives":f.weaker,"withheld_rule_alternatives":f.withheld,
    "known_source_paradigm":known,"wordnet_noun_candidates":wn,"wordnet_exception_veto_evidence":wex,"exact_ewt_readings":exact["readings"],
    "source_artifact_sha256":meta["canonical_sha256"],"catalog_sha256":cat.receipt["rule_catalog_sha256"],
    "exact_forward_inverse_replay_verified":true,"sense_resolved":false,"human_semantics_acquired":false,"world_commitment":false});
   c["candidate_id"]=json!(format!("morphq-{}",sha(&c)?));
   let lemma_conflict=!lemmas.is_empty()&&(lemmas.len()!=1||lemmas[0]!=lemma);
   if lemma_conflict{exact_lemma_conflict=true;}
   let wn_conflict=wex["conflict"]==true;if wn_conflict{wordnet_exception_conflict=true;}
   if competing||lemma_conflict||wn_conflict{
    withheld.push(json!({"candidate":c,"reason":if competing||lemma_conflict{"competing_exact_lexical_reading_or_plural_lemma"}else{"conflicting_wordnet_noun_exception_veto_only"}}));
   }else{candidates.push(c);}
  }
  db.close()?;
  if exact_lemma_conflict||wordnet_exception_conflict{for c in candidates.drain(..){withheld.push(json!({"candidate":c,"reason":if exact_lemma_conflict{"competing_derived_lemma_with_existing_exact_weak_plural"}else{"competing_wordnet_noun_exception_alternative"}}));}}
  out["inverse_lemma_count"]=json!(inverse_count);out["candidate_count"]=json!(candidates.len());
  out["withheld_candidates"]=json!(withheld);out["candidates"]=json!(candidates);
  if competing||lemmas.len()>1||exact_lemma_conflict{out["status"]=json!("abstain_competing_exact_lexical_reading");out["reason"]=json!("observed_exact_or_case_variant_nonplural_reading_wrapper_or_plural_lemma_competes");}
  else if wordnet_exception_conflict{out["status"]=json!("abstain_conflicting_wordnet_noun_exception");out["reason"]=json!("separately_attributed_wordnet_noun_exception_veto_no_positive_derivation");}
  else if out["candidate_count"].as_u64().unwrap_or(0)>1||divergent_forms{out["status"]=json!("abstain_ambiguous_morphology");out["reason"]=json!("competing_learned_lemma_or_equally_specific_forms");}
  else if out["candidate_count"]==1{out["status"]=json!("derived_noun_plural_candidate_requires_attestation");out["reason"]=json!("unique_bounded_derived_form_and_exact_dictionary_noun_candidate_not_source_attestation");}
  else{out["reason"]=json!("no_supported_conflict_free_learned_inverse_with_exact_wordnet_noun_candidate");}
  seal(out)
 }
 pub fn a9q_morphology_verify(&self,surface:&str,receipt:Value)->Res<Value>{
  let exact=self.a9q_morphology_propose(surface)?;
  if exact!=receipt{return Err("exact A9q morphology receipt mismatch".into())}
  let admitted=exact["status"]=="derived_noun_plural_candidate_requires_attestation";
  Ok(json!({"status":if admitted{"verified_exact_derived_morphology_receipt"}else{"verified_exact_morphology_refusal"},
   "receipt_id":exact["receipt_id"],"surface_sha256":exact["surface_sha256"],"source_attested_exact_form":false,
   "deterministic_source_replay_verified":true,"human_semantics_acquired":false,"sense_resolved":false,"world_commitment":false}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 fn metadata()->Value{json!({"source_key":EWT,"split":"train","canonical_sha256":"a".repeat(64),"source_sha256":"b".repeat(64),"commit":"authored-fixture-not-ewt"})}
 fn source_row(i:usize,lemma:&str,form:&str)->Value{
  let rec=json!({"form":form,"reading":{"lemma":lemma,"upos":"NOUN","xpos":"NNS","feats":{"Number":"Plur"}},
   "support":{"occurrences":1,"sentence_ids":[format!("{:064x}",i+100)],"document_ids":[format!("{:064x}",i+1)]}});
  json!({"ordinal":i,"record_sha256":sha(&rec).unwrap(),"record":rec})
 }
 fn source_fixture()->Vec<Value>{
  // Invented English paradigms used solely to test the learner, not an EWT
  // source substitute or proof that these are observed training records.
  let list=[("planet","planets"),("garden","gardens"),("river","rivers"),("stone","stones"),("table","tables"),
   ("castle","castles"),("candle","candles"),("bottle","bottles"),("picture","pictures"),("flower","flowers"),
   ("train","trains"),("bridge","bridges"),("letter","letters"),("window","windows"),("ticket","tickets"),
   ("teacher","teachers"),("market","markets"),("button","buttons"),("forest","forests"),("mouse","mice"),
   ("child","children"),("sheep","sheep"),("city","cities"),("story","stories"),("party","parties"),("berry","berries"),
   ("box","boxes"),("brush","brushes"),("wish","wishes"),("church","churches"),("dish","dishes")];
  list.into_iter().enumerate().map(|(i,(l,f))|source_row(i,l,f)).collect()
 }
 #[test]
 fn authored_edit_operators_derive_and_independently_replay(){
  let pairs=[("planet","planets"),("city","cities"),("brush","brushes"),("leaf","leaves")];
  for (lemma,form) in pairs{
   let e=Edit::derive(lemma,form).unwrap();
   assert_eq!(e.apply(lemma).as_deref(),Some(form));
   assert_eq!(e.independent_apply(lemma).as_deref(),Some(form));
   assert_eq!(e.inverse(form).as_deref(),Some(lemma));
  }
  assert!(Edit::derive("sheep","sheep").is_none());
  assert!(Edit::derive("person","people").is_none()||Edit::derive("person","people").unwrap().apply("person").as_deref()==Some("people"));
  assert!(Edit::derive("x","ys").is_none());
 }
 #[test]
 fn source_rules_distinct_lemmas_docs_and_fixed_holdback(){
  let raw=source_fixture();let a=catalog(&metadata(),&raw).unwrap();let b=catalog(&metadata(),&raw).unwrap();
  assert_eq!(a.receipt,b.receipt);assert!(!a.rules.is_empty());
  assert_eq!(a.receipt["source_plural_rows"],raw.len());
  assert_eq!(a.receipt["development_diagnostic"]["observed_dev_forms_used_for_rule_induction"],false);
  assert_eq!(a.receipt["development_diagnostic"]["rule_tuned_on_dev"],false);
  assert!(a.receipt["development_held_lemmas"].as_u64().unwrap()>0);
  for r in &a.rules{assert!(r.distinct_training_lemmas>=MIN_LEMMAS&&r.distinct_training_documents>=MIN_DOCS);
   assert!(r.training_lemmas.iter().all(|l|!held(l)));
   for x in &r.training_records{let o=a.rows.get(&(x["ordinal"].as_u64().unwrap() as usize)).unwrap();
    assert_eq!(r.key.apply(&o.record.reading.lemma).as_deref(),Some(o.record.form.as_str()));
   }
  }
  let d=&a.receipt["development_diagnostic"];
  assert_eq!(d["correct_unique"].as_u64().unwrap()+d["wrong_unique"].as_u64().unwrap(),d["unique"].as_u64().unwrap());
  assert_eq!(d["unique"].as_u64().unwrap()+d["ambiguous"].as_u64().unwrap()+d["unsupported"].as_u64().unwrap(),d["held_lemmas"].as_u64().unwrap());
  let mut changed=raw.clone();changed[0]["record"]["form"]=json!("tampered");assert!(catalog(&metadata(),&changed).is_err());
  let f=forward("mouse",&a.rules,&a.full,&a.rows).unwrap();assert!(!f.forms.contains_key("mouses"));
  let f=forward("child",&a.rules,&a.full,&a.rows).unwrap();assert!(!f.forms.contains_key("childs"));
  let f=forward("sheep",&a.rules,&a.full,&a.rows).unwrap();assert!(!f.forms.contains_key("sheeps"));
 }
 #[test]
 fn distinct_equally_specific_conflicts_remain_ambiguous_and_exceptions_veto(){
  // Minimal artificial procedures with identical structural guards; evidence
  // inventories are intentionally fixture-only here. Test the selection
  // mechanism, not admission of these two programs from source.
  let make=|append:&str|Rule{
   rule_id:format!("fixture-{append}"),key:RuleKey{edit:Edit{remove_suffix:String::new(),append_suffix:append.into()},guard_suffix:"x".into()},
   specificity:1,distinct_training_lemmas:3,distinct_training_documents:3,distinct_training_sentences:3,
   training_lemmas:vec![],training_records:vec![],training_records_sha256:raw_sha("records"),training_document_ids_sha256:raw_sha("docs"),
   training_sentence_ids_sha256:raw_sha("sent"),exceptions:vec![],exceptions_sha256:raw_sha("exceptions")};
  let rules=vec![make("s"),make("es")];let p=Paradigms::new();let r=BTreeMap::new();
  let f=forward("box",&rules,&p,&r).unwrap();assert_eq!(f.forms.keys().cloned().collect::<Vec<_>>(),vec!["boxes","boxs"]);
  let mut known=Paradigms::new();add_form(&mut known,"box","boxes",0);
  let f=forward("box",&rules,&known,&r).unwrap();assert_eq!(f.forms.keys().cloned().collect::<Vec<_>>(),vec!["boxes"]);
  assert_eq!(f.withheld[0]["reason"],"known_observed_paradigm_exception");
 }
 #[test]
 fn exact_competing_verb_is_preserved_even_if_one_document(){
  let source=source_row(0,"object","objects");
  let mut verb=source["record"].clone();verb["reading"]=json!({"lemma":"object","upos":"VERB","xpos":"VBZ","feats":{"Number":"Sing","Person":"3","Tense":"Pres","VerbForm":"Fin"}});
  let lattice=json!({"status":"lexical_proposals","source_key":EWT,"text":"objects","selected_path":null,"world_commitment":false,
   "source_artifact_sha256":"a".repeat(64),"orthographic_spans":[{"start_byte":0,"end_byte":7,"surface":"objects"}],
   "span_lattice":[{"start_byte":0,"end_byte":7,"surface":"objects","exact_readings":[verb],"case_variant_readings":[],"observed_wrapper_paths":[]}]});
  let v=exact_ewt("objects",&lattice).unwrap();assert_eq!(v["competing_nonplural_readings"].as_array().unwrap().len(),1);
  assert_eq!(v["competing_nonplural_readings"][0]["reading"]["upos"],"VERB");
  assert_eq!(v["competing_nonplural_readings"][0]["support"]["document_count"],1);
  assert_eq!(v["reusable_exact_or_case_variant_plural_present"],false);
  let mut l=lattice.clone();l["text"]=json!("object");assert!(exact_ewt("objects",&l).is_err());
 }
 #[test]
 fn explicit_wordnet_exceptions_are_veto_only(){
  let idx=WordNetExceptions::from_rows(BTreeMap::from([
   ("mice".into(),vec!["mouse".into()]),("geese".into(),vec!["goose".into()]),
   ("axes".into(),vec!["ax".into(),"axis".into()])])).unwrap();
  let pin=json!({"source_file":"synthetic-noun-exception-fixture"});
  let bad=idx.evidence("mouse","mouses",&pin).unwrap();assert_eq!(bad["conflict"],true);
  assert_eq!(bad["positive_derivation_used"],false);assert_eq!(bad["lemma_exact_exception_forms"],json!(["mice"]));
  let same=idx.evidence("mouse","mice",&pin).unwrap();assert_eq!(same["conflict"],false);assert_eq!(same["positive_derivation_used"],false);
  let rival=idx.evidence("ax","axes",&pin).unwrap();assert_eq!(rival["conflict"],true);
  assert_eq!(rival["different_exact_surface_base"],true);assert_eq!(rival["surface_exact_exception_bases"],json!(["ax","axis"]));
  let absent=idx.evidence("cube","cubes",&pin).unwrap();assert_eq!(absent["conflict"],false);assert_eq!(absent["exact_records"],json!([]));
 }
 #[test]
 fn actual_registered_prior_authored_proposals(){
  let Some(p)=std::env::var_os("IDEA_A9Q_MORPHOLOGY_SMOKE_DB")else{eprintln!("actual disposable registered development DB not provided");return};
  let s=Store::open(&std::path::PathBuf::from(p)).unwrap();
  let cat=s.a9q_morphology_catalog().unwrap();let again=s.a9q_morphology_catalog().unwrap();assert_eq!(cat,again);
  assert_eq!(cat["status"],"learned_morphology_catalog");assert!(cat["catalog_receipt"]["reusable_rules"].as_u64().unwrap()>0);
  eprintln!("ACTUAL_CATALOG {}",cat["catalog_receipt"]);
  for surface in ["objects","cubes","spheres","cylinders","books","circles","mouses","childs","zzzzzzs","red cubes","cübès"]{
   let p=s.a9q_morphology_propose(surface).unwrap();let v=s.a9q_morphology_verify(surface,p.clone()).unwrap();
   assert_eq!(v["deterministic_source_replay_verified"],true);assert_eq!(p["source_attested_exact_form"],false);
   assert_eq!(p["human_semantics_acquired"],false);assert_eq!(p["world_commitment"],false);
   if surface=="objects"{assert_eq!(p["status"],"abstain_competing_exact_lexical_reading");assert_eq!(p["candidate_count"],0);}
   eprintln!("AUTHORED {} {}",surface,json!({"status":p["status"],"reason":p["reason"],"candidate_count":p["candidate_count"],
    "lemmas":p["candidates"].as_array().unwrap().iter().map(|c|&c["reading"]["lemma"]).collect::<Vec<_>>(),
    "exact_competing":p["exact_ewt_evidence"]["competing_nonplural_readings"],"receipt_id":p["receipt_id"]}));
   if p["status"]=="derived_noun_plural_candidate_requires_attestation"{assert_eq!(p["candidate_count"],1);assert_eq!(v["status"],"verified_exact_derived_morphology_receipt");}
   else{assert_eq!(v["status"],"verified_exact_morphology_refusal");}
   let mut bad=p;bad["human_semantics_acquired"]=json!(true);assert!(s.a9q_morphology_verify(surface,bad).is_err());
  }s.close().unwrap();
 }
}
