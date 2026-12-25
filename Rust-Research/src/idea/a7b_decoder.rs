//! A7b bounded event decoder. EWT lexical and syntax evidence license raw
//! constructions; Phase33 learned frame arcs alone supply semantic roles.
//! A capitalized unseen nominal is a local mention hypothesis, never identity.
use super::{Res,Store};
use serde::Serialize;
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const MAX_TOKENS:usize=24;
const MAX_MATCHES:usize=256;
const SYNTAX_SOURCE:&str="source:ewt-syntax-a7";
const LEX_SOURCE:&str="source:ewt-lexicon-a7b";
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
pub(super) struct Class{pub(super) upos:String,pub(super) verb_form:Option<String>}
impl Class{
    fn from(v:&Value)->Option<Self>{Some(Self{upos:v["upos"].as_str()?.into(),verb_form:v["morph"]["VerbForm"].as_str().map(str::to_owned)})}
    pub(super) fn nominal(&self)->bool{matches!(self.upos.as_str(),"NOUN"|"PROPN"|"PRON")}
}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
pub(super) struct Slot{pub(super) side:String,pub(super) relation:String,pub(super) class:Class}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize)]
pub(super) struct Shape{pub(super) head:Class,pub(super) children:Vec<Slot>}
#[derive(Clone,Debug,Default)]
pub(super) struct Support{pub(super) ordinals:BTreeSet<usize>,pub(super) documents:BTreeSet<String>,pub(super) sentences:BTreeSet<String>,pub(super) occurrences:u64}
impl Support{
    fn add(&mut self,ordinal:usize,row:&Value)->Res<()>{
        self.ordinals.insert(ordinal);
        self.occurrences+=row["support"]["occurrences"].as_u64().ok_or("missing syntax occurrences")?;
        for (k,set) in [("document_ids",&mut self.documents),("sentence_ids",&mut self.sentences)]{
            for id in row["support"][k].as_array().ok_or("missing syntax support")?{
                set.insert(id.as_str().ok_or("invalid syntax support ID")?.into());
            }
        }
        Ok(())
    }
    pub(super) fn value(&self)->Value{json!({"source":SYNTAX_SOURCE,"pattern_ordinals":self.ordinals,
        "documents":self.documents.len(),"sentences":self.sentences.len(),"occurrences":self.occurrences,
        "projection":"UPOS + VerbForm + ordered dependency relation/side; all other source morphology retained in source records, not inferred here"})}
}
pub(super) fn base(r:&str)->&str{r.split(':').next().unwrap_or(r)}
pub(super) fn event_argument(r:&str)->bool{matches!(base(r),"nsubj"|"obj"|"iobj"|"obl")}
/// The projected shape is induced from observed patterns, never a hand-coded
/// mapping of syntactic position to semantic roles. Unsupported scope and
/// clausal/subordinate slots are excluded from this bounded event slice.
pub(super) struct A7bSyntaxIndex{
    events:Vec<(Shape,Support)>,
    pub(super) generic_events:Vec<(Shape,Support)>,
    nominals:BTreeMap<String,Vec<(Shape,Support)>>,
}
impl A7bSyntaxIndex{
    pub(super) fn from_patterns(patterns:&[Value])->Res<Self>{
        let mut events=BTreeMap::<Shape,Support>::new();
        let mut generic_events=BTreeMap::<Shape,Support>::new();
        let mut nominal=BTreeMap::<Shape,Support>::new();
        for (ordinal,r) in patterns.iter().enumerate(){
            let p=&r["pattern"];
            let family=p["family"].as_str().ok_or("syntax pattern family")?;
            if !matches!(family,"argument_shape"|"nominal_shape"){continue}
            let head=Class::from(&p["head"]).ok_or("syntax head class")?;
            let children=p["children"].as_array().ok_or("syntax children")?.iter().map(|x|Some(Slot{
                side:x["side"].as_str()?.into(),relation:x["relation"].as_str()?.into(),class:Class::from(&x["class"])?})).collect::<Option<Vec<_>>>().ok_or("syntax child class")?;
            if children.iter().any(|s|!matches!(s.side.as_str(),"before"|"after")){return Err("invalid syntax slot side".into())}
            if children.windows(2).any(|p|p[0].side=="after"&&p[1].side=="before"){return Err("unordered syntax projection".into())}
            let shape=Shape{head,children};
            if family=="argument_shape" {
                // A finite positive, local event slice: participant slots,
                // auxiliaries and no other scope-bearing modifiers.
                if shape.head.upos!="VERB"||shape.children.is_empty()||shape.children.len()>5||
                    !shape.children.iter().any(|s|event_argument(&s.relation))||
                    shape.children.iter().any(|s|!(event_argument(&s.relation)&&s.class.nominal()||base(&s.relation)=="aux"&&s.class.upos=="AUX")){
                    continue;
                }
                // Independent A7f projection: preserve each source relation,
                // side and verb/auxiliary form, but generalize observed nominal
                // UPOS to one nominal class. A7b exact events remain unchanged.
                let mut generic=shape.clone();
                for slot in &mut generic.children{if slot.class.nominal(){slot.class.upos="NOMINAL".into();slot.class.verb_form=None;}}
                generic_events.entry(generic).or_default().add(ordinal,r)?;
                events.entry(shape).or_default().add(ordinal,r)?;
            }else{
                // Local nominal phrases from actual learned nominal shapes.
                // No relative/complement, possessive, coordination or scope
                // interpretation is guessed here. Phase33 handles only its
                // supported constituent cases.
                if !shape.head.nominal()||shape.children.len()>2||
                    shape.children.iter().any(|s|!matches!(base(&s.relation),"det"|"case"|"amod"|"compound"|"flat")){continue}
                nominal.entry(shape).or_default().add(ordinal,r)?;
            }
        }
        let events:Vec<_>=events.into_iter().filter(|(_,e)|e.documents.len()>=2).collect();
        let mut nominals=BTreeMap::<String,Vec<(Shape,Support)>>::new();
        for (s,e) in nominal.into_iter().filter(|(_,e)|e.documents.len()>=2){nominals.entry(s.head.upos.clone()).or_default().push((s,e));}
        if events.is_empty()||nominals.is_empty(){return Err("no multi-document syntax projections".into())}
        let generic_events=generic_events.into_iter().filter(|(_,e)|e.documents.len()>=2).collect();
        Ok(Self{events,nominals,generic_events})
    }
}
#[derive(Clone,Debug)]
pub(super) struct Token{pub(super) index:usize,pub(super) surface:String,pub(super) start:usize,pub(super) end:usize,pub(super) lex:Vec<Lex>}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Lex{pub(super) upos:String,pub(super) lemma:String,pub(super) verb_form:Option<String>,pub(super) unseen_name:bool,pub(super) source:String,pub(super) reading:Value,pub(super) evidence:Value}
fn unsigned(v:&Value)->Option<usize>{v.as_u64()?.try_into().ok()}
pub(super) fn lexical_tokens(sentence:&str,lattice:&Value)->Res<Vec<Token>>{
    if lattice["text"].as_str()!=Some(sentence){return Err("EWT lexical lattice input mismatch".into())}
    let tokens=super::chart::token_spans(sentence);
    let spans=lattice["span_lattice"].as_array().ok_or("missing EWT span lattice")?;
    tokens.as_array().ok_or("chart token spans")?.iter().map(|t|{
        let index=unsigned(&t["index"]).ok_or("token index")?;
        let start=unsigned(&t["start_byte"]).ok_or("token start")?;
        let end=unsigned(&t["end_byte"]).ok_or("token end")?;
        let surface=t["surface"].as_str().ok_or("token surface")?.to_owned();
        if sentence.get(start..end)!=Some(&surface){return Err("invalid token byte spans".into())}
        let mut lex=vec![];
        let mut wrappers=false;
        for l in spans.iter().filter(|v|unsigned(&v["start_byte"])==Some(start)&&unsigned(&v["end_byte"])==Some(end)){
            wrappers|=l["observed_wrapper_paths"].as_array().is_some_and(|x|!x.is_empty());
            for k in ["exact_readings","case_variant_readings"]{
                for e in l[k].as_array().ok_or("missing EWT lexical readings")?{
                    let r=&e["reading"];
                    let upos=r["upos"].as_str().ok_or("EWT lexical UPOS")?;
                    let lemma=r["lemma"].as_str().ok_or("EWT lexical lemma")?;
                    lex.push(Lex{upos:upos.into(),lemma:lemma.into(),verb_form:r["feats"]["VerbForm"].as_str().map(str::to_owned),
                        unseen_name:false,source:LEX_SOURCE.into(),reading:r.clone(),
                        evidence:json!({"form":e["form"],"match":k,"occurrences":e["support"]["occurrences"],
                            "documents":e["support"]["document_ids"].as_array().map(Vec::len),
                            "sentences":e["support"]["sentence_ids"].as_array().map(Vec::len),
                            "source_document_ids":e["support"]["document_ids"].as_array().map(|v|v.iter().take(3).collect::<Vec<_>>())})});
                }
            }
        }
        // Only propose an unseen proper-name category for a complete unknown
        // alphabetic capitalized surface. It cannot become a grammatical
        // mention until a multi-document nominal+argument shape consumes it.
        if lex.is_empty()&&!wrappers&&surface.chars().next().is_some_and(char::is_uppercase)&&
            surface.chars().all(|c|c.is_alphabetic()||matches!(c,'-'|'\''|'’')){
            lex.push(Lex{upos:"PROPN".into(),lemma:surface.clone(),verb_form:None,unseen_name:true,
                source:"orthographic hypothesis; must be licensed by learned syntax".into(),reading:Value::Null,
                evidence:json!({"identity_resolved":false,"lexically_observed":false})});
        }
        Ok(Token{index,surface,start,end,lex})
    }).collect()
}
pub(super) fn options(t:&Token,c:&Class,allow_unseen:bool)->Vec<Lex>{
    t.lex.iter().filter(|l|l.upos==c.upos&&(allow_unseen||!l.unseen_name)&&
        c.verb_form.as_ref().is_none_or(|v|l.verb_form.as_ref()==Some(v))).cloned().collect()
}
#[derive(Clone,Debug,Serialize)]
pub(super) struct Binding{pub(super) token:usize,pub(super) class:Class,pub(super) relation:String,pub(super) lexical_options:Vec<Lex>,pub(super) nominal_head:bool}
#[derive(Clone,Debug,Serialize)]
pub(super) struct NominalMatch{pub(super) head:usize,pub(super) end:usize,pub(super) bindings:Vec<Binding>,pub(super) shape:Shape,pub(super) evidence:Value}
pub(super) fn nominal_matches(index:&A7bSyntaxIndex,ts:&[Token],start:usize,class:&Class,rel:&str)->Vec<NominalMatch>{
    let Some(shapes)=index.nominals.get(&class.upos)else{return vec![]};
    let mut out=vec![];
    for (shape,e) in shapes{
        let need=shape.children.len()+1;
        if start+need>ts.len(){continue}
        let before=shape.children.iter().filter(|s|s.side=="before").count();
        let h=start+before;
        let head_options=options(&ts[h],&shape.head,true);
        if head_options.is_empty(){continue}
        let mut bindings=vec![Binding{token:ts[h].index,class:shape.head.clone(),relation:rel.into(),lexical_options:head_options,nominal_head:true}];
        let mut ok=true;
        for (j,s) in shape.children.iter().enumerate(){
            let k=start+j+usize::from(j>=before);
            // Unknown capitalization only licenses the head of an explicit
            // nominal argument, never a modifier or function token.
            let choices=options(&ts[k],&s.class,false);
            if choices.is_empty(){ok=false;break}
            bindings.push(Binding{token:ts[k].index,class:s.class.clone(),relation:s.relation.clone(),lexical_options:choices,nominal_head:false});
        }
        if ok{bindings.sort_by_key(|x|x.token);out.push(NominalMatch{head:ts[h].index,end:start+need,bindings,shape:shape.clone(),evidence:e.value()});}
    }
    out
}
#[derive(Clone,Debug,Serialize)]
struct SyntaxMatch{root:usize,shape:Shape,evidence:Value,bindings:Vec<Binding>,nominals:Vec<NominalMatch>}
#[derive(Clone,Default)]
struct Partial{at:usize,root:Option<usize>,bindings:Vec<Binding>,nominals:Vec<NominalMatch>}
#[derive(Clone,Debug)]
struct AnchorPlan{root:usize,participants:BTreeMap<usize,String>,nominal_defs:BTreeMap<usize,(bool,String)>}
fn anchor_plan(g:&Value,ts:&[Token])->Option<AnchorPlan>{
    if g["status"]!="candidate"{return None}
    let root=unsigned(&g["root"]["Var"])?;
    let mut participants=BTreeMap::new();
    let mut nominal_defs=BTreeMap::new();
    for a in g["meaning_graph"].as_array()?{
        if matches!(a["suffix"].as_str(),Some(". agent"|". theme"|". recipient")){
            let args=a["args"].as_array()?;
            if args.len()!=2||unsigned(&args[0]["Var"])!=Some(root){return None}
            let (index,cat)=if let Some(i)=unsigned(&args[1]["Var"]){(i,"NOUN")}else{
                let name=args[1]["Name"].as_str()?;
                let positions:Vec<_>=ts.iter().filter(|t|t.surface==name).map(|t|t.index).collect();
                if positions.len()!=1{return None}(positions[0],"PROPN")
            };
            participants.insert(index,cat.into());
        }else if a["suffix"]==""{
            let args=a["args"].as_array()?;if args.len()!=1{return None}
            nominal_defs.insert(unsigned(&args[0]["Var"])?,(a["def"].as_bool()?,a["p"].as_str()?.into()));
        }else{return None;}
    }
    if participants.is_empty(){return None}
    Some(AnchorPlan{root,participants,nominal_defs})
}
fn syntax_matches(index:&A7bSyntaxIndex,ts:&[Token],anchors:Option<&AnchorPlan>)->Res<Vec<SyntaxMatch>>{
    let mut out=vec![];
    for (shape,evidence) in &index.events{
        if shape.children.len()+1>ts.len()||anchors.is_some_and(|a|shape.children.iter().filter(|s|s.class.nominal()).count()!=a.participants.len()){continue}
        let split=shape.children.iter().filter(|s|s.side=="before").count();
        let mut seq:Vec<Option<&Slot>>=shape.children.iter().map(Some).collect();seq.insert(split,None);
        let mut partials=vec![Partial::default()];
        for item in seq{
            let mut next=vec![];
            for mut p in partials{
                if p.at>=ts.len(){continue}
                match item{
                    None=>{
                        let t=&ts[p.at];if anchors.is_some_and(|a|a.root!=t.index){continue}let lex=options(t,&shape.head,false);if lex.is_empty(){continue}
                        p.root=Some(t.index);p.at+=1;p.bindings.push(Binding{token:t.index,class:shape.head.clone(),relation:"root".into(),lexical_options:lex,nominal_head:false});next.push(p);
                    }
                    Some(s) if s.class.nominal()=>{
                        for n in nominal_matches(index,ts,p.at,&s.class,&s.relation){
                            if let Some(a)=anchors{
                                if a.participants.get(&n.head)!=Some(&s.class.upos)||
                                    (s.side=="before"&&n.end>a.root)||(s.side=="after"&&p.at<=a.root){continue}
                                // Phase33's learned definite/indefinite NP
                                // atom provides a determiner constraint, not
                                // referent identity. Intersect with EWT actual
                                // DET/Definite lexical evidence to avoid
                                // spurious name/compound analyses of articles.
                                if let Some((def,lemma))=a.nominal_defs.get(&n.head){
                                    let head_ok=n.bindings.iter().find(|b|b.nominal_head).is_some_and(|b|
                                        b.lexical_options.iter().any(|l|&l.lemma==lemma));
                                    let wanted=if *def{"Def"}else{"Ind"};
                                    let det_ok=n.bindings.iter().any(|b|b.class.upos=="DET"&&base(&b.relation)=="det"&&
                                        b.lexical_options.iter().any(|l|l.reading["feats"]["Definite"]==wanted));
                                    if !head_ok||!det_ok{continue}
                                }
                            }
                            let mut q=p.clone();q.at=n.end;q.bindings.extend(n.bindings.clone());q.nominals.push(n);next.push(q);
                            if next.len()>MAX_MATCHES{return Err("syntax candidate budget exhausted".into())}
                        }
                    }
                    Some(s)=>{
                        let t=&ts[p.at];let lex=options(t,&s.class,false);if lex.is_empty(){continue}
                        p.at+=1;p.bindings.push(Binding{token:t.index,class:s.class.clone(),relation:s.relation.clone(),lexical_options:lex,nominal_head:false});next.push(p);
                    }
                }
            }
            partials=next;if partials.is_empty(){break}
        }
        for p in partials.into_iter().filter(|p|p.at==ts.len()){
            if let Some(root)=p.root{
                out.push(SyntaxMatch{root,shape:shape.clone(),evidence:evidence.value(),bindings:p.bindings,nominals:p.nominals});
                if out.len()>MAX_MATCHES{return Err("syntax candidate budget exhausted".into())}
            }
        }
    }
    Ok(out)
}
fn graph_compatible(g:&Value,m:&SyntaxMatch,ts:&[Token])->bool{
    if unsigned(&g["root"]["Var"])!=Some(m.root){return false}
    let Some(atoms)=g["meaning_graph"].as_array()else{return false};
    let mut targets=BTreeSet::new();
    let Some(event_binding)=m.bindings.iter().find(|b|b.token==m.root&&b.relation=="root")else{return false};
    let mut event=false;
    for a in atoms{
        if matches!(a["suffix"].as_str(),Some(". agent"|". theme"|". recipient")){
            let args=match a["args"].as_array(){Some(x) if x.len()==2=>x,_=>return false};
            if unsigned(&args[0]["Var"])!=Some(m.root)||!a["p"].as_str().is_some_and(|p|event_binding.lexical_options.iter().any(|l|l.lemma==p)){return false}
            event=true;
            let target=if let Some(i)=unsigned(&args[1]["Var"]){i}else if let Some(n)=args[1]["Name"].as_str(){
                let positions:Vec<_>=ts.iter().filter(|t|t.surface==n).map(|t|t.index).collect();
                if positions.len()!=1{return false} positions[0]
            }else{return false};
            let Some(b)=m.bindings.iter().find(|b|b.nominal_head&&b.token==target)else{return false};
            if args[1]["Name"].is_string()&&b.class.upos!="PROPN"{return false}
            if args[1]["Var"].is_number()&&b.class.upos!="NOUN"{return false}
            targets.insert(target);
        }else if a["suffix"]==""{
            let Some(args)=a["args"].as_array()else{return false};if args.len()!=1{return false}
            let Some(i)=unsigned(&args[0]["Var"])else{return false};
            if !m.bindings.iter().any(|b|b.nominal_head&&b.token==i&&b.class.upos=="NOUN"&&a["p"].as_str().is_some_and(|p|b.lexical_options.iter().any(|l|l.lemma==p))){return false}
        }else{return false} // no unsupported nonlocal semantic atoms
    }
    event&&targets==m.nominals.iter().map(|n|n.head).collect()
}
fn candidate_forms(matches:&[SyntaxMatch])->BTreeMap<usize,Vec<(String,String)>>{
    let mut forms=BTreeMap::<usize,BTreeSet<(String,String)>>::new();
    for m in matches{for b in &m.bindings{for l in &b.lexical_options{
        let cat=match b.class.upos.as_str(){"VERB"=>"V","NOUN"=>"N","PROPN" if b.nominal_head=>"P",_=>continue};
        forms.entry(b.token).or_default().insert((cat.into(),l.lemma.clone()));
    }}}
    forms.into_iter().map(|(i,f)|(i,f.into_iter().collect())).collect()
}
fn abstain(sentence:&str,reason:&str,mut evidence:Value)->Value{
    if !evidence.is_object(){evidence=json!({"detail":evidence})}
    json!({"status":"abstain","reason":reason,"input":sentence,"token_spans":super::chart::token_spans(sentence),
        "a7b_decoder":evidence,"provenance":{"source":"A7b candidate syntax decoder","asserted_world_fact":false}})
}
pub(super) fn decode_with(
    index:&A7bSyntaxIndex,sentence:&str,lattice:&Value,
    mut chart:impl FnMut(&BTreeMap<usize,Vec<(String,String)>>)->Res<Value>,
)->Res<Value>{
    let mut tokens=lexical_tokens(sentence,lattice)?;
    if tokens.last().is_some_and(|t|t.surface=="."){tokens.pop();}
    if tokens.is_empty()||tokens.len()>MAX_TOKENS{return Ok(abstain(sentence,"unsupported_token_budget",Value::Null))}
    // A strict learned chart candidate can supply exact root and nominal
    // anchor positions to reduce syntactic lattice search, without assuming
    // any correspondence between UD subject/object relations and roles.
    // Unknown names still require complete EWT patterns before being proposed.
    let strict=chart(&BTreeMap::new())?;
    let anchors=anchor_plan(&strict,&tokens);
    let syntactic=match syntax_matches(index,&tokens,anchors.as_ref()){
        Ok(x)=>x,Err(e)=>return Ok(abstain(sentence,"syntax_candidate_budget",json!(e.to_string())))
    };
    if syntactic.is_empty(){
        return Ok(abstain(sentence,"no_complete_evidenced_event_shape",json!({"lexical_options":tokens.iter().map(|t|json!({"index":t.index,"surface":t.surface,"start_byte":t.start,"end_byte":t.end,"readings":t.lex})).collect::<Vec<_>>()})))
    }
    let forms=candidate_forms(&syntactic);
    let mut result=if anchors.is_some(){strict}else{chart(&forms)?};
    let compatible:Vec<_>=syntactic.iter().enumerate().filter(|(_,m)|graph_compatible(&result,m,&tokens)).collect();
    if result["status"]!="candidate"||compatible.is_empty(){
        return Ok(abstain(sentence,"no_compatible_learned_semantic_chart",json!({"syntax_candidates":syntactic,"chart":result,"forms":forms})))
    }
    let mut hypotheses=BTreeMap::<usize,BTreeSet<String>>::new();
    for (_,m) in &compatible{for b in &m.bindings{
        if b.nominal_head&&b.class.upos=="PROPN"{hypotheses.entry(b.token).or_default().insert(b.relation.clone());}
    }}
    let names:Vec<_>=hypotheses.into_iter().filter_map(|(i,rels)|tokens.iter().find(|t|t.index==i).map(|t|json!({
        "token_index":i,"surface":t.surface,"start_byte":t.start,"end_byte":t.end,"syntactic_relations":rels,
        "unseen_orthographic_hypothesis":t.lex.iter().any(|l|l.unseen_name),"identity_resolved":false,
        "mention_only":true,"global_named_entity_fact":false
    }))).collect();
    result["a7b_decoder"]=json!({"source":SYNTAX_SOURCE,"lexical_source":LEX_SOURCE,"semantic_source":"source:phase33-chart",
        "syntax_candidates":syntactic,"compatible_syntax_candidates":compatible.len(),"compatible_syntax_candidate_indices":compatible.iter().map(|(i,_)|i).collect::<Vec<_>>(),"name_hypotheses":names,
        "proposed_chart_forms":forms,"strict_chart_anchor_preparse":anchors.is_some(),"asserted_world_fact":false,
        "note":"Complete bounded syntactic projections license category hypotheses. Actual Phase33 chart arcs, not UD subject/object labels, supply semantic roles. Equal name spelling is not identity."});
    Ok(result)
}
impl Store{
    pub fn a7b_decode(&self,sentence:&str)->Res<Value>{
        if self.a7b_syntax_cache.get().is_none(){
            let patterns=self.syntax_patterns()?;
            if patterns.is_empty(){return Ok(abstain(sentence,"ewt_syntax_not_registered",Value::Null))}
            let _=self.a7b_syntax_cache.set(A7bSyntaxIndex::from_patterns(&patterns)?);
        }
        self.syntax_cache_integrity()?;
        let index=self.a7b_syntax_cache.get().ok_or("A7b syntax cache missing")?;
        let lattice=self.ewt_lexicon_lookup(sentence)?;
        if !lattice["span_lattice"].is_array(){return Ok(abstain(sentence,"ewt_lexicon_not_registered",lattice))}
        decode_with(index,sentence,&lattice,|forms|self.chart_parse_with_forms(sentence,forms))
    }
}


#[cfg(test)]
mod tests{
    use super::*;
    fn roles(r:&Value)->BTreeMap<String,String>{
        r["meaning_graph"].as_array().expect("graph").iter().filter_map(|a|{
            Some((a["suffix"].as_str()?.into(),a["args"][1]["Name"].as_str()?.into()))
        }).collect()
    }
    fn check_span(r:&Value,text:&str){
        for t in r["token_spans"].as_array().unwrap(){
            let i=unsigned(&t["start_byte"]).unwrap();let j=unsigned(&t["end_byte"]).unwrap();
            assert_eq!(text.get(i..j),t["surface"].as_str());
        }
    }
    #[test]fn real_registered_prior_development_smoke(){
        // This is an explicitly exposed development fixture, not a held-out
        // benchmark. Only runs if caller supplies a closed disposable copy
        // of a Store with registered verified chart, syntax and lexical priors.
        let Some(p)=std::env::var_os("IDEA_A7B_DECODER_SMOKE_DB")else{
            eprintln!("registered disposable development DB not supplied; real-prior smoke not run");return
        };
        let store=Store::open(std::path::Path::new(&p)).unwrap();
        for (text,agent,theme) in [
            ("Néva helped Oril","Néva","Oril"),
            ("Oril was helped by Néva","Néva","Oril"),
            ("Télin helped Mivaro.","Télin","Mivaro"),
            ("Mivaro was helped by Télin.","Télin","Mivaro"),
            ("Oril helped Néva.","Oril","Néva"),
            ("Néva was helped by Oril.","Oril","Néva"),
        ]{
            let r=store.a7b_decode(text).unwrap();
            assert_eq!(r["status"],"candidate","{}: {}",text,r);
            assert_eq!(roles(&r).get(". agent").map(String::as_str),Some(agent));
            assert_eq!(roles(&r).get(". theme").map(String::as_str),Some(theme));
            check_span(&r,text);
            assert_eq!(r["provenance"]["asserted_world_fact"],false);
            assert!(r["a7b_decoder"]["name_hypotheses"].as_array().unwrap().iter().all(|n|n["identity_resolved"]==false&&n["global_named_entity_fact"]==false));
        }
        let common="A boy helped a dog.";
        let r=store.a7b_decode(common).unwrap();assert_eq!(r["status"],"candidate","{}: {}",common,r);
        assert!(r["meaning_graph"].as_array().unwrap().iter().any(|a|a["p"]=="boy"));
        assert!(r["meaning_graph"].as_array().unwrap().iter().any(|a|a["p"]=="dog"));
        assert_eq!(r["a7b_decoder"]["strict_chart_anchor_preparse"],true);check_span(&r,common);
        for text in ["Néva flarbed Oril.","Néva Oril.","néva helped oril.","Néva helped Néva.","Néva did not help Oril."]{
            let r=store.a7b_decode(text).unwrap();assert_eq!(r["status"],"abstain","{}: {}",text,r);check_span(&r,text);
        }
        store.close().unwrap();
    }
}
