//! A9v exact owner-occurrence predicates. Source and candidate occurrence IDs
//! are deliberately erased only AFTER exact role inventory validation. This
//! module grants no catalogue authority, lexical admission or English meaning;
//! callers must verify full source receipts and a complete runtime path/tree.
//! Candidate matching is an additional complete-star constraint, never an edge
//! constructor, search-pruning rule or license to discard weak competitors.
use super::a9r_catalog::{Incoming, Shape, OpenPort, Lexical};
use super::a9t_star::{Context, StarEntry};
use super::a9u_compose::{Instance, PathAlternative, Tree};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) type OwnerResult<T> = Result<T, &'static str>;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum OwnerRole {
    Vertex { center:usize, shape:Shape, context:Context },
    Incoming { center:usize, relation:String, endpoint_shape:Shape,
        child_before_head:bool, adjacent:bool, context:Context },
    Outbound { center:usize, relation:String, endpoint_shape:Shape,
        child_before_head:bool, adjacent:bool, context:Context },
}
impl OwnerRole {
    fn context(&self)->&Context {
        match self { Self::Vertex{context,..}|Self::Incoming{context,..}|Self::Outbound{context,..}=>context }
    }
    fn center_kind(&self)->(usize,u8) {
        match self { Self::Vertex{center,..}=>(*center,0),Self::Incoming{center,..}=>(*center,1),Self::Outbound{center,..}=>(*center,2) }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnerObservation {
    pub(crate) role:OwnerRole,
    pub(crate) owner_id:String,
    pub(crate) component_id:String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct OwnerGroup {
    pub(crate) variant_id:String,
    pub(crate) arity:usize,
    pub(crate) alignment:String,
    pub(crate) roles:Vec<OwnerRole>,
}
pub(crate) type OwnerPartition=Vec<OwnerGroup>;

fn meta(c:&Context)->OwnerResult<(&str,usize,usize,&'static str)> {
    match c {
        Context::Wrapper{variant_id,ordinal,arity,virtual_component}
            if !variant_id.is_empty()&&(2..=4).contains(arity)&&ordinal<arity =>
            Ok((variant_id,*ordinal,*arity,if *virtual_component{"virtual_replace_whole"}else{"exact_partition"})),
        _=>Err("owner role lacks valid wrapper context"),
    }
}
// serde_json::Value object maps use ordered keys in the pinned workspace;
// sorting serialized UTF-8 compact objects makes the normalization independent
// of Rust field declaration order and equivalent to the scanner's JSON sort.
fn key(x:&impl Serialize)->OwnerResult<Vec<u8>> {
    serde_json::to_value(x).and_then(|v|serde_json::to_vec(&v)).map_err(|_|"owner serialization failed")
}
fn canonical_sort<T:Serialize>(xs:&mut Vec<T>)->OwnerResult<()> {
    let keys=xs.iter().map(key).collect::<OwnerResult<Vec<_>>>()?;
    let old=std::mem::take(xs);
    let mut pairs=keys.into_iter().zip(old).collect::<Vec<_>>();
    pairs.sort_by(|a,b|a.0.cmp(&b.0));
    *xs=pairs.into_iter().map(|(_,x)|x).collect();
    Ok(())
}
fn check_expected_roles(expected:&[OwnerRole])->OwnerResult<()> {
    let mut unique=BTreeSet::new();
    for r in expected {
        meta(r.context())?;
        let (c,k)=r.center_kind();
        // Runtime mapped vertices are bounded 1..=4; source projection uses
        // source-relative IDs only inside verified receipts, not in role atoms.
        if c>=4 || (k!=2&&!unique.insert((c,k))) {return Err("invalid/duplicate singleton role")}
        match r {
            OwnerRole::Vertex{shape,..}|OwnerRole::Incoming{endpoint_shape:shape,..}|OwnerRole::Outbound{endpoint_shape:shape,..}=>{
                if shape.upos.is_empty()||shape.xpos.is_empty(){return Err("invalid role shape")}
            }
        }
        match r {
            OwnerRole::Incoming{relation,..}|OwnerRole::Outbound{relation,..}
                if relation.is_empty()||relation=="root"=>return Err("invalid open role relation"),
            _=>{}
        }
    }
    Ok(())
}
/// Uses the independent expected role multiset as an inventory commitment.
/// Repeated role observations can refer to the SAME physical component in
/// different stars, not to the same component twice at one center/role kind.
/// Each owner's ordinal identifies exactly one physical component, and the
/// same component cannot alias two distinct owners or two ordinals.
pub(crate) fn canonical_partition(expected:&[OwnerRole], observed:&[OwnerObservation])->OwnerResult<OwnerPartition> {
    check_expected_roles(expected)?;
    let mut e=expected.to_vec();
    let mut a=observed.iter().map(|x|x.role.clone()).collect::<Vec<_>>();
    e.sort();a.sort();
    if e!=a{return Err("owner role inventory mismatch")}
    let mut groups=BTreeMap::<String,OwnerGroup>::new();
    let mut ordinals=BTreeMap::<(String,usize),String>::new();
    let mut components=BTreeMap::<String,(String,usize)>::new();
    let mut locations=BTreeSet::new();
    for x in observed {
        if x.owner_id.is_empty()||x.component_id.is_empty(){return Err("missing physical occurrence identity")}
        let (id,ordinal,arity,alignment)=meta(x.role.context())?;
        let g=groups.entry(x.owner_id.clone()).or_insert_with(||OwnerGroup{variant_id:id.into(),arity,alignment:alignment.into(),roles:vec![]});
        if g.variant_id!=id||g.arity!=arity||g.alignment!=alignment{return Err("owner metadata conflict")}
        if let Some(old)=ordinals.insert((x.owner_id.clone(),ordinal),x.component_id.clone()) {
            if old!=x.component_id{return Err("one owner ordinal aliases different components")}
        }
        let pos=(x.owner_id.clone(),ordinal);
        if let Some(old)=components.insert(x.component_id.clone(),pos.clone()){
            if old!=pos{return Err("one component aliases different owners or ordinals")}
        }
        if !locations.insert((x.role.center_kind(),x.component_id.clone())){return Err("duplicate component at same role location")}
        g.roles.push(x.role.clone());
    }
    let mut out=groups.into_values().collect::<Vec<_>>();
    for g in &mut out{canonical_sort(&mut g.roles)?}
    canonical_sort(&mut out)?;
    Ok(out)
}
/// Verifies canonical source predicate structure and full role inventory. The
/// source audit must independently validate actual component IDs and ownership
/// receipts; this normalized predicate has intentionally erased those IDs.
pub(crate) fn validate_partition(expected:&[OwnerRole], partition:&OwnerPartition)->OwnerResult<()> {
    let mut observations=Vec::new();
    for (i,g) in partition.iter().enumerate(){
        if g.roles.is_empty(){return Err("empty owner group")}
        for role in &g.roles{
            let (variant,ord,arity,alignment)=meta(role.context())?;
            if variant!=g.variant_id||arity!=g.arity||alignment!=g.alignment{return Err("group metadata mismatch")}
            observations.push(OwnerObservation{role:role.clone(),owner_id:i.to_string(),component_id:format!("{i}:{ord}")});
        }
    }
    if &canonical_partition(expected,&observations)?!=partition{return Err("noncanonical owner partition")}
    Ok(())
}
pub(crate) fn matches_partition(expected:&[OwnerRole], partition:&OwnerPartition, observed:&[OwnerObservation])->OwnerResult<bool>{
    validate_partition(expected,partition)?;
    Ok(&canonical_partition(expected,observed)?==partition)
}

fn vertex_role(center:usize,shape:Shape,context:Context)->OwnerRole {OwnerRole::Vertex{center,shape,context}}
fn port_role(center:usize,incoming:bool,port:&OpenPort,context:Context)->OwnerRole {
    if incoming{OwnerRole::Incoming{center,relation:port.relation.clone(),endpoint_shape:port.endpoint_shape.clone(),child_before_head:port.child_before_head,adjacent:port.adjacent,context}}
    else{OwnerRole::Outbound{center,relation:port.relation.clone(),endpoint_shape:port.endpoint_shape.clone(),child_before_head:port.child_before_head,adjacent:port.adjacent,context}}
}
fn open_port(relation:&str,shape:&Shape,before:bool,adjacent:bool)->OpenPort{
    OpenPort{state:"open".into(),relation:relation.into(),endpoint_shape:shape.clone(),child_before_head:before,adjacent}
}
/// Derive full role inventory from the legacy typed projected body. Includes
/// plain roles here for full descriptor comparison; only wrapper roles form the
/// new owner partition. Root and consumed edges are not additional open roles.
fn full_expected(entry:&StarEntry)->OwnerResult<Vec<OwnerRole>> {
    let n=entry.body.vertices.len();
    if !(1..=4).contains(&n)||entry.contexts.len()!=n||entry.incoming_contexts.len()!=n||entry.outbound_contexts.len()!=n{return Err("invalid typed fragment role lengths")}
    let mut out=vec![];
    if !entry.body.complete_basic_stars_only||entry.body.scope!="unresolved"||entry.body.semantic_claim||entry.body.edges.len()!=n-1{return Err("invalid fragment body contract")}
    let mut internal=BTreeMap::new();
    for e in &entry.body.edges{
        if e.child>=n||e.head>=n||e.child==e.head||e.relation=="root"||e.relation.is_empty()||internal.insert(e.child,(e.head,e.relation.as_str())).is_some(){return Err("invalid fragment edge inventory")}
    }
    let mut orders=BTreeSet::new();
    for o in &entry.body.order_pairs{
        if o.before>=o.after||o.after>=n||!orders.insert((o.before,o.after)){return Err("invalid fragment order inventory")}
    }
    if orders.len()!=n*(n-1)/2{return Err("incomplete fragment order inventory")}
    for start in 0..n{
        let mut i=start;let mut seen=BTreeSet::new();
        while let Some((head,_))=internal.get(&i){
            if !seen.insert(i){return Err("cyclic fragment edge inventory")}
            i=*head;
        }
    }
    let mut roots=0;
    for (i,v) in entry.body.vertices.iter().enumerate(){
        if v.vertex!=i||entry.outbound_contexts[i].len()!=v.outbound_open.len()||v.outbound_state!=if v.outbound_open.is_empty(){"closed_complete_basic_star"}else{"open"}{return Err("invalid typed fragment vertex roles")}
        match &v.incoming{
            Incoming::Root{relation}=>{roots+=1;if roots>1||relation!="root"||internal.contains_key(&i){return Err("invalid fragment root")}},
            Incoming::Consumed{head_vertex,relation} if internal.get(&i)==Some(&(*head_vertex,relation.as_str()))=>{},
            Incoming::Open{relation,..} if !relation.is_empty()&&relation!="root"&&!internal.contains_key(&i)=>{},
            _=>return Err("invalid fragment parent commitment"),
        }
        match &v.lexical{
            Lexical::Literal{..}=>{},
            Lexical::Slot{slot} if entry.body.abstraction=="abstract"&&*slot==i&&!v.protected&&matches!(entry.contexts[i],Context::Plain)&&matches!(v.shape.upos.as_str(),"NOUN"|"ADJ")=>{},
            _=>return Err("invalid fragment lexical guard"),
        }
        out.push(vertex_role(i,v.shape.clone(),entry.contexts[i].clone()));
        match (&v.incoming,&entry.incoming_contexts[i]){
            (Incoming::Open{relation,endpoint_shape,child_before_head,adjacent},Some(ctx))=>out.push(port_role(i,true,&open_port(relation,endpoint_shape,*child_before_head,*adjacent),ctx.clone())),
            (Incoming::Root{..}|Incoming::Consumed{..},None)=>{},
            _=>return Err("invalid typed fragment incoming role"),
        }
        for (port,ctx) in v.outbound_open.iter().zip(&entry.outbound_contexts[i]){
            if port.state!="open"{return Err("invalid typed fragment outgoing state")}
            out.push(port_role(i,false,port,ctx.clone()));
        }
    }
    Ok(out)
}
pub(crate) fn expected_wrapper_roles(entry:&StarEntry)->OwnerResult<Vec<OwnerRole>>{
    Ok(full_expected(entry)?.into_iter().filter(|r|!matches!(r.context(),Context::Plain)).collect())
}

/// Reconstruct physical ownership from a complete, verified candidate path,
/// and complete stars from its full tree. Wrapper owner ID is the position of
/// the selected parent choice, not its variant or spelling. Exact spans,
/// ordinals and alignment are rechecked; virtual alignment remains diagnostic.
/// Caller must also authenticate the original path inventory and catalogue
/// witness support. Returns false when a valid complete placement disagrees
/// with its local owner predicate; malformed inventories fail closed.
pub(crate) fn match_complete_placement(entry:&StarEntry, partition:&OwnerPartition,
    instance:&Instance, tree:&Tree, path:&PathAlternative)->OwnerResult<bool>{
    let n=path.components.len();let m=&instance.mapping;let k=entry.body.vertices.len();
    if path.unresolved||tree.path_id!=path.path_id||!(1..=16).contains(&n)||tree.span_indices.len()!=n||tree.class_ids.len()!=n||tree.root>=n||tree.edges.len()!=n-1||m.len()!=k||instance.class_ids.len()!=k||m.iter().any(|&p|p>=n)||m.windows(2).any(|p|p[0]>=p[1]){return Err("invalid complete placement inventory")}
    if !entry.body.complete_basic_stars_only||entry.body.semantic_claim||entry.body.scope!="unresolved"{return Err("invalid typed star scope")}
    let mut parents=vec![None;n];
    for e in &tree.edges {
        if e.child>=n||e.head>=n||e.child==e.head||e.child==tree.root||e.relation.is_empty()||e.relation=="root"||parents[e.child].replace((e.head,e.relation.as_str())).is_some(){return Err("invalid complete tree edges")}
    }
    for i in 0..n {
        let mut j=i;let mut seen=BTreeSet::new();
        while j!=tree.root{
            if !seen.insert(j){return Err("cycle in complete tree")}
            j=parents[j].ok_or("missing complete tree edge")?.0;
        }
    }
    let mut selected=Vec::with_capacity(n);
    let mut owners=Vec::with_capacity(n);
    let mut last_end=0;
    let mut span_ids=BTreeSet::new();
    for (i,c) in path.choices.iter().enumerate(){
        if c.unresolved_reason.is_some()||c.start>=c.end||c.start<last_end||!span_ids.insert(c.span_index){return Err("invalid physical parent span")}
        last_end=c.end;
        let arity=c.ownership.len();
        let plain=c.alignment=="plain";
        let virt=c.alignment=="virtual_replace_whole";
        if (plain&&(arity!=1||c.variant_id.is_some()))||(!plain&&(!(2..=4).contains(&arity)||c.variant_id.as_ref().is_none_or(String::is_empty)||(!virt&&c.alignment!="exact_partition"))){return Err("invalid physical parent choice")}
        let mut end=c.start;
        for (ord,o) in c.ownership.iter().enumerate(){
            let p=selected.len();
            if p>=n||tree.span_indices[p]!=c.span_index||o.ordinal!=ord||o.virtual_component!=virt{return Err("invalid path component ownership")}
            if virt {
                if o.raw_start.is_some()||o.raw_end.is_some(){return Err("virtual owner has fabricated offsets")}
            } else {
                if o.raw_start!=Some(end)||o.raw_end.is_none_or(|x|x<=end||x>c.end){return Err("invalid exact owner partition")}
                end=o.raw_end.unwrap();
            }
            let expected=if plain{Context::Plain}else{Context::Wrapper{variant_id:c.variant_id.clone().unwrap(),ordinal:ord,arity,virtual_component:virt}};
            let classes=&path.components[p];
            let mut candidates=classes.iter().filter(|x|x.class_id==tree.class_ids[p]);
            let x=candidates.next().ok_or("missing selected lexical class")?;
            if candidates.next().is_some()||x.span_index!=c.span_index||x.context!=expected{return Err("selected class ownership conflict")}
            selected.push(x);owners.push(i);
        }
        if !virt&&end!=c.end{return Err("incomplete exact parent span")}
    }
    if selected.len()!=n{return Err("incomplete physical component path")}
    let shape=|p:usize|Shape{upos:selected[p].upos.clone(),xpos:selected[p].xpos.clone(),feats:selected[p].feats.clone()};
    let context=|p:usize|selected[p].context.clone();
    let full_expected=full_expected(entry)?;
    let expected=full_expected.iter().filter(|r|!matches!(r.context(),Context::Plain)).cloned().collect::<Vec<_>>();
    validate_partition(&expected,partition)?;
    let mut roles=Vec::new();
    let mut observations=Vec::new();
    let mut add=|r:OwnerRole,p:usize|{
        if !matches!(r.context(),Context::Plain){observations.push(OwnerObservation{role:r.clone(),owner_id:owners[p].to_string(),component_id:p.to_string()})}
        roles.push(r);
    };
    for (i,v) in entry.body.vertices.iter().enumerate(){
        let p=m[i];
        if instance.class_ids[i]!=tree.class_ids[p]{return Ok(false)}
        if v.shape!=shape(p)||entry.contexts[i]!=context(p){return Ok(false)}
        match &v.lexical{Lexical::Literal{lemma_sha256} if lemma_sha256!=&selected[p].lemma_sha256=>return Ok(false),Lexical::Slot{slot} if *slot!=i||v.protected||!matches!(context(p),Context::Plain)=>return Ok(false),_=>{}}
        add(vertex_role(i,shape(p),context(p)),p);
        match (&v.incoming,parents[p]){
            (Incoming::Root{relation},None) if relation=="root"=>{},
            (Incoming::Consumed{head_vertex,relation},Some((head,r))) if m.get(*head_vertex)==Some(&head)&&relation==r=>{},
            (Incoming::Open{..},Some((head,r))) if !m.contains(&head)=>{
                add(port_role(i,true,&open_port(r,&shape(head),p<head,p.abs_diff(head)==1),context(head)),head);
            },
            _=>return Ok(false),
        }
        for (child,par) in parents.iter().enumerate(){
            if let Some((head,r))=par{
                if *head!=p{continue}
                if let Some(local)=m.iter().position(|&x|x==child){
                    if !entry.body.edges.iter().any(|e|e.head==i&&e.child==local&&e.relation==*r){return Ok(false)}
                }else{add(port_role(i,false,&open_port(r,&shape(child),child<p,child.abs_diff(p)==1),context(child)),child)}
            }
        }
    }
    for e in &entry.body.edges{
        if e.child>=k||e.head>=k||parents[m[e.child]]!=Some((m[e.head],e.relation.as_str())){return Ok(false)}
    }
    for op in &entry.body.order_pairs{
        if op.before>=k||op.after>=k||m[op.before]>=m[op.after]||(m[op.before].abs_diff(m[op.after])==1)!=op.adjacent{return Ok(false)}
    }
    let mut a=roles;let mut e=full_expected;a.sort();e.sort();
    if a!=e{return Ok(false)}
    matches_partition(&expected,partition,&observations)
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::a9r_catalog::{FragmentBody,Support,Vertex};
    use super::super::a9u_compose::{ComponentClass,ComponentOwnership,ParentChoice,TreeEdge};
    fn shape()->Shape{Shape{upos:"X".into(),xpos:"X".into(),feats:BTreeMap::new()}}
    fn ctx(ord:usize,virt:bool)->Context{Context::Wrapper{variant_id:"authored-variant".into(),ordinal:ord,arity:2,virtual_component:virt}}
    fn outbound(ord:usize,virt:bool)->OwnerRole{port_role(0,false,&open_port("dep",&shape(),false,false),ctx(ord,virt))}
    fn obs(r:OwnerRole,owner:&str,component:&str)->OwnerObservation{OwnerObservation{role:r,owner_id:owner.into(),component_id:component.into()}}
    #[test]fn alpha_renaming_and_owner_identity_not_variant(){
        let a=vertex_role(0,shape(),ctx(0,false));let b=outbound(1,false);
        let expected=vec![a.clone(),b.clone()];
        let one=canonical_partition(&expected,&[obs(a.clone(),"1","a"),obs(b.clone(),"1","b")]).unwrap();
        let rename=canonical_partition(&expected,&[obs(b.clone(),"Z","99"),obs(a.clone(),"Z","100")]).unwrap();
        let two=canonical_partition(&expected,&[obs(a,"1","a"),obs(b,"2","b")]).unwrap();
        assert_eq!(one,rename);assert_ne!(one,two);assert_eq!(one.len(),1);assert_eq!(two.len(),2);
        validate_partition(&expected,&one).unwrap();validate_partition(&expected,&two).unwrap();
    }
    #[test]fn identical_port_atoms_keep_multiplicities_and_groups(){
        let r=outbound(0,false);
        let p=canonical_partition(&[r.clone(),r.clone()],&[obs(r.clone(),"A","a"),obs(r.clone(),"B","b")]).unwrap();
        assert_eq!(p.len(),2);assert_eq!(p[0],p[1]);validate_partition(&[r.clone(),r.clone()],&p).unwrap();
        assert!(canonical_partition(&[r.clone(),r.clone()],&[obs(r.clone(),"A","a"),obs(r,"A","a")]).is_err());
    }
    #[test]fn one_component_at_distinct_stars_allowed(){
        let a=outbound(0,false);
        let b=port_role(1,true,&open_port("dep",&shape(),true,false),ctx(0,false));
        let p=canonical_partition(&[a.clone(),b.clone()],&[obs(a,"A","a"),obs(b,"A","a")]).unwrap();
        assert_eq!(p[0].roles.len(),2);
    }
    #[test]fn owner_and_component_conflicts_rejected(){
        let a=vertex_role(0,shape(),ctx(0,false));let b=outbound(1,false);let c=outbound(0,false);
        assert!(canonical_partition(&[a.clone(),b.clone()],&[obs(a.clone(),"A","x"),obs(b.clone(),"A","x")]).is_err());
        assert!(canonical_partition(&[a.clone(),c.clone()],&[obs(a.clone(),"A","x"),obs(c,"A","y")]).is_err());
        assert!(canonical_partition(&[a.clone(),b.clone()],&[obs(a.clone(),"A","x"),obs(b,"B","x")]).is_err());
        assert!(canonical_partition(&[a.clone()],&[obs(a,"","x")]).is_err());
    }
    #[test]fn malformed_metadata_plain_and_inventory_rejected(){
        let a=vertex_role(0,shape(),ctx(0,false));let b=outbound(1,true);
        assert!(canonical_partition(&[a.clone(),b.clone()],&[obs(a.clone(),"A","x"),obs(b,"A","y")]).is_err());
        assert!(canonical_partition(&[a.clone()],&[]).is_err());
        let plain=vertex_role(0,shape(),Context::Plain);
        assert!(canonical_partition(&[plain.clone()],&[obs(plain,"A","a")]).is_err());
        let mut p=canonical_partition(&[a.clone()],&[obs(a.clone(),"A","a")]).unwrap();
        p[0].alignment="virtual_replace_whole".into();assert!(validate_partition(&[a],&p).is_err());
    }
    fn class(id:&str,si:usize,context:Context)->ComponentClass{
        ComponentClass{class_id:id.into(),form:"invented".into(),lemma:"invented".into(),lemma_sha256:"fixture".into(),upos:"X".into(),xpos:"X".into(),feats:BTreeMap::new(),member_ids:vec!["authored".into()],admitted_member_ids:vec![],admitted:false,span_index:si,context}
    }
    fn choice(si:usize,start:usize,virt:bool)->ParentChoice{
        ParentChoice{span_index:si,start,end:start+2,variant_id:Some("authored-variant".into()),upstream_wrapper_ids:vec![],plain_variant_links:vec![],unresolved_reason:None,alignment:if virt{"virtual_replace_whole"}else{"exact_partition"}.into(),ownership:(0..2).map(|i|ComponentOwnership{ordinal:i,raw_start:(!virt).then_some(start+i),raw_end:(!virt).then_some(start+i+1),virtual_component:virt}).collect()}
    }
    fn fixture(virt:bool)->(StarEntry,Instance,Tree,PathAlternative){
        let e=StarEntry{body:FragmentBody{kind:"root".into(),vertices:vec![Vertex{vertex:0,shape:shape(),lexical:Lexical::Literal{lemma_sha256:"fixture".into()},protected:false,incoming:Incoming::Root{relation:"root".into()},outbound_open:vec![open_port("dep",&shape(),false,true),open_port("dep",&shape(),false,false)],outbound_state:"open".into()}],edges:vec![],order_pairs:vec![],abstraction:"literal".into(),scope:"unresolved".into(),semantic_claim:false,complete_basic_stars_only:true},contexts:vec![ctx(0,virt)],incoming_contexts:vec![None],outbound_contexts:vec![vec![ctx(1,virt),ctx(1,virt)]],support:Support{document_count:0,witness_count:0,slots:BTreeMap::new(),reusable:false},witness_sha256:vec![]};
        let instance=Instance{fragment_id:"f".into(),mapping:vec![0],class_ids:vec!["a".into()]};
        let path=PathAlternative{path_id:"p".into(),choices:vec![choice(0,0,virt),choice(1,3,virt)],components:vec![vec![class("a",0,ctx(0,virt))],vec![class("b",0,ctx(1,virt))],vec![class("c",1,ctx(0,virt))],vec![class("d",1,ctx(1,virt))]],unresolved:false,has_wrapper:true};
        let tree=Tree{path_id:"p".into(),span_indices:vec![0,0,1,1],class_ids:vec!["a".into(),"b".into(),"c".into(),"d".into()],root:0,edges:vec![TreeEdge{child:1,head:0,relation:"dep".into()},TreeEdge{child:2,head:3,relation:"dep".into()},TreeEdge{child:3,head:0,relation:"dep".into()}]};
        (e,instance,tree,path)
    }
    #[test]fn complete_path_constraints_and_same_variant_distinct_owners(){
        let (e,i,t,p)=fixture(false);
        let rs=expected_wrapper_roles(&e).unwrap();
        let good=canonical_partition(&rs,&[obs(rs[0].clone(),"A","a"),obs(rs[1].clone(),"A","b"),obs(rs[2].clone(),"B","d")]).unwrap();
        assert!(match_complete_placement(&e,&good,&i,&t,&p).unwrap());
        let wrong=canonical_partition(&rs,&[obs(rs[0].clone(),"B","a"),obs(rs[1].clone(),"A","b"),obs(rs[2].clone(),"B","d")]).unwrap();
        assert!(!match_complete_placement(&e,&wrong,&i,&t,&p).unwrap());
        let mut bad=p.clone();bad.choices[1].span_index=0;assert!(match_complete_placement(&e,&good,&i,&t,&bad).is_err());
        let mut bad=t.clone();bad.edges[1].head=0;assert!(!match_complete_placement(&e,&good,&i,&bad,&p).unwrap());
        let mut bad=t.clone();bad.edges[1].head=2;assert!(match_complete_placement(&e,&good,&i,&bad,&p).is_err());
    }
    #[test]fn virtual_is_diagnostic_and_offsets_never_fabricated(){
        let (e,i,t,p)=fixture(true);let rs=expected_wrapper_roles(&e).unwrap();
        let good=canonical_partition(&rs,&[obs(rs[0].clone(),"A","a"),obs(rs[1].clone(),"A","b"),obs(rs[2].clone(),"B","d")]).unwrap();
        assert!(match_complete_placement(&e,&good,&i,&t,&p).unwrap());
        let mut bad=p;bad.choices[0].ownership[0].raw_start=Some(0);
        assert!(match_complete_placement(&e,&good,&i,&t,&bad).is_err());
    }
}
