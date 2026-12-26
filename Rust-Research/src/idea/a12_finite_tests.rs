//! Fixed authored 19,180-row finite oracle, producer + independent verifier.
use super::{a12_finite_core as core,a12_finite_verify as verify};
use serde_json::{json,Value};
fn members(s:&str)->Vec<String>{vec![format!("{s}0"),format!("{s}1")]}
fn term(s:&str,i:usize)->Value{json!({"kind":"const","sort":s,"id":format!("{s}{i}")})}
fn var(n:u32)->Value{json!({"kind":"var","binder":n})}
fn atom(r:&str,args:Vec<Value>)->Value{json!({"op":"atom","relation":r,"args":args})}
fn domain(s:&str)->Value{json!({"members":members(s),"complete":true})}
fn sig(r:&str,sorts:&[&str])->Value{json!({"id":r,"arguments":sorts.iter().enumerate().map(|(i,s)|json!({"position":i,"sort":s,"role":format!("role{i}")})).collect::<Vec<_>>()})}
fn fact(r:&str,values:Vec<String>,truth:bool)->Value{json!({"atom":{"relation":r,"args":values},"truth":truth,"extent":if truth{"witnessed_positive"}else{"declared_complete_negative"}})}
fn req(domains:Value,signatures:Vec<Value>,observations:Vec<Value>,f:Value)->Value{
 json!({"schema":"idea-a12-finite-request-v1","snapshot":{"schema":"idea-a12-authored-typed-snapshot-v1","scope_contract":"caller_attested_authored_fixture_only","world_id":"fixture","extent_id":"scope","revision":0,"domains":domains,"signatures":signatures,"observations":observations},"formula":f})
}
fn t_idx(mut n:usize,k:usize)->Vec<usize>{let mut a=vec![0;k];for i in(0..k).rev(){a[i]=n&1;n>>=1;}a}
fn terms(t:&[usize])->Vec<Value>{t.iter().map(|i|term("entity",*i)).collect()}
fn ids(t:&[usize])->Vec<String>{t.iter().map(|i|format!("entity{i}")).collect()}
fn idx(t:&[usize])->usize{t.iter().fold(0,|a,b|2*a+*b)}
fn check(q:&Value,answer:Option<bool>){
 let receipt=core::evaluate(q,"fixture-book").unwrap();assert_eq!(receipt["answer"],json!(answer));
 assert_eq!(receipt["status"],match answer{Some(true)=>"conditional_true",Some(false)=>"conditional_false",None=>"abstain_unresolved_evidence"});
 assert_eq!(receipt["world_commitment"],false);assert_eq!(verify::verify(q,"fixture-book",&receipt).unwrap()["answer"],json!(answer));
}
#[test]fn complete_directed_and_ternary_order(){
 let mut rows=0;let mut contrasting=0;
 for k in[2,3]{
  let tuples=1usize<<k;
  for table in 0..(1usize<<tuples){
   let facts=(0..tuples).map(|i|fact("rel",ids(&t_idx(i,k)),table&(1<<i)!=0)).collect::<Vec<_>>();
   for target in 0..tuples{
    let t=t_idx(target,k);let mut rev=t.clone();rev.swap(k-2,k-1);
    let a=table&(1<<target)!=0;let b=table&(1<<idx(&rev))!=0;if a!=b{contrasting+=1;}
    for(t,answer)in[(&t,a),(&rev,b)]{check(&req(json!({"entity":domain("entity")}),vec![sig("rel",&vec!["entity";k])],facts.clone(),atom("rel",terms(t))),Some(answer));rows+=1;}
   }
  }
 }assert_eq!((rows,contrasting),(4224,528));
}
#[test]fn same_event_not_pooled_roles(){
 let mut rows=0;let mut contrasting=0;let roles=["r0","r1","r2"];
 for e0 in 0..8{for e1 in 0..8{
  let tuples=[t_idx(e0,3),t_idx(e1,3)];let mut fs=Vec::new();
  for(e,t)in tuples.iter().enumerate(){for(i,r)in roles.iter().enumerate(){for v in 0..2{fs.push(fact(r,vec![format!("event{e}"),format!("entity{v}")],t[i]==v));}}}
  for i in 0..8{
   let t=t_idx(i,3);let same=tuples.contains(&t);let pooled=(0..3).all(|j|tuples.iter().any(|e|e[j]==t[j]));if same!=pooled{contrasting+=1;}
   let and_same=json!({"op":"and","items":roles.iter().enumerate().map(|(j,r)|atom(r,vec![var(0),term("entity",t[j])])).collect::<Vec<_>>()});
   let f0=json!({"op":"exists","binder":0,"sort":"event","body":and_same});
   let f1=json!({"op":"and","items":roles.iter().enumerate().map(|(j,r)|json!({"op":"exists","binder":j,"sort":"event","body":atom(r,vec![var(j as u32),term("entity",t[j])])})).collect::<Vec<_>>()});
   for(f,a)in[(f0,same),(f1,pooled)]{check(&req(json!({"entity":domain("entity"),"event":domain("event")}),roles.iter().map(|r|sig(r,&["event","entity"])).collect(),fs.clone(),f),Some(a));rows+=1;}
  }
 }}
 assert_eq!((rows,contrasting),(1024,96));
}
fn partial(mut code:usize,n:usize)->Vec<Option<bool>>{let mut o=vec![None;n];for i in(0..n).rev(){o[i]=match code%3{0=>None,1=>Some(false),_=>Some(true)};code/=3;}o}
fn quant(k:usize,op:&str)->Value{
 let mut f=atom("rel",(0..k).map(|i|var(i as u32)).collect());for i in(0..k).rev(){f=json!({"op":op,"binder":i,"sort":"entity","body":f});}f
}
#[test]fn all_partial_completions_and_correlation(){
 let mut rows=0;let mut unknown=0;let mut correlations=0;
 for k in[2,3]{let n=1usize<<k;for code in 0..3usize.pow(n as u32){
  let p=partial(code,n);let fs=p.iter().enumerate().filter_map(|(i,v)|v.map(|truth|fact("rel",ids(&t_idx(i,k)),truth))).collect::<Vec<_>>();
  let ex=if p.contains(&Some(true)){Some(true)}else if p.contains(&None){None}else{Some(false)};
  let all=if p.contains(&Some(false)){Some(false)}else if p.contains(&None){None}else{Some(true)};
  for(f,a)in[(quant(k,"exists"),ex),(quant(k,"all"),all)]{check(&req(json!({"entity":domain("entity")}),vec![sig("rel",&vec!["entity";k])],fs.clone(),f),a);rows+=1;if a.is_none(){unknown+=1;}}
  if k==2{for i in 0..4{let a=atom("rel",terms(&t_idx(i,2)));let b=json!({"op":"not","body":a.clone()});for(op,v)in[("or",true),("and",false)]{
   check(&req(json!({"entity":domain("entity")}),vec![sig("rel",&["entity","entity"])],fs.clone(),json!({"op":op,"items":[a.clone(),b.clone()]})),Some(v));correlations+=1;}}}
 }}assert_eq!((rows,unknown,correlations),(13284,540,648));
}
#[test]fn incomplete_conflict_stale_and_wrong_sort(){
 let a=atom("rel",vec![term("entity",0),term("entity",1)]);let base=req(json!({"entity":domain("entity")}),vec![sig("rel",&["entity","entity"])],vec![],a);
 let mut q=base.clone();q["snapshot"]["domains"]["entity"]["complete"]=json!(false);let r=core::evaluate(&q,"gen").unwrap();assert_eq!(r["status"],"abstain_incomplete_domain");assert!(verify::verify(&q,"gen",&r).is_ok());
 q=base.clone();q["snapshot"]["observations"]=json!([fact("rel",vec!["entity0".into(),"entity1".into()],true),fact("rel",vec!["entity0".into(),"entity1".into()],false)]);
 let r=core::evaluate(&q,"gen").unwrap();assert_eq!(r["status"],"abstain_conflicting_evidence");assert!(r["answer"].is_null());assert!(verify::verify(&q,"gen",&r).is_ok());assert!(verify::verify(&q,"new-gen",&r).is_err());
 q=base.clone();q["formula"]["args"][1]["sort"]=json!("event");assert!(core::evaluate(&q,"gen").is_err());
 q=base.clone();q["snapshot"]["signatures"][0]["arguments"][1]["position"]=json!(0);assert!(core::evaluate(&q,"gen").is_err());
 let mut r=core::evaluate(&base,"gen").unwrap();r["proof"]["completion_count"]=json!(9);assert!(verify::verify(&base,"gen",&r).is_err());
}
#[test]fn empty_domain_no_existential_import_and_resource_cap(){
 for(op,expected)in[("exists",false),("all",true)]{check(&req(json!({"entity":{"members":[],"complete":true}}),vec![sig("rel",&["entity"])],vec![],quant(1,op)),Some(expected));}
 let q=req(json!({"entity":{"members":["a","b","c","d"],"complete":true}}),vec![sig("rel",&["entity","entity"])],vec![],quant(2,"exists"));
 let r=core::evaluate(&q,"gen").unwrap();assert_eq!(r["status"],"abstain_resource_limit");assert!(r["proof"].is_null());assert!(verify::verify(&q,"gen",&r).is_ok());
}
