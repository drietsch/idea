//! A7c bounded raw-language negative-cue and attachment proposal compiler.
//! Uses verified EWT lexical/morphological readings and training-only
//! dependency-shape evidence. Attachment is NOT logical negation scope.
//! Existing Phase33/A7b semantic role candidates are optional, and only from
//! the unchanged raw input. This module never deletes cues, asserts positive
//! or negative events, or guesses an interpretation of a reporting clause.
//! Earlier Phase29 VP negation branches were authored rules, while Phase31
//! evaluates explicitly supplied formulas. Neither supplies acquired scope
//! evidence for this raw sentence, so neither is used to turn these syntax
//! candidates into a `Not` proposition. The A7c typed reasoner can consume
//! independently supported scope later; this stage marks closure false.
use super::{Res,Store};
use serde::Serialize;
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};
const MAX_TOKENS:usize=32;
const MAX_MATCHES:usize=128;
const LEX_SOURCE:&str="source:ewt-lexicon-a7b";
const SYNTAX_SOURCE:&str="source:ewt-syntax-a7";

#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Span {start_byte:usize,end_byte:usize,surface:String}
impl Span {fn decode(s:&str,v:&Value)->Option<Self>{let start_byte=usize::try_from(v["start_byte"].as_u64()?).ok()?;let end_byte=usize::try_from(v["end_byte"].as_u64()?).ok()?;let surface=v["surface"].as_str()?.to_owned();if start_byte>=end_byte||s.get(start_byte..end_byte)!=Some(surface.as_str()){return None}Some(Self{start_byte,end_byte,surface})}}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class {upos:String,verb_form:Option<String>,polarity:Option<String>}
impl Class {
    fn from(v:&Value,morph:&str)->Option<Self>{Some(Self{upos:v["upos"].as_str()?.into(),verb_form:v[morph]["VerbForm"].as_str().map(str::to_owned),polarity:v[morph]["Polarity"].as_str().map(str::to_owned)})}
    fn nominal(&self)->bool{matches!(self.upos.as_str(),"NOUN"|"PROPN"|"PRON")}
    fn negative(&self)->bool{self.polarity.as_deref()==Some("Neg")}
}
#[derive(Clone,Debug)]
struct Reading{class:Class,lemma:String,evidence:Value}
#[derive(Clone,Debug)]
struct Token{span:Span,readings:Vec<Reading>}
#[derive(Clone,Debug,Serialize)]
struct Cue {span:Span,lexical_surface:String,lemma:String,class:Class,lexical_evidence:Value,wrapper:Option<Span>,alternate_nonnegative_reading:bool}
#[derive(Clone,Debug,Default)]
struct Support{ordinals:BTreeSet<usize>,documents:BTreeSet<String>,sentences:BTreeSet<String>,occurrences:u64}
impl Support{
    fn add(&mut self,ordinal:usize,row:&Value)->Res<()>{
        self.ordinals.insert(ordinal);self.occurrences=self.occurrences.checked_add(row["support"]["occurrences"].as_u64().ok_or("missing syntax occurrences")?).ok_or("syntax count overflow")?;
        for (k,set) in [("document_ids",&mut self.documents),("sentence_ids",&mut self.sentences)]{for x in row["support"][k].as_array().ok_or("missing syntax support IDs")?{set.insert(x.as_str().ok_or("invalid syntax support ID")?.to_owned());}}
        Ok(())
    }
    fn usable(&self)->bool{self.documents.len()>=2}
    fn json(&self)->Value{json!({"source":SYNTAX_SOURCE,"pattern_ordinals":self.ordinals,"documents":self.documents.len(),"sentences":self.sentences.len(),"occurrences":self.occurrences,"example_document_ids":self.documents.iter().take(3).collect::<Vec<_>>(),"projection":"observed UPOS, VerbForm, Polarity, dependency relation and side"})}
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Slot {side:String,relation:String,class:Class}
impl Slot{fn from(v:&Value)->Option<Self>{let side=v["side"].as_str()?;if !matches!(side,"before"|"after"){return None}Some(Self{side:side.into(),relation:v["relation"].as_str()?.into(),class:Class::from(&v["class"],"morph")?})}}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Shape {head:Class,children:Vec<Slot>}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Attachment {surface:String,lemma:String,cue:Class,host:Slot}
struct SyntaxIndex {attachments:Vec<(Attachment,Support)>,events:Vec<(Shape,Support)>,nominals:BTreeMap<Class,Vec<(Shape,Support)>>}
fn base(s:&str)->&str{s.split(':').next().unwrap_or(s)}
fn argument(s:&str)->bool{matches!(base(s),"nsubj"|"obj"|"iobj"|"obl")}
fn shape(v:&Value)->Option<Shape>{let head=Class::from(&v["head"],"morph")?;let children=v["children"].as_array()?.iter().map(Slot::from).collect::<Option<Vec<_>>>()?;if children.windows(2).any(|p|p[0].side=="after"&&p[1].side=="before"){return None}Some(Shape{head,children})}
impl SyntaxIndex {
    fn build(rows:&[Value])->Res<Self>{
        let mut a=BTreeMap::<Attachment,Support>::new();let mut e=BTreeMap::<Shape,Support>::new();let mut n=BTreeMap::<Shape,Support>::new();
        for (i,row) in rows.iter().enumerate(){let p=&row["pattern"];
            match p["family"].as_str(){
                Some("negative_attachment_candidate")=>{
                    let Some(cue)=Class::from(&p["head"],"morph")else{continue};let Some(host)=Slot::from(&p["attachment"])else{continue};let Some(surface)=p["surface"].as_str()else{continue};let Some(lemma)=p["lemma"].as_str()else{continue};if !cue.negative(){continue}
                    a.entry(Attachment{surface:surface.into(),lemma:lemma.into(),cue,host}).or_default().add(i,row)?;
                }
                Some("argument_shape")=>{
                    let Some(s)=shape(p)else{continue};
                    // A complete, local single-event syntax hypothesis only.
                    // Negation attaches by observed dependency slot, not by
                    // blindly taking the next verb. No clausal complements,
                    // relative clauses, unlicensed adverbs, or coordination.
                    if s.head.upos!="VERB"||s.children.len()>6||s.children.iter().filter(|x|x.class.negative()).count()!=1||!s.children.iter().any(|x|argument(&x.relation))||s.children.iter().any(|x|!(argument(&x.relation)&&x.class.nominal()||base(&x.relation)=="aux"&&x.class.upos=="AUX"||base(&x.relation)=="advmod"&&x.class.negative())){continue}
                    e.entry(s).or_default().add(i,row)?;
                }
                Some("nominal_shape")=>{
                    let Some(s)=shape(p)else{continue};if !s.head.nominal()||s.head.negative()||s.children.len()>2||s.children.iter().any(|x|x.class.negative()||!matches!(base(&x.relation),"det"|"case"|"amod"|"compound"|"flat")){continue}
                    n.entry(s).or_default().add(i,row)?;
                }
                _=>{}
            }
        }
        let attachments=a.into_iter().filter(|(_,s)|s.usable()).collect();let events=e.into_iter().filter(|(_,s)|s.usable()).collect();let mut nominals=BTreeMap::<Class,Vec<(Shape,Support)>>::new();for(s,p) in n.into_iter().filter(|(_,x)|x.usable()){nominals.entry(s.head.clone()).or_default().push((s,p));}
        Ok(Self{attachments,events,nominals})
    }
}
fn evidence(v:&Value,match_kind:&str)->Option<Value>{
    let docs=v["support"]["document_ids"].as_array()?;let sentences=v["support"]["sentence_ids"].as_array()?;let occurrences=v["support"]["occurrences"].as_u64()?;
    if docs.len()<2||occurrences<sentences.len() as u64||sentences.len()<docs.len(){return None}
    Some(json!({"source":LEX_SOURCE,"entry_form":v["form"],"match":match_kind,"documents":docs.len(),"sentences":sentences.len(),"occurrences":occurrences,"example_document_ids":docs.iter().take(3).collect::<Vec<_>>() }))
}
fn reading(entry:&Value,kind:&str)->Option<Reading>{let r=&entry["reading"];Some(Reading{class:Class::from(r,"feats")?,lemma:r["lemma"].as_str()?.into(),evidence:evidence(entry,kind)?})}
fn readings(entry:&Value)->Res<Vec<Reading>>{let mut out=Vec::new();for k in ["exact_readings","case_variant_readings"]{for e in entry[k].as_array().ok_or("lexical reading array")?{if let Some(r)=reading(e,k){out.push(r)}}}Ok(out)}
fn lexical(sentence:&str,lattice:&Value)->Res<(Vec<Token>,Vec<Cue>,Vec<Value>)>{
    if lattice["text"].as_str()!=Some(sentence)||lattice["source_key"]!=LEX_SOURCE||lattice["world_commitment"]!=false{return Err("unverified lexical lattice or input mismatch".into())}
    let orthographic=lattice["orthographic_spans"].as_array().ok_or("orthographic spans")?;let entries=lattice["span_lattice"].as_array().ok_or("lexical span lattice")?;
    if orthographic.is_empty()||orthographic.len()>MAX_TOKENS{return Err("orthographic token budget".into())}
    let mut ts=Vec::new();let mut cues=Vec::new();let mut wrappers=Vec::new();let mut end=0;
    for o in orthographic{
        let sp=Span::decode(sentence,o).ok_or("invalid orthographic span")?;
        if sp.start_byte<end||!sentence.get(end..sp.start_byte).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("orthographic spans omit source text".into())}end=sp.end_byte;
        let matches:Vec<_>=entries.iter().filter(|e|Span::decode(sentence,e).as_ref()==Some(&sp)).collect();if matches.len()!=1{return Err("missing/duplicate exact lexical span".into())}let entry=matches[0];
        let rs=readings(entry)?;let nonnegative=rs.iter().any(|r|!r.class.negative());
        for r in rs.iter().filter(|r|r.class.negative()){cues.push(Cue{span:sp.clone(),lexical_surface:sp.surface.to_lowercase(),lemma:r.lemma.clone(),class:r.class.clone(),lexical_evidence:r.evidence.clone(),wrapper:None,alternate_nonnegative_reading:nonnegative});}
        // Wrapper alternatives are lexical observations. Only exact bytewise
        // concatenation may locate component cues. Do not select or rewrite a
        // contraction path; a wrapped cue remains diagnostic, not syntax proof.
        for w in entry["observed_wrapper_paths"].as_array().ok_or("wrapper paths")?{
            let Some(ev)=evidence(w,"observed_wrapper_path")else{continue};let Some(cs)=w["components"].as_array()else{continue};
            let mut off=sp.start_byte;let mut parts=Vec::new();let mut valid=true;
            for c in cs{let Some(form)=c["form"].as_str()else{valid=false;break};let stop=off+form.len();if stop>sp.end_byte||!sentence.get(off..stop).is_some_and(|x|x.eq_ignore_ascii_case(form)){valid=false;break}let Some(class)=Class::from(&c["reading"],"feats")else{valid=false;break};let Some(lemma)=c["reading"]["lemma"].as_str()else{valid=false;break};parts.push((Span{start_byte:off,end_byte:stop,surface:sentence[off..stop].into()},form.to_lowercase(),class,lemma.to_owned()));off=stop;}
            if valid&&off==sp.end_byte{
                for (part,form,class,lemma) in parts.iter().filter(|(_,_,c,_)|c.negative()) {cues.push(Cue{span:part.clone(),lexical_surface:form.clone(),lemma:lemma.clone(),class:class.clone(),lexical_evidence:ev.clone(),wrapper:Some(sp.clone()),alternate_nonnegative_reading:true});}
                wrappers.push(json!({"wrapper":sp,"component_spans":parts.iter().map(|(s,_,c,_)|json!({"span":s,"class":c})).collect::<Vec<_>>(),"evidence":ev,"selected":false}));
            }else if cs.iter().any(|c|c["reading"]["feats"]["Polarity"]=="Neg"){
                wrappers.push(json!({"wrapper":sp,"negative_component_observed":true,"cue_offsets_unresolved":true,"evidence":ev,"selected":false}));
            }
        }
        ts.push(Token{span:sp,readings:rs});
    }
    if !sentence.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("orthographic spans omit source suffix".into())}
    Ok((ts,cues,wrappers))
}
fn has(t:&Token,c:&Class)->bool{t.readings.iter().any(|r|&r.class==c)}
fn before(a:&Span,b:&Span)->Option<&'static str>{if a.end_byte<=b.start_byte{Some("before")}else if b.end_byte<=a.start_byte{Some("after")}else{None}}
fn attachment_matches<'a>(idx:&'a SyntaxIndex,c:&Cue,host:&Token,relation:Option<&str>)->Vec<&'a (Attachment,Support)>{
    idx.attachments.iter().filter(|(a,_)|a.surface==c.lexical_surface&&a.lemma==c.lemma&&a.cue==c.class&&before(&c.span,&host.span)==Some(a.host.side.as_str())&&has(host,&a.host.class)&&relation.is_none_or(|r|r==a.host.relation)).collect()
}
#[derive(Clone,Debug,Serialize)]
struct Binding {token:usize,relation:String,class:Class}
#[derive(Clone,Debug,Serialize)]
struct Participant {head:usize,relation:String,phrase_start:usize,phrase_end:usize,nominal_evidence:Value}
#[derive(Clone,Debug,Default)]
struct Partial {at:usize,root:Option<usize>,negative:Option<(usize,String)>,bindings:Vec<Binding>,participants:Vec<Participant>}
#[derive(Clone,Debug,Serialize)]
struct WholeMatch {root:usize,cue:usize,attachment_evidence:Vec<Value>,event_evidence:Value,shape:Shape,bindings:Vec<Binding>,participants:Vec<Participant>}
fn ordered(s:&Shape)->Vec<Option<&Slot>>{let count=s.children.iter().filter(|x|x.side=="before").count();let mut seq:Vec<_>=s.children.iter().map(Some).collect();seq.insert(count,None);seq}
fn nominal_matches(idx:&SyntaxIndex,tokens:&[Token],start:usize,slot:&Slot)->Vec<(usize,Vec<Binding>,Participant)> {
    let mut out=Vec::new();
    if let Some(shapes)=idx.nominals.get(&slot.class){for (s,e) in shapes {
        let num=s.children.len()+1;if start+num>tokens.len(){continue}let mut bindings=Vec::new();let mut head=None;let mut ok=true;
        for (i,x) in ordered(s).into_iter().enumerate(){let t=start+i;let (cl,rel)=if let Some(x)=x{(&x.class,x.relation.clone())}else{head=Some(t);(&s.head,slot.relation.clone())};if !has(&tokens[t],cl){ok=false;break}bindings.push(Binding{token:t,relation:rel,class:cl.clone()});}
        if ok{if let Some(h)=head{out.push((start+num,bindings,Participant{head:h,relation:slot.relation.clone(),phrase_start:start,phrase_end:start+num,nominal_evidence:e.json()}));}}
    }}out
}
fn complete_shapes(idx:&SyntaxIndex,ts:&[Token],cues:&[Cue])->Res<(Vec<WholeMatch>,bool)>{
    let tokens=if ts.last().is_some_and(|t|t.span.surface=="."){&ts[..ts.len()-1]}else{ts};
    let mut results=Vec::new();
    // Multiple cue spans or wrapper segmentation remain ambiguous; do not
    // choose a scope, even if an isolated clause shape happens to match.
    let cue_spans:BTreeSet<_>=cues.iter().map(|c|c.span.clone()).collect();if cue_spans.len()!=1||cues.iter().any(|c|c.wrapper.is_some()){return Ok((results,false))}
    for (s,support) in &idx.events{
        let mut partials=vec![Partial::default()];
        for slot in ordered(s){let mut next=Vec::new();for mut p in partials{if p.at>=tokens.len(){continue}let i=p.at;
            match slot{
                None=>{if has(&tokens[i],&s.head){p.root=Some(i);p.at+=1;p.bindings.push(Binding{token:i,relation:"root".into(),class:s.head.clone()});next.push(p);}},
                Some(slot) if slot.class.nominal()=>{for(end,b,nominal) in nominal_matches(idx,tokens,i,slot){let mut q=p.clone();q.at=end;q.bindings.extend(b);q.participants.push(nominal);next.push(q);if next.len()>MAX_MATCHES{return Ok((results,true))}}},
                Some(slot)=>{if has(&tokens[i],&slot.class){if slot.class.negative(){if !cues.iter().any(|c|c.span==tokens[i].span&&c.class==slot.class){continue}p.negative=Some((i,slot.relation.clone()));}p.at+=1;p.bindings.push(Binding{token:i,relation:slot.relation.clone(),class:slot.class.clone()});next.push(p);}},
            }}partials=next;if partials.is_empty(){break}
        }
        for p in partials.into_iter().filter(|p|p.at==tokens.len()){
            let (Some(root),Some((cue,rel)))=(p.root,p.negative)else{continue};
            let mut att=Vec::new();for c in cues.iter().filter(|c|c.span==tokens[cue].span){for (a,e) in attachment_matches(idx,c,&tokens[root],Some(&rel)){if a.host.class==s.head&&a.cue==c.class{att.push(json!({"pattern":a,"evidence":e.json()}));}}}
            if att.is_empty(){continue}
            results.push(WholeMatch{root,cue,attachment_evidence:att,event_evidence:support.json(),shape:s.clone(),bindings:p.bindings,participants:p.participants});if results.len()>MAX_MATCHES{results.truncate(MAX_MATCHES);return Ok((results,true))}
        }
    }
    Ok((results,false))
}

fn graph_span(v:&Value,gts:&[Span])->Option<Span>{
    if let Some(i)=v["Var"].as_u64().and_then(|n|usize::try_from(n).ok()){return gts.get(i).cloned()}
    let name=v["Name"].as_str()?;if name=="?"||name=="__EXTERNAL_GAP__"{return None}let matches:Vec<_>=gts.iter().filter(|s|s.surface==name).collect();if matches.len()!=1{return None}Some(matches[0].clone())
}
fn graph_tokens(sentence:&str,g:&Value)->Option<Vec<Span>>{
    if g["status"]!="candidate"||g["input"].as_str()!=Some(sentence)||g["provenance"]["asserted_world_fact"]!=false{return None}
    let mut out=Vec::new();let mut end=0;
    for (i,t) in g["token_spans"].as_array()?.iter().enumerate(){if t["index"].as_u64()!=Some(i as u64){return None}let s=Span::decode(sentence,t)?;if s.start_byte<end||!sentence.get(end..s.start_byte)?.chars().all(char::is_whitespace){return None}end=s.end_byte;out.push(s);}
    if !sentence.get(end..)?.chars().all(char::is_whitespace){return None}Some(out)
}
/// Semantic roles MUST come from a candidate graph of the original complete
/// input; graph and observed negative clause syntax must agree on every event
/// and role span. Even an affirmative candidate around a cue cannot license
/// negation; retain only a role skeleton, not an asserted proposition.
fn role_skeleton(sentence:&str,g:&Value,ts:&[Token],complete:&[WholeMatch])->Option<Value>{
    let gts=graph_tokens(sentence,g)?;let root=graph_span(&g["root"],&gts)?;
    let mut predicate:Option<String>=None;let mut roles=BTreeMap::<String,Value>::new();let mut role_targets=BTreeSet::<Span>::new();let mut nouns=BTreeMap::<Span,(String,bool)>::new();
    for a in g["meaning_graph"].as_array()?{
        let suf=a["suffix"].as_str()?;let args=a["args"].as_array()?;let p=a["p"].as_str()?;
        match suf {
            ". agent"|". theme"|". recipient"=>{
                if args.len()!=2||graph_span(&args[0],&gts)?!=root{return None}let t=graph_span(&args[1],&gts)?;if t==root||predicate.as_ref().is_some_and(|x|x!=p){return None}predicate=Some(p.into());
                if roles.insert(suf[2..].into(),json!({"semantic_role_source":"raw_phase33_chart_candidate","head_span":t,"argument":args[1]})).is_some(){return None}role_targets.insert(t);
            }
            "" if args.len()==1=>{let n=graph_span(&args[0],&gts)?;if n==root||nouns.insert(n,(p.into(),a["def"].as_bool()?)).is_some(){return None}},
            _=>return None, // no complements or nested event flattening
        }
    }
    let predicate=predicate?;
    if nouns.keys().any(|n|!role_targets.contains(n)){return None}
    let compatible:Vec<_>=complete.iter().enumerate().filter(|(_,m)|ts[m.root].span==root&&ts[m.root].readings.iter().any(|r|r.lemma==predicate&&r.class==m.shape.head)&&m.participants.iter().map(|p|ts[p.head].span.clone()).collect::<BTreeSet<_>>()==role_targets).map(|(i,_)|i).collect();
    if compatible.is_empty(){return None}
    // Multiple compatible nominal segmentations remain explicit candidates.
    for role in roles.values_mut(){let h=Span::decode(sentence,&role["head_span"])?;let mut phrases=BTreeSet::new();for i in &compatible{for p in &complete[*i].participants{if ts[p.head].span==h{phrases.insert((ts[p.phrase_start].span.start_byte,ts[p.phrase_end-1].span.end_byte));}}}role["participant_span_candidates"]=json!(phrases.iter().map(|(a,b)|json!({"start_byte":a,"end_byte":b,"surface":sentence[*a..*b]})).collect::<Vec<_>>());if let Some((noun,def))=nouns.get(&h){role["noun_lemma"]=json!(noun);role["definite_reference_unresolved"]=json!(def);}}
    Some(json!({"predicate":predicate,"predicate_span":root,"roles":roles,"compatible_negative_shape_indices":compatible,"chart_provenance":g["provenance"],"scope_confirmed":false,"asserted_world_fact":false,"affirmative_projection_not_adopted":true,"note":"Role skeleton of the unchanged input only; not a positive or negative claim."}))
}
fn abstain(sentence:&str,reason:&str)->Value{json!({"status":"abstain","reason":reason,"input":sentence,"logical_polarity":"unresolved","scope_exhaustive":false,"claim_recorded":false,"asserted_world_fact":false})}
/// Public pure entry for independently verified prior records supplied by Store.
/// No claim is ever emitted. Existing A7c typed reasoner requires an additional
/// evidenced semantic scope proposal before recording a negative claim.
pub(super) fn compile_negation(sentence:&str,lattice:&Value,patterns:&[Value],decoder:&Value,chart:&Value)->Res<Value>{
    if sentence.is_empty()||sentence.len()>8192{return Ok(abstain(sentence,"input_size"))}
    if patterns.is_empty()||lattice["status"]!="lexical_proposals"{return Ok(abstain(sentence,"registered_ewt_priors_required"))}
    let (ts,cues,wrappers)=match lexical(sentence,lattice){Ok(v)=>v,Err(e)=>{let mut r=abstain(sentence,"unsupported_lexical_lattice");r["detail"]=json!(e.to_string());return Ok(r)}};
    if cues.is_empty(){let mut r=abstain(sentence,if wrappers.iter().any(|w|w["negative_component_observed"]==true){"negative_wrapper_cue_offsets_unresolved"}else{"no_reusable_negative_morphology_observed"});r["wrapper_diagnostics"]=json!(wrappers);r["note"]=json!("No learned negative cue is not evidence of affirmative truth.");return Ok(r)}
    let index=SyntaxIndex::build(patterns)?;
    let (complete,complete_shape_search_abstained)=match complete_shapes(&index,&ts,&cues){Ok((v,exhausted))=>(v,exhausted.then(||"negative shape search budget exhausted; retained complete candidates are non-exhaustive".to_owned())),Err(e)=>(Vec::new(),Some(e.to_string()))};
    let mut attachment_groups=BTreeMap::<(Span,Span,String,Class),BTreeMap<Attachment,Value>>::new();
    for c in &cues{for host in &ts{for (a,e) in attachment_matches(&index,c,host,None){attachment_groups.entry((c.span.clone(),host.span.clone(),a.host.relation.clone(),a.host.class.clone())).or_default().insert(a.clone(),e.json());}}}
    let attachment_candidates_truncated=attachment_groups.len()>MAX_MATCHES;
    let attachments:Vec<_>=attachment_groups.into_iter().take(MAX_MATCHES).map(|((cue,host,relation,host_class),patterns)|json!({"cue":cue,"candidate_host":host,"learned_dependency_relation":relation,"host_class":host_class,"evidence":patterns.into_iter().map(|(p,e)|json!({"pattern":p,"support":e})).collect::<Vec<_>>(),"attachment_hypothesis_only":true,"scope_resolved":false})).collect();
    let complete_output:Vec<_>=complete.iter().map(|m|json!({"host":ts[m.root].span,"cue":ts[m.cue].span,"shape":m.shape,"attachment_evidence":m.attachment_evidence,"event_shape_evidence":m.event_evidence,"bindings":m.bindings.iter().map(|b|json!({"span":ts[b.token].span,"dependency_relation":b.relation,"class":b.class})).collect::<Vec<_>>(),"syntax_participants":m.participants.iter().map(|p|json!({"head_span":ts[p.head].span,"phrase_span":{"start_byte":ts[p.phrase_start].span.start_byte,"end_byte":ts[p.phrase_end-1].span.end_byte,"surface":sentence[ts[p.phrase_start].span.start_byte..ts[p.phrase_end-1].span.end_byte]},"dependency_relation":p.relation,"nominal_evidence":p.nominal_evidence,"semantic_role":Value::Null})).collect::<Vec<_>>(),"scope_resolved":false})).collect();
    let skeleton=role_skeleton(sentence,decoder,&ts,&complete).or_else(||role_skeleton(sentence,chart,&ts,&complete));
    let distinct_cues:BTreeSet<_>=cues.iter().map(|c|c.span.clone()).collect();
    let status=if !complete.is_empty(){"conditional_local_negative_attachment"}else if !attachments.is_empty(){"conditional_negative_attachment_candidates"}else{"negative_morphology_only"};
    let scope_alternatives=if complete.is_empty(){vec!["current_claim_content","embedded_content","attitude_occurrence","participant_or_quantifier_scope","other_or_unknown"]}else{vec!["local_event_content_if_independently_established","participant_or_quantifier_scope","other_or_unknown"]};
    Ok(json!({"status":status,"input":sentence,"cues":cues,"distinct_cue_count":distinct_cues.len(),"wrapper_diagnostics":wrappers,"attachment_candidates":attachments,"attachment_candidates_truncated":attachment_candidates_truncated,"complete_shape_search_abstained":complete_shape_search_abstained,"complete_local_syntax_candidates":complete_output,"semantic_role_skeleton":skeleton,"raw_decoder_status":decoder["status"],"raw_decoder_reason":decoder["reason"],"raw_chart_status":chart["status"],"scope_alternatives":scope_alternatives,"scope_exhaustive":false,"logical_polarity":"unresolved","negative_claim_recorded":false,"claim_recorded":false,"asserted_world_fact":false,"formal_constraints":["Negative cue morphology and dependency attachment do not determine logical scope.","Any negative claim requires independently supported unique semantic scope over the identical typed event, preserving attribution/modality and participant identity.","Do not distribute negation across existential participants, report content, or other clauses.","No missing claim or unsupported parser output is negation."],"semantic_scope_rule_acquired":false,"note":"Train-only EWT lexical and syntax evidence; semantic role skeleton, if any, from untouched raw chart candidate. No affirmative projection, negation, or external truth is asserted."}))
}
impl Store {
    pub fn a7c_negation(&self,sentence:&str)->Res<Value>{
        let lattice=self.ewt_lexicon_lookup(sentence)?;let patterns=self.syntax_patterns()?;
        // Both existing parsers are invoked on the exact original sentence.
        // NEVER remove a negative cue or strip an auxiliary for a surrogate
        // affirmative parse. Current A7b may abstain on negative syntax.
        let decoded=self.a7b_decode(sentence)?;let chart=self.chart_parse(sentence)?;
        compile_negation(sentence,&lattice,&patterns,&decoded,&chart)
    }
}

/// Authored development exposure ledger; no held-out sources accessed.
pub const AUTHORED_NEGATION_EXAMPLES:&[&str]=&[
    "Mara did not help a robot.",
    "A boy did not help a dog.",
    "A boy said a dog did not help a cat.",
    "A boy helped a dog.",
    "A boy didn't help a dog.",
    "A boy did not not help a dog.",
];
#[cfg(test)]
mod tests{
    use super::*;
    fn support()->Value{json!({"occurrences":2,"document_ids":["doc1","doc2"],"sentence_ids":["sentence1","sentence2"]})}
    fn reading(form:&str,lemma:&str,upos:&str,feats:Value)->Value{json!({"form":form,"reading":{"lemma":lemma,"upos":upos,"feats":feats},"support":support()})}
    fn cl(upos:&str,morph:Value)->Value{json!({"upos":upos,"morph":morph})}
    fn slot(side:&str,relation:&str,class:Value)->Value{json!({"side":side,"relation":relation,"class":class})}
    fn row(family:&str,head:Value,children:Vec<Value>,attach:Value,surface:Value,lemma:Value)->Value{json!({"pattern":{"family":family,"head":head,"children":children,"attachment":attach,"surface":surface,"lemma":lemma},"support":support()})}
    fn priors()->Vec<Value>{let noun=cl("NOUN",json!({}));let verb=cl("VERB",json!({"VerbForm":"Inf"}));let neg=cl("PART",json!({"Polarity":"Neg"}));vec![
        row("nominal_shape",noun.clone(),vec![slot("before","det",cl("DET",json!({})))],Value::Null,Value::Null,Value::Null),
        row("negative_attachment_candidate",neg.clone(),vec![],slot("before","advmod",verb.clone()),json!("not"),json!("not")),
        row("negative_attachment_candidate",neg.clone(),vec![],slot("before","advmod",verb.clone()),json!("n't"),json!("not")),
        row("argument_shape",verb,vec![slot("before","nsubj",noun.clone()),slot("before","aux",cl("AUX",json!({"VerbForm":"Fin"}))),slot("before","advmod",neg),slot("after","obj",noun)],Value::Null,Value::Null,Value::Null)
    ]}
    fn lattice(sentence:&str,words:&[&str])->Value{
        let mut off=0;let mut spans=Vec::new();let mut entries=Vec::new();
        for w in words{let start=off+sentence[off..].find(w).unwrap();off=start+w.len();let span=json!({"start_byte":start,"end_byte":off,"surface":w});let low=w.to_lowercase();let r=match low.as_str(){"a"=>vec![reading(w,"a","DET",json!({}))],"boy"|"dog"|"cat"=>vec![reading(w,&low,"NOUN",json!({}))],"did"=>vec![reading(w,"do","AUX",json!({"VerbForm":"Fin"}))],"not"=>vec![reading(w,"not","PART",json!({"Polarity":"Neg"}))],"help"=>vec![reading(w,"help","VERB",json!({"VerbForm":"Inf"}))],"said"=>vec![reading(w,"say","VERB",json!({"VerbForm":"Fin"}))],"helped"=>vec![reading(w,"help","VERB",json!({"VerbForm":"Fin"}))],_=>vec![]};let mut ent=span.clone();ent["exact_readings"]=json!(r);ent["case_variant_readings"]=json!([]);ent["observed_wrapper_paths"]=if low=="didn't"{json!([{"form":"didn't","components":[{"form":"did","reading":{"lemma":"do","upos":"AUX","feats":{"VerbForm":"Fin"}}},{"form":"n't","reading":{"lemma":"not","upos":"PART","feats":{"Polarity":"Neg"}}}],"support":support()}])}else{json!([])};spans.push(span);entries.push(ent);}
        json!({"status":"lexical_proposals","source_key":LEX_SOURCE,"world_commitment":false,"text":sentence,"orthographic_spans":spans,"span_lattice":entries})
    }
    fn absent()->Value{json!({"status":"abstain","reason":"no_complete_evidenced_event_shape"})}
    fn chart(sentence:&str,l:&Value)->Value{let mut ts=l["orthographic_spans"].clone();for(i,t) in ts.as_array_mut().unwrap().iter_mut().enumerate(){t["index"]=json!(i)}json!({"status":"candidate","input":sentence,"token_spans":ts,"root":{"Var":4},"meaning_graph":[{"def":false,"p":"boy","suffix":"","args":[{"Var":1}]},{"def":false,"p":"dog","suffix":"","args":[{"Var":6}]},{"def":false,"p":"help","suffix":". agent","args":[{"Var":4},{"Var":1}]},{"def":false,"p":"help","suffix":". theme","args":[{"Var":4},{"Var":6}]}],"provenance":{"asserted_world_fact":false,"source":"authored schema probe"}})}
    #[test]fn complete_observed_negative_shape_still_does_not_assert_scope(){
        let s=AUTHORED_NEGATION_EXAMPLES[1];let l=lattice(s,&["A","boy","did","not","help","a","dog","."]);let out=compile_negation(s,&l,&priors(),&absent(),&absent()).unwrap();assert_eq!(out["status"],"conditional_local_negative_attachment");assert_eq!(out["scope_exhaustive"],false);assert_eq!(out["asserted_world_fact"],false);assert_eq!(out["semantic_role_skeleton"],Value::Null);assert_eq!(out["cues"][0]["span"]["surface"],"not");assert_eq!(out["complete_local_syntax_candidates"][0]["host"]["surface"],"help");assert_eq!(out["complete_local_syntax_candidates"][0]["syntax_participants"][0]["phrase_span"]["surface"],"A boy");
        let graph=chart(s,&l);let out=compile_negation(s,&l,&priors(),&graph,&absent()).unwrap();assert_eq!(out["semantic_role_skeleton"]["roles"]["agent"]["head_span"]["surface"],"boy");assert_eq!(out["semantic_role_skeleton"]["affirmative_projection_not_adopted"],true);assert_eq!(out["logical_polarity"],"unresolved");
        let mut graph=graph;graph["input"]=json!(AUTHORED_NEGATION_EXAMPLES[3]);let out=compile_negation(s,&l,&priors(),&graph,&absent()).unwrap();assert!(out["semantic_role_skeleton"].is_null());
    }
    #[test]fn reported_or_multi_cue_input_retains_only_attachment_hypotheses(){
        let s=AUTHORED_NEGATION_EXAMPLES[2];let l=lattice(s,&["A","boy","said","a","dog","did","not","help","a","cat","."]);let out=compile_negation(s,&l,&priors(),&absent(),&absent()).unwrap();assert_eq!(out["status"],"conditional_negative_attachment_candidates");assert_eq!(out["complete_local_syntax_candidates"].as_array().unwrap().len(),0);assert!(out["scope_alternatives"].as_array().unwrap().contains(&json!("embedded_content")));assert_eq!(out["claim_recorded"],false);
        let s=AUTHORED_NEGATION_EXAMPLES[5];let l=lattice(s,&["A","boy","did","not","not","help","a","dog","."]);let out=compile_negation(s,&l,&priors(),&absent(),&absent()).unwrap();assert_eq!(out["distinct_cue_count"],2);assert_eq!(out["complete_local_syntax_candidates"].as_array().unwrap().len(),0);assert_eq!(out["logical_polarity"],"unresolved");
    }
    #[test]fn wrapper_preserves_exact_component_offsets_but_not_selected_path(){
        let s=AUTHORED_NEGATION_EXAMPLES[4];let l=lattice(s,&["A","boy","didn't","help","a","dog","."]);let out=compile_negation(s,&l,&priors(),&absent(),&absent()).unwrap();let cue=&out["cues"][0]["span"];assert_eq!(&s[cue["start_byte"].as_u64().unwrap() as usize..cue["end_byte"].as_u64().unwrap() as usize],"n't");assert_eq!(out["wrapper_diagnostics"][0]["selected"],false);assert_eq!(out["complete_local_syntax_candidates"].as_array().unwrap().len(),0);
    }
    #[test]fn missing_or_single_document_cue_evidence_does_not_imply_affirmative(){
        let s=AUTHORED_NEGATION_EXAMPLES[3];let out=compile_negation(s,&lattice(s,&["A","boy","helped","a","dog","."]),&priors(),&absent(),&absent()).unwrap();assert_eq!(out["status"],"abstain");assert_eq!(out["logical_polarity"],"unresolved");
        let s=AUTHORED_NEGATION_EXAMPLES[1];let mut l=lattice(s,&["A","boy","did","not","help","a","dog","."]);l["span_lattice"][3]["exact_readings"][0]["support"]["document_ids"]=json!(["doc1"]);assert_eq!(compile_negation(s,&l,&priors(),&absent(),&absent()).unwrap()["status"],"abstain");
    }
    #[test]fn verified_prior_smoke_opt_in(){
        let Some(path)=std::env::var_os("IDEA_A7C_NEGATION_SMOKE_DB")else{return};let store=Store::open(std::path::Path::new(&path)).unwrap();
        for text in [AUTHORED_NEGATION_EXAMPLES[0],AUTHORED_NEGATION_EXAMPLES[1],AUTHORED_NEGATION_EXAMPLES[2],AUTHORED_NEGATION_EXAMPLES[4]]{let r=store.a7c_negation(text).unwrap();assert_eq!(r["asserted_world_fact"],false);assert_eq!(r["scope_exhaustive"],false);assert!(r["cues"].as_array().is_some_and(|v|!v.is_empty())||r["reason"]=="negative_wrapper_cue_offsets_unresolved");eprintln!("A7c raw cue smoke: {} -> {}; cues {}; complete {}",text,r["status"],r["distinct_cue_count"],r["complete_local_syntax_candidates"].as_array().map(Vec::len).unwrap_or(0));}
    }
}
