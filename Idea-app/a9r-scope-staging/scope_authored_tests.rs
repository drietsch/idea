//! Separate synthetic teacher and mechanics. No learner target AST passed.
//! These are authored controls, not blind eval or an English test.
use super::*;

/// Independent physical controller: uses raw object rows, explicit authored
/// reference and geometry/visibility flags, never selector, projection, or AST.
fn teacher(raw:&AuthoredScene, profile:usize, boolean:bool)->Option<Answer>{
    if !raw.complete_existence || !raw.complete_literal_membership{return None;}
    if profile>=6{return None;}
    if profile%2==1&&!raw.complete_visibility{return None;}
    if (profile==2||profile==3)&&(!raw.complete_box_assignments||raw.box_referents.len()!=1){return None;}
    if profile>=4&&(raw.group_referents.len()!=1||!raw.groups.iter().any(|g|g.id==raw.group_referents[0]&&g.complete)){return None;}
    let mut count=0u8;
    for o in &raw.objects{
        if o.shape!=Some(Shape::Circle)||o.color!=Some(Color::Black){continue;}
        // Direct control rules: all, visible, box, visible box, group, visible group.
        let in_area=match profile {
            0|1=>true,
            2|3=>{if !raw.complete_box_assignments||raw.box_referents.len()!=1{return None;}o.box_id?==raw.box_referents[0]},
            4|5=>{if raw.group_referents.len()!=1{return None;}let g=raw.groups.iter().find(|g|g.id==raw.group_referents[0])?;if !g.complete{return None;}g.members.contains(&o.id)},
            _=>return None,
        };
        if !in_area{continue;}
        if profile%2==1{
            if !raw.complete_visibility{return None;}
            if !o.visible?{continue;}
        }
        count+=1;
    }
    Some(if boolean {
        // Several distinct opaque numerical operations, imperative teacher
        // does not access candidate code or behavior tables.
        Answer::Bool(match profile{0=>count==2,1=>count>=1,2=>count<3,3=>count>1,4=>count==0,5=>count<=2,_=>unreachable!()})
    }else{Answer::Count(count)})
}
fn learn(profile:usize,mode:Mode)->(Controller,Policy,usize){
    let mut l=Controller::new(format!("authored-r5-opaque-{profile}-{mode:?}"),mode).unwrap();
    let mut n=0;
    while let Some(w)=l.next(){
        assert!(!l.designs[w.design].reserved);
        let s=l.raw_selected_scene(&w).unwrap();
        let label=teacher(&s,profile,mode==Mode::JointBool);
        l.observe(w,label).unwrap();n+=1;
        assert!(n<=32,"finite authored workload cap");
    }
    assert_eq!(l.status(),Status::Ready,"profile {profile} mode {mode:?}");
    let p=l.activate().unwrap();assert_eq!(l.policy_scope(&p).unwrap(),SCOPES[profile]);(l,p,n)
}
#[test]
fn exact_finite_catalog_and_independent_cell_oracle(){
    let ds=pool();assert_eq!(ds.len(),495);
    assert_eq!(ds.iter().map(|d|d.cells).collect::<BTreeSet<_>>().len(),495);
    assert_eq!(ds.iter().filter(|d|d.reserved).count(),44);
    assert!(!ds[0].reserved);assert_eq!(ds[0].cells,[0;8]);
    let c=nat_catalog();assert_eq!(c.len(),13);
    for mode in [Mode::Count,Mode::JointBool]{
        let l=Controller::new("authored-r5-catalog".into(),mode).unwrap();
        assert_eq!(l.programs.len(),if mode==Mode::Count{6}else{78});
        assert_eq!(l.classes(&l.remaining()).len(),if mode==Mode::Count{6}else{68});
        for (i,d) in ds.iter().enumerate(){for (j,p) in l.programs.iter().enumerate(){
            let n=independent_cell_count(d.cells,p.scope);
            let want=match p.numeric{Numeric::Count=>Answer::Count(n),Numeric::Bool(a)=>Answer::Bool(independent_nat(a)[n as usize])};
            assert_eq!(p.execute(&d.scene),Ok(want));
            assert_eq!(l.signatures[j][i],want);
        }}
    }
}
#[test]
fn active_scope_and_joint_numeric_acquisition_all_authored_profiles(){
    let mut stats=vec![];
    for mode in [Mode::Count,Mode::JointBool]{for profile in 0..6{
        let (l,p,n)=learn(profile,mode);let mut reserved=0;
        for d in &l.designs{
            if d.reserved{reserved+=1;}
            let receipt=l.apply_receipt(&p,&d.scene).unwrap();
            assert_eq!(Some(receipt.answer),teacher(&d.scene.raw,profile,mode==Mode::JointBool));
            l.verify_application(&p,&d.scene,&receipt).unwrap();
        }
        assert_eq!(reserved,44);stats.push((mode,profile,n));
    }}
    println!("AUTHORED_SYNTHETIC_ACQUISITION groups_per_profile={stats:?}; 12x495 replay incl 12x44 reserved authored designs, no human claim");
}
#[test]
fn orthogonal_interventions_preserve_unrelated_values(){
    let mut raw=scene_from_cells([0,0,0,0,0,0,0,2]).unwrap();
    let baseline=raw.clone();let counts=|r:&AuthoredScene|(0..6).map(|p|teacher(r,p,false).unwrap()).collect::<Vec<_>>();
    // Same exact IDs, same literal tuples, same total and visibility, only
    // selected-box allocation changed. Group remains the same.
    raw.objects[0].box_id=Some(1);
    let a=counts(&baseline);let b=counts(&raw);for i in [0,1,4,5]{assert_eq!(a[i],b[i]);}for i in [2,3]{assert_ne!(a[i],b[i]);}
    // Same exact identities, literal, box and group; only visibility changed.
    raw=baseline.clone();raw.objects[0].visible=Some(false);
    let b=counts(&raw);for i in [0,2,4]{assert_eq!(a[i],b[i]);}for i in [1,3,5]{assert_ne!(a[i],b[i]);}
    // Same exact IDs and literal tuples/box/visibility; change group reference
    // from group 1 to an explicitly different group 2. Not a lexical inference.
    raw=baseline.clone();raw.groups.push(Group{id:2,members:vec![1],complete:true});raw.group_referents=vec![2];
    let b=counts(&raw);for i in [0,1,2,3]{assert_eq!(a[i],b[i]);}for i in [4,5]{assert_ne!(a[i],b[i]);}
}
#[test]
fn missing_and_ambiguous_evidence_not_false_or_zero(){
    let base=scene_from_cells([0,0,0,0,0,0,0,2]).unwrap();
    let mut s=base.clone();s.complete_visibility=false;s.objects[0].visible=None;
    let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[0]).unwrap().len(),2);
    for i in [1,3,5]{assert_eq!(scoped_ids(&v,SCOPES[i]),Err(Refusal::IncompleteVisibility));}
    let mut s=base.clone();s.complete_existence=false;let v=authored_seal(s,FILTER).unwrap();
    for p in SCOPES{assert_eq!(scoped_ids(&v,p),Err(Refusal::IncompleteExistence));}
    let mut s=base.clone();s.complete_literal_membership=false;s.objects[0].shape=None;
    let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[0]),Err(Refusal::IncompleteLiteral));
    let mut s=base.clone();s.complete_box_assignments=false;s.objects[0].box_id=None;
    let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[2]),Err(Refusal::IncompleteBox));
    let mut s=base.clone();s.groups.push(Group{id:2,members:s.groups[0].members.clone(),complete:true});s.group_referents=vec![1,2];
    let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[4]),Err(Refusal::UnresolvedGroup));assert_eq!(scoped_ids(&v,SCOPES[5]),Err(Refusal::UnresolvedGroup));
    let mut s=base.clone();s.box_referents=vec![0,1];let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[2]),Err(Refusal::UnresolvedBox));
    let mut s=base.clone();s.groups[0].members.clear();s.groups[0].complete=false;let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[4]),Err(Refusal::IncompleteGroup));
    let mut s=base.clone();s.groups[0].members.clear();let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[4]),Ok(Set::new()));
    let mut s=base;s.objects[0].visible=Some(false);let v=authored_seal(s,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[0]).unwrap().len(),2);assert_eq!(scoped_ids(&v,SCOPES[1]).unwrap().len(),1);
}
#[test]
fn strict_identity_and_projection_tamper_checks(){
    let base=scene_from_cells([0,0,0,0,0,0,0,2]).unwrap();
    let p=project(&base,FILTER).unwrap();let mut wrong=p.clone();wrong.visible.remove(&0);assert!(verify_and_seal(base.clone(),FILTER,wrong).is_err());
    let mut swapped=base.clone();swapped.objects[0].id=8;swapped.groups[0].members[0]=8;assert!(verify_and_seal(swapped,FILTER,p).is_err());
    let mut x=base.clone();x.objects[1].id=x.objects[0].id;assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.groups[0].members.push(99);assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.groups.push(x.groups[0].clone());assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.objects[0].visible=None;assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.objects[0].box_id=Some(3);assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.group_referents=vec![8];assert!(authored_seal(x,FILTER).is_err());
    let mut x=base.clone();x.groups[0].members.push(0);assert!(authored_seal(x,FILTER).is_err());
    let mut x=base;x.objects[0].shape=Some(Shape::Square);let v=authored_seal(x,FILTER).unwrap();assert_eq!(scoped_ids(&v,SCOPES[0]).unwrap().len(),1);
}
#[test]
fn unknown_conflict_correction_and_stale_policy(){
    let mut c=Controller::new("opaque-unknown".into(),Mode::Count).unwrap();
    let w=c.next().unwrap();let count=c.remaining().len();c.observe(w.clone(),None).unwrap();
    assert_eq!(c.remaining().len(),count);assert!(c.observe(w,None).is_err());
    assert!(c.activate().is_err());assert!(c.correct(0,Some(Answer::Count(5))).is_err());
    let (mut c,p,_)=learn(2,Mode::Count);
    let old=c.history[0].clone();let wrong=match old.answer.unwrap(){Answer::Count(n)=>Answer::Count((n+1)%5),_=>unreachable!()};
    let raw=c.designs[old.design].scene.clone();let old_n=c.labels().len();
    c.challenge(old.design,wrong).unwrap();assert_eq!(c.status(),Status::Conflict);assert!(c.apply(&p,&raw).is_err());assert_eq!(c.labels().len(),old_n);
    let conflict=c.history_count()-1;c.correct(conflict,old.answer).unwrap();assert_eq!(c.status(),Status::Ready);assert_eq!(c.labels().len(),old_n);
    assert!(c.correct(conflict,None).is_err());assert!(c.apply(&p,&raw).is_err());
    let new=c.activate().unwrap();assert_eq!(c.apply(&new,&raw).ok(),old.answer);
}
#[test]
fn equivalent_scope_hypotheses_stay_ambiguous(){
    let mut c=Controller::new("opaque-equivalent".into(),Mode::JointBool).unwrap();
    while let Some(w)=c.next(){c.observe(w,Some(Answer::Bool(true))).unwrap();}
    assert_eq!(c.status(),Status::Underdetermined{remaining:6,classes:1});
    assert!(c.activate().is_err());
}
#[test]
fn active_selection_invariance_and_reserved_refusal(){
    let a=Controller::new("opaque-A".into(),Mode::Count).unwrap();
    let mut b=Controller::new("opaque-B".into(),Mode::Count).unwrap();
    let x=a.next().unwrap();let y=b.next().unwrap();
    assert_eq!((x.design,x.cells,x.response_partitions.clone()),(y.design,y.cells,y.response_partitions));
    assert!(b.observe(x,None).is_err());
    let mut w=b.next().unwrap();w.design=b.designs.iter().position(|d|d.reserved).unwrap();w.cells=b.designs[w.design].cells;
    assert!(b.observe(w,None).is_err());
    // Mathematically validate that the next selected witness maximizes exact
    // distinct behavior class elimination, not raw AST count or profile.
    let w=b.next().unwrap();let classes=b.classes(&b.remaining());
    for (i,d) in b.designs.iter().enumerate().filter(|(_,d)|!d.reserved){
        let mut p=BTreeMap::<Answer,usize>::new();for &j in &classes{*p.entry(b.signatures[j][i]).or_default()+=1;}
        assert!(classes.len()-p.values().copied().max().unwrap()<=w.worst_case_elimination);
    }
}

#[test]
fn reserved_counterexample_invalidates_scope_and_exact_receipt(){
    let (mut c,p,_)=learn(4,Mode::Count);
    let design=c.designs.iter().position(|d|d.reserved).unwrap();let scene=c.designs[design].scene.clone();
    let receipt=c.apply_receipt(&p,&scene).unwrap(); c.verify_application(&p,&scene,&receipt).unwrap();
    let mut bad=receipt.clone();bad.members.insert(99);assert!(c.verify_application(&p,&scene,&bad).is_err());
    let right=receipt.answer;
    let wrong=match right{Answer::Count(n)=>Answer::Count((n+1)%5),_=>unreachable!()};
    assert!(c.challenge_reserved(&p,design,&scene,right).is_err());
    // An authored separate contrary feedback invalidates a unique program.
    c.challenge_reserved(&p,design,&scene,wrong).unwrap();
    assert_eq!(c.status(),Status::NoCompatible);assert!(c.verify_application(&p,&scene,&receipt).is_err());
    assert!(c.activate().is_err());assert!(c.challenge_reserved(&p,design,&scene,wrong).is_err());
    let i=c.history_count()-1;c.correct(i,Some(right)).unwrap();
    assert_eq!(c.status(),Status::Ready);let p2=c.activate().unwrap();assert!(c.apply(&p,&scene).is_err());
    c.verify_application(&p2,&scene,&c.apply_receipt(&p2,&scene).unwrap()).unwrap();
}
