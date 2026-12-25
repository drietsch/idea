//! Authored prospective evaluator-reference controls, NOT IDEA implementation.
//! No NLVR text/scene/label, EWT prior, Store or production learner access.
//! These tests describe finite combinatorial and projection invariants only.
//! Production tests must call actual Store/API plus independent original-source checker.
#![cfg(test)]
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Object { index: u16, tag_a: bool, tag_b: bool }
type Scene = Vec<Vec<Object>>;
type Id = (usize, u16);
fn fixture() -> Scene {
    // Authored, opaque attributes, total 9 objects; six match both attributes.
    vec![
        vec![Object{index:0,tag_a:true,tag_b:true},Object{index:1,tag_a:true,tag_b:true},Object{index:2,tag_a:true,tag_b:false}],
        vec![Object{index:0,tag_a:true,tag_b:true},Object{index:1,tag_a:true,tag_b:true},Object{index:2,tag_a:false,tag_b:true}],
        vec![Object{index:0,tag_a:true,tag_b:true},Object{index:1,tag_a:true,tag_b:true},Object{index:2,tag_a:false,tag_b:false}],
    ]
}
// Oracle reference direct scan. Production would instead validate source schema,
// exact provenance/completeness and independently replay all attributes and IDs.
fn direct(scene:&Scene,max_box:usize,max_scene:usize)->Result<BTreeSet<Id>,&'static str>{
    if scene.len()!=3{return Err("three boxes required")}
    let mut total=0usize; let mut seen=BTreeSet::new(); let mut selected=BTreeSet::new();
    for (b,objects) in scene.iter().enumerate(){
        if objects.len()>max_box{return Err("box bound")}
        total=total.checked_add(objects.len()).ok_or("overflow")?;
        if total>max_scene{return Err("scene bound")}
        for o in objects {
            let id=(b,o.index);
            if !seen.insert(id){return Err("duplicate object")}
            if o.tag_a && o.tag_b {selected.insert(id);}
        }
    }
    Ok(selected)
}
// Independent index-oriented membership oracle; equal cardinality not enough.
fn index_oracle(scene:&Scene)->BTreeSet<Id>{
    let a:BTreeSet<_>=scene.iter().enumerate().flat_map(|(b,objects)|objects.iter().filter(|o|o.tag_a).map(move|o|(b,o.index))).collect();
    let c:BTreeSet<_>=scene.iter().enumerate().flat_map(|(b,objects)|objects.iter().filter(|o|o.tag_b).map(move|o|(b,o.index))).collect();
    a.intersection(&c).copied().collect()
}

#[test] fn complete_membership_and_bounds(){
    let s=fixture();
    let a=direct(&s,3,9).unwrap();
    assert_eq!(a.len(),6); // do not truncate to prior 4-object domain.
    assert_eq!(a,index_oracle(&s));
    assert!(direct(&s,3,8).is_err());
    assert!(direct(&s,2,9).is_err());
    assert!(direct(&s[..2].to_vec(),3,9).is_err());
    let mut s4=s.clone();s4.push(vec![]);assert!(direct(&s4,3,9).is_err());
    let mut dup=s.clone();dup[0][1].index=0;assert!(direct(&dup,3,9).is_err());
    let mut zero=s.clone();for b in &mut zero{for o in b{o.tag_b=false;}};
    assert!(direct(&zero,3,9).unwrap().is_empty());
    let mut alt=s.clone();alt[0][0].tag_b=false;alt[0][2].tag_b=true;
    let x=direct(&alt,3,9).unwrap();assert_eq!(a.len(),x.len());assert_ne!(a,x);
}

// Finite grammar specification: explicit arithmetic, not learned language values.
// A real producer must enumerate all candidates from typed ASTs; this oracle
// independently constructs the expected distinct behavior sets.
type Behavior=Vec<bool>;
fn count_oracle(m:usize)->BTreeSet<Behavior>{
    let mut r=BTreeSet::from([vec![false;m+1],vec![true;m+1]]);
    for k in 0..=m {
        r.insert((0..=m).map(|n|n==k).collect());
        r.insert((0..=m).map(|n|n<k).collect());
        r.insert((0..=m).map(|n|n<=k).collect());
        r.insert((0..=m).map(|n|n>k).collect());
        r.insert((0..=m).map(|n|n>=k).collect());
    }
    r
}
fn agree<'a>(pool:&'a BTreeSet<Behavior>,obs:&[(usize,Option<bool>)])->Vec<&'a Behavior>{
    pool.iter().filter(|h|obs.iter().all(|(n,y)|h.get(*n).is_some_and(|p|y.is_none_or(|v|*p==v)))).collect()
}
#[test] fn exhaustive_finite_equivalence_and_refusals(){
    let pool=count_oracle(9);
    assert_eq!(pool.len(),28); // 8 interior points + 18 nontrivial cuts + 2 constants.
    assert!(pool.iter().all(|v|v.len()==10));
    assert_eq!(agree(&pool,&[(0,None)]).len(),pool.len());
    assert!(agree(&pool,&[(2,Some(false)),(2,Some(true))]).is_empty());
    assert!(agree(&pool,&[(10,Some(true))]).is_empty());
    assert!(agree(&pool,&[(0,Some(false)),(2,Some(false))]).len()>1);
    // Authored hidden-controller outcomes, not an English surface-to-number map.
    let hidden=|n:usize| {let mut events=0;for _ in 0..n{events+=1;} events>=3};
    let complete:Vec<_>=(0..=9).map(|n|(n,Some(hidden(n)))).collect();
    let found=agree(&pool,&complete);assert_eq!(found.len(),1);
    assert_eq!(found[0],&(0..=9).map(hidden).collect::<Vec<_>>());
    // A changed bound cannot silently reuse the ten-place receipt.
    assert_ne!(count_oracle(10),pool);
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Row { group: &'static str, row: &'static str, count:usize }
fn choose(rows:&[Row],used:&BTreeSet<&str>,survivors:&[&Behavior])->Option<Row>{
    let mut best:Option<(usize,Row)>=None;
    for r in rows.iter().filter(|r|!used.contains(r.group)) {
        // Independent selection specification: no feedback values in request.
        if survivors.iter().any(|b|r.count>=b.len()){return None}
        let t=survivors.iter().filter(|h|h[r.count]).count();
        let utility=t.min(survivors.len()-t);
        if utility==0{continue}
        if best.as_ref().is_none_or(|(u,old)|utility>*u || (utility==*u && r<old)){
            best=Some((utility,r.clone()));
        }
    }
    best.map(|(_,r)|r)
}
#[test] fn label_blind_distinct_group_selection_and_opaque_key(){
    let rows=vec![Row{group:"a9n-authored-g0",row:"a9n-authored-r0",count:2},Row{group:"a9n-authored-g0",row:"a9n-authored-r1",count:8},Row{group:"a9n-authored-g1",row:"a9n-authored-r2",count:4},Row{group:"a9n-authored-g2",row:"a9n-authored-r3",count:0}];
    let pool=count_oracle(9);let all=agree(&pool,&[]);
    let mut used=BTreeSet::new();let first=choose(&rows,&used,&all).unwrap();used.insert(first.group);
    let second=choose(&rows,&used,&all).unwrap();assert_ne!(first.group,second.group);
    let bindings=BTreeMap::from([("a9n-opaque-surface-x",pool.clone()),("a9n-opaque-surface-y",pool.clone())]);
    assert_eq!(bindings["a9n-opaque-surface-x"],bindings["a9n-opaque-surface-y"]);
}

// Future integration tests MUST add original source byte/identity and exact EWT
// support verification, unknown input-field rejection, semantic binding refusals,
// immutable correction/invalidation, Grafeo cold replay and physical/logical audits.
