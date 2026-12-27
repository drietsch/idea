//! A15 bounded learned relative-clause composition of positive passage claims.
//! No handcrafted relative marker lexicon; verified Phase33 learned marker and
//! WH-prefix evidence, exact graph variable binding, typed A7/A9 and A12 reuse.
//! All results conditional on retained ranked chart candidates, not a complete
//! syntax census, real-world truth, negative inference, or final answer.
use super::{Store,Res,sha,discourse::{Discourse,Span,SourceKind,EntityId,Claim,Commitment,Modality,Polarity},
    discourse_adapter::{BuiltDiscourse,entity_json,claim_json},discourse_inference::deduction,
    question_compiler::proof_validation,a12_role_core as role,a12_role_store as adapter,
    a12_finite_core,a12_finite_verify};
use serde::Serialize;
use serde_json::{json,Value};
use sha2::{Sha256,Digest};
use std::collections::{BTreeMap,BTreeSet};

type R<T>=Result<T,String>;
const MAX_BYTES:usize=512;
const MAX_TOKENS:usize=32;
const MAX_GRAPHS:usize=2;
const MAX_LOCAL_VARS:usize=4;
const MAX_PLANS:usize=32;
const MAX_TOTAL_PLANS:usize=64;
const MAX_TOTAL_WITNESSES:usize=64;
const MAX_JOIN_STEPS:u64=250_000;
const MAX_OUTPUT:usize=2*1024*1024;
fn need(x:bool,e:&str)->R<()>{if x{Ok(())}else{Err(e.into())}}
fn digest(v:&impl Serialize)->R<String>{sha(v).map_err(|e|e.to_string())}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn ix(v:&Value)->R<usize>{v.as_u64().ok_or_else(||"missing token index".into()).and_then(|n|n.try_into().map_err(|_|"token index overflow".into()))}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize)]
enum Arg{Var(usize),Gap}
fn arg(v:&Value)->R<Arg>{
 let m=v.as_object().ok_or("malformed argument")?;
 need(m.len()==1,"ambiguous argument shape")?;
 if let Some(i)=m.get("Var"){return Ok(Arg::Var(ix(i)?))}
 if m.get("Name").and_then(Value::as_str)==Some("?"){return Ok(Arg::Gap)}
 Err("only explicit indefinite variables and learned WH gap supported".into())
}
fn var(v:&Value)->R<usize>{match arg(v)?{Arg::Var(i)=>Ok(i),_=>Err("expected exact variable".into())}}
#[derive(Clone,Debug,Eq,PartialEq,Serialize)]
struct Anchor{index:usize,start_byte:usize,end_byte:usize,text:String}
impl Anchor{fn span(&self,id:&str)->Span{Span{source:id.into(),start:self.start_byte,end:self.end_byte}}}
fn anchors(text:&str,chart:&Value)->R<Vec<Anchor>>{
 need(chart["input"].as_str()==Some(text),"chart input mismatch")?;
 let raw=chart["token_spans"].as_array().ok_or("missing chart tokens")?;
 need(!raw.is_empty()&&raw.len()<=MAX_TOKENS,"token scope cap")?;
 let mut end=0;let mut out=Vec::new();
 for (i,t) in raw.iter().enumerate(){
    let a=ix(&t["start_byte"])?;let b=ix(&t["end_byte"])?;
    let s=t["surface"].as_str().ok_or("missing token surface")?;
    need(ix(&t["index"])?==i&&a>=end&&a<b&&text.get(a..b)==Some(s)&&
         text.get(end..a).is_some_and(|s|s.chars().all(char::is_whitespace)),"exact token byte coverage")?;
    out.push(Anchor{index:i,start_byte:a,end_byte:b,text:s.into()});end=b;
 }
 let joined=out.iter().map(|t|t.text.as_str()).collect::<Vec<_>>().join(" ");
 need(text.get(end..).is_some_and(|s|s.chars().all(char::is_whitespace))&&
      chart["chart_input"].as_str()==Some(joined.as_str()),"uncovered raw input")?;
 Ok(out)
}
fn take(used:&mut BTreeSet<usize>,i:usize,ts:&[Anchor])->R<()>{
 need(i<ts.len()&&used.insert(i),"overlapping or invalid graph anchor")
}
#[derive(Clone,Debug,Eq,PartialEq,Serialize)]
struct Nominal{variable:usize,class:String,determiner:Anchor,head:Anchor}
#[derive(Clone,Debug,Eq,PartialEq,Serialize)]
struct Event{variable:usize,predicate:String,head:Anchor,roles:BTreeMap<String,Arg>}
#[derive(Clone,Debug,Eq,PartialEq,Serialize)]
struct Relative{nominal:usize,child:usize,marker:Anchor,registered_support:u64}
#[derive(Clone,Debug,Serialize)]
struct Graph{root:usize,events:Vec<Event>,nominals:Vec<Nominal>,relative:Option<Relative>,wh_prefix:Vec<Anchor>}
fn same_selected(a:&Value,b:&Value)->bool{
 ["root","root_lemma","meaning_graph","extensional_projection","definite_presupposition_anchors"].iter().all(|k|a[*k]==b[*k])
}
fn retained(chart:&Value)->R<Vec<Value>>{
 if chart["status"]!="candidate"&&chart["reason"]!="tied_semantic_candidates"{return Ok(vec![])}
 let gs=chart["candidates"].as_array().ok_or("missing retained graph census")?;
 need(!gs.is_empty()&&gs.len()<=MAX_GRAPHS,"retained graph cap")?;
 need(chart["status"]!="candidate"||gs.iter().any(|g|same_selected(chart,g)),"selected graph not in retained census")?;
 Ok(gs.clone())
}
fn scope_guard(s:&str)->bool{
 let w=s.to_lowercase();
 matches!(w.as_str(),"not"|"never"|"no"|"cannot"|"must"|"might"|"may"|"could"|"would"|"should"|"can"|"if"|"all"|"every"|"any"|"either"|"neither"|"or"|"some"|"he"|"she"|"it"|"they"|"him"|"her"|"them"|"we"|"us"|"i"|"you"|"me")||w.ends_with("n't")||w.ends_with("n’t")
}
fn compile(text:&str,chart:&Value,scope:&Value,v:&Value,question:bool)->R<Graph>{
 need(chart["provenance"]["registered"]==true&&chart["provenance"]["source"]=="source:phase33-chart"&&
      chart["provenance"]["asserted_world_fact"]==false&&!chart["lexical_bridge"].is_object(),"unverified or lexical-bridge chart candidate")?;
 need(scope["registered"]==true&&scope["source"]==chart["provenance"]["source"]&&
      scope["grammar_digest"]==chart["provenance"]["grammar_digest"]&&scope["chart_digest"]==chart["provenance"]["chart_digest"]&&
      scope["chart_input"]==chart["chart_input"],"learned marker inventory provenance mismatch")?;
 if question{need(v["extensional_projection"].is_null(),"question projection not open WH")?}
 else{need(v["extensional_projection"].as_str().is_some()&&v["definite_presupposition_anchors"].as_array().is_some_and(|a|a.is_empty()),"nonpositive or definite passage projection")?}
 let ts=anchors(text,chart)?;
 need(ts.last().is_some_and(|t|t.text==if question{"?"}else{"."})&&!ts[..ts.len()-1].iter().any(|t|scope_guard(&t.text)),"unsupported surface scope")?;
 let root=var(&v["root"])?;
 let atoms=v["meaning_graph"].as_array().ok_or("missing semantic atoms")?;
 need(!atoms.is_empty()&&atoms.len()<=12,"semantic atom cap")?;
 let mut names=BTreeMap::<usize,String>::new();
 let mut events=BTreeMap::<usize,(String,BTreeMap<String,Arg>)>::new();
 let mut links=Vec::new();
 for a in atoms{
    need(a["def"]==false,"definite, scoped or malformed atom")?;
    let p=a["p"].as_str().ok_or("missing learned lemma")?;
    need(!p.is_empty()&&p.len()<=128&&!p.chars().any(|c|c.is_control()||c.is_whitespace()),"invalid learned lemma")?;
    let args=a["args"].as_array().ok_or("missing atom arguments")?;
    match a["suffix"].as_str().ok_or("missing semantic suffix")?{
        ""=>{need(args.len()==1,"non-unary class")?;let n=var(&args[0])?;
             need(names.insert(n,p.into()).is_none(),"duplicate nominal variable")?}
        ". agent"|". theme"|". recipient"=>{
            need(args.len()==2,"role arity mismatch")?;let h=var(&args[0])?;let x=arg(&args[1])?;
            let role=a["suffix"].as_str().unwrap()[2..].to_string();
            let entry=events.entry(h).or_insert((p.into(),BTreeMap::new()));
            need(entry.0==p&&entry.1.insert(role,x).is_none(),"inconsistent event predicate or duplicate role")?;
        }
        ". nmod"=>{need(args.len()==2,"relative link arity")?;links.push((var(&args[0])?,var(&args[1])?,p.to_string()));}
        _=>return Err("nonlocal scope, complement, negation, or unsupported modifier".into())
    }
 }
 need(events.contains_key(&root)&&v["root_lemma"].as_str()==Some(events[&root].0.as_str())&&
      events.len()<=2&&links.len()+1==events.len()&&links.len()<=1,"unsupported event/link census")?;
 let mut used=BTreeSet::new();let mut gaps=0;let mut participants=BTreeSet::new();
 let mut evs=Vec::new();let mut noms=Vec::new();
 for (&h,(p,roles)) in &events{
    take(&mut used,h,&ts)?;
    need(!roles.is_empty()&&!names.contains_key(&h),"event variable also nominal")?;
    for a in roles.values(){match a{Arg::Var(n)=>{need(names.contains_key(n)&&!events.contains_key(n),"untyped role variable")?;participants.insert(*n);},Arg::Gap=>{gaps+=1;}}}
    evs.push(Event{variable:h,predicate:p.clone(),head:ts[h].clone(),roles:roles.clone()});
 }
 need(gaps==usize::from(question)&&participants==names.keys().copied().collect()&&names.len()+gaps<=MAX_LOCAL_VARS,"local variables, WH gap or unused nominal census")?;
 // Same already admitted A13 indefinite scope; additionally require the
 // exact determiner attested in the registered learned grammar.
 for (&n,class) in &names{
    let det=n.checked_sub(1).ok_or("nominal missing determiner")?;
    take(&mut used,det,&ts)?;take(&mut used,n,&ts)?;
    need(matches!(ts[det].text.to_lowercase().as_str(),"a"|"an"),"only prior indefinite singular scope")?;
    need(scope["indefinite_determiners"].as_array().ok_or("missing determiner evidence")?.iter().any(|a|
        a["index"].as_u64()==Some(det as u64)&&a["surface"]==ts[det].text&&a["support"].as_u64().is_some_and(|c|c>=2)),
        "unattested definite/indefinite marker")?;
    noms.push(Nominal{variable:n,class:class.clone(),determiner:ts[det].clone(),head:ts[n].clone()});
 }
 let relative=if let Some((n,child,lemma))=links.first(){
    need(*child!=root&&events.contains_key(child)&&names.get(n)==Some(lemma),"relative attachment outside exact nominal/event identity")?;
    let ra=Arg::Var(*n);let main=&events[&root].1;let other=&events[child].1;
    need(main.values().filter(|a|**a==ra).count()==1&&other.values().filter(|a|**a==ra).count()==1&&
         main.values().filter(|a|other.values().any(|b|b==*a)).count()==1,"shared gap must be exact one nominal in both events")?;
    let m=n.checked_add(1).ok_or("relative marker overflow")?;
    take(&mut used,m,&ts)?;need(*child>m,"relative child event outside learned NP suffix")?;
    // The learned construction is exactly NP(l,l+2), marker(mid),
    // followed by a contiguous G constituent. Other than its shared gap,
    // the child event's explicit nominal arguments must occupy that suffix.
    let mut body=BTreeSet::from([*child]);
    for a in other.values(){
        match a{Arg::Var(v)if v!=n=>{
            let det=v.checked_sub(1).ok_or("child nominal anchor missing")?;
            need(det>m&&body.insert(det)&&body.insert(*v),"relative body nominal geometry")?;
        },Arg::Var(_)=>{},Arg::Gap=>return Err("only root WH gap supported".into())}
    }
    let last=*body.iter().next_back().ok_or("empty relative body")?;
    need(body==(m+1..=last).collect()&&!body.contains(&root)&&
         main.values().all(|a|match a{Arg::Var(v)if v!=n=>!body.contains(v)&&v.checked_sub(1).is_some_and(|det|!body.contains(&det)),_=>true}),
         "relative gap body not exact contiguous learned constituent")?;
    let markers=scope["relative_markers"].as_array().ok_or("missing learned relative marker evidence")?;
    let hits=markers.iter().filter(|x|x["index"].as_u64()==Some(m as u64)&&x["surface"]==ts[m].text&&
        x["support"].as_u64().is_some_and(|c|c>=2)).collect::<Vec<_>>();
    need(hits.len()==1,"missing exact registered relative marker support")?;
    Some(Relative{nominal:*n,child:*child,marker:ts[m].clone(),registered_support:hits[0]["support"].as_u64().unwrap()})
 }else{None};
 // No unanchored content. The only question-only leftover tokens must be
 // the exact learned full WH-prefix construction, no surface word list.
 take(&mut used,ts.len()-1,&ts)?;
 let mut wh_prefix=Vec::new();
 if question{
    let hits=scope["wh_prefixes"].as_array().ok_or("missing learned WH-prefix census")?.iter().filter_map(|x|{
        let p=x["surfaces"].as_array()?;
        let n=p.len();
        if n>0&&n<ts.len()&&x["support"].as_u64().is_some_and(|c|c>=2)&&
          p.iter().enumerate().all(|(i,w)|w.as_str()==Some(ts[i].text.to_lowercase().as_str())&&!used.contains(&i))&&
          used.len()+n==ts.len(){Some(n)}else{None}
    }).collect::<Vec<_>>();
    need(hits.len()==1,"no unique exact learned WH-prefix coverage")?;
    for i in 0..hits[0]{take(&mut used,i,&ts)?;wh_prefix.push(ts[i].clone());}
 }
 need(used.len()==ts.len(),"unanchored token, extra scope or unsupported surface construction")?;
 Ok(Graph{root,events:evs,nominals:noms,relative,wh_prefix})
}
fn passage_graph(id:&str,text:&str,g:&Graph)->R<BuiltDiscourse>{
 let mut d=Discourse::default();d.add_source(id,text,SourceKind::Passage)?;
 let mut entities=BTreeMap::new();
 for n in &g.nominals{
    let s=Span{source:id.into(),start:n.determiner.start_byte,end:n.head.end_byte};
    let raw=text.get(s.start..s.end).ok_or("invalid nominal source span")?;
    let e=d.introduce_entity(raw,BTreeSet::from([n.class.clone()]),s.clone())?;
    entities.insert(n.variable,d.entity_reference(BTreeSet::from([e]),true,s.clone(),vec![s])?);
 }
 for e in &g.events{
    let get=|r:&str|->R<Option<_>>{match e.roles.get(r){None=>Ok(None),Some(Arg::Var(n))=>Ok(Some(entities.get(n).ok_or("missing typed variable")?.clone())),_=>Err("WH gap in passage".into())}};
    d.record_claim(Claim{predicate:e.predicate.clone(),agent:get("agent")?,theme:get("theme")?,recipient:get("recipient")?,
        event_time:None,planned_for:None,polarity:Polarity::Positive,modality:Modality::Occurrence,scope:vec![],
        predicate_evidence:e.head.span(id),whole_evidence:Span{source:id.into(),start:0,end:text.len()},
        commitment:Commitment::PassageClaimOnly})?;
 }
 let all_entities=d.entities().map(entity_json).collect::<Vec<_>>();
 let claims=d.claims().map(|r|claim_json(r.id,&r.claim)).collect::<Vec<_>>();
 let snapshot=json!({"schema":"idea-a15-conditional-relative-passage-v1","source":{"id":id,"text":text},
    "entities":all_entities,"claims":claims,"rejections":[],"world_commitment":false,
    "conditional_on_graph":true,"global_entity_identity_verified":false});
 Ok(BuiltDiscourse{discourse:d,snapshot})
}
fn class_options(b:&BuiltDiscourse,id:&str,class:&str)->R<Vec<Value>>{
 let s=&b.snapshot;let text=s["source"]["text"].as_str().ok_or("missing source")?;
 need(s["source"]["id"]==id&&s["world_commitment"]==false,"nonlocal passage class scope")?;
 let mut out=Vec::new();let mut seen=BTreeSet::new();
 for e in s["entities"].as_array().ok_or("missing class entity census")?{
    let n=e["entity_id"].as_u64().ok_or("invalid class entity id")?;
    need(seen.insert(n),"duplicate entity")?;
    let fs=e["features"].as_array().ok_or("missing class features")?;
    let neg=format!("!{class}");
    if !fs.iter().any(|f|f.as_str()==Some(class))||fs.iter().any(|f|f.as_str()==Some(neg.as_str())){continue}
    let span=&e["introduced"];let lo=ix(&span["start_byte"])?;let hi=ix(&span["end_byte"])?;
    need(span["source"]==id&&lo<hi,"nonlocal or empty class span")?;
    let surface=text.get(lo..hi).ok_or("invalid class UTF8 span")?;
    out.push(json!({"entity":format!("discourse:{id}:entity:{n}"),"entity_number":n,"class":class,
        "evidence":{"source":id,"start_byte":lo,"end_byte":hi,"text":surface},"world_commitment":false}));
 }
 Ok(out)
}
fn query(g:&Graph,assign:&BTreeMap<usize,Value>)->R<Value>{
 let mut clauses=Vec::new();
 for e in &g.events{
    let mut c=serde_json::Map::new();c.insert("predicate".into(),json!(e.predicate));
    for (r,a) in &e.roles{
        let term=match a{Arg::Gap=>json!({"var":"answer"}),Arg::Var(n)=>json!({"entity":assign.get(n).ok_or("missing class substitution")?["entity"]})};
        c.insert(r.clone(),term);
    }
    clauses.push(Value::Object(c));
 }
 Ok(json!({"clauses":clauses,"select":["answer"],"distinct_claims":false}))
}
fn product(g:&Graph,b:&BuiltDiscourse,id:&str)->R<Option<(Vec<Value>,Vec<Value>)>>{
 let mut groups=Vec::new();let mut count=1usize;
 for n in &g.nominals{
    let c=class_options(b,id,&n.class)?;count=count.checked_mul(c.len()).ok_or("class plan count overflow")?;
    groups.push(json!({"variable":n.variable,"class":n.class,"candidates":c,"inventory_closed":false}));
 }
 if count>MAX_PLANS{return Ok(None)}
 let mut rows=vec![BTreeMap::<usize,Value>::new()];
 for n in &groups{
    let mut next=Vec::new();
    for row in &rows{for c in n["candidates"].as_array().ok_or("class candidates")?{
        let mut r=row.clone();r.insert(ix(&n["variable"])?,c.clone());next.push(r);
    }}
    rows=next;
 }
 need(rows.len()==count,"class product incomplete")?;
 let mut plans=Vec::new();
 for a in rows{plans.push(json!({"query":query(g,&a)?,"class_substitutions":a}));}
 Ok(Some((groups,plans)))
}
/// Independently replay the finite positive class product by mixed-radix
/// index (not the nested product writer). Unknown membership stays open.
fn verify_product(g:&Graph,b:&BuiltDiscourse,id:&str,groups:&[Value],plans:&[Value])->R<Value>{
 need(groups.len()==g.nominals.len(),"incomplete class group census")?;
 let mut options=Vec::new();let mut count=1usize;
 for (n,row) in g.nominals.iter().zip(groups){
    let c=class_options(b,id,&n.class)?;
    need(row==&json!({"variable":n.variable,"class":n.class,"candidates":c,"inventory_closed":false}),"class group omission or mutation")?;
    count=count.checked_mul(c.len()).ok_or("class product overflow")?;options.push(c);
 }
 need(count<=MAX_PLANS&&plans.len()==count,"incomplete known class product plan census")?;
 for (index,p) in plans.iter().enumerate(){
    let mut r=index;let mut expected=BTreeMap::new();
    for (n,c) in g.nominals.iter().zip(&options).rev(){
        need(!c.is_empty(),"zero class dimension produced plan")?;
        expected.insert(n.variable,c[r%c.len()].clone());r/=c.len();
    }
    need(r==0&&p["class_substitutions"]==json!(expected)&&p["query"]==query(g,&expected)?,"class plan order, binding or omission mismatch")?;
 }
 Ok(json!({"known_local_class_plan_census_verified":true,"known_plan_count":count,
    "class_inventory_closed":false,"plan_census_sha256":digest(&plans)?,"world_commitment":false}))
}
/// Reuse A12's executable SameEvent role program and typed finite projection,
/// not persisted A12 raw roots. The exact A9 witness claim provides the only
/// event in this finite witness submodel; no passage domain closure asserted.
fn role_receipt(w:&Value,b:&BuiltDiscourse,id:&str,generation:&str)->Res<Value>{
 let cid=w["claim_id"].as_str().ok_or("missing witness claim")?;
 let claims=b.snapshot["claims"].as_array().ok_or("missing passage claims")?;
 let c=claims.iter().find(|c|c["claim_id"].as_u64().is_some_and(|n|format!("discourse:{id}:claim:{n}")==cid)).ok_or("unknown witness claim")?;
 let eid=format!("ev{}",c["claim_id"].as_u64().ok_or("claim ID")?);
 let mut rs=Vec::new();let mut slots=Vec::new();let mut facts=Vec::new();let mut members=BTreeSet::new();
 for r in ["agent","theme","recipient"]{
    let v=&c[r];if v.is_null(){continue}
    let n=v["resolved"].as_u64().ok_or("unresolved role witness")?;
    if v["exhaustive"]!=true||v["candidates"]!=json!([n])||w["roles"][r]["entity"]!=format!("discourse:{id}:entity:{n}"){return Err("role identity proof mismatch".into())}
    let member=role::TypedId{sort:"entity".into(),id:format!("e{n}")};
    let position=slots.len();members.insert(member.id.clone());
    rs.push(role::Role{id:r.into(),sort:"entity".into()});
    facts.push(json!({"key":{"EventRole":{"concept":"event","event":eid,"position":position,"member":member}},"truth":true,"complete_negative":false}));
    slots.push(member);
 }
 let concept=role::Concept{id:"event".into(),definition_pin:sha(&json!({"predicate":c["predicate"],"roles":rs}))?,
    roles:rs,kind:role::Kind::Event};
 let mut frame=vec![role::Token::Literal("a15-typed-witness".into())];frame.extend((0..slots.len()).map(role::Token::Slot));
 let slot_sorts=vec!["entity".into();slots.len()];
 let concepts=vec![concept];
 let root=role::Root{id:"a15-witness".into(),registry_pin:sha(&json!(concepts))?,frame_pin:sha(&json!({"frame":frame,"slot_sorts":slot_sorts}))?,
    frame,slot_sorts,concepts};
 let inv=role::enumerate(&root)?;
 let ordered=(0..slots.len()).collect::<Vec<_>>();
 let m=inv.models.iter().find(|m|m.program==role::Program::SameEvent&&m.ordered_slots==ordered).ok_or("missing A12 same-event program")?;
 let raw=json!({"id":"a15-role-proof","slots":slots,"scene":{"scope":{"ledger":"a15-local-witness","world":"a15-local-witness","extent":"single-exact-claim","revision":0},
    "domains":[{"sort":"entity","members":members,"complete":true}],"event_domains":[{"concept":"event","event_ids":[eid],"complete":true}],"facts":facts}});
 let ex=adapter::seal_ex(&raw,&root)?;
 let(t,work)=role::adapter_truth(&root,m,&ex)?;
 if t!=role::Truth::True{return Err("A12 role procedure did not verify positive witness".into())}
 let rq=adapter::ir_request(&root,m,&ex)?;
 let receipt=a12_finite_core::evaluate(&rq,generation)?;
 let verified=a12_finite_verify::verify(&rq,generation,&receipt)?;
 if receipt["answer"]!=true{return Err("A12 finite role proof mismatch".into())}
 Ok(json!({"claim_id":cid,"scope":"finite_positive_witness_only","internal_A15_witness_construction":true,"external_caller_attested":false,
    "persisted_A12_acquisition_claimed":false,"program":"A12_SameEvent","typed_model":m,
    "exact_slots":slots,"role_work":work,"finite_request":rq,"finite_receipt":receipt,"independent_verification":verified,
    "world_commitment":false}))
}
// Compose the existing A12 SameEvent formulas, preserving shared entity
// constants across clauses while making every event binder and role signature
// capture-safe. Each clause's domain is only its exact witness event; no
// world completeness or global distinctness assertion is made.
fn rename_formula(v:&mut Value,prefix:&str,event_sort:&str,binder:u64)->R<()>{
 match v["op"].as_str(){
    Some("exists")=>{
        need(v["sort"]=="a12event0"&&v["binder"]==0,"unexpected A12 event binder")?;
        v["sort"]=json!(event_sort);v["binder"]=json!(binder);
        rename_formula(&mut v["body"],prefix,event_sort,binder)?;
    }
    Some("and")=>{for x in v["items"].as_array_mut().ok_or("missing A12 conjunction")?{rename_formula(x,prefix,event_sort,binder)?}}
    Some("atom")=>{
        let r=v["relation"].as_str().ok_or("missing A12 role relation")?;
        v["relation"]=json!(format!("{prefix}{r}"));
        let args=v["args"].as_array_mut().ok_or("missing A12 role args")?;
        need(args.len()==2&&args[0]==json!({"kind":"var","binder":0})&&args[1]["kind"]=="const"&&args[1]["sort"]=="entity","unexpected A12 role term")?;
        args[0]["binder"]=json!(binder);
    }
    _=>return Err("unexpected A12 SameEvent formula shape".into())
 }Ok(())
}
fn composed_receipt(rs:&[Value],p:&Value,generation:&str)->Res<Value>{
 let mut domains=BTreeMap::<String,Value>::new();let mut members=BTreeSet::<String>::new();
 let mut signatures=Vec::new();let mut observations=Vec::new();let mut conjuncts=Vec::new();
 for (i,r) in rs.iter().enumerate(){
    let q=&r["finite_request"];let src=&q["snapshot"];
    let event_sort=format!("event{i}");let prefix=format!("c{i}_");
    let e=&src["domains"]["a12event0"];
    if e["complete"]!=true||e["members"].as_array().map(Vec::len)!=Some(1){return Err("invalid positive witness event domain".into())}
    domains.insert(event_sort.clone(),e.clone());
    for x in src["domains"]["entity"]["members"].as_array().ok_or("missing A12 entity witnesses")?{
        members.insert(x.as_str().ok_or("invalid A12 entity member")?.into());
    }
    for s in src["signatures"].as_array().ok_or("missing A12 signatures")?{
        let mut x=s.clone();x["id"]=json!(format!("{prefix}{}",s["id"].as_str().ok_or("invalid A12 relation ID")?));
        for a in x["arguments"].as_array_mut().ok_or("invalid A12 signature args")?{
            if a["sort"]=="a12event0"{a["sort"]=json!(event_sort)}else if a["sort"]!="entity"{return Err("unexpected A12 role sort".into())}
        }
        signatures.push(x);
    }
    for o in src["observations"].as_array().ok_or("missing A12 witness observations")?{
        if o["truth"]!=true||o["extent"]!="witnessed_positive"{return Err("nonpositive witness observation".into())}
        let mut x=o.clone();x["atom"]["relation"]=json!(format!("{prefix}{}",o["atom"]["relation"].as_str().ok_or("invalid A12 observation relation")?));observations.push(x);
    }
    let mut f=q["formula"].clone();rename_formula(&mut f,&prefix,&event_sort,i as u64)?;conjuncts.push(f);
 }
 for (i,(_,c)) in p["class_substitutions"].as_object().ok_or("missing class assignments")?.iter().enumerate(){
    let n=c["entity_number"].as_u64().ok_or("invalid class entity")?;
    let x=format!("e{n}");let relation=format!("class{i}");members.insert(x.clone());
    signatures.push(json!({"id":relation,"arguments":[{"position":0,"sort":"entity","role":"class_member"}]}));
    observations.push(json!({"atom":{"relation":relation,"args":[x]},"truth":true,"extent":"witnessed_positive"}));
    conjuncts.push(json!({"op":"atom","relation":relation,"args":[{"kind":"const","sort":"entity","id":x}]}));
 }
 if members.len()>MAX_LOCAL_VARS||conjuncts.is_empty(){return Err("finite joined witness domain cap".into())}
 domains.insert("entity".into(),json!({"members":members,"complete":true}));
 let q=json!({"schema":"idea-a12-finite-request-v1","snapshot":{"schema":"idea-a12-authored-typed-snapshot-v1",
    "scope_contract":"caller_attested_authored_fixture_only","world_id":"a15-composed-witness","extent_id":"exact-local-positive-join",
    "revision":0,"domains":domains,"signatures":signatures,"observations":observations},
    "formula":{"op":"and","items":conjuncts}});
 let receipt=a12_finite_core::evaluate(&q,generation)?;
 let verified=a12_finite_verify::verify(&q,generation,&receipt)?;
 if receipt["answer"]!=true{return Err("A12 composed positive witness proof mismatch".into())}
 Ok(json!({"scope":"finite_positive_joined_witness_only","internal_A15_witness_construction":true,
    "external_caller_attested":false,"persisted_A12_acquisition_claimed":false,"binder_identity_capture_safe":true,
    "finite_request":q,"finite_receipt":receipt,"independent_verification":verified,"world_commitment":false}))
}
/// Check exact query projection and all positive class substitutions against
/// the independently reconstructed class census. Query class binding is
/// constant across every occurrence of its variable (including relative gap).
fn verify_plan(g:&Graph,b:&BuiltDiscourse,id:&str,p:&Value)->R<Value>{
 let a=p["class_substitutions"].as_object().ok_or("missing class assignments")?;
 need(a.len()==g.nominals.len(),"incomplete class substitution census")?;
 let mut map=BTreeMap::new();
 for n in &g.nominals{
    let row=a.get(&n.variable.to_string()).ok_or("missing class assignment")?;
    need(class_options(b,id,&n.class)?.contains(row),"forged or nonlocal class substitution")?;
    map.insert(n.variable,row.clone());
 }
 need(p["query"]==query(g,&map)?,"typed join or class binding mismatch")?;
 Ok(json!({"class_and_shared_variable_bindings_verified":true,"query_sha256":digest(&p["query"])?,
    "class_substitutions_sha256":digest(&p["class_substitutions"])?,"world_commitment":false}))
}

fn execute(g:&Graph,b:&BuiltDiscourse,id:&str,plans:&[Value],generation:&str,steps:&mut u64,witnesses:&mut usize)->Res<Option<Vec<Value>>>{
 let mut out=Vec::new();
 for p in plans{
    let pv=verify_plan(g,b,id,p)?;
    let result=deduction(&b.discourse,id,p["query"].clone(),0)?;
    let proof=proof_validation::check(&b.snapshot,id,&p["query"],&result)?;
    *steps=steps.checked_add(result["join_steps"].as_u64().ok_or("missing join steps")?).ok_or("join work overflow")?;
    let answers=result["answers"].as_array().ok_or("missing answer census")?;
    *witnesses=witnesses.checked_add(answers.len()).ok_or("witness count overflow")?;
    if *steps>MAX_JOIN_STEPS||*witnesses>MAX_TOTAL_WITNESSES||result["status"]=="unknown_resource_limit"{return Ok(None)}
    let mut finite=Vec::new();
    for a in answers{
        let evidence=a["evidence"].as_array().ok_or("missing proof clauses")?;
        let receipts=evidence.iter().map(|w|role_receipt(w,b,id,generation)).collect::<Res<Vec<_>>>()?;
        let composed=composed_receipt(&receipts,p,generation)?;
        finite.push(json!({"exact_A9_answer_bindings":a["bindings"],"selected":a["selected"],"A12_role_witnesses":receipts,
            "A12_composed_witness":composed,"shared_identity_verified_by_A9_join":true,"world_commitment":false}));
    }
    out.push(json!({"plan":p,"plan_verification":pv,"execution":result,"proof_verification":proof,"finite_role_receipts":finite,
        "conditional_not_answer":true}));
 }
 Ok(Some(out))
}

pub(super) fn propose(passage:&str,question:&str,pc:&Value,ps:&Value,qc:&Value,qs:&Value,generation:&str)->Res<Value>{
 let mut out=json!({"schema":"idea-a15-relative-composition-v1","status":"unknown","passage_sha256":raw_sha(passage),
    "question_sha256":raw_sha(question),"generation_sha256":generation,
    "passage_chart":pc,"passage_scope_evidence":ps,"question_chart":qc,"question_scope_evidence":qs,
    "complete_candidate_census":false,"positive_witness_census_complete":false,"final_answer_verified":false,"world_commitment":false,"writes":0,
    "candidate_pairs":[],"positive_witnesses_emitted":0,
    "note":"Bounded positive indefinite learned relative-clause graph candidates; exact local witness identity only. A9 checks positive witness soundness, not completeness. A15 constructs A12 finite positive witness submodels internally under the existing finite contract, not external caller attestation or persisted A12 acquisition. No complete syntax census, global coreference, negative inference, world fact or final answer."});
 let pg=retained(pc)?;let qg=retained(qc)?;
 out["chart_gate_census"]=json!({"passage":{"status":pc["status"],"reason":pc["reason"],"retained_for_scope":pg.len(),"withheld":pg.is_empty()},
    "question":{"status":qc["status"],"reason":qc["reason"],"retained_for_scope":qg.len(),"withheld":qg.is_empty()}});
 let mut pschemas=Vec::new();let mut qschemas=Vec::new();
 for (i,v) in pg.iter().enumerate(){pschemas.push((i,compile(passage,pc,ps,v,false)))}
 for (i,v) in qg.iter().enumerate(){qschemas.push((i,compile(question,qc,qs,v,true)))}
 let diag=|xs:&[(usize,R<Graph>)]|xs.iter().map(|(i,x)|match x{Ok(g)=>json!({"index":i,"status":"conditional_graph","graph":g}),Err(e)=>json!({"index":i,"status":"unsupported_graph","reason":e})}).collect::<Vec<_>>();
 out["passage_graph_diagnostics"]=json!(diag(&pschemas));out["question_graph_diagnostics"]=json!(diag(&qschemas));
 let mut pairs=Vec::new();let mut pair_census=Vec::new();let mut plans_total=0;let mut steps=0;let mut witnesses=0;let mut budget=false;
 // First plan exact bounded products across ALL retained graph pairs.
 for (i,pg) in &pschemas{for (j,qg) in &qschemas{
    let mut row=json!({"passage_graph_index":i,"question_graph_index":j,"status":"unsupported_graph_pair"});
    let (Ok(p),Ok(q))=(pg,qg)else{pair_census.push(row);continue};
    if p.relative.is_none()&&q.relative.is_none(){row["status"]=json!("nonrelative_pair_outside_slice");pair_census.push(row);continue}
    let id=format!("a15-relative-{i}-{j}");
    let b=passage_graph(&id,passage,p)?;
    let Some((classes,plans))=product(q,&b,&id)?else{budget=true;row["status"]=json!("known_class_plan_budget");pair_census.push(row);continue};
    let plan_census=verify_product(q,&b,&id,&classes,&plans)?;
    row["status"]=json!("known_local_class_plan_census");row["known_plan_count"]=json!(plans.len());pair_census.push(row);
    plans_total+=plans.len();budget|=plans_total>MAX_TOTAL_PLANS;
    pairs.push((i,j,id,b,q,classes,plans,plan_census));
 }}
 if pair_census.len()!=pg.len()*qg.len(){return Err("retained graph pair census incomplete".into())}
 out["retained_graph_pair_census"]=json!(pair_census);
 out["known_local_typed_plans_counted"]=json!(plans_total);
 if budget{out["status"]=json!("unknown_resource_limit");return seal(out)}
 let mut emitted=Vec::new();
 for (i,j,id,b,q,classes,plans,plan_census) in pairs{
    let Some(executions)=execute(q,&b,&id,&plans,generation,&mut steps,&mut witnesses)?else{
        out["status"]=json!("unknown_resource_limit");return seal(out)
    };
    emitted.push(json!({"passage_graph_index":i,"question_graph_index":j,"exact_conditional_snapshot":b.snapshot,
        "class_census":classes,"typed_plans":plans,"class_plan_census_verification":plan_census,"executions":executions,"conditional_not_answer":true}));
 }
 out["status"]=json!(if emitted.is_empty(){"unsupported_or_unresolved_composition"}else{"conditional_composition_candidates"});
 out["candidate_pairs"]=json!(emitted);out["positive_witnesses_emitted"]=json!(witnesses);out["join_steps"]=json!(steps);
 seal(out)
}
fn seal(mut out:Value)->Res<Value>{
 out["receipt_sha256"]=json!(sha(&out)?);
 if serde_json::to_vec(&out)?.len()>MAX_OUTPUT{
    let mut refused=json!({"schema":"idea-a15-relative-composition-v1","status":"unknown_resource_limit","reason":"receipt_budget",
        "generation_sha256":out["generation_sha256"],"passage_sha256":out["passage_sha256"],"question_sha256":out["question_sha256"],
        "candidate_pairs":[],"positive_witnesses_emitted":0,"complete_candidate_census":false,"final_answer_verified":false,"world_commitment":false,"writes":0});
    refused["receipt_sha256"]=json!(sha(&refused)?);return Ok(refused)
 }
 Ok(out)
}
pub(super) fn input_resource_reason(passage:&str,question:&str)->Option<&'static str>{
 if passage.is_empty()||question.is_empty()||passage.len()>MAX_BYTES||question.len()>MAX_BYTES{return Some("input_byte_budget")}
 // Use the exact same lossless tokenizer as chart_parse before chart search,
 // so the smaller A15 projection cap also bounds its actual parser work.
 if [passage,question].iter().any(|s|super::chart::token_spans(s).as_array().is_none_or(|a|a.is_empty()||a.len()>MAX_TOKENS)){
    return Some("input_token_budget")
 }
 None
}
impl Store{
 pub fn a15_relative_propose(&self,passage:&str,question:&str)->Res<Value>{
    self.question_require_readonly()?;
    let g=self.question_book_digest()?.0;
    if let Some(reason)=input_resource_reason(passage,question){
        return seal(json!({"schema":"idea-a15-relative-composition-v1","status":"unknown_resource_limit","reason":reason,
            "candidate_pairs":[],"positive_witnesses_emitted":0,"complete_candidate_census":false,"positive_witness_census_complete":false,"final_answer_verified":false,
            "world_commitment":false,"writes":0,"generation_sha256":g,
            "passage_sha256":raw_sha(passage),"question_sha256":raw_sha(question)}))
    }
    let pc=self.chart_parse(passage)?;let qc=self.chart_parse(question)?;
    let ps=self.chart_relative_scope_evidence(passage)?;let qs=self.chart_relative_scope_evidence(question)?;
    propose(passage,question,&pc,&ps,&qc,&qs,&g)
 }
 pub fn a15_relative_verify(&self,passage:&str,question:&str,receipt:Value)->Res<Value>{
    let exact=self.a15_relative_propose(passage,question)?;
    if exact!=receipt{return Err("A15 receipt mismatch or stale generation".into())}
    Ok(json!({"schema":"idea-a15-relative-composition-verified-v1","receipt_sha256":exact["receipt_sha256"],
        "conditional_replay_verified":true,"final_answer_verified":false,"world_commitment":false,"writes":0}))
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use crate::idea::chart;
 const G:&str="aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
 fn v(i:usize)->Value{json!({"Var":i})}
 fn gap()->Value{json!({"Name":"?"})}
 fn atom(p:&str,s:&str,args:Vec<Value>)->Value{json!({"p":p,"suffix":s,"args":args,"def":false})}
 fn graph(root:usize,lemma:&str,atoms:Vec<Value>,score:i32,q:bool)->Value{
    json!({"root":v(root),"root_lemma":lemma,"meaning_graph":atoms,"evidence_score":score,"role_transfers":0,
        "extensional_projection":if q{Value::Null}else{json!("authored positive extensional graph fixture")},
        "definite_presupposition_anchors":if q{Value::Null}else{json!([])}})
 }
 fn envelope(text:&str,gs:Vec<Value>,marker:Option<usize>,wh:Option<usize>)->(Value,Value){
    let mut c=gs[0].clone();let ts=chart::token_spans(text);
    c["input"]=json!(text);c["token_spans"]=ts.clone();
    c["chart_input"]=json!(ts.as_array().unwrap().iter().map(|t|t["surface"].as_str().unwrap()).collect::<Vec<_>>().join(" "));
    c["status"]=json!("candidate");c["candidates"]=json!(gs);
    c["provenance"]=json!({"registered":true,"source":"source:phase33-chart","asserted_world_fact":false,
       "grammar_digest":"authored-schema-probe","chart_digest":"authored-schema-probe"});
    // Authored chart fixtures only. Actual Store route obtains counts from
    // the registered Grammar3. Deliberately use nonstandard marker to prove
    // this adapter does not depend on a canned relative-word list.
    let markers=marker.map(|i|json!({"index":i,"surface":ts[i]["surface"],"support":3})).into_iter().collect::<Vec<_>>();
    let dets=ts.as_array().unwrap().iter().filter(|t|matches!(t["surface"].as_str(),Some("A"|"a"|"an"|"An")))
        .map(|t|json!({"index":t["index"],"surface":t["surface"],"support":4})).collect::<Vec<_>>();
    let prefs=wh.map(|n|json!({"surfaces":ts.as_array().unwrap()[..n].iter().map(|t|t["surface"].as_str().unwrap().to_lowercase()).collect::<Vec<_>>(),"support":2})).into_iter().collect::<Vec<_>>();
    let s=json!({"registered":true,"source":"source:phase33-chart","grammar_digest":"authored-schema-probe",
       "chart_digest":"authored-schema-probe","chart_input":c["chart_input"],"relative_markers":markers,"indefinite_determiners":dets,"wh_prefixes":prefs});
    (c,s)
 }
 fn emit(name:&str,value:&Value){
    if let Some(p)=std::env::var_os("A15_AUTHORED_RECEIPTS_DIR"){
        let path=std::path::PathBuf::from(p);std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join(format!("{name}.json")),serde_json::to_vec_pretty(value).unwrap()).unwrap();
    }
 }
 const P:&str="A girl that helped a boy gave a book.";
 const Q:&str="What did a girl that helped a boy give?";
 fn pg(score:i32)->Value{
    graph(6,"give",vec![atom("girl","",vec![v(1)]),atom("boy","",vec![v(5)]),atom("book","",vec![v(8)]),
        atom("give",". agent",vec![v(6),v(1)]),atom("give",". theme",vec![v(6),v(8)]),
        atom("help",". agent",vec![v(3),v(1)]),atom("help",". theme",vec![v(3),v(5)]),
        atom("girl",". nmod",vec![v(1),v(3)])],score,false)
 }
 fn qg(score:i32)->Value{
    graph(8,"give",vec![atom("girl","",vec![v(3)]),atom("boy","",vec![v(7)]),
        atom("give",". agent",vec![v(8),v(3)]),atom("give",". theme",vec![v(8),gap()]),
        atom("help",". agent",vec![v(5),v(3)]),atom("help",". theme",vec![v(5),v(7)]),
        atom("girl",". nmod",vec![v(3),v(5)])],score,true)
 }
 fn positive(r:&Value)->Vec<String>{
    r["candidate_pairs"].as_array().unwrap().iter().flat_map(|x|x["executions"].as_array().unwrap())
      .flat_map(|e|e["execution"]["answers"].as_array().unwrap()).map(|a|
        a["evidence"].as_array().unwrap().iter().find(|w|w["predicate"]=="give").unwrap()["roles"]["theme"]["mention"]["text"].as_str().unwrap().to_owned()).collect()
 }
 #[test]fn authored_relative_join_exact_identity_and_composed_A12_witness(){
    let (p,ps)=envelope(P,vec![pg(7)],Some(2),None);let(q,qs)=envelope(Q,vec![qg(7)],Some(4),Some(2));
    let r=propose(P,Q,&p,&ps,&q,&qs,G).unwrap();
    assert_eq!(r["status"],"conditional_composition_candidates","{r}");emit("positive",&r);
    assert_eq!(positive(&r),vec!["a book"]);assert_eq!(r["positive_witnesses_emitted"],1);
    let pair=&r["candidate_pairs"][0];
    assert_eq!(pair["exact_conditional_snapshot"]["entities"].as_array().unwrap().len(),3);
    assert_eq!(pair["exact_conditional_snapshot"]["claims"].as_array().unwrap().len(),2);
    assert_eq!(pair["class_plan_census_verification"]["known_local_class_plan_census_verified"],true);
    let finite=&pair["executions"][0]["finite_role_receipts"][0];
    assert_eq!(finite["A12_role_witnesses"].as_array().unwrap().len(),2);
    assert!(finite["A12_role_witnesses"].as_array().unwrap().iter().all(|x|x["program"]=="A12_SameEvent"&&x["finite_receipt"]["answer"]==true));
    assert_eq!(finite["A12_composed_witness"]["finite_receipt"]["answer"],true);
    let f=&finite["A12_composed_witness"]["finite_request"]["formula"];
    assert_eq!(f["items"][0]["binder"],0);assert_eq!(f["items"][1]["binder"],1);
    assert_eq!(r["complete_candidate_census"],false);assert_eq!(r["final_answer_verified"],false);
    assert_eq!(r["world_commitment"],false);assert_eq!(r,propose(P,Q,&p,&ps,&q,&qs,G).unwrap());
 }
 fn two_girls(swap:bool,score:i32)->Value{
    // A girl that a girl helped gave a book.
    let (a,t)=if swap{(v(1),v(4))}else{(v(4),v(1))};
    graph(6,"give",vec![atom("girl","",vec![v(1)]),atom("girl","",vec![v(4)]),atom("book","",vec![v(8)]),
        atom("give",". agent",vec![v(6),v(1)]),atom("give",". theme",vec![v(6),v(8)]),
        atom("help",". agent",vec![v(5),a]),atom("help",". theme",vec![v(5),t]),
        atom("girl",". nmod",vec![v(1),v(5)])],score,false)
 }
 fn two_girls_q()->Value{
    graph(8,"give",vec![atom("girl","",vec![v(3)]),atom("girl","",vec![v(7)]),
        atom("give",". agent",vec![v(8),v(3)]),atom("give",". theme",vec![v(8),gap()]),
        atom("help",". agent",vec![v(5),v(3)]),atom("help",". theme",vec![v(5),v(7)]),
        atom("girl",". nmod",vec![v(3),v(5)])],1,true)
 }
 #[test]fn authored_wrong_shared_entity_and_competing_graphs_do_not_pool_or_rank(){
    let ptext="A girl that a girl helped gave a book.";let qtext="What did a girl that helped a girl give?";
    let (q,qs)=envelope(qtext,vec![two_girls_q()],Some(4),Some(2));
    let (p,ps)=envelope(ptext,vec![two_girls(false,1)],Some(2),None);
    let r=propose(ptext,qtext,&p,&ps,&q,&qs,G).unwrap();
    assert_eq!(r["candidate_pairs"][0]["typed_plans"].as_array().unwrap().len(),4);
    assert!(positive(&r).is_empty());assert_eq!(r["positive_witnesses_emitted"],0);emit("wrong-shared",&r);
    for (a,b) in [(9,1),(1,9),(3,3)]{
        let (mut p,ps)=envelope(ptext,vec![two_girls(false,a),two_girls(true,b)],Some(2),None);
        if a==b{p["status"]=json!("abstain");p["reason"]=json!("tied_semantic_candidates")}
        let r=propose(ptext,qtext,&p,&ps,&q,&qs,G).unwrap();
        assert_eq!(r["candidate_pairs"].as_array().unwrap().len(),2);
        assert!(r["candidate_pairs"][0]["executions"].as_array().unwrap().iter().all(|x|x["execution"]["answers"]==json!([])));
        assert_eq!(positive(&r),vec!["a book"]);emit(&format!("competing-{a}-{b}"),&r);
        assert_eq!(r["final_answer_verified"],false);
    }
 }
 #[test]fn authored_learned_marker_not_canned_and_malformed_attachment_refused(){
    let ptext="A girl zorp helped a boy gave a book.";
    let (p,s)=envelope(ptext,vec![pg(1)],Some(2),None);
    assert!(compile(ptext,&p,&s,&p["candidates"][0],false).is_ok());
    let mut bad=s.clone();bad["relative_markers"][0]["support"]=json!(1);
    assert!(compile(ptext,&p,&bad,&p["candidates"][0],false).is_err());
    let mut bad=s.clone();bad["grammar_digest"]=json!("stale");
    assert!(compile(ptext,&p,&bad,&p["candidates"][0],false).is_err());
    let mut bad=p["candidates"][0].clone();bad["meaning_graph"][7]["args"][0]=v(5);
    assert!(compile(ptext,&p,&s,&bad,false).is_err());
    let mut bad=p["candidates"][0].clone();bad["meaning_graph"][5]["args"][1]=v(5);
    assert!(compile(ptext,&p,&s,&bad,false).is_err());
    let mut bad=p["candidates"][0].clone();bad["meaning_graph"][0]["def"]=json!(true);
    assert!(compile(ptext,&p,&s,&bad,false).is_err());
    let mut bad=p.clone();bad["lexical_bridge"]=json!({});
    assert!(compile(ptext,&bad,&s,&bad["candidates"][0],false).is_err());
 }
 #[test]fn authored_mixed_radix_complete_class_plan_omission_refused(){
    let ptext="A girl that a girl helped gave a book.";let qtext="What did a girl that helped a girl give?";
    let (p,ps)=envelope(ptext,vec![two_girls(false,1)],Some(2),None);
    let(q,qs)=envelope(qtext,vec![two_girls_q()],Some(4),Some(2));
    let pg=compile(ptext,&p,&ps,&p["candidates"][0],false).unwrap();
    let qg=compile(qtext,&q,&qs,&q["candidates"][0],true).unwrap();
    let b=passage_graph("a15-author",ptext,&pg).unwrap();
    let (groups,plans)=product(&qg,&b,"a15-author").unwrap().unwrap();
    assert_eq!(plans.len(),4);assert!(verify_product(&qg,&b,"a15-author",&groups,&plans).is_ok());
    let mut omitted=plans.clone();omitted.pop();assert!(verify_product(&qg,&b,"a15-author",&groups,&omitted).is_err());
    let mut omitted=groups.clone();omitted[0]["candidates"].as_array_mut().unwrap().pop();
    assert!(verify_product(&qg,&b,"a15-author",&omitted,&plans[..2]).is_err());
    let mut altered=plans.clone();altered[0]=altered[1].clone();assert!(verify_product(&qg,&b,"a15-author",&groups,&altered).is_err());
 }
 #[test]fn authored_utf8_geometry_and_resource_refusal(){
    let long=format!("{}.", "a ".repeat(33));
    assert_eq!(input_resource_reason(&long,Q),Some("input_token_budget"));
    assert_eq!(input_resource_reason(P,Q),None);
    let ptext="A girl that helped a boy gave a book.";
    let(p,ps)=envelope(ptext,vec![pg(1)],Some(2),None);let(q,qs)=envelope(Q,vec![qg(1)],Some(4),Some(2));
    let r=propose(ptext,Q,&p,&ps,&q,&qs,G).unwrap();assert_eq!(positive(&r),vec!["a book"]);emit("utf8",&r);
    let text="A girl that helped gave a boy a book.";
    let malformed=graph(4,"give",vec![atom("girl","",vec![v(1)]),atom("boy","",vec![v(6)]),atom("book","",vec![v(8)]),
        atom("give",". agent",vec![v(4),v(1)]),atom("give",". theme",vec![v(4),v(8)]),
        atom("help",". agent",vec![v(3),v(1)]),atom("help",". theme",vec![v(3),v(6)]),
        atom("girl",". nmod",vec![v(1),v(3)])],1,false);
    let(p,ps)=envelope(text,vec![malformed],Some(2),None);
    let r=propose(text,Q,&p,&ps,&q,&qs,G).unwrap();
    assert_eq!(r["passage_graph_diagnostics"][0]["reason"],"relative gap body not exact contiguous learned constituent");
    assert_eq!(r["candidate_pairs"],json!([]));emit("malformed-geometry",&r);
    let text="A girl that a girl helped gave a girl a girl.";
    let many=graph(6,"give",vec![atom("girl","",vec![v(1)]),atom("girl","",vec![v(4)]),atom("girl","",vec![v(8)]),atom("girl","",vec![v(10)]),
        atom("give",". agent",vec![v(6),v(1)]),atom("give",". theme",vec![v(6),v(8)]),atom("give",". recipient",vec![v(6),v(10)]),
        atom("help",". agent",vec![v(5),v(4)]),atom("help",". theme",vec![v(5),v(1)]),atom("girl",". nmod",vec![v(1),v(5)])],1,false);
    let qt="What did a girl that a girl helped give a girl?";
    let mq=graph(8,"give",vec![atom("girl","",vec![v(3)]),atom("girl","",vec![v(6)]),atom("girl","",vec![v(10)]),
        atom("give",". agent",vec![v(8),v(3)]),atom("give",". theme",vec![v(8),gap()]),atom("give",". recipient",vec![v(8),v(10)]),
        atom("help",". agent",vec![v(7),v(6)]),atom("help",". theme",vec![v(7),v(3)]),atom("girl",". nmod",vec![v(3),v(7)])],1,true);
    let(p,ps)=envelope(text,vec![many],Some(2),None);let(q,qs)=envelope(qt,vec![mq],Some(4),Some(2));
    let r=propose(text,qt,&p,&ps,&q,&qs,G).unwrap();
    assert_eq!(r["status"],"unknown_resource_limit");assert_eq!(r["candidate_pairs"],json!([]));
    assert_eq!(r["positive_witnesses_emitted"],0);emit("resource",&r);
 }
 #[test]fn authored_no_wh_prefix_extra_token_or_negative_scope(){
    let (q,s)=envelope(Q,vec![qg(1)],Some(4),Some(2));
    let mut no=s.clone();no["wh_prefixes"]=json!([]);
    assert!(compile(Q,&q,&no,&q["candidates"][0],true).is_err());
    let mut bad=q.clone();bad["token_spans"][3]["end_byte"]=json!(1);
    assert!(compile(Q,&bad,&s,&bad["candidates"][0],true).is_err());
    let mut bad=q["candidates"][0].clone();bad["meaning_graph"][0]["suffix"]=json!(". ccomp");
    assert!(compile(Q,&q,&s,&bad,true).is_err());
    let text="What did a girl that not helped a boy give?";
    let (c,sc)=envelope(text,vec![qg(1)],Some(4),Some(2));
    assert!(compile(text,&c,&sc,&c["candidates"][0],true).is_err());
 }
}
