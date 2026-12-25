//! A7h: raw syntax scope proposals + explicitly grounded operational family
//! acquisition. No raw word is assumed to denote Report/Plan/Every/Some.
//! Recursive syntax is projected from the registered EWT TRAIN prior; clause
//! operator keys require a matching complete observed PropBank role frame.
//! The existing A7e activated scope program evaluates only grounded, uniquely
//! scoped single-level proposals on a supplied closed finite world.
use super::{Book,Res,Store,rec,sha,valid_id};
use super::negation_model::{Boundary,Family,Frame,World};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};

const SYNTAX:&str="source:ewt-syntax-a7";
const LEX:&str="source:ewt-lexicon-a7b";
const ROLE:&str="source:propbank-ewt-role-a7d";
const MAX_TOKENS:usize=24;
const MAX_DEPTH:usize=3;
const MAX_PATHS:usize=24;
const MAX_STATES:usize=60_000;
const MAX_CLAUSES:usize=256;
const MAX_OUTPUT:usize=256;
const DOMAIN_ATTEST:&str="caller_attested_closed_operational_domain";
const MEASUREMENT_ATTEST:&str="caller_attested_controlled_measurement";

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct Span{start_byte:usize,end_byte:usize,surface:String}
impl Span{
    fn from(sentence:&str,v:&Value)->Option<Self>{
        let a=v["start_byte"].as_u64()?.try_into().ok()?;
        let b=v["end_byte"].as_u64()?.try_into().ok()?;
        let surface=v["surface"].as_str()?.to_owned();
        if a>=b||sentence.get(a..b)!=Some(surface.as_str()){return None}
        Some(Self{start_byte:a,end_byte:b,surface})
    }
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Class{upos:String,form:Option<String>,polarity:Option<String>,pron_type:Option<String>}
impl Class{
    fn from(v:&Value,morph:&str)->Option<Self>{
        let upos=v["upos"].as_str()?.to_owned();let m=&v[morph];
        Some(Self{pron_type:if upos=="DET"{m["PronType"].as_str().map(str::to_owned)}else{None},
            upos,form:m["VerbForm"].as_str().map(str::to_owned),polarity:m["Polarity"].as_str().map(str::to_owned)})
    }
    fn nominal(&self)->bool{matches!(self.upos.as_str(),"NOUN"|"PROPN"|"PRON")}
    fn neg(&self)->bool{self.polarity.as_deref()==Some("Neg")}
    fn quant(&self)->bool{self.upos=="DET"&&self.pron_type.as_deref().is_some_and(|x|x.split(',').any(|p|matches!(p,"Tot"|"Ind"|"Neg")))}
    fn compatible(&self,other:&Self)->bool{
        self.upos==other.upos&&self.form==other.form&&self.polarity==other.polarity&&self.pron_type==other.pron_type
    }
    fn nominal_projection()->Self{Self{upos:"NOMINAL".into(),form:None,polarity:None,pron_type:None}}
}
#[derive(Clone,Debug,Serialize)]
struct Reading{class:Class,lemma:String,evidence:Value,hypothesis_only:bool,correction_marked:bool}
#[derive(Clone,Debug,Serialize)]
struct Token{span:Span,readings:Vec<Reading>,wrapper:Option<Span>}
fn compact_support(v:&Value)->Res<Value>{
    let s=&v["support"];
    let d=s["document_ids"].as_array().ok_or("lexical evidence document IDs")?;
    let t=s["sentence_ids"].as_array().ok_or("lexical evidence sentence IDs")?;
    let count=s["occurrences"].as_u64().ok_or("lexical occurrences")?;
    if d.is_empty()||d.len()>t.len()||t.len() as u64>count{return Err("invalid lexical support".into())}
    Ok(json!({"source":LEX,"occurrences":count,"documents":d.len(),"sentences":t.len(),
        "example_document_ids":d.iter().take(3).collect::<Vec<_>>()}))
}
fn reading(v:&Value,ev:Value)->Option<Reading>{
    Some(Reading{class:Class::from(v,"feats")?,lemma:v["lemma"].as_str()?.to_owned(),evidence:ev,hypothesis_only:false,correction_marked:v["feats"]["Typo"]=="Yes"||v["feats"]["Abbr"]=="Yes"})
}
fn lexical_paths(sentence:&str,lattice:&Value)->Res<(Vec<Vec<Token>>,Vec<Value>)>{
    if lattice["text"].as_str()!=Some(sentence)||lattice["source_key"]!=LEX||lattice["world_commitment"]!=false{return Err("unverified lexical lattice".into())}
    let spans=lattice["orthographic_spans"].as_array().ok_or("orthographic spans")?;
    if spans.is_empty()||spans.len()>MAX_TOKENS{return Err("orthographic token budget".into())}
    let entries=lattice["span_lattice"].as_array().ok_or("lexical lattice entries")?;
    let mut paths=vec![vec![]];let mut diagnostics=vec![];let mut prev=0;
    for o in spans{
        let span=Span::from(sentence,o).ok_or("invalid orthographic bytes")?;
        if span.start_byte<prev||!sentence.get(prev..span.start_byte).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("orthographic path omits source".into())}
        prev=span.end_byte;
        let found:Vec<_>=entries.iter().filter(|v|Span::from(sentence,v).as_ref()==Some(&span)).collect();
        if found.len()!=1{return Err("missing or duplicate lexical span".into())}
        let entry=found[0];let mut direct=vec![];
        for k in ["exact_readings","case_variant_readings"]{
            for e in entry[k].as_array().ok_or("lexical readings")?{
                let mut ev=compact_support(e)?;ev["match"]=json!(k);ev["observed_form"]=e["form"].clone();
                if let Some(r)=reading(&e["reading"],ev){direct.push(r)}
            }
        }
        let wrappers=entry["observed_wrapper_paths"].as_array().ok_or("wrapper paths")?;
        let mut alternatives=vec![];
        // Unknown capitalized nominal is only a local syntactic proposal.
        if direct.is_empty()&&wrappers.is_empty()&&span.surface.chars().next().is_some_and(char::is_uppercase)&&
            span.surface.chars().all(|c|c.is_alphabetic()||matches!(c,'-'|'\''|'’')){
            direct.push(Reading{class:Class{upos:"PROPN".into(),form:None,polarity:None,pron_type:None},
                lemma:span.surface.clone(),hypothesis_only:true,correction_marked:false,evidence:json!({"source":"capitalization hypothesis; no lexical/name identity claim"})});
        }
        if !direct.is_empty()||wrappers.is_empty(){alternatives.push(vec![Token{span:span.clone(),readings:direct,wrapper:None}]);}
        for w in wrappers{
            let ev=compact_support(w)?;let mut at=span.start_byte;let mut parts=vec![];let mut exact=true;
            let cs=w["components"].as_array().ok_or("wrapper components")?;
            for c in cs{
                let f=c["form"].as_str().ok_or("wrapper component form")?;
                let end=at+f.len();let Some(surface)=sentence.get(at..end)else{exact=false;break};
                if end>span.end_byte||surface.to_lowercase()!=f.to_lowercase(){exact=false;break}
                let mut ev=ev.clone();ev["match"]=json!("observed_wrapper_component");ev["wrapper_form"]=w["form"].clone();
                let Some(r)=reading(&c["reading"],ev)else{exact=false;break};
                parts.push(Token{span:Span{start_byte:at,end_byte:end,surface:surface.into()},readings:vec![r],wrapper:Some(span.clone())});at=end;
            }
            if exact&&at==span.end_byte&&parts.len()>=2{
                diagnostics.push(json!({"wrapper":span,"component_spans":parts.iter().map(|t|&t.span).collect::<Vec<_>>(),"source":LEX,"exact_byte_segmentation":true,"selected":false}));
                alternatives.push(parts);
            }else{
                // A negative component without exact source offsets cannot
                // be removed or guessed. It blocks complete raw grounding.
                diagnostics.push(json!({"wrapper":span,"exact_byte_segmentation":false,
                    "negative_component_observed":cs.iter().any(|c|c["reading"]["feats"]["Polarity"]=="Neg"),"selected":false}));
            }
        }
        if alternatives.is_empty(){alternatives.push(vec![Token{span:span.clone(),readings:vec![],wrapper:None}]);}
        let mut next=vec![];
        for p in paths{for a in &alternatives{
            let mut q=p.clone();q.extend(a.clone());next.push(q);
            if next.len()>MAX_PATHS{return Err("lexical path budget exhausted".into())}
        }}
        paths=next;
    }
    if !sentence.get(prev..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("orthographic path omits suffix".into())}
    for path in &mut paths{if path.last().is_some_and(|t|t.span.surface=="."){path.pop();}}
    Ok((paths,diagnostics))
}

#[derive(Clone,Debug,Default)]
struct Support{ordinals:BTreeSet<usize>,documents:BTreeSet<String>,sentences:BTreeSet<String>,occurrences:u64}
impl Support{
    fn add(&mut self,ordinal:usize,row:&Value)->Res<()>{
        self.ordinals.insert(ordinal);
        self.occurrences=self.occurrences.checked_add(row["support"]["occurrences"].as_u64().ok_or("syntax count")?).ok_or("syntax count overflow")?;
        for (k,set) in [("document_ids",&mut self.documents),("sentence_ids",&mut self.sentences)]{
            for x in row["support"][k].as_array().ok_or("syntax support ids")?{set.insert(x.as_str().ok_or("syntax support id")?.into());}
        }
        Ok(())
    }
    fn usable(&self)->bool{self.documents.len()>=2}
    fn proof(&self)->Value{json!({"source":SYNTAX,"pattern_ordinals":self.ordinals,"documents":self.documents.len(),
        "sentences":self.sentences.len(),"occurrences":self.occurrences,"example_document_ids":self.documents.iter().take(3).collect::<Vec<_>>()})}
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Slot{side:String,relation:String,class:Class}
impl Slot{
    fn from(v:&Value)->Option<Self>{let side=v["side"].as_str()?;if !matches!(side,"before"|"after"){return None}
        Some(Self{side:side.into(),relation:v["relation"].as_str()?.into(),class:Class::from(&v["class"],"morph")?})}
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Shape{head:Class,children:Vec<Slot>}
fn base(r:&str)->&str{r.split(':').next().unwrap_or(r)}
fn arg(r:&str)->bool{matches!(base(r),"nsubj"|"obj"|"iobj"|"obl")}
fn comp(r:&str)->bool{matches!(r,"ccomp"|"xcomp")}
fn shape(v:&Value)->Option<Shape>{
    let head=Class::from(&v["head"],"morph")?;
    let children=v["children"].as_array()?.iter().map(Slot::from).collect::<Option<Vec<_>>>()?;
    if children.windows(2).any(|p|p[0].side=="after"&&p[1].side=="before"){return None}
    Some(Shape{head,children})
}
fn event_shape(mut s:Shape)->Option<Shape>{
    if s.head.upos!="VERB"||s.head.neg()||s.children.len()>6||s.children.iter().filter(|x|comp(&x.relation)).count()>1{return None}
    for child in &mut s.children{
        if arg(&child.relation)&&child.class.nominal(){child.class=Class::nominal_projection();}
        else if comp(&child.relation)&&child.class.upos=="VERB"&&!child.class.neg(){}
        else if base(&child.relation)=="aux"&&child.class.upos=="AUX"&&!child.class.neg(){}
        else if child.relation=="mark"&&matches!(child.class.upos.as_str(),"PART"|"SCONJ")&&!child.class.neg(){}
        else if child.relation=="advmod"&&child.class.neg(){}
        else{return None}
    }
    Some(s)
}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Link{parent:Class,side:String,relation:String,child:Class}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct EmbedKey{parent:Class,side:String,relation:String,shape:Shape}
#[derive(Clone,Debug,Serialize,PartialEq,Eq,PartialOrd,Ord)]
struct Attach{surface:String,lemma:String,cue:Class,host:Slot}
#[derive(Clone)]
struct Pattern{shape:Shape,proof:Value}
pub(super) struct GrammarIndex{
    root:Vec<Pattern>,embedded:BTreeMap<Link,Vec<Pattern>>,nominals:Vec<Pattern>,
    negative:Vec<(Attach,Value)>,
}
impl GrammarIndex{
    pub(super) fn build(rows:&[Value])->Res<Self>{
        let mut roots=BTreeMap::<Shape,Support>::new();let mut embeddings=BTreeMap::<EmbedKey,Support>::new();
        let mut nominal=BTreeMap::<Shape,Support>::new();let mut negative=BTreeMap::<Attach,Support>::new();
        for (i,r) in rows.iter().enumerate(){let v=&r["pattern"];match v["family"].as_str(){
            Some("argument_shape")=>{
                if let Some(s)=shape(v).and_then(event_shape){
                    // An overt subordinate marker is not a licensed root assertion.
                    if !s.children.iter().any(|c|c.relation=="mark"){roots.entry(s).or_default().add(i,r)?;}
                }
            }
            Some("complement_or_subordinate_shape")=>{
                let Some(s)=shape(v).and_then(event_shape)else{continue};let Some(a)=Slot::from(&v["attachment"])else{continue};
                if a.class.upos=="VERB"&&comp(&a.relation){
                    embeddings.entry(EmbedKey{parent:a.class,side:a.side,relation:a.relation,shape:s}).or_default().add(i,r)?;
                }
            }
            Some("nominal_shape")=>{
                let Some(s)=shape(v)else{continue};
                if s.head.nominal()&&s.children.len()<=2&&s.children.iter().all(|c|matches!(base(&c.relation),"det"|"case"|"amod"|"compound"|"flat")){
                    nominal.entry(s).or_default().add(i,r)?;
                }
            }
            Some("negative_attachment_candidate")=>{
                let Some(cue)=Class::from(&v["head"],"morph")else{continue};let Some(host)=Slot::from(&v["attachment"])else{continue};
                let (Some(surface),Some(lemma))=(v["surface"].as_str(),v["lemma"].as_str())else{continue};
                if cue.neg(){negative.entry(Attach{surface:surface.into(),lemma:lemma.into(),cue,host}).or_default().add(i,r)?;}
            }
            _=>{}
        }}
        let mut embedded=BTreeMap::<Link,Vec<Pattern>>::new();
        for (k,e) in embeddings.into_iter().filter(|(_,e)|e.usable()){
            let link=Link{parent:k.parent,side:k.side,relation:k.relation,child:k.shape.head.clone()};
            embedded.entry(link).or_default().push(Pattern{shape:k.shape,proof:e.proof()});
        }
        let pats=|m:BTreeMap<Shape,Support>|m.into_iter().filter(|(_,p)|p.usable()).map(|(shape,p)|Pattern{shape,proof:p.proof()}).collect::<Vec<_>>();
        let root=pats(roots);let nominals=pats(nominal);let negative=negative.into_iter().filter(|(_,p)|p.usable()).map(|(a,p)|(a,p.proof())).collect();
        Ok(Self{root,embedded,nominals,negative})
    }
    fn inventory(&self)->Value{json!({"root_shapes":self.root.len(),"embedded_link_keys":self.embedded.len(),
        "embedded_shapes":self.embedded.values().map(Vec::len).sum::<usize>(),"nominal_shapes":self.nominals.len(),
        "negative_attachment_shapes":self.negative.len(),"minimum_source_documents":2,
        "projection":"ordered source relation+side+UPOS+VerbForm+Polarity+DET PronType, nominal argument UPOS projected; complement source parent links retained"})}
}

#[derive(Clone,Debug,Serialize)]
struct Binding{token:usize,relation:String,class:Class,options:Vec<Reading>}
#[derive(Clone,Debug,Serialize)]
struct Cue{token:usize,host:usize,lemma:String,kind:String,evidence:Value}
#[derive(Clone,Debug,Serialize)]
struct Nominal{start:usize,end:usize,head:usize,relation:String,side:String,shape:Shape,proof:Value,bindings:Vec<Binding>,cues:Vec<Cue>}
#[derive(Clone,Debug,Serialize)]
struct Child{relation:String,side:String,clause:Box<Clause>}
#[derive(Clone,Debug,Serialize)]
struct Clause{start:usize,end:usize,root:usize,shape:Shape,proof:Value,bindings:Vec<Binding>,
    nominals:Vec<Nominal>,children:Vec<Child>,local_cues:Vec<Cue>}
#[derive(Clone,Default)]
struct Partial{at:usize,root:Option<usize>,bindings:Vec<Binding>,nominals:Vec<Nominal>,children:Vec<Child>}
fn ordered(s:&Shape)->Vec<Option<&Slot>>{let n=s.children.iter().filter(|x|x.side=="before").count();let mut v:Vec<_>=s.children.iter().map(Some).collect();v.insert(n,None);v}
fn reading_options(t:&Token,c:&Class,hyp:bool)->Vec<Reading>{
    t.readings.iter().filter(|r|!r.correction_marked&&c.compatible(&r.class)&&(hyp||!r.hypothesis_only)).cloned().collect()
}
fn cue_evidence(idx:&GrammarIndex,ts:&[Token],b:&Binding,host:usize,host_class:&Class,kind:&str)->Vec<Cue>{
    let side=if b.token<host{"before"}else{"after"};let mut result=vec![];
    for l in &b.options{
        if !l.class.neg(){continue}
        let matches:Vec<_>=idx.negative.iter().filter(|(a,_)|a.surface==ts[b.token].span.surface.to_lowercase()&&
            a.lemma==l.lemma&&a.cue==l.class&&a.host.class==*host_class&&a.host.side==side&&a.host.relation==b.relation)
            .map(|(a,p)|json!({"pattern":a,"support":p})).collect();
        if !matches.is_empty(){result.push(Cue{token:b.token,host,lemma:l.lemma.clone(),kind:kind.into(),evidence:json!(matches)})}
    }
    // Multiple lexical observations of same lemma and same structural cue
    // are evidence, not multiple negations; dedup exactly by canonical value.
    let mut uniq=BTreeMap::new();for c in result{uniq.insert((c.token,c.host,c.lemma.clone(),c.kind.clone()),c);}
    uniq.into_values().collect()
}
struct Parser<'a>{g:&'a GrammarIndex,ts:&'a[Token],states:usize,memo:BTreeMap<(usize,usize,Option<Link>),Vec<Clause>>}
impl<'a> Parser<'a>{
    fn step(&mut self,n:usize)->Res<()>{self.states+=n;if self.states>MAX_STATES{return Err("recursive syntax budget exhausted".into())}Ok(())}
    fn nominals(&mut self,start:usize,parent:&Slot)->Res<Vec<Nominal>>{
        let mut out=vec![];
        // At most a two-child nominal learned locally; whole clause parser
        // requires complete source-token coverage. No free token omission.
        for pattern in &self.g.nominals{
            let s=&pattern.shape;let len=s.children.len()+1;if start+len>self.ts.len(){continue}
            let mut bindings=vec![];let mut head=None;let mut ok=true;
            for (j,slot) in ordered(s).into_iter().enumerate(){
                let k=start+j;let (class,rel,hyp)=match slot{None=>{head=Some(k);(&s.head,parent.relation.as_str(),true)},Some(c)=>(&c.class,c.relation.as_str(),false)};
                let opts=reading_options(&self.ts[k],class,hyp);if opts.is_empty(){ok=false;break}
                bindings.push(Binding{token:k,relation:rel.into(),class:class.clone(),options:opts});
            }
            if !ok{continue}
            let Some(head)=head else{continue};
            let mut cues=vec![];
            for b in bindings.iter().filter(|b|b.class.neg()){
                let ev=cue_evidence(self.g,self.ts,b,head,&s.head,"nominal_negative_attachment");
                if ev.is_empty(){ok=false;break}cues.extend(ev);
            }
            if !ok{continue}
            out.push(Nominal{start,end:start+len,head,relation:parent.relation.clone(),side:parent.side.clone(),shape:s.clone(),proof:pattern.proof.clone(),bindings,cues});
            if out.len()>MAX_CLAUSES{return Err("nominal ambiguity budget exhausted".into())}
        }
        self.step(out.len())?;Ok(out)
    }
    fn clauses(&mut self,start:usize,depth:usize,link:Option<Link>)->Res<Vec<Clause>>{
        if start>=self.ts.len()||depth>MAX_DEPTH{return Ok(vec![])}
        let key=(start,depth,link.clone());
        if let Some(c)=self.memo.get(&key){return Ok(c.clone())}
        // Clone compact proofs only; avoid mutable recursion borrowing index.
        let patterns=if let Some(l)=&link{self.g.embedded.get(l).cloned().unwrap_or_default()}else{self.g.root.clone()};
        let mut out=vec![];
        for pattern in patterns{
            let s=&pattern.shape;if start+s.children.len()+1>self.ts.len(){continue}
            let mut parts=vec![Partial{at:start,..Default::default()}];
            for slot in ordered(s){
                let mut next=vec![];
                for mut p in parts{
                    if p.at>=self.ts.len(){continue}
                    match slot{
                        None=>{let opts=reading_options(&self.ts[p.at],&s.head,false);if opts.is_empty(){continue}
                            p.root=Some(p.at);p.bindings.push(Binding{token:p.at,relation:"root".into(),class:s.head.clone(),options:opts});p.at+=1;next.push(p);}
                        Some(c) if c.class.upos=="NOMINAL"=>{
                            for n in self.nominals(p.at,c)?{let mut q=p.clone();q.at=n.end;q.nominals.push(n);next.push(q);}
                        }
                        Some(c) if comp(&c.relation)=>{
                            let l=Link{parent:s.head.clone(),side:c.side.clone(),relation:c.relation.clone(),child:c.class.clone()};
                            for child in self.clauses(p.at,depth+1,Some(l))?{
                                let mut q=p.clone();q.at=child.end;q.children.push(Child{relation:c.relation.clone(),side:c.side.clone(),clause:Box::new(child)});next.push(q);
                            }
                        }
                        Some(c)=>{let opts=reading_options(&self.ts[p.at],&c.class,false);if opts.is_empty(){continue}
                            p.bindings.push(Binding{token:p.at,relation:c.relation.clone(),class:c.class.clone(),options:opts});p.at+=1;next.push(p);}
                    }
                    if next.len()>MAX_CLAUSES{return Err("clause ambiguity budget exhausted".into())}
                }
                self.step(next.len())?;parts=next;if parts.is_empty(){break}
            }
            for p in parts{
                if link.is_none()&&p.at!=self.ts.len(){continue}
                let Some(root)=p.root else{continue};let mut cues=vec![];let mut ok=true;
                for b in p.bindings.iter().filter(|b|b.class.neg()){
                    let ev=cue_evidence(self.g,self.ts,b,root,&s.head,"clausal_negative_attachment");
                    if ev.is_empty(){ok=false;break}cues.extend(ev);
                }
                if !ok{continue}
                // Source shape side for children is preserved; no implicit
                // attachment of a negator to a neighboring predicate.
                out.push(Clause{start,end:p.at,root,shape:s.clone(),proof:pattern.proof.clone(),bindings:p.bindings,nominals:p.nominals,children:p.children,local_cues:cues});
                if out.len()>MAX_CLAUSES{return Err("clause output budget exhausted".into())}
            }
        }
        self.step(out.len())?;self.memo.insert(key,out.clone());Ok(out)
    }
}

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
struct OperatorKey{
    kind:String,lemma:String,roleset:Option<String>,relation:String,voice:String,
    cue_lemma:String,cue_kind:String,cue_upos:String,
}
#[derive(Clone)]
struct LocatedCue{cue:Cue,path:Vec<usize>}
fn located_cues(c:&Clause,path:&mut Vec<usize>,out:&mut Vec<LocatedCue>){
    for cue in c.local_cues.iter().chain(c.nominals.iter().flat_map(|n|&n.cues)){
        out.push(LocatedCue{cue:cue.clone(),path:path.clone()});
    }
    for (i,ch) in c.children.iter().enumerate(){path.push(i);located_cues(&ch.clause,path,out);path.pop();}
}
fn depth(c:&Clause)->usize{c.children.iter().map(|x|1+depth(&x.clause)).max().unwrap_or(0)}
fn voice(c:&Clause)->String{
    if c.shape.children.iter().any(|a|matches!(a.relation.as_str(),"aux:pass"|"nsubj:pass"|"obl:agent")){"passive_syntax".into()}else{"nonpassive_syntax".into()}
}
fn root_readings(c:&Clause)->&[Reading]{c.bindings.iter().find(|b|b.token==c.root&&b.relation=="root").map_or(&[],|b|b.options.as_slice())}
fn phrase_span(ts:&[Token],start:usize,end:usize,s:&str)->Option<Span>{
    let a=ts.get(start)?.span.start_byte;let b=ts.get(end.checked_sub(1)?)?.span.end_byte;
    Some(Span{start_byte:a,end_byte:b,surface:s.get(a..b)?.into()})
}
struct LocalSlot<'a>{side:&'a str,relation:&'a str,upos:&'a str,case_options:Vec<Vec<String>>,head:usize}
fn local_slots(c:&Clause)->Vec<LocalSlot<'_>>{
    let mut out=vec![];
    for n in &c.nominals{
        let mut cases:Vec<_>=n.bindings.iter().filter(|x|base(&x.relation)=="case").collect();cases.sort_by_key(|x|x.token);
        out.push(LocalSlot{side:&n.side,relation:&n.relation,upos:&n.shape.head.upos,
            case_options:cases.into_iter().map(|b|b.options.iter().map(|o|o.lemma.clone()).collect()).collect(),head:n.head});
    }
    for ch in &c.children{out.push(LocalSlot{side:&ch.side,relation:&ch.relation,upos:&ch.clause.shape.head.upos,case_options:vec![],head:ch.clause.root})}
    out.sort_by_key(|x|x.head);out
}
fn nominal_upos(s:&str)->bool{matches!(s,"NOUN"|"PROPN"|"PRON")}
fn exact_role_frames(c:&Clause,lemma:&str,rows:&[Value])->Res<BTreeMap<String,Value>>{
    // Match actual complete ordered syntactic role frame, including a
    // complement, case markers, and observed voice. Role labels are not
    // converted to A7e families or universal Agent/Theme.
    let actual=local_slots(c);let voice=voice(c);
    let mut found=BTreeMap::<String,(BTreeSet<String>,Vec<Value>)>::new();
    for row in rows.iter().filter(|r|r["family"]=="frames"){
        let f=&row["record"];if f["lemma"]!=lemma||f["voice"]!=voice{continue}
        let slots=f["slots"].as_array().ok_or("role source slots")?;
        if slots.len()!=actual.len()||!slots.iter().any(|x|x["relation"].as_str().is_some_and(comp)){continue}
        let mut ok=true;
        for (x,a) in slots.iter().zip(&actual){
            let upos=x["upos"].as_str().ok_or("role UPOS")?;
            if x["side"]!=a.side||x["relation"]!=a.relation||!(upos==a.upos||nominal_upos(upos)&&nominal_upos(a.upos)){ok=false;break}
            let case=x["case_lemmas"].as_array().ok_or("role case lemmas")?;
            if case.len()!=a.case_options.len()||case.iter().zip(&a.case_options).any(|(v,opts)|!v.as_str().is_some_and(|s|opts.iter().any(|x|x==s))){ok=false;break}
        }
        if !ok{continue}
        let rs=f["roleset"].as_str().ok_or("roleset id")?;
        let support=&row["support"];let docs=support["documents"].as_array().ok_or("role document IDs")?;
        let (ds,proofs)=found.entry(rs.into()).or_default();
        for d in docs{ds.insert(d.as_str().ok_or("role document id")?.into());}
        proofs.push(json!({"source":ROLE,"ordinal":row["ordinal"],"observed_frame":f,
            "support_documents":docs.len(),"support_digest":sha(support)?,
            "example_document_ids":docs.iter().take(3).collect::<Vec<_>>(),
            "compatibility":"exact lemma, observed voice, ordered side/relation/case; nominal UPOS projection permitted"}));
    }
    Ok(found.into_iter().map(|(r,(d,p))|(r,json!({"support_documents":d.len(),"complete_frame_evidence":p,"source":ROLE}))).collect())
}
fn cue_upos(c:&LocatedCue,ts:&[Token])->Option<String>{
    ts.get(c.cue.token)?.readings.iter().find(|r|r.class.neg()&&r.lemma==c.cue.lemma).map(|r|r.class.upos.clone())
}
fn family_domain(kind:&str)->Vec<Family>{
    // These are the supplied finite operational families, not lexical
    // translations. Any real operator outside this caller-attested closed
    // domain remains unsupported by the finite learner.
    match kind{"clause_operator"=>vec![Family::Report,Family::Plan],"quantifier_operator"=>vec![Family::Every,Family::Some],_=>vec![]}
}
fn operator_proposals(
    clause:&Clause,path:&mut Vec<usize>,cue:&LocatedCue,ts:&[Token],sentence:&str,rows:&[Value],
    entire_depth:usize,cue_count:usize,tree_index:usize,out:&mut Vec<Value>
)->Res<()>{
    if !cue.path.starts_with(path){return Ok(())}
    // Matrix/embedded are syntactic boundary candidates before operational
    // grounding, not learned truth conditions. Nested model cannot execute.
    for (i,ch) in clause.children.iter().enumerate(){
        let mut child_path=path.clone();child_path.push(i);
        let boundary=if cue.cue.kind!="clausal_negative_attachment"{Boundary::Unknown}
            else if cue.path==*path{Boundary::Matrix}
            else if cue.path.starts_with(&child_path){Boundary::Embedded}else{Boundary::Unknown};
        if boundary==Boundary::Unknown&&cue.path!=*path&&!cue.path.starts_with(&child_path){continue}
        let mut lemmas=BTreeSet::new();
        for r in root_readings(clause){if !r.hypothesis_only{lemmas.insert(r.lemma.clone());}}
        for lemma in lemmas{
            let frames=exact_role_frames(clause,&lemma,rows)?;
            // A structural relation without an observed complete role frame
            // remains visible but cannot license operational family learning.
            let alternatives:Vec<(Option<String>,Value)>=if frames.is_empty(){vec![(None,Value::Null)]}
                else{frames.into_iter().map(|(r,v)|(Some(r),v)).collect()};
            for (roleset,ev) in alternatives{
                let key=OperatorKey{kind:"clause_operator".into(),lemma:lemma.clone(),roleset,
                    relation:ch.relation.clone(),voice:voice(clause),cue_lemma:cue.cue.lemma.clone(),cue_kind:cue.cue.kind.clone(),
                    cue_upos:cue_upos(cue,ts).unwrap_or_default()};
                let groundable=entire_depth==1&&path.is_empty()&&cue_count==1&&boundary!=Boundary::Unknown&&
                    ev["support_documents"].as_u64().is_some_and(|x|x>=2);
                out.push(json!({"tree_index":tree_index,"operator_key":key,"boundary":boundary,
                    "structural_scope_path":cue.path,"operator_clause_path":path,"operator_span":ts[clause.root].span,
                    "embedded_span":phrase_span(ts,ch.clause.start,ch.clause.end,sentence),"cue_span":ts[cue.cue.token].span,
                    "cue_host_span":ts[cue.cue.host].span,"cue_wrapper_span":ts[cue.cue.token].wrapper,
                    "role_relation_evidence":ev,"family_hypotheses_if_closed_domain_attested":family_domain("clause_operator"),
                    "family_grounded":false,"groundable_structure":groundable,
                    "nested_formula_not_supported":entire_depth>1,"asserted_world_fact":false,
                    "reason":if entire_depth>1{"nested_scope_requires_richer_formula"}else if cue_count!=1{"multiple_cue_hypotheses"}else if boundary==Boundary::Unknown{"negation_not_attached_to_clause_predicate"}else if groundable{"observed_complete_structure_needs_operational_family_feedback"}else{"missing_multi_document_complete_roleset_relation"}}));
            }
        }
        path.push(i);operator_proposals(&ch.clause,path,cue,ts,sentence,rows,entire_depth,cue_count,tree_index,out)?;path.pop();
    }
    // A quantified nominal supplies structural evidence of an operator,
    // but attachment alone cannot settle inverse quantifier scope. Both
    // matrix/embedded readings remain explicit, neither is executed.
    for n in &clause.nominals{for b in n.bindings.iter().filter(|b|b.relation=="det"){for r in b.options.iter().filter(|r|r.class.quant()){
        for boundary in [Boundary::Matrix,Boundary::Embedded]{
            let key=OperatorKey{kind:"quantifier_operator".into(),lemma:r.lemma.clone(),roleset:None,relation:"det".into(),
                voice:voice(clause),cue_lemma:cue.cue.lemma.clone(),cue_kind:cue.cue.kind.clone(),cue_upos:cue_upos(cue,ts).unwrap_or_default()};
            out.push(json!({"tree_index":tree_index,"operator_key":key,"boundary":boundary,
                "operator_span":ts[b.token].span,"nominal_span":phrase_span(ts,n.start,n.end,sentence),
                "cue_span":ts[cue.cue.token].span,"cue_host_span":ts[cue.cue.host].span,"structural_scope_path":cue.path,
                "nominal_evidence":n.proof,"lexical_operator_evidence":r.evidence,
                "family_hypotheses_if_closed_domain_attested":family_domain("quantifier_operator"),
                "groundable_structure":false,"family_grounded":false,"asserted_world_fact":false,
                "reason":"quantifier_scope_ambiguous_without_semantic_grounding"}));
        }
    }}}
    Ok(())
}
fn tree_value(c:&Clause,ts:&[Token],s:&str)->Value{
    json!({"root_span":ts[c.root].span,"clause_span":phrase_span(ts,c.start,c.end,s),
        "shape":c.shape,"syntax_evidence":c.proof,
        "bindings":c.bindings.iter().map(|b|json!({"span":ts[b.token].span,"wrapper":ts[b.token].wrapper,
            "relation":b.relation,"class":b.class,"lexical_options":b.options})).collect::<Vec<_>>(),
        "nominals":c.nominals.iter().map(|n|json!({"head_span":ts[n.head].span,"phrase_span":phrase_span(ts,n.start,n.end,s),
            "relation":n.relation,"shape":n.shape,"syntax_evidence":n.proof,"identity_resolved":false,
            "bindings":n.bindings.iter().map(|b|json!({"span":ts[b.token].span,"relation":b.relation,"lexical_options":b.options})).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "negative_attachments":c.local_cues.iter().map(|x|json!({"cue_span":ts[x.token].span,"host_span":ts[x.host].span,
            "cue_lemma":x.lemma,"evidence":x.evidence})).collect::<Vec<_>>(),
        "children":c.children.iter().map(|x|json!({"relation":x.relation,"side":x.side,"clause":tree_value(&x.clause,ts,s)})).collect::<Vec<_>>()})
}
fn lexical_diagnostics(paths:&[Vec<Token>])->Vec<Value>{
    let mut v=BTreeMap::<String,Value>::new();
    for ts in paths{for t in ts{for r in &t.readings{
        // "never" is included only as a requested diagnostic surface, not
        // assigned a negative operator. The EWT prior may lack Polarity=Neg.
        if r.class.neg()||r.class.quant()||r.lemma=="never"||r.correction_marked{
            let x=json!({"span":t.span,"wrapper":t.wrapper,"reading":r,
                "acquired_negative_morphology":r.class.neg(),"source_correction_not_adopted":r.correction_marked,
                "requested_temporal_surface_not_automatically_negation":r.lemma=="never"&&!r.class.neg()});
            if let Ok(k)=serde_json::to_string(&x){v.insert(k,x);}
        }
    }}}
    v.into_values().collect()
}
fn proposals_envelope(sentence:&str,status:&str,reason:&str,trees:Vec<Value>,scopes:Vec<Value>,diag:Value)->Value{
    json!({"status":status,"reason":reason,"input":sentence,"complete_clause_candidates":trees,"scope_candidates":scopes,
        "diagnostics":diag,"logical_polarity":"unresolved","family_grounded":false,"claim_recorded":false,
        "asserted_world_fact":false,"world_commitment":false,
        "provenance":{"lexical_source":LEX,"syntax_source":SYNTAX,"role_source":ROLE,
            "syntax_basis":"actual EWT training projected ordered clause/nominal/attachment records, minimum two source documents",
            "semantic_scope_basis":"none until separately attested operational feedback and active A7e model",
            "no_category_to_semantic_role_heuristic":true}})
}
fn local_quantifier_phrases(index:&GrammarIndex,paths:&[Vec<Token>],sentence:&str)->Res<Value>{
    // Local observed nominal structure only. Useful diagnostics when the
    // complete recursive clause search is refused or locally ambiguous.
    let mut groups=BTreeMap::<String,Value>::new();let mut exhausted=false;
    'paths:for ts in paths{for start in 0..ts.len(){for p in &index.nominals{
        if !p.shape.children.iter().any(|s|s.relation=="det"&&s.class.quant()){continue}
        let len=p.shape.children.len()+1;if start+len>ts.len(){continue}
        let mut bindings=vec![];let mut head=None;let mut ok=true;
        for (i,s) in ordered(&p.shape).into_iter().enumerate(){
            let k=start+i;let(class,relation,hyp)=match s{Some(x)=>(&x.class,x.relation.as_str(),false),
                None=>{head=Some(k);(&p.shape.head,"nominal_head",true)}};
            let opts=reading_options(&ts[k],class,hyp);if opts.is_empty(){ok=false;break}
            bindings.push(Binding{token:k,relation:relation.into(),class:class.clone(),options:opts});
        }
        if !ok{continue}
        let Some(head)=head else{continue};
        for b in bindings.iter().filter(|b|b.relation=="det"&&b.class.quant()){
            let cue=if b.class.neg(){cue_evidence(index,ts,b,head,&p.shape.head,"nominal_negative_attachment")}else{vec![]};
            let v=json!({"operator_span":ts[b.token].span,"nominal_head_span":ts[head].span,
                "phrase_span":phrase_span(ts,start,start+len,sentence),"lexical_operator_readings":b.options,
                "nominal_shape":p.shape,"nominal_evidence":p.proof,"nominal_negative_attachment_evidence":cue,
                "boundary_alternatives_if_later_operator_grounded":[Boundary::Matrix,Boundary::Embedded],
                "family_hypotheses_if_closed_domain_attested":family_domain("quantifier_operator"),
                "complete_clause_scope_confirmed":false,"family_grounded":false,"asserted_world_fact":false});
            groups.insert(sha(&v)?,v);
            if groups.len()>MAX_OUTPUT{exhausted=true;break 'paths}
        }
    }}}
    Ok(json!({"phrases":if exhausted{vec![]}else{groups.into_values().collect::<Vec<_>>()},
        "diagnostic_budget_exhausted":exhausted,
        "note":"Local nominal evidence only; no quantifier scope execution or whole-clause interpretation is licensed."}))
}
fn add_group(groups:&mut BTreeMap<String,Value>,mut candidate:Value)->Res<()>{
    // Same operator, exact spans, path/boundary and grounding status are
    // one scope alternative. Preserve original tree indices and each
    // distinct source evidence alternative, rather than counting a tree
    // duplication as semantic ambiguity or silently dropping proof data.
    let obj=candidate.as_object_mut().ok_or("scope candidate object")?;
    let tree=obj.remove("tree_index").ok_or("scope tree index")?;
    let mut evidence=serde_json::Map::new();
    for k in ["role_relation_evidence","nominal_evidence","lexical_operator_evidence"]{
        if let Some(v)=obj.remove(k){evidence.insert(k.into(),v);}
    }
    let evidence=Value::Object(evidence);
    let digest=sha(&candidate)?;
    let entry=groups.entry(digest).or_insert_with(||{
        let mut c=candidate.clone();
        c["tree_index"]=tree.clone();
        c["tree_indices"]=json!([]);
        c["source_evidence_alternatives"]=json!([]);
        if let Some(e)=evidence.as_object(){for(k,v)in e{c[k]=v.clone();}}
        c
    });
    let ts=entry["tree_indices"].as_array_mut().ok_or("scope tree indices")?;
    if !ts.contains(&tree){ts.push(tree);}
    let ev=entry["source_evidence_alternatives"].as_array_mut().ok_or("source evidence alternatives")?;
    if !ev.contains(&evidence){ev.push(evidence);}
    if ev.len()>MAX_OUTPUT{return Err("scope evidence budget".into())}
    Ok(())
}
fn propose_with(index:&GrammarIndex,sentence:&str,lattice:&Value,rows:&[Value])->Res<Value>{
    let (paths,wrapper_diag)=match lexical_paths(sentence,lattice){Ok(v)=>v,Err(e)=>return Ok(proposals_envelope(sentence,"abstain","unsupported_lexical_lattice",vec![],vec![],json!(e.to_string())))};
    if paths.iter().any(|p|p.len()>MAX_TOKENS){return Ok(proposals_envelope(sentence,"abstain","token_budget",vec![],vec![],json!({"wrapper_diagnostics":wrapper_diag}))) }
    let lexical_diag=lexical_diagnostics(&paths);
    let local_quantifiers=local_quantifier_phrases(index,&paths,sentence)?;
    let diag=||json!({"grammar_inventory":index.inventory(),"lexical_cues_and_quantifier_candidates":lexical_diag,
        "wrapper_diagnostics":wrapper_diag,"tokenization_paths":paths.len(),"partial_quantifier_phrases":local_quantifiers});
    if wrapper_diag.iter().any(|w|w["exact_byte_segmentation"]==false&&w["negative_component_observed"]==true){
        return Ok(proposals_envelope(sentence,"abstain","negative_wrapper_offsets_unresolved",vec![],vec![],diag()))
    }
    let mut trees=vec![];let mut grouped_scopes=BTreeMap::new();let mut seen=BTreeSet::new();
    let mut path_unresolved=false;
    for ts in &paths{
        if ts.is_empty(){path_unresolved=true;continue}
        let mut parser=Parser{g:index,ts,states:0,memo:BTreeMap::new()};
        let parsed=match parser.clauses(0,0,None){Ok(x)=>x,Err(e)=>return Ok(proposals_envelope(sentence,"abstain","recursive_syntax_budget",vec![],vec![],json!({"detail":e.to_string(),"inventory":diag()})))};
        if parsed.is_empty(){path_unresolved=true;}
        for c in parsed{
            let mut cues=vec![];located_cues(&c,&mut vec![],&mut cues);
            let tree=tree_value(&c,ts,sentence);let fingerprint=sha(&tree)?;
            if !seen.insert(fingerprint){continue}
            // Include positive-looking parses to avoid silently choosing a
            // negative parse in the presence of ambiguous lexical paths.
            let i=trees.len();trees.push(json!({"tree_index":i,"tree":tree,"cue_count":cues.len(),"complement_depth":depth(&c)}));
            if cues.is_empty(){path_unresolved=true;}
            let mut local=vec![];
            for cue in &cues{
                operator_proposals(&c,&mut vec![],cue,ts,sentence,rows,depth(&c),cues.len(),i,&mut local)?;
            }
            if local.is_empty(){path_unresolved=true;}
            for c in local{
                if add_group(&mut grouped_scopes,c).is_err()||grouped_scopes.len()>MAX_OUTPUT{
                    return Ok(proposals_envelope(sentence,"abstain","scope_candidate_budget",vec![],vec![],diag()))
                }
            }
            if trees.len()>MAX_OUTPUT{return Ok(proposals_envelope(sentence,"abstain","clause_candidate_budget",vec![],vec![],diag()))}
        }
    }
    let mut scopes:Vec<_>=grouped_scopes.into_values().collect();
    let mut d=diag();d["unresolved_tokenization_or_cueless_syntax_alternative"]=json!(path_unresolved);
    if scopes.is_empty(){
        let reason=if lexical_diag.iter().any(|x|x["acquired_negative_morphology"]==true){"no_complete_supported_operator_scope"}else{"no_acquired_negative_morphology_or_scope"};
        return Ok(proposals_envelope(sentence,"abstain",reason,trees,scopes,d))
    }
    if path_unresolved{for c in &mut scopes{c["groundable_structure"]=json!(false);c["path_ambiguity_unresolved"]=json!(true);}}
    let mut result=proposals_envelope(sentence,"scope_structure_candidates","operational_family_grounding_required",trees,scopes,d);
    if let Some((operator,boundary))=unique_structure(&result){
        let candidates=result["scope_candidates"].as_array().ok_or("scope candidates array")?;
        let unresolved=candidates.iter().filter(|x|x["groundable_structure"]!=true).count();
        result["scope_boundary_agreement"]=json!({"operator_key":operator,"boundary":boundary,
            "all_structural_alternatives_agree_on_operator_and_boundary":true,
            "unique_roleset_backed_operator_candidate":true,
            "unresolved_participant_attachment_alternatives":unresolved,
            "all_scope_alternatives_roleset_backed":unresolved==0,
            "complete_argument_parse_resolved":false,
            "family_grounding_required":true});
    }
    Ok(result)
}

fn lexical_verb_lemmas(lattice:&Value)->BTreeSet<String>{
    let mut out=BTreeSet::new();
    if let Some(spans)=lattice["span_lattice"].as_array(){for s in spans{
        for k in ["exact_readings","case_variant_readings"]{if let Some(readings)=s[k].as_array(){for e in readings{
            if e["reading"]["upos"]=="VERB"{if let Some(l)=e["reading"]["lemma"].as_str(){out.insert(l.into());}}
        }}}
        if let Some(wrappers)=s["observed_wrapper_paths"].as_array(){for w in wrappers{
            if let Some(cs)=w["components"].as_array(){for c in cs{if c["reading"]["upos"]=="VERB"{if let Some(l)=c["reading"]["lemma"].as_str(){out.insert(l.into());}}}}
        }}
    }}
    out
}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct RawObservation{id:String,sentence:String,world:World,truth:bool,source:String}
#[derive(Clone,Debug,Deserialize,Serialize)]
#[serde(deny_unknown_fields)]
struct AcquisitionSpec{closed_family_domain:Vec<Family>,domain_attestation:String,observations:Vec<RawObservation>}
fn unique_structure(v:&Value)->Option<(OperatorKey,Boundary)>{
    if v["status"]!="scope_structure_candidates"{return None}
    let mut grounded=BTreeSet::new();
    let mut unresolved=vec![];
    for x in v["scope_candidates"].as_array()?{
        if x["family_grounded"]!=false{return None}
        let k:OperatorKey=serde_json::from_value(x["operator_key"].clone()).ok()?;
        let b:Boundary=serde_json::from_value(x["boundary"].clone()).ok()?;
        if b==Boundary::Unknown{return None}
        if x["groundable_structure"]==true{
            if k.roleset.is_none(){return None}
            grounded.insert((k,b));
        }else{
            // A complete syntax tree may leave participant attachment
            // underdetermined even while operator lexical identity and
            // negation boundary agree. Retain the unsupported roleset
            // alternative explicitly; it can never supply an acquired key.
            // Any other ambiguity (different scope/sense, nested/quantifier,
            // ambiguous tokenization, etc.) blocks operational application.
            if k.roleset.is_some()||x["reason"]!="missing_multi_document_complete_roleset_relation"||
                x["nested_formula_not_supported"]==true||x["path_ambiguity_unresolved"]==true{return None}
            unresolved.push((k,b));
        }
    }
    if grounded.len()!=1{return None}
    let (key,boundary)=grounded.into_iter().next()?;
    let mut operator_without_roleset=key.clone();operator_without_roleset.roleset=None;
    if unresolved.iter().any(|(k,b)|k!=&operator_without_roleset||b!=&boundary){return None}
    Some((key,boundary))
}
fn binding_key(id:&str)->String{format!("a7h-raw-scope:{id}")}
fn unresolved(reason:&str,detail:Value)->Value{
    json!({"status":"abstain","reason":reason,"answer":null,"detail":detail,
        "raw_operator_family_grounded":false,"asserted_world_fact":false,"world_commitment":false})
}
impl Store{
    pub fn a7h_scope_propose(&self,sentence:&str)->Res<Value>{
        if sentence.is_empty()||sentence.len()>8192{return Ok(proposals_envelope(sentence,"abstain","input_size",vec![],vec![],Value::Null))}
        if self.a7h_scope_cache.get().is_none(){
            let patterns=self.syntax_patterns()?;
            if patterns.is_empty(){return Ok(proposals_envelope(sentence,"abstain","syntax_prior_not_registered",vec![],vec![],Value::Null))}
            let _=self.a7h_scope_cache.set(GrammarIndex::build(&patterns)?);
        }
        self.syntax_cache_integrity()?;
        let index=self.a7h_scope_cache.get().ok_or("raw scope grammar cache missing")?;
        let lattice=self.ewt_lexicon_lookup(sentence)?;
        if lattice["status"]!="lexical_proposals"{return Ok(proposals_envelope(sentence,"abstain","lexical_prior_not_registered",vec![],vec![],Value::Null))}
        let lemmas=lexical_verb_lemmas(&lattice);
        if lemmas.len()>128{return Ok(proposals_envelope(sentence,"abstain","lexical_verb_budget",vec![],vec![],Value::Null))}
        let rows=self.role_prior_records_for(&lemmas)?;
        if rows.is_empty()&&self.role_prior_summary()?["status"]=="not_registered"{
            return Ok(proposals_envelope(sentence,"abstain","role_prior_not_registered",vec![],vec![],Value::Null))
        }
        propose_with(index,sentence,&lattice,&rows)
    }
    fn active_scope_policy(&self,id:&str)->Res<Option<Value>>{
        let st=self.negation_scope_status(id)?;
        if st["status"]!="active"||st["policy"].is_null(){return Ok(None)}
        Ok(Some(json!({"policy":st["policy"],"observation_digest":st["observation_digest"],"status":"active"})))
    }
    fn acquire_replay(&self,policy_id:&str,spec:&AcquisitionSpec)->Res<Value>{
        if spec.domain_attestation!=DOMAIN_ATTEST||spec.closed_family_domain.len()<2||spec.observations.len()<2||spec.observations.len()>64{
            return Err("explicit closed operational family domain and 2..64 observations required".into())
        }
        let domain:BTreeSet<_>=spec.closed_family_domain.iter().copied().collect();
        if domain.len()!=spec.closed_family_domain.len(){return Err("duplicate family hypothesis".into())}
        let Some(policy)=self.active_scope_policy(policy_id)?else{return Ok(unresolved("scope_policy_not_active",Value::Null))};
        let policy_digest=sha(&policy)?;
        let mut survivors=domain.clone();let mut key:Option<OperatorKey>=None;
        let mut proofs=vec![];let mut boundaries=BTreeSet::new();
        let mut ids=BTreeSet::new();let mut pairs=BTreeSet::new();let mut worlds=BTreeSet::new();
        for obs in &spec.observations{
            if obs.id.is_empty()||obs.id.len()>160||!ids.insert(obs.id.clone())||obs.source!=MEASUREMENT_ATTEST||
                obs.sentence.len()>8192||obs.world.population.len()>64{return Err("invalid or duplicate caller-attested raw observation".into())}
            let world_digest=sha(&obs.world)?;
            if !pairs.insert((obs.sentence.clone(),world_digest.clone())){return Err("duplicate raw sentence/world measurement".into())}
            worlds.insert(world_digest);
            let structure=self.a7h_scope_propose(&obs.sentence)?;
            let Some((operator,boundary))=unique_structure(&structure)else{
                return Ok(unresolved("training_structure_unresolved",json!({"observation_id":obs.id,"structure":structure})))
            };
            let allowed:BTreeSet<_>=family_domain(&operator.kind).into_iter().collect();
            // The caller must attest the finite domain; syntax alone never
            // excludes other real linguistic meanings. Restrict to supplied
            // family primitives compatible with this structural class.
            if domain!=allowed{return Err("closed domain must match the supplied family alternatives for this structural operator class".into())}
            if key.as_ref().is_some_and(|k|k!=&operator){return Ok(unresolved("training_operator_key_changed",json!({"previous":key,"current":operator})))}
            key=Some(operator.clone());boundaries.insert(boundary);
            let mut predictions=vec![];
            for f in &domain{
                let frame=Frame{family:*f,boundary};
                let r=self.negation_scope_apply(policy_id,serde_json::to_value(frame)?,serde_json::to_value(&obs.world)?)?;
                if r["status"]!="conditional_typed_prediction"{return Ok(unresolved("scope_policy_not_applicable",r))}
                let answer=r["answer"].as_bool().ok_or("active typed policy returned no answer")?;
                if answer!=obs.truth{survivors.remove(f);}
                predictions.push(json!({"family":f,"frame":frame,"answer":answer,"formula":r["formula"],"consistent_with_attested_observation":answer==obs.truth}));
            }
            proofs.push(json!({"observation_id":obs.id,"source":obs.source,"sentence":obs.sentence,"observed_truth":obs.truth,
                "operator_key":operator,"boundary":boundary,"structure_digest":sha(&structure)?,
                "world_digest":sha(&obs.world)?,"predictions":predictions,"surviving_families":survivors}));
        }
        let status=if survivors.is_empty(){"contradicted_family_domain"}
            else if survivors.len()!=1{"underdetermined_family"}
            else if boundaries.len()<2||worlds.len()<2{"family_candidate_needs_cross_boundary_observations"}
            else{"learned_operational_operator_family"};
        let learned=if status=="learned_operational_operator_family"{survivors.iter().next().copied()}else{None};
        Ok(json!({"status":status,"operator_key":key,"closed_family_domain":domain,"domain_attestation":spec.domain_attestation,
            "surviving_families":survivors,"learned_family":learned,"policy_digest":policy_digest,
            "scope_policy":policy,"observed_boundaries":boundaries,"distinct_worlds":worlds.len(),"proofs":proofs,
            "raw_operator_family_grounded":learned.is_some(),"operational_domain_only":true,
            "asserted_world_fact":false,"world_commitment":false,
            "note":"Family mapping learned from explicitly closed caller-attested operational measurements and actual A7e program predictions; not unrestricted raw-English lexical truth."}))
    }
    pub fn a7h_scope_acquire(&mut self,id:&str,policy_id:&str,spec:Value)->Res<Value>{
        valid_id(id)?;valid_id(policy_id)?;
        let spec:AcquisitionSpec=serde_json::from_value(spec)?;
        let outcome=self.acquire_replay(policy_id,&spec)?;
        if outcome["status"]=="abstain"{return Ok(outcome)}
        let source_key=format!("negation-scope:{policy_id}:policy");
        let value=json!({"schema":"a7h-operational-raw-operator-binding-v1","policy_id":policy_id,
            "spec":spec,"outcome":outcome,"outcome_digest":sha(&outcome)?,"world_commitment":false});
        let record=rec("IdeaRawScopeOperatorBinding",value,&[("SCOPE_POLICY",&source_key),("LEXICAL_PRIOR",LEX),("SYNTAX_PRIOR",SYNTAX),("ROLE_PRIOR",ROLE)]);
        let n=self.append(Book::from([(binding_key(id),record)]))?;
        Ok(json!({"binding_id":id,"records_appended":n,"outcome":outcome,"world_commitment":false}))
    }
    pub fn a7h_scope_status(&self,id:&str)->Res<Value>{
        valid_id(id)?;
        let Some(r)=self.book.get(&binding_key(id))else{return Ok(unresolved("unknown_raw_scope_binding",Value::Null))};
        if r.kind!="IdeaRawScopeOperatorBinding"||r.value["schema"]!="a7h-operational-raw-operator-binding-v1"{return Err("raw scope binding schema mismatch".into())}
        Ok(r.value.clone())
    }
    pub fn a7h_scope_apply(&self,id:&str,policy_id:&str,sentence:&str,world:Value)->Res<Value>{
        valid_id(id)?;valid_id(policy_id)?;
        let binding=self.a7h_scope_status(id)?;
        if binding["status"]=="abstain"{return Ok(binding)}
        if binding["policy_id"]!=policy_id{return Ok(unresolved("raw_binding_policy_mismatch",Value::Null))}
        let outcome=&binding["outcome"];
        if outcome["status"]!="learned_operational_operator_family"{return Ok(unresolved("raw_operator_family_not_uniquely_grounded",outcome.clone()))}
        if sha(outcome)?!=binding["outcome_digest"].as_str().ok_or("raw binding digest")?{return Err("raw scope binding receipt changed".into())}
        let Some(policy)=self.active_scope_policy(policy_id)?else{return Ok(unresolved("scope_policy_not_active_or_challenged",Value::Null))};
        if sha(&policy)?!=outcome["policy_digest"].as_str().ok_or("policy digest")?{
            return Ok(unresolved("scope_policy_changed_since_raw_acquisition",Value::Null))
        }
        // Recompute actual candidate elimination and syntax proofs on the
        // immutable registered sources, not a copied label from a record.
        let spec:AcquisitionSpec=serde_json::from_value(binding["spec"].clone())?;
        let replay=self.acquire_replay(policy_id,&spec)?;
        if &replay!=outcome{return Err("raw operator acquisition replay mismatch".into())}
        let structure=self.a7h_scope_propose(sentence)?;
        let Some((operator,boundary))=unique_structure(&structure)else{return Ok(unresolved("raw_scope_structure_unresolved",structure))};
        let bound:OperatorKey=serde_json::from_value(outcome["operator_key"].clone())?;
        if operator!=bound{return Ok(unresolved("raw_operator_key_not_grounded_by_this_binding",json!({"bound":bound,"current":operator,"structure":structure})))}
        let family:Family=serde_json::from_value(outcome["learned_family"].clone())?;
        let world:World=serde_json::from_value(world)?;
        if world.population.len()>64{return Err("finite population budget".into())}
        let frame=Frame{family,boundary};
        let prediction=self.negation_scope_apply(policy_id,serde_json::to_value(frame)?,serde_json::to_value(&world)?)?;
        if prediction["status"]!="conditional_typed_prediction"{return Ok(unresolved("scope_policy_not_applicable",prediction))}
        Ok(json!({"status":"conditional_raw_scope_prediction","input":sentence,"answer":prediction["answer"],
            "frame":frame,"formula":prediction["formula"],"operator_key":operator,"scope_structure":structure,
            "raw_operator_family_grounded":true,"binding_id":id,"policy_id":policy_id,"acquisition_replay_verified":true,
            "binding_digest":sha(&binding)?,"policy_digest":outcome["policy_digest"],"typed_prediction":prediction,
            "operational_domain_only":true,"asserted_world_fact":false,"claim_recorded":false,"world_commitment":false,
            "note":"Conditional execution in a supplied finite complete operational world. False or absent actual-world fact is never inferred from negative language or missing open-world evidence."}))
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn world(actual:bool,rp:bool,rn:bool,pp:bool,pn:bool,pop:Vec<bool>)->World{
        World{actual,report_positive:rp,report_negative:rn,plan_positive:pp,plan_negative:pn,population:pop}
    }
    fn observe(id:&str,sentence:&str,family:Family,boundary:Boundary,w:World)->RawObservation{
        // Development environment teacher uses the existing independent
        // operational oracle, not the raw learner's family prediction.
        let truth=super::super::negation_model::oracle::observe(Frame{family,boundary},&w).unwrap();
        RawObservation{id:id.into(),sentence:sentence.into(),world:w,truth,source:MEASUREMENT_ATTEST.into()}
    }
    fn brief(v:&Value)->Value{
        json!({"status":v["status"],"reason":v["reason"],"tree_count":v["complete_clause_candidates"].as_array().map(Vec::len),
            "candidate_pairs":v["scope_candidates"].as_array().map(|cs|cs.iter().map(|c|json!({
                "key":c["operator_key"],"boundary":c["boundary"],"groundable":c["groundable_structure"],"reason":c["reason"]})).collect::<Vec<_>>()),
            "diagnostics":v["diagnostics"].get("unresolved_tokenization_or_cueless_syntax_alternative")})
    }
    #[test]fn actual_registered_raw_scope_development(){
        let Some(p)=std::env::var_os("IDEA_A7H_SCOPE_SMOKE_DB")else{
            eprintln!("disposable v7f registered development DB not supplied; integration smoke not run");return
        };
        let path=std::path::PathBuf::from(p);let mut store=Store::open(&path).unwrap();
        let mut bytes=[0u8;8];getrandom::fill(&mut bytes).unwrap();
        let suffix=bytes.iter().map(|b|format!("{b:02x}")).collect::<String>();
        let policy=format!("a7h-dev-policy-{suffix}");
        let report_binding=format!("a7h-dev-report-{suffix}");
        let plan_binding=format!("a7h-dev-plan-{suffix}");
        let learned=store.negation_scope_simulate(&policy).unwrap();
        assert_eq!(learned["status"]["status"],"active");
        let matrix="She did not say that he helped a dog.";
        let embedded="She said that he did not help a dog.";
        for (text,boundary) in [(matrix,Boundary::Matrix),(embedded,Boundary::Embedded)]{
            let p=store.a7h_scope_propose(text).unwrap();
            eprintln!("{text}: {}",brief(&p));
            let (k,b)=unique_structure(&p).unwrap_or_else(||panic!("no unique structural candidate {text}: {}",brief(&p)));
            assert_eq!(k.lemma,"say");assert_eq!(k.roleset.as_deref(),Some("say.01"));assert_eq!(b,boundary);
            assert_eq!(p["family_grounded"],false);
            assert_eq!(p["scope_boundary_agreement"]["complete_argument_parse_resolved"],false);
        }
        let spec=AcquisitionSpec{closed_family_domain:vec![Family::Report,Family::Plan],domain_attestation:DOMAIN_ATTEST.into(),
            observations:vec![
                observe("report-matrix",matrix,Family::Report,Boundary::Matrix,world(true,false,false,true,false,vec![true,false])),
                observe("report-embedded",embedded,Family::Report,Boundary::Embedded,world(false,true,true,false,false,vec![false,true])),
            ]};
        let learned=store.a7h_scope_acquire(&report_binding,&policy,serde_json::to_value(&spec).unwrap()).unwrap();
        eprintln!("say operational binding: {}",json!({"status":learned["outcome"]["status"],"family":learned["outcome"]["learned_family"]}));
        assert_eq!(learned["outcome"]["status"],"learned_operational_operator_family","{learned}");
        assert_eq!(learned["outcome"]["learned_family"],"Report");
        // New raw constructions and complete worlds not used for family
        // acquisition. Same exact learned operator key; no family guessed.
        for (text,boundary,w) in [
            ("He did not say that she helped a dog.",Boundary::Matrix,world(true,true,true,false,true,vec![true,true,false])),
            ("He said that she did not help a dog.",Boundary::Embedded,world(true,false,true,true,false,vec![false,true,true])),
            ("She didn't say that he helped a dog.",Boundary::Matrix,world(false,false,true,true,true,vec![true,false,false])),
            ("She said that he didn't help a dog.",Boundary::Embedded,world(true,true,false,false,true,vec![false,false,true])),
        ]{
            let p=store.a7h_scope_apply(&report_binding,&policy,text,serde_json::to_value(&w).unwrap()).unwrap();
            eprintln!("raw operational apply {text}: {}",json!({"status":p["status"],"reason":p["reason"],"frame":p["frame"],"answer":p["answer"],"formula":p["formula"]}));
            assert_eq!(p["status"],"conditional_raw_scope_prediction","{text}: {}",brief(&p["detail"]));
            assert_eq!(p["answer"],super::super::negation_model::oracle::observe(Frame{family:Family::Report,boundary},&w).unwrap());
            assert_eq!(p["asserted_world_fact"],false);assert_eq!(p["acquisition_replay_verified"],true);
        }
        // Potential Plan mapping uses independent source-supported xcomp
        // construction and separate caller-attested operational feedback.
        let ambiguous_plan="She did not plan to leave.";
        let p=store.a7h_scope_propose(ambiguous_plan).unwrap();eprintln!("ungrounded/ambiguous plan {ambiguous_plan}: {}",brief(&p));
        assert!(unique_structure(&p).is_none());
        let pm="She did not plan to arrive.";let pe="He planned not to help a dog.";
        let mut plan_ok=true;
        for (text,boundary) in [(pm,Boundary::Matrix),(pe,Boundary::Embedded)]{
            let p=store.a7h_scope_propose(text).unwrap();eprintln!("plan proposal {text}: {}",brief(&p));
            plan_ok&=unique_structure(&p).is_some_and(|(k,b)|k.lemma=="plan"&&b==boundary);
        }
        if plan_ok{
            let spec=AcquisitionSpec{closed_family_domain:vec![Family::Report,Family::Plan],domain_attestation:DOMAIN_ATTEST.into(),
                observations:vec![
                    observe("plan-matrix",pm,Family::Plan,Boundary::Matrix,world(false,true,false,false,false,vec![false,true])),
                    observe("plan-embedded",pe,Family::Plan,Boundary::Embedded,world(true,false,false,true,true,vec![true,false])),
                ]};
            let v=store.a7h_scope_acquire(&plan_binding,&policy,serde_json::to_value(&spec).unwrap()).unwrap();
            assert_eq!(v["outcome"]["learned_family"],"Plan","{v}");
            eprintln!("plan operational binding: acquired");
        }else{eprintln!("plan operational binding withheld; actual grammar did not license both boundaries")}
        // Nested, quantifier, unsupported scope and malformed constructions
        // must never silently become a single flat truth prediction.
        for text in ["She said that he believed that they did not help a dog.","Every boy did not help a dog.",
            "Some boy did not help a dog.","No boy helped a dog.","She never said that he helped a dog.",
            "She said that he never helped a dog.","She did not flarb that he helped a dog.",
            "She said that he helped a dog.","She did not say that he did not help a dog."]{
            let p=store.a7h_scope_propose(text).unwrap();eprintln!("unsupported/ambiguous {text}: {}",brief(&p));
            assert!(unique_structure(&p).is_none(),"{text}: {}",brief(&p));
            assert_eq!(p["asserted_world_fact"],false);
        }
        store.close().unwrap();
        let mut store=Store::open(&path).unwrap();
        let w=world(true,true,true,false,false,vec![true,false,true,false]);
        let v=store.a7h_scope_apply(&report_binding,&policy,"She said that he did not help a dog.",serde_json::to_value(&w).unwrap()).unwrap();
        assert_eq!(v["status"],"conditional_raw_scope_prediction");assert_eq!(v["answer"],true);assert_eq!(v["acquisition_replay_verified"],true);
        let first=store.explain(&format!("negation-scope:{policy}:obs:00000000")).unwrap();
        let obs=&first["record"]["value"]["observation"];
        let experiment=obs["experiment"]["id"].as_str().unwrap();
        let truth=obs["truth"].as_bool().unwrap();
        let challenged=store.negation_scope_challenge(&policy,experiment,!truth).unwrap();
        assert_eq!(challenged["status"],"challenged");
        let blocked=store.a7h_scope_apply(&report_binding,&policy,embedded,serde_json::to_value(&w).unwrap()).unwrap();
        assert_eq!(blocked["status"],"abstain");assert!(blocked["answer"].is_null());
        store.close().unwrap();
    }
}
