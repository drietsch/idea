//! A9e raw controlled copular class proposals. The EWT prior supports syntax
//! and morphology only. The small logical contract below is supplied; neither
//! source nor formal proof resolves senses or establishes real-world truth.
//! Complete input coverage is obligatory; no fallback to invented atoms.
use super::{Res,Store};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const LEX_SOURCE:&str="source:ewt-lexicon-a7b";
const SYNTAX_SOURCE:&str="source:ewt-syntax-a7";
const EWT_TRAIN_SHA:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
const CONTRACT:&str="controlled_literal_v1";
const MAX_BYTES:usize=1024;
const MAX_PREMISES:usize=16;
const MAX_TOKENS:usize=24;
const MAX_PREDICATES:usize=8;
const MAX_COMBINATIONS:usize=512;
const MAX_CANDIDATES:usize=16;
const MORPH_KEYS:[&str;13]=["Case","Definite","Number","Person","Gender","Poss","PronType","Reflex","Polarity","VerbForm","Voice","Tense","Mood"];
fn digest(x:impl AsRef<[u8]>)->String{format!("{:x}",Sha256::digest(x))}
fn json_digest(v:&impl Serialize)->Res<String>{Ok(digest(serde_json::to_vec(v)?))}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
impl Span{
    fn decode(text:&str,v:&Value)->Option<Self>{
        let s:Self=serde_json::from_value(v.clone()).ok()?;
        (s.start_byte<s.end_byte&&text.get(s.start_byte..s.end_byte)==Some(s.surface.as_str())).then_some(s)
    }
    fn cover(text:&str,first:&Self,last:&Self)->Self{Self{start_byte:first.start_byte,end_byte:last.end_byte,surface:text[first.start_byte..last.end_byte].into()}}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class{upos:String,morph:BTreeMap<String,String>}
impl Class{
    fn from_reading(v:&Value)->Option<Self>{
        let all: BTreeMap<String,String>=serde_json::from_value(v["feats"].clone()).ok()?;
        Some(Self{upos:v["upos"].as_str()?.into(),morph:all.into_iter().filter(|(k,_)|MORPH_KEYS.contains(&k.as_str())).collect()})
    }
    fn feat(&self,k:&str)->Option<&str>{self.morph.get(k).map(String::as_str)}
    fn noun(&self)->bool{self.upos=="NOUN"&&matches!(self.feat("Number"),Some("Sing"|"Plur"))}
    fn neg(&self)->bool{self.feat("Polarity")==Some("Neg")}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Slot{side:String,relation:String,class:Class}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Shape{head:Class,children:Vec<Slot>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct NegativeShape{cue:Class,host:Slot,surface:String,lemma:String}

/// Keep full IDs internally for intersection, emit representative hashed IDs
/// and a digest over complete support. EWT document/sentence IDs are already
/// source hashes; no source text or document identifiers are exported here.
#[derive(Clone,Debug,Default)]
struct Support{documents:BTreeSet<String>,sentences:BTreeSet<String>,occurrences:u64}
impl Support{
    fn from(v:&Value)->Res<Self>{
        fn ids(v:&Value)->Res<BTreeSet<String>>{
            let a=v.as_array().ok_or("missing source support IDs")?;
            let mut s=BTreeSet::new();
            for x in a{let x=x.as_str().ok_or("invalid support ID")?;
                if x.len()!=64||!x.bytes().all(|b|b.is_ascii_hexdigit())||!s.insert(x.to_owned()){return Err("invalid/duplicate support ID".into())}
            }Ok(s)
        }
        let s=Self{documents:ids(&v["document_ids"])?,sentences:ids(&v["sentence_ids"])?,occurrences:v["occurrences"].as_u64().ok_or("missing support count")?};
        if s.documents.is_empty()||s.sentences.len()<s.documents.len()||s.occurrences<s.sentences.len() as u64{return Err("invalid source support counts".into())}
        Ok(s)
    }
    fn merge(&mut self,other:Self)->Res<()>{
        self.occurrences=self.occurrences.checked_add(other.occurrences).ok_or("support count overflow")?;
        self.documents.extend(other.documents);self.sentences.extend(other.sentences);Ok(())
    }
    fn reusable(&self)->bool{self.documents.len()>=2}
    fn receipt(&self)->Res<Value>{Ok(json!({
        "occurrences":self.occurrences,"document_count":self.documents.len(),"sentence_count":self.sentences.len(),
        "sample_document_ids":self.documents.iter().take(2).collect::<Vec<_>>(),
        "sample_sentence_ids":self.sentences.iter().take(2).collect::<Vec<_>>(),
        "support_ids_sha256":json_digest(&(&self.documents,&self.sentences))?
    }))}
}
#[derive(Clone,Debug)]
struct PatternRow{ordinal:usize,pattern:Value,support:Support}
impl PatternRow{
    fn receipt(&self)->Res<Value>{Ok(json!({"source":SYNTAX_SOURCE,"ordinal":self.ordinal,
        "pattern":self.pattern,"pattern_sha256":json_digest(&self.pattern)?,"support":self.support.receipt()?}))}
}
#[derive(Default)]
struct Index{
    nominals:BTreeMap<Shape,Vec<PatternRow>>,
    clauses:BTreeMap<Shape,Vec<PatternRow>>,
    negative:BTreeMap<NegativeShape,Vec<PatternRow>>,
}
fn shape(v:&Value)->Option<Shape>{
    Some(Shape{head:serde_json::from_value(v["head"].clone()).ok()?,children:serde_json::from_value(v["children"].clone()).ok()?})
}
fn slot(relation:&str,class:Class)->Slot{Slot{side:"before".into(),relation:relation.into(),class}}
impl Index{
    fn new(rows:&[Value])->Res<Self>{
        let mut out=Self::default();
        for (ordinal,row) in rows.iter().enumerate(){
            let p=&row["pattern"];
            let Some(s)=shape(p)else{continue};
            let family=p["family"].as_str().unwrap_or("");
            let relevant=match family{
                "nominal_shape"=>s.head.noun()&&(s.children.is_empty()||
                    s.children.len()==1&&s.children[0].relation=="det"&&s.children[0].side=="before"&&s.children[0].class.upos=="DET"),
                "argument_shape"=>s.head.noun()&&matches!(s.children.len(),2|3)&&
                    s.children[0].relation=="nsubj"&&s.children[0].class.noun()&&
                    s.children[1].relation=="cop"&&s.children[1].class.upos=="AUX"&&
                    s.children.iter().all(|x|x.side=="before")&&
                    (s.children.len()==2||s.children[2].relation=="advmod"&&s.children[2].class.neg()),
                "negative_attachment_candidate"=>s.head.neg()&&s.children.is_empty()&&p["surface"]=="not"&&p["lemma"]=="not",
                _=>false,
            };
            if !relevant{continue}
            let support=Support::from(&row["support"])?;
            // Only independent reusable pattern evidence is admissible.
            if !support.reusable(){continue}
            let r=PatternRow{ordinal,pattern:p.clone(),support};
            match family{
                "nominal_shape"=>out.nominals.entry(s).or_default().push(r),
                "argument_shape"=>out.clauses.entry(s).or_default().push(r),
                "negative_attachment_candidate"=>{
                    let Ok(host)=serde_json::from_value::<Slot>(p["attachment"].clone())else{continue};
                    if host.side!="before"||host.relation!="advmod"||!host.class.noun(){continue}
                    let key=NegativeShape{cue:s.head,host,surface:"not".into(),lemma:"not".into()};
                    out.negative.entry(key).or_default().push(r);
                },_=>{}
            }
        }
        Ok(out)
    }
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct ReadingKey{lemma:String,upos:String,xpos:String,feats:BTreeMap<String,String>}
#[derive(Clone,Debug)]
struct Reading{key:ReadingKey,class:Class,forms:BTreeSet<(String,String)>,support:Support}
impl Reading{
    fn from(v:&Value,kind:&str)->Res<Self>{
        let r=&v["reading"];let class=Class::from_reading(r).ok_or("invalid lexical reading")?;
        let key=ReadingKey{lemma:r["lemma"].as_str().ok_or("lexical lemma")?.into(),upos:class.upos.clone(),
            xpos:r["xpos"].as_str().ok_or("lexical xpos")?.into(),feats:serde_json::from_value(r["feats"].clone())?};
        Ok(Self{key,class,forms:BTreeSet::from([(kind.into(),v["form"].as_str().ok_or("lexical form")?.into())]),support:Support::from(&v["support"])?})
    }
    fn receipt(&self,span:&Span)->Res<Value>{Ok(json!({"span":span,"source":LEX_SOURCE,"reading":self.key,"matched_forms":self.forms,
        "syntax_class":self.class,"support":self.support.receipt()?,"sense_resolved":false}))}
}
#[derive(Clone,Debug)]
struct Token{span:Span,readings:Vec<Reading>}
fn lexical(text:&str,lattice:&Value)->Res<Result<Vec<Token>,&'static str>>{
    if lattice["status"]!="lexical_proposals"||lattice["text"].as_str()!=Some(text)||lattice["source_key"]!=LEX_SOURCE||
        lattice["world_commitment"]!=false||lattice["selected_path"]!=Value::Null{return Ok(Err("lexical_prior_missing_or_unverified"))}
    let spans=lattice["orthographic_spans"].as_array().ok_or("missing orthographic spans")?;
    let entries=lattice["span_lattice"].as_array().ok_or("missing span lattice")?;
    if spans.is_empty(){return Ok(Err("empty_sentence"))}
    if spans.len()>MAX_TOKENS{return Ok(Err("token_budget"))}
    let mut end=0;
    let mut out=Vec::new();
    for v in spans{
        let s=Span::decode(text,v).ok_or("invalid orthographic span")?;
        if s.start_byte<end||!text.get(end..s.start_byte).is_some_and(|x|x.chars().all(char::is_whitespace)){return Err("source omitted by lexical tokenizer".into())}
        end=s.end_byte;
        let hits:Vec<_>=entries.iter().filter(|e|Span::decode(text,e).as_ref()==Some(&s)).collect();
        if hits.len()!=1{return Err("missing/duplicate base span lattice entry".into())}
        let e=hits[0];
        if !e["observed_wrapper_paths"].as_array().ok_or("missing wrapper paths")?.is_empty(){return Ok(Err("unresolved_token_wrapper"))}
        let mut rs=BTreeMap::<ReadingKey,Reading>::new();
        for kind in ["exact_readings","case_variant_readings"]{
            for entry in e[kind].as_array().ok_or("missing readings")?{
                let r=Reading::from(entry,kind)?;
                if let Some(old)=rs.get_mut(&r.key){old.forms.extend(r.forms);old.support.merge(r.support)?;}
                else{rs.insert(r.key.clone(),r);}
            }
        }
        out.push(Token{span:s,readings:rs.into_values().collect()});
    }
    if !text.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("source suffix omitted by lexical tokenizer".into())}
    // Alternate attested merged paths are not silently discarded.
    for e in entries{
        let s=Span::decode(text,e).ok_or("invalid lattice span")?;
        if !out.iter().any(|t|t.span==s){return Ok(Err("unresolved_merged_tokenization"))}
    }
    Ok(Ok(out))
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Quant{All,Some,No}
#[derive(Clone,Debug)]struct Layout{quant:Quant,marker:usize,subject:usize,copula:usize,negative:Option<usize>,article:Option<usize>,predicate:usize,period:Option<usize>}
fn layout(ts:&[Token])->Result<Layout,&'static str>{
    // This is the explicit admitted surface envelope, not a syntax parser.
    // Actual dependency roles and exact morphology must subsequently match
    // all acquired argument/nominal/negative attachment structures.
    let n=ts.len();if n<4{return Err("outside_copular_fragment")}
    let word=|i:usize|ts[i].span.surface.to_lowercase();
    let period=(ts[n-1].span.surface==".").then_some(n-1);let stop=period.unwrap_or(n);
    if !(4..=6).contains(&stop)||ts[..stop].iter().any(|t|!t.span.surface.chars().all(char::is_alphabetic)){return Err("outside_copular_fragment")}
    let quant=match word(0).as_str(){"every"|"all"|"each"=>Quant::All,"some"=>Quant::Some,"no"=>Quant::No,
        _=>return Err("unsupported_or_ambiguous_quantifier")};
    if !matches!(word(2).as_str(),"is"|"are"){return Err("unsupported_copula")}
    let negative=(word(3)=="not").then_some(3);let i=3+usize::from(negative.is_some());
    if i>=stop{return Err("missing_predicate")}
    let article=matches!(word(i).as_str(),"a"|"an").then_some(i);
    let predicate=i+usize::from(article.is_some());
    if predicate+1!=stop{return Err("outside_copular_fragment")}
    // Even predicate-attached syntax alone does not determine the scope of
    // "every/all ... not" or a negative determiner plus "not".
    if negative.is_some()&&quant!=Quant::Some{return Err("ambiguous_negation_scope")}
    Ok(Layout{quant,marker:0,subject:1,copula:2,negative,article,predicate,period})
}
fn noun_reading(r:&Reading)->bool{r.class.noun()&&!r.key.lemma.is_empty()&&r.key.lemma.chars().all(char::is_alphabetic)&&r.key.lemma==r.key.lemma.to_lowercase()}
fn role_reading(t:&Token,r:&Reading,i:usize,l:&Layout)->bool{
    let w=t.span.surface.to_lowercase();
    // A lexical entry externally functioning as a different POS in a fixed
    // construction is not evidence for the standalone slot in this envelope.
    if r.key.feats.get("ExtPos").is_some_and(|p|p!=&r.key.upos){return false}
    if i==l.subject||i==l.predicate{return noun_reading(r)}
    if i==l.marker{return r.class.upos=="DET"&&r.key.lemma==w}
    if i==l.copula{return r.class.upos=="AUX"&&r.key.lemma=="be"&&r.class.feat("VerbForm")==Some("Fin")&&r.class.feat("Tense")==Some("Pres")}
    if Some(i)==l.negative{return r.key.lemma=="not"&&r.class.neg()&&matches!(r.class.upos.as_str(),"PART"|"ADV")}
    if Some(i)==l.article{return r.class.upos=="DET"&&matches!(r.key.lemma.as_str(),"a"|"an")&&r.class.feat("Definite")==Some("Ind")}
    // Literal sentence-boundary period, not an observed comma-tagged
    // punctuation alternative. Punctuation never changes the formula.
    if Some(i)==l.period{return r.class.upos=="PUNCT"&&r.key.lemma=="."&&r.key.xpos=="."}
    false
}
fn agreement(ts:&[Token],rs:&[&Reading],l:&Layout)->bool{
    let s=&rs[l.subject].class;let p=&rs[l.predicate].class;
    let n=s.feat("Number");let marker=ts[l.marker].span.surface.to_lowercase();let cop=ts[l.copula].span.surface.to_lowercase();
    // Exclude collective/mass coercions and bare singular complements.
    if n!=p.feat("Number")||match (n,cop.as_str(),l.article.is_some()){(Some("Sing"),"is",true)|(Some("Plur"),"are",false)=>false,_=>true}{return false}
    if matches!(marker.as_str(),"every"|"each")&&n!=Some("Sing")||marker=="all"&&n!=Some("Plur"){return false}
    let copc=&rs[l.copula].class;
    if copc.feat("Number").is_some_and(|x|Some(x)!=n)||copc.feat("Person").is_some_and(|x|x!="3"){return false}
    let det=&rs[l.marker].class;
    if det.feat("Number").is_some_and(|x|Some(x)!=n){return false}
    true
}
fn lookup_shapes<'a>(idx:&'a Index,rs:&[&Reading],l:&Layout)->Result<Vec<(&'static str,&'a Vec<PatternRow>)>,&'static str>{
    let subj=rs[l.subject].class.clone();let pred=rs[l.predicate].class.clone();
    let subject_shape=Shape{head:subj.clone(),children:vec![slot("det",rs[l.marker].class.clone())]};
    let predicate_shape=Shape{head:pred.clone(),children:l.article.map(|i|vec![slot("det",rs[i].class.clone())]).unwrap_or_default()};
    let mut children=vec![slot("nsubj",subj),slot("cop",rs[l.copula].class.clone())];
    if let Some(i)=l.negative{children.push(slot("advmod",rs[i].class.clone()))}
    let clause=Shape{head:pred.clone(),children};
    let mut result=vec![("copular_argument_shape",idx.clauses.get(&clause).ok_or("copular_argument_shape")?),
        ("restrictor_nominal_shape",idx.nominals.get(&subject_shape).ok_or("restrictor_nominal_shape")?),
        ("predicate_nominal_shape",idx.nominals.get(&predicate_shape).ok_or("predicate_nominal_shape")?)];
    if let Some(i)=l.negative{
        let a=NegativeShape{cue:rs[i].class.clone(),host:slot("advmod",pred),surface:"not".into(),lemma:"not".into()};
        result.push(("negative_attachment_candidate",idx.negative.get(&a).ok_or("negative_attachment_candidate")?));
    }
    Ok(result)
}

fn symbol(r:&Reading)->String{
    // The local controlled contract explicitly co-reads attested noun
    // inflections of the same lower-case lemma; no source synonym/alias.
    format!("p_{}",&digest(format!("NOUN\0{}",r.key.lemma))[..60])
}
fn atom(p:&str)->Value{json!({"op":"atom","predicate":p,"args":[{"kind":"var","binder":1}]})}
fn formula(q:Quant,negative:bool,p:&str,s:&str)->Value{
    let a=atom(p);let b=if negative||q==Quant::No{json!({"op":"not","body":atom(s)})}else{atom(s)};
    if q==Quant::Some{json!({"op":"exists","binder":1,"body":{"op":"and","items":[a,b]}})}
    else{json!({"op":"all","binder":1,"body":{"op":"implies","left":a,"right":b}})}
}
fn syntax_receipts(shapes:&[(&str,&Vec<PatternRow>)])->Res<Value>{
    let mut rows=Vec::new();let mut intersection:Option<BTreeSet<String>>=None;
    for (kind,patterns) in shapes{
        let ids:BTreeSet<_>=patterns.iter().flat_map(|x|x.support.sentences.iter().cloned()).collect();
        intersection=Some(match intersection{None=>ids,Some(s)=>s.intersection(&ids).cloned().collect()});
        rows.push(json!({"component":kind,"matches":patterns.iter().map(PatternRow::receipt).collect::<Res<Vec<_>>>()?}));
    }
    // Shared TRAIN sentence IDs do not identify a shared predicate occurrence;
    // this projection is always compositional, never a claimed observed parse.
    let shared=intersection.unwrap_or_default();
    Ok(json!({"components":rows,"shared_source_sentence_count":shared.len(),"joint_dependency_instance_verified":false,
        "compositional_pattern_proposal":true,"syntax_only":true,"source_training_sha256":EWT_TRAIN_SHA}))
}
fn candidate(text:&str,ts:&[Token],rs:&[&Reading],l:&Layout,shapes:&[(&str,&Vec<PatternRow>)])->Res<Value>{
    let p=symbol(rs[l.subject]);let q=symbol(rs[l.predicate]);let f=formula(l.quant,l.negative.is_some(),&p,&q);
    let sp=|i:usize|ts[i].span.clone();
    let lex=rs.iter().zip(ts).map(|(r,t)|r.receipt(&t.span)).collect::<Res<Vec<_>>>()?;
    let marker=ts[l.marker].span.surface.to_lowercase();
    let operation=if l.quant==Quant::Some{if l.negative.is_some(){"exists_restrictor_and_not_scope"}else{"exists_restrictor_and_scope"}}
        else if l.quant==Quant::No{"forall_restrictor_implies_not_scope"}else{"forall_restrictor_implies_scope"};
    let mut bindings=vec![json!({"child":sp(l.marker),"head":sp(l.subject),"dependency":"det"}),
        json!({"child":sp(l.subject),"head":sp(l.predicate),"dependency":"nsubj"}),
        json!({"child":sp(l.copula),"head":sp(l.predicate),"dependency":"cop"})];
    if let Some(i)=l.negative{bindings.push(json!({"child":sp(i),"head":sp(l.predicate),"dependency":"advmod"}));}
    if let Some(i)=l.article{bindings.push(json!({"child":sp(i),"head":sp(l.predicate),"dependency":"det"}));}
    Ok(json!({"canonical_formula":f,"formula_sha256":json_digest(&f)?,
        "span_map":{"operator":sp(l.marker),"restrictor_head":sp(l.subject),"restrictor_phrase":Span::cover(text,&sp(l.marker),&sp(l.subject)),
          "copula":sp(l.copula),"negative_cue":l.negative.map(sp),"predicate_head":sp(l.predicate),
          "predicate_phrase":Span::cover(text,&sp(l.article.unwrap_or(l.predicate)),&sp(l.predicate)),
          "terminal_punctuation":l.period.map(sp),"dependency_candidates":bindings},
        "lexical_evidence":lex,"syntax_evidence":syntax_receipts(shapes)?,
        "operator_contract":{"version":CONTRACT,"origin":"supplied_formal_contract_not_learned","marker":marker,"operation":operation,
          "negative_scope_supplied":l.negative.is_some()||l.quant==Quant::No,"existential_import_from_universal":false,
          "scope_semantics_acquired":false,"same_lemma_reading_local_assumption":true},
        "symbol_readings":[{"symbol":p,"lemma":rs[l.subject].key.lemma,"upos":"NOUN","reading":rs[l.subject].key,"span":sp(l.subject)},
                           {"symbol":q,"lemma":rs[l.predicate].key.lemma,"upos":"NOUN","reading":rs[l.predicate].key,"span":sp(l.predicate)}],
        "all_lexical_readings_reusable":rs.iter().all(|r|r.support.reusable()),"sense_resolved":false,
        "semantic_correctness_verified":false,"interpretation_exhaustive":false,"world_commitment":false}))
}
fn sentence_result(text:&str,status:&str,reason:&str,candidates:Vec<Value>,spans:Value)->Value{
    json!({"source":text,"source_sha256":digest(text),"status":status,"reason":reason,
        "span_map":spans,"candidates":candidates,"semantic_correctness_verified":false,
        "interpretation_exhaustive":false,"world_commitment":false})
}
fn compile_sentence(text:&str,lattice:&Value,idx:&Index)->Res<Value>{
    if text.len()>MAX_BYTES{return Ok(sentence_result(text,"resource_limit","sentence_byte_budget",vec![],Value::Null))}
    let ts=match lexical(text,lattice)?{Ok(x)=>x,Err(reason)=>return Ok(sentence_result(text,if reason=="token_budget"{"resource_limit"}else if reason.starts_with("unresolved_"){"ambiguous_interpretation"}else{"unsupported"},reason,vec![],lattice["orthographic_spans"].clone()))};
    let spans=json!(ts.iter().map(|t|&t.span).collect::<Vec<_>>());
    let l=match layout(&ts){Ok(l)=>l,Err(r)=>return Ok(sentence_result(text,if r=="ambiguous_negation_scope"{"ambiguous_interpretation"}else{"unsupported"},r,vec![],spans))};
    let choices:Vec<Vec<&Reading>>=ts.iter().enumerate().map(|(i,t)|t.readings.iter().filter(|r|role_reading(t,r,i,&l)).collect()).collect();
    let mut diagnostics=json!({"lexical_slot_counts":ts.iter().zip(&choices).map(|(t,c)|json!({
        "span":t.span,"attested_readings":t.readings.len(),"admitted_role_readings":c.len(),
        "independently_reusable_admitted_readings":c.iter().filter(|r|r.support.reusable()).count()
    })).collect::<Vec<_>>()});
    let finish=|mut v:Value,d:Value|{v["candidate_generation"]=d;v};
    if choices.iter().any(Vec::is_empty){return Ok(finish(sentence_result(text,"unsupported","no_attested_lexical_role_reading",vec![],spans),diagnostics))}
    let mut combinations=1usize;
    for c in &choices{combinations=combinations.saturating_mul(c.len());}
    diagnostics["lexical_combinations"]=json!(combinations);
    if combinations>MAX_COMBINATIONS{return Ok(finish(sentence_result(text,"resource_limit","lexical_combination_budget",vec![],spans),diagnostics))}
    let mut candidates=Vec::new();let mut matched=0;let mut agreement_count=0;let mut missing=BTreeMap::<&str,usize>::new();
    for n in 0..combinations{
        let mut k=n;let rs:Vec<_>=choices.iter().map(|c|{let v=c[k%c.len()];k/=c.len();v}).collect();
        if !agreement(&ts,&rs,&l){continue}agreement_count+=1;
        let shapes=match lookup_shapes(idx,&rs,&l){Ok(s)=>s,Err(k)=>{*missing.entry(k).or_default()+=1;continue}};
        matched+=1;
        if matched>MAX_CANDIDATES{return Ok(finish(sentence_result(text,"resource_limit","complete_candidate_budget",candidates,spans),diagnostics))}
        candidates.push(candidate(text,&ts,&rs,&l,&shapes)?);
    }
    diagnostics["agreement_compatible_combinations"]=json!(agreement_count);
    diagnostics["complete_projected_syntax_combinations"]=json!(matched);
    diagnostics["first_missing_syntax_component_counts"]=json!(missing);
    if candidates.is_empty(){return Ok(finish(sentence_result(text,"unsupported","no_reusable_compatible_projected_syntax",candidates,spans),diagnostics))}
    // Preserve all complete alternatives. Agreement is only about an
    // explicitly controlled formula + exact noun reading/span bundle, NOT
    // convergence on a raw parse or resolved sense. Don't rank or select the
    // first candidate. Function-word annotation alternatives may agree on
    // this symbolic result while their syntax receipts remain distinct.
    let agreements:BTreeSet<_>=candidates.iter().map(|c|Ok((serde_json::to_string(&c["canonical_formula"])?,serde_json::to_string(&c["symbol_readings"])?))).collect::<Res<_>>()?;
    diagnostics["distinct_controlled_symbolic_readings"]=json!(agreements.len());
    if agreements.len()!=1{return Ok(finish(sentence_result(text,"ambiguous_interpretation","different_compatible_symbolic_or_noun_readings",candidates,spans),diagnostics))}
    if candidates.iter().any(|c|c["all_lexical_readings_reusable"]!=true){return Ok(finish(sentence_result(text,"unsupported","insufficient_independent_lexical_evidence",candidates,spans),diagnostics))}
    let (f,readings)=agreements.into_iter().next().ok_or("missing unique controlled reading")?;
    let reason=if candidates.len()==1{"one_compatible_reading_with_supplied_semantics"}else{"all_compatible_reusable_alternatives_agree_under_supplied_semantics"};
    let mut v=finish(sentence_result(text,"controlled_candidate",reason,candidates,spans),diagnostics);
    v["canonical_formula"]=serde_json::from_str(&f)?;v["symbol_readings"]=serde_json::from_str(&readings)?;
    v["selected_syntax_candidate"]=Value::Null;
    v["controlled_consensus_only"]=json!(true);
    Ok(v)
}

fn base_response(status:&str,language:&str,reason:&str)->Value{json!({
    "schema":"idea-a9e-logic-v1","status":status,"language_status":language,"reason":reason,
    "formal_status":null,"typed_request":null,"premise_candidates":[],"conclusion_candidates":[],
    "symbol_readings":{},"source_pins":{},"operator_contract":CONTRACT,"semantic_correctness_verified":false,
    "interpretation_exhaustive":false,"world_commitment":false,"asserted_world_fact":false,"raw_text_persisted":false,
    "conditional_on_controlled_literal_assumptions":true,"lexical_axioms_injected":false,
    "policy_and_budget":{"max_sentence_bytes":MAX_BYTES,"max_tokens":MAX_TOKENS,"max_premises":MAX_PREMISES,
        "max_predicates":MAX_PREDICATES,"max_lexical_combinations_per_sentence":MAX_COMBINATIONS,"max_candidates_per_sentence":MAX_CANDIDATES}
})}
fn combine(premises:Vec<Value>,conclusion:Value,source_pins:Value)->Res<Value>{
    let all:Vec<_>=premises.iter().chain(std::iter::once(&conclusion)).collect();
    let bad=all.iter().find(|x|x["status"]=="resource_limit")
        .or_else(||all.iter().find(|x|x["status"]=="ambiguous_interpretation"))
        .or_else(||all.iter().find(|x|x["status"]!="controlled_candidate"));
    let mut result=if let Some(x)=bad{base_response("abstain",x["status"].as_str().unwrap_or("unsupported"),"whole_request_withheld_no_premise_dropped")}
        else{base_response("conditional_typed_candidate","controlled_candidate","all_sentences_have_one_admitted_controlled_reading")};
    if bad.is_none(){
        let mut symbols=BTreeMap::<String,Value>::new();let mut sig=BTreeMap::<String,u32>::new();let mut fs=Vec::new();
        for (i,s) in all.iter().enumerate(){
            fs.push(s["canonical_formula"].clone());
            for sr in s["symbol_readings"].as_array().ok_or("missing symbol readings")?{
                let p=sr["symbol"].as_str().ok_or("missing symbol")?;
                let entry=symbols.entry(p.into()).or_insert_with(||json!({"lemma":sr["lemma"],"upos":"NOUN","occurrences":[],"sense_resolved":false}));
                if entry["lemma"]!=sr["lemma"]{return Err("symbol hash collision".into())}
                entry["occurrences"].as_array_mut().ok_or("symbol occurrences")?.push(json!({"sentence_index":i,"reading":sr["reading"],"span":sr["span"]}));
                sig.insert(p.into(),1);
            }
        }
        if sig.len()>MAX_PREDICATES{result=base_response("abstain","resource_limit","predicate_budget");}
        else{
            let h=fs.pop().ok_or("missing conclusion formula")?;
            let typed=json!({"schema":"idea-a9e-typed-v1","signature":{"predicates":sig,"constants":[]},"premises":fs,"conclusion":h});
            result["typed_request_sha256"]=json!(json_digest(&typed)?);result["typed_request"]=typed;
            result["symbol_readings"]=json!(symbols);
            result["literal_assumptions"]=json!(["All premises are hypothetical, not world facts.",
                "Attested common-noun inflections of the same lower-case lemma are co-read as one local unary symbol; this is a caller-controlled assumption, not resolved senses.",
                "No lexical synonym, hypernym, concept fact, named identity or nonempty class axiom is added.",
                "The source supports projected syntax only; the mathematical truth conditions are supplied."]);
        }
    }
    result["premise_candidates"]=json!(premises);result["conclusion_candidates"]=json!([conclusion]);result["source_pins"]=source_pins;
    Ok(result)
}

impl Store{
    /// Read-only candidate compiler. Empty premises permit single-sentence
    /// proposal; caller must explicitly opt into controlled solving elsewhere.
    pub fn a9e_logic_compile_english(&self,premises:Vec<String>,conclusion:&str)->Res<Value>{
        if premises.len()>MAX_PREMISES||conclusion.len()>MAX_BYTES||premises.iter().any(|s|s.len()>MAX_BYTES){
            return Ok(base_response("abstain","resource_limit","request_budget"))
        }
        let patterns=self.syntax_patterns()?;
        if patterns.is_empty(){return Ok(base_response("abstain","unsupported","syntax_prior_not_registered"))}
        let index=Index::new(&patterns)?;
        // syntax_patterns performs the registered graph fingerprint/digest
        // check at cold start and an open-store metadata tripwire each call.
        let syntax_pin=self.book.get(SYNTAX_SOURCE).ok_or("missing syntax prior record")?.value["prior"].clone();
        let mut lex_pin=Value::Null;
        let mut parsed=Vec::new();
        for text in premises.iter().map(String::as_str).chain(std::iter::once(conclusion)){
            let l=self.ewt_lexicon_lookup(text)?;
            let pin=l["source_artifact_sha256"].clone();
            if lex_pin==Value::Null{lex_pin=pin.clone();}
            if pin!=lex_pin{return Err("lexical source pin changed within request".into())}
            parsed.push(compile_sentence(text,&l,&index)?);
        }
        let c=parsed.pop().ok_or("missing conclusion")?;
        combine(parsed,c,json!({"syntax":{"source":SYNTAX_SOURCE,"training_sha256":syntax_pin["source_sha256"],
            "artifact_sha256":syntax_pin["artifact_sha256"],"patterns_digest":syntax_pin["patterns_digest"],"split":"train"},
            "lexical":{"source":LEX_SOURCE,"artifact_sha256":lex_pin,"training_sha256":EWT_TRAIN_SHA,"split":"train"}}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    // Invented miniature source evidence for structural/unit tests ONLY.
    // No claim that these are actual EWT rows. Separate Store smoke must use
    // the registered cold graph, not these fixture patterns.
    const UNIVERSAL:&str="Every pilot is an artist.";
    const EXIST_NEG:&str="Some artists are not builders.";
    const NO:&str="No poets are builders.";
    const AMBIG:&str="Every poet is not a builder.";
    const GENERIC:&str="A pilot is an artist.";
    const COORD:&str="Every pilot is an artist and a painter.";
    const SPACE:&str=" Every  pilot is an artist. ";
    const PLURAL:&str="All pilots are artists.";
    const EXIST_POS:&str="Some artists are poets.";
    const CHAIN:&str="Every artist is a painter.";
    fn sup(n:usize)->Value{json!({"occurrences":n,"document_ids":(0..n).map(|i|digest(format!("synthetic_doc_{i}"))).collect::<Vec<_>>(),
        "sentence_ids":(0..n).map(|i|digest(format!("synthetic_sentence_{i}"))).collect::<Vec<_>>()})}
    fn class(upos:&str,fs:&[(&str,&str)])->Class{Class{upos:upos.into(),morph:fs.iter().map(|(k,v)|(k.to_string(),v.to_string())).collect()}}
    fn noun(n:&str)->Class{class("NOUN",&[("Number",n)])}
    fn cop(n:&str)->Class{class("AUX",&[("Number",n),("VerbForm","Fin"),("Tense","Pres"),("Mood","Ind"),("Person","3")])}
    fn det(w:&str)->Class{
        if matches!(w,"a"|"an"){class("DET",&[("Definite","Ind"),("PronType","Art")])}
        else if w=="no"{class("DET",&[("PronType","Neg")])}
        else if w=="some"{class("DET",&[("PronType","Ind")])}
        else{class("DET",&[("PronType","Tot")])}
    }
    fn not()->Class{class("PART",&[("Polarity","Neg")])}
    fn row(family:&str,head:Class,kids:Vec<Slot>,attachment:Option<Slot>,negative:bool,n:usize)->Value{
        json!({"pattern":{"family":family,"head":head,"children":kids,"attachment":attachment,"surface":negative.then_some("not"),"lemma":negative.then_some("not")},"support":sup(n)})
    }
    fn rows()->Vec<Value>{
        let mut a=Vec::new();
        for n in ["Sing","Plur"]{
            let h=noun(n);let c=cop(n);
            for d in ["every","some","no","a"]{
                a.push(row("nominal_shape",h.clone(),vec![slot("det",det(d))],None,false,2));
            }
            a.push(row("nominal_shape",h.clone(),vec![],None,false,2));
            a.push(row("argument_shape",h.clone(),vec![slot("nsubj",h.clone()),slot("cop",c.clone())],None,false,2));
            a.push(row("argument_shape",h.clone(),vec![slot("nsubj",h.clone()),slot("cop",c),slot("advmod",not())],None,false,2));
            a.push(row("negative_attachment_candidate",not(),vec![],Some(slot("advmod",h)),true,2));
        }
        a
    }
    fn reading(w:&str)->(String,Class){
        match w{
            "every"|"all"|"each"|"some"|"no"|"a"|"an"=>(if w=="an"{"a".into()}else{w.into()},det(w)),
            "is"=>("be".into(),cop("Sing")),"are"=>("be".into(),cop("Plur")),
            "not"=>("not".into(),not()),"."=>(".".into(),class("PUNCT",&[])),
            "and"=>("and".into(),class("CCONJ",&[])),
            _ if w.ends_with('s')=>(w[..w.len()-1].into(),noun("Plur")),
            _=>(w.into(),noun("Sing"))
        }
    }
    fn lattice(text:&str)->Value{
        let mut spans=Vec::new();let mut at=None;let mut pos=Vec::new();
        for (i,c) in text.char_indices(){
            if c.is_alphabetic(){if at.is_none(){at=Some(i)}}
            else{if let Some(a)=at.take(){pos.push((a,i))}if !c.is_whitespace(){pos.push((i,i+c.len_utf8()))}}
        }
        if let Some(a)=at{pos.push((a,text.len()))}
        let entries:Vec<_>=pos.into_iter().map(|(a,b)|{
            let w=&text[a..b];let (lemma,c)=reading(&w.to_lowercase());let s=json!({"start_byte":a,"end_byte":b,"surface":w});spans.push(s.clone());
            json!({"start_byte":a,"end_byte":b,"surface":w,"exact_readings":[{"form":w,"reading":{"lemma":lemma,"upos":c.upos,"xpos":if w=="."{"."}else{"SYNTHETIC"},"feats":c.morph},"support":sup(2)}],
            "case_variant_readings":[],"observed_wrapper_paths":[]})
        }).collect();
        json!({"status":"lexical_proposals","text":text,"source_key":LEX_SOURCE,"source_artifact_sha256":"synthetic-fixture-not-EWT",
            "world_commitment":false,"selected_path":null,"orthographic_spans":spans,"span_lattice":entries})
    }
    fn parse(t:&str,idx:&Index)->Value{compile_sentence(t,&lattice(t),idx).unwrap()}
    fn complete(t:&str,idx:&Index)->Value{
        let v=parse(t,idx);assert_eq!(v["status"],"controlled_candidate","{v}");v["candidates"][0].clone()
    }
    #[test]fn supplied_quantifier_contract_no_existential_import(){
        let idx=Index::new(&rows()).unwrap();
        let a=complete(UNIVERSAL,&idx);assert_eq!(a["canonical_formula"]["op"],"all");assert_eq!(a["canonical_formula"]["body"]["op"],"implies");
        assert_eq!(a["operator_contract"]["existential_import_from_universal"],false);
        assert_eq!(a["operator_contract"]["origin"],"supplied_formal_contract_not_learned");
        assert_eq!(a["syntax_evidence"]["joint_dependency_instance_verified"],false);
        assert_eq!(a["span_map"]["restrictor_head"]["surface"],"pilot");
        let pl=complete(PLURAL,&idx);assert_eq!(a["canonical_formula"],pl["canonical_formula"]);
        let ep=complete(EXIST_POS,&idx);assert_eq!(ep["canonical_formula"]["op"],"exists");assert_eq!(ep["canonical_formula"]["body"]["op"],"and");
        let no=complete(NO,&idx);assert_eq!(no["canonical_formula"]["op"],"all");assert_eq!(no["canonical_formula"]["body"]["right"]["op"],"not");
        let neg=complete(EXIST_NEG,&idx);assert_eq!(neg["canonical_formula"]["body"]["items"][1]["op"],"not");
        let cue=&neg["span_map"]["negative_cue"];assert_eq!(&EXIST_NEG[cue["start_byte"].as_u64().unwrap() as usize..cue["end_byte"].as_u64().unwrap() as usize],"not");
    }
    #[test]fn missing_or_ambiguous_evidence_withheld(){
        let idx=Index::new(&rows()).unwrap();
        for (t,status) in [(AMBIG,"ambiguous_interpretation"),(GENERIC,"unsupported"),(COORD,"unsupported")]{assert_eq!(parse(t,&idx)["status"],status);}
        let mut rs=rows();rs.retain(|r|r["pattern"]["family"]!="negative_attachment_candidate");
        assert_eq!(parse(EXIST_NEG,&Index::new(&rs).unwrap())["status"],"unsupported");
        let mut rs=rows();for r in &mut rs{r["support"]=sup(1);}
        assert_eq!(parse(UNIVERSAL,&Index::new(&rs).unwrap())["status"],"unsupported");
        let mut l=lattice(UNIVERSAL);let mut alternative=l["span_lattice"][1]["exact_readings"][0].clone();alternative["reading"]["lemma"]=json!("painter");
        l["span_lattice"][1]["exact_readings"].as_array_mut().unwrap().push(alternative);
        let v=compile_sentence(UNIVERSAL,&l,&idx).unwrap();assert_eq!(v["status"],"ambiguous_interpretation");assert_eq!(v["candidates"].as_array().unwrap().len(),2);
    }
    #[test]fn complete_request_do_not_drop_unsupported(){
        let idx=Index::new(&rows()).unwrap();let u=parse(UNIVERSAL,&idx);let chain=parse(CHAIN,&idx);
        let x=combine(vec![u.clone()],chain.clone(),json!({})).unwrap();
        assert_eq!(x["status"],"conditional_typed_candidate");assert_eq!(x["typed_request"]["schema"],"idea-a9e-typed-v1");
        assert_eq!(x["typed_request"]["signature"]["predicates"].as_object().unwrap().len(),3);
        assert_eq!(x["typed_request"]["signature"]["constants"],json!([]));
        assert_eq!(x["typed_request"]["premises"][0]["body"]["right"],x["typed_request"]["conclusion"]["body"]["left"]);
        let y=combine(vec![u,parse(GENERIC,&idx)],chain.clone(),json!({})).unwrap();
        assert_eq!(y["typed_request"],Value::Null);assert_eq!(y["premise_candidates"].as_array().unwrap().len(),2);
        let z=combine(vec![],chain,json!({})).unwrap();assert_eq!(z["typed_request"]["premises"],json!([]));
    }
    #[test]fn preserve_complete_source_bytes_and_reject_bad_spans(){
        let idx=Index::new(&rows()).unwrap();let a=complete(SPACE,&idx);assert_eq!(a["span_map"]["restrictor_phrase"]["surface"],"Every  pilot");
        assert_eq!(a["span_map"]["operator"]["start_byte"],1);
        let mut bad=lattice(SPACE);bad["orthographic_spans"][1]["start_byte"]=json!(2);
        assert!(compile_sentence(SPACE,&bad,&idx).is_err());
    }
    #[test]fn controlled_consensus_without_choosing_syntax_or_weakening_support(){
        let idx=Index::new(&rows()).unwrap();let mut l=lattice(PLURAL);
        // Two independently supported function-word annotations, same noun
        // readings and controlled formula: retain both, select neither.
        let mut alternative=l["span_lattice"][0]["exact_readings"][0].clone();
        alternative["reading"]["xpos"]=json!("PDT");
        l["span_lattice"][0]["exact_readings"].as_array_mut().unwrap().push(alternative.clone());
        let v=compile_sentence(PLURAL,&l,&idx).unwrap();assert_eq!(v["status"],"controlled_candidate");
        assert_eq!(v["candidates"].as_array().unwrap().len(),2);assert_eq!(v["selected_syntax_candidate"],Value::Null);
        assert_eq!(v["canonical_formula"],v["candidates"][1]["canonical_formula"]);
        // Incompatible standalone external POS and comma-tagged punctuation
        // do not license a fragment reading.
        let mut nonstandalone=alternative.clone();nonstandalone["reading"]["feats"]["ExtPos"]=json!("ADV");
        l["span_lattice"][0]["exact_readings"].as_array_mut().unwrap().push(nonstandalone);
        let mut comma=l["span_lattice"][4]["exact_readings"][0].clone();comma["reading"]["xpos"]=json!(",");
        l["span_lattice"][4]["exact_readings"].as_array_mut().unwrap().push(comma);
        assert_eq!(compile_sentence(PLURAL,&l,&idx).unwrap()["candidates"].as_array().unwrap().len(),2);
        // Every surviving compatible interpretation must remain independently
        // reusable, even if its symbolic reading agrees.
        l["span_lattice"][0]["exact_readings"][1]["support"]=sup(1);
        assert_eq!(compile_sentence(PLURAL,&l,&idx).unwrap()["status"],"unsupported");
    }
}
