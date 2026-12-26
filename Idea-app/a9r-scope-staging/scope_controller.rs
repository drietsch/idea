//! A9r R5 isolated authored finite scope acquisition, not an IDEA runtime API.
//! All sources are explicitly synthetic. No text, external labels, graph, I/O,
//! or cryptographic source authentication. See SCOPE-ACQUISITION-PROTOCOL.md.
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_COUNT: usize = 4;
pub const MAX_GROUPS: usize = 64;
const CELL_COUNT: usize = 8;
type Id = u8;
type Set = BTreeSet<Id>;
pub type Cells = [u8; CELL_COUNT];
type Res<T> = Result<T, &'static str>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shape { Circle, Square, Triangle }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Color { Black, Blue, Yellow }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Literal { pub shape: Shape, pub color: Option<Color> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub id: Id, pub shape: Option<Shape>, pub color: Option<Color>,
    pub box_id: Option<Id>, pub visible: Option<bool>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub id: Id, pub members: Vec<Id>, pub complete: bool,
}
/// These completeness flags are authored stipulations, not trust in a caller.
/// Production sidecar/source lineage verification is not implemented here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthoredScene {
    pub objects: Vec<Object>,
    pub complete_existence: bool,
    pub complete_literal_membership: bool,
    pub complete_box_assignments: bool,
    pub complete_visibility: bool,
    pub box_referents: Vec<Id>,
    pub group_referents: Vec<Id>,
    pub groups: Vec<Group>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    present: Set, matching: Set, unknown_literal: Set,
    visible: Set, unknown_visible: Set,
    boxes: BTreeMap<Id, Set>, unassigned_box: Set,
    groups: BTreeMap<Id, (Set, bool)>,
    box_referents: Set, group_referents: Set,
    complete_existence: bool, complete_literal_membership: bool,
    complete_box_assignments: bool, complete_visibility: bool,
}
/// No public field or constructor: verify exact raw-source projection first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealedAuthoredScene { raw: AuthoredScene, literal: Literal, projection: Projection }

fn unique(v: &[Id]) -> Res<Set> {
    let s = v.iter().copied().collect::<Set>();
    if s.len()!=v.len() { return Err("duplicate identity or referent"); } Ok(s)
}
fn literal_match(o: &Object, l: Literal) -> Option<bool> {
    match o.shape {
        Some(s) if s != l.shape => Some(false),
        Some(_) if l.color.is_none() => Some(true),
        Some(_) => o.color.map(|c| Some(c)==l.color),
        None => match (l.color,o.color) {
            (Some(wanted),Some(got)) if wanted != got => Some(false),
            _=>None,
        },
    }
}
/// Producer: iterate original object rows; retain exact known/unresolved IDs.
pub fn project(raw: &AuthoredScene, literal: Literal) -> Res<Projection> {
    if raw.objects.len()>MAX_COUNT {return Err("outside declared scene bound");}
    if raw.groups.len()>MAX_GROUPS || raw.group_referents.len()>MAX_GROUPS || raw.box_referents.len()>3 {return Err("reference resource bound");}
    let mut p=Projection {
        present:Set::new(),matching:Set::new(),unknown_literal:Set::new(),
        visible:Set::new(),unknown_visible:Set::new(),boxes:(0..3).map(|i|(i,Set::new())).collect(),
        unassigned_box:Set::new(),groups:BTreeMap::new(),
        box_referents:unique(&raw.box_referents)?,group_referents:unique(&raw.group_referents)?,
        complete_existence:raw.complete_existence,complete_literal_membership:raw.complete_literal_membership,
        complete_box_assignments:raw.complete_box_assignments,complete_visibility:raw.complete_visibility,
    };
    if p.box_referents.iter().any(|b|*b>=3){return Err("invalid box referent");}
    for o in &raw.objects {
        if !p.present.insert(o.id){return Err("duplicate source object");}
        match literal_match(o,literal){Some(true)=>{p.matching.insert(o.id);},Some(false)=>{},None=>{p.unknown_literal.insert(o.id);}}
        match o.visible{Some(true)=>{p.visible.insert(o.id);},Some(false)=>{},None=>{p.unknown_visible.insert(o.id);}}
        match o.box_id{Some(b)=>{p.boxes.get_mut(&b).ok_or("invalid box assignment")?.insert(o.id);},None=>{p.unassigned_box.insert(o.id);}}
    }
    for g in &raw.groups{
        let members=unique(&g.members)?;
        if !members.is_subset(&p.present){return Err("dangling group member");}
        if p.groups.insert(g.id,(members,g.complete)).is_some(){return Err("duplicate group identity");}
    }
    if p.group_referents.iter().any(|g|!p.groups.contains_key(g)){return Err("dangling group referent");}
    if (p.complete_literal_membership&&!p.unknown_literal.is_empty())||
       (p.complete_box_assignments&&!p.unassigned_box.is_empty())||
       (p.complete_visibility&&!p.unknown_visible.is_empty()){
        return Err("completeness claim contradicted by source");
    }
    Ok(p)
}
/// Independent checker: scan exact source IDs with set comprehensions and
/// a separate literal tri-state truth procedure; does not call project().
fn replay(raw: &AuthoredScene, l: Literal) -> Res<Projection> {
    if raw.objects.len()>4||raw.groups.len()>64||raw.group_referents.len()>64||raw.box_referents.len()>3 {return Err("raw resource cap");}
    let ids=unique(&raw.objects.iter().map(|o|o.id).collect::<Vec<_>>())?;
    if raw.objects.iter().any(|o|o.box_id.is_some_and(|b|b>2)){return Err("bad box");}
    let truth=|o:&Object| {
        let shape=o.shape.map(|s|s==l.shape);
        let color=match l.color {None=>Some(true),Some(c)=>o.color.map(|x|x==c)};
        match (shape,color) {(Some(false),_)|(_,Some(false))=>Some(false),(Some(true),Some(true))=>Some(true),_=>None}
    };
    let matching=raw.objects.iter().filter(|o|truth(o)==Some(true)).map(|o|o.id).collect();
    let unknown_literal=raw.objects.iter().filter(|o|truth(o).is_none()).map(|o|o.id).collect::<Set>();
    let visible=raw.objects.iter().filter(|o|o.visible==Some(true)).map(|o|o.id).collect();
    let unknown_visible=raw.objects.iter().filter(|o|o.visible.is_none()).map(|o|o.id).collect::<Set>();
    let unassigned_box=raw.objects.iter().filter(|o|o.box_id.is_none()).map(|o|o.id).collect::<Set>();
    if raw.complete_literal_membership&&!unknown_literal.is_empty(){return Err("literal completeness contradicted");}
    if raw.complete_box_assignments&&!unassigned_box.is_empty(){return Err("box completeness contradicted");}
    if raw.complete_visibility&&!unknown_visible.is_empty(){return Err("visibility completeness contradicted");}
    let boxes=(0..=2).map(|b|(b,raw.objects.iter().filter(|o|o.box_id==Some(b)).map(|o|o.id).collect())).collect();
    unique(&raw.groups.iter().map(|g|g.id).collect::<Vec<_>>())?;
    let groups=raw.groups.iter().map(|g|{
        let m=unique(&g.members)?;
        if !m.is_subset(&ids){return Err("group outside universe");}Ok((g.id,(m,g.complete)))
    }).collect::<Res<BTreeMap<_,_>>>()?;
    let box_referents=unique(&raw.box_referents)?;
    let group_referents=unique(&raw.group_referents)?;
    if box_referents.iter().any(|x|*x>2)||group_referents.iter().any(|x|!groups.contains_key(x)){return Err("bad reference");}
    Ok(Projection{present:ids,matching,unknown_literal,visible,unknown_visible,boxes,unassigned_box,groups,box_referents,group_referents,
        complete_existence:raw.complete_existence,complete_literal_membership:raw.complete_literal_membership,
        complete_box_assignments:raw.complete_box_assignments,complete_visibility:raw.complete_visibility})
}
pub fn verify_and_seal(raw: AuthoredScene, literal: Literal, claim: Projection) -> Res<SealedAuthoredScene>{
    if replay(&raw,literal)?!=claim {return Err("exact source projection mismatch");}
    Ok(SealedAuthoredScene{raw,literal,projection:claim})
}
pub fn authored_seal(raw: AuthoredScene,literal:Literal)->Res<SealedAuthoredScene>{
    let p=project(&raw,literal)?;verify_and_seal(raw,literal,p)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Selector { WholeScene, ReferencedBox, ReferencedGroup }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extent { Exists, Visible }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Scope {pub selector:Selector,pub extent:Extent}
pub const SCOPES:[Scope;6]=[
    Scope{selector:Selector::WholeScene,extent:Extent::Exists},
    Scope{selector:Selector::WholeScene,extent:Extent::Visible},
    Scope{selector:Selector::ReferencedBox,extent:Extent::Exists},
    Scope{selector:Selector::ReferencedBox,extent:Extent::Visible},
    Scope{selector:Selector::ReferencedGroup,extent:Extent::Exists},
    Scope{selector:Selector::ReferencedGroup,extent:Extent::Visible},
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal{IncompleteExistence,IncompleteLiteral,UnresolvedBox,IncompleteBox,UnresolvedGroup,IncompleteGroup,IncompleteVisibility}
pub fn scoped_ids(scene:&SealedAuthoredScene,scope:Scope)->Result<Set,Refusal>{
    let p=&scene.projection;
    if !p.complete_existence {return Err(Refusal::IncompleteExistence);}
    if !p.complete_literal_membership || !p.unknown_literal.is_empty(){return Err(Refusal::IncompleteLiteral);}
    let area=match scope.selector{
        Selector::WholeScene=>&p.present,
        Selector::ReferencedBox=>{
            if p.box_referents.len()!=1{return Err(Refusal::UnresolvedBox);}
            if !p.complete_box_assignments||!p.unassigned_box.is_empty(){return Err(Refusal::IncompleteBox);}
            &p.boxes[p.box_referents.iter().next().unwrap()]
        }
        Selector::ReferencedGroup=>{
            if p.group_referents.len()!=1{return Err(Refusal::UnresolvedGroup);}
            let (m,complete)=&p.groups[p.group_referents.iter().next().unwrap()];
            if !complete{return Err(Refusal::IncompleteGroup);}m
        }
    };
    let result=area.intersection(&p.matching).copied().collect::<Set>();
    match scope.extent{
        Extent::Exists=>Ok(result),
        Extent::Visible=>{
            if !p.complete_visibility||!result.is_disjoint(&p.unknown_visible){return Err(Refusal::IncompleteVisibility);}
            Ok(result.intersection(&p.visible).copied().collect())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {Count(u8),Bool(bool)}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode{Count,JointBool}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum NatAst{Const(bool),Eq(u8),Lt(u8),Le(u8),Gt(u8),Ge(u8)}
impl NatAst {
    fn run(self,n:u8)->bool{match self{Self::Const(x)=>x,Self::Eq(k)=>n==k,Self::Lt(k)=>n<k,Self::Le(k)=>n<=k,Self::Gt(k)=>n>k,Self::Ge(k)=>n>=k}}
    fn table(self)->[bool;5]{std::array::from_fn(|i|self.run(i as u8))}
}
/// independent finite truth sets, rather than calling the interpreter.
fn independent_nat(a:NatAst)->[bool;5]{
    let s:BTreeSet<u8>=match a{
        NatAst::Const(false)=>BTreeSet::new(),NatAst::Const(true)=>(0..=4).collect(),
        NatAst::Eq(k)=>[k].into_iter().collect(),NatAst::Lt(k)=>(0..k).collect(),
        NatAst::Le(k)=>(0..=k).collect(),NatAst::Gt(k)=>(k+1..=4).collect(),
        NatAst::Ge(k)=>(k..=4).collect(),
    };std::array::from_fn(|i|s.contains(&(i as u8)))
}
fn nat_catalog()->Vec<NatAst>{
    let mut a=vec![NatAst::Const(false),NatAst::Const(true)];
    for k in 0..=4 {a.extend([NatAst::Eq(k),NatAst::Lt(k),NatAst::Le(k),NatAst::Gt(k),NatAst::Ge(k)]);}
    let mut m=BTreeMap::new();
    for x in a {let t=x.table();assert_eq!(t,independent_nat(x));m.entry(t).or_insert(x);}
    m.into_values().collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Numeric { Count, Bool(NatAst) }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Program {pub scope:Scope,numeric:Numeric}
impl Program {
    fn execute(self,s:&SealedAuthoredScene)->Result<Answer,Refusal>{
        let n=scoped_ids(s,self.scope)?.len()as u8;
        Ok(match self.numeric{Numeric::Count=>Answer::Count(n),Numeric::Bool(a)=>Answer::Bool(a.run(n))})
    }
}
fn programs(mode:Mode)->Vec<Program>{
    let nums=match mode{Mode::Count=>vec![Numeric::Count],Mode::JointBool=>nat_catalog().into_iter().map(Numeric::Bool).collect()};
    SCOPES.iter().flat_map(|&scope|nums.iter().map(move|&numeric|Program{scope,numeric})).collect()
}
const FILTER:Literal=Literal{shape:Shape::Circle,color:Some(Color::Black)};

pub fn all_cells()->Vec<Cells>{
    fn walk(i:usize,left:u8,a:&mut Cells,out:&mut Vec<Cells>){
        if i==8{out.push(*a);return;}
        for n in 0..=left{a[i]=n;walk(i+1,left-n,a,out);}
    }
    let mut out=vec![];walk(0,4,&mut [0;8],&mut out);out
}
/// Cell bit2 selected box; bit1 selected group; bit0 visible.
pub fn scene_from_cells(c:Cells)->Res<AuthoredScene>{
    if c.iter().map(|x|*x as usize).sum::<usize>()>4{return Err("cell bound");}
    let mut objects=vec![];let mut members=vec![];
    for (i,&n) in c.iter().enumerate(){for _ in 0..n{
        let id=objects.len()as u8;
        objects.push(Object{id,shape:Some(Shape::Circle),color:Some(Color::Black),
            box_id:Some(if i&4!=0{0}else{1}),visible:Some(i&1!=0)});
        if i&2!=0{members.push(id);}
    }}
    Ok(AuthoredScene{objects,complete_existence:true,complete_literal_membership:true,complete_box_assignments:true,
        complete_visibility:true,box_referents:vec![0],group_referents:vec![1],groups:vec![Group{id:1,members,complete:true}]})
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Design{cells:Cells,scene:SealedAuthoredScene,reserved:bool}
fn pool()->Vec<Design>{all_cells().into_iter().enumerate().map(|(i,c)|Design{cells:c,scene:authored_seal(scene_from_cells(c).unwrap(),FILTER).unwrap(),reserved:i!=0&&i%11==0}).collect()}
fn independent_cell_count(c:Cells,s:Scope)->u8{
    c.iter().enumerate().filter(|(i,_)|{
        let loc=match s.selector{Selector::WholeScene=>true,Selector::ReferencedBox=>i&4!=0,Selector::ReferencedGroup=>i&2!=0};
        loc&&(s.extent==Extent::Exists||i&1!=0)
    }).map(|(_,x)|*x).sum()
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EventKind{Acquisition,SameDesignChallenge,ReservedCounterexample,Correction}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Observation{ design:usize, answer:Option<Answer>, supersedes:Option<usize>,kind:EventKind }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection{
    root_id:String, mode:Mode, history:Vec<Observation>, pub design:usize, pub cells:Cells, pub is_corroboration:bool,
    pub behavior_classes:usize,pub response_partitions:BTreeMap<Answer,usize>,pub worst_case_elimination:usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy{opaque_construction_id:String,mode:Mode,history:Vec<Observation>,catalog:Vec<Program>,domain:Vec<Cells>,program:Program}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationReceipt{policy:Policy,scene:SealedAuthoredScene,pub members:Set,pub answer:Answer}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status{Conflict,NoCompatible,Underdetermined{remaining:usize,classes:usize},Ready}
pub struct Controller{
    opaque_construction_id:String,mode:Mode,designs:Vec<Design>,programs:Vec<Program>,
    signatures:Vec<Vec<Answer>>,history:Vec<Observation>,
}
impl Controller{
    pub fn new(opaque_construction_id:String,mode:Mode)->Res<Self>{
        if opaque_construction_id.is_empty()||opaque_construction_id.len()>128{return Err("opaque construction bound");}
        let designs=pool();let programs=programs(mode);
        let signatures=programs.iter().map(|p|designs.iter().map(|d|p.execute(&d.scene).unwrap()).collect()).collect();
        Ok(Self{opaque_construction_id,mode,designs,programs,signatures,history:vec![]})
    }
    pub fn raw_selected_scene(&self,w:&Selection)->Res<AuthoredScene>{
        if self.next().as_ref()!=Some(w){return Err("stale or invalid selected witness");}
        Ok(self.designs[w.design].scene.raw.clone())
    }
    pub fn history_count(&self)->usize{self.history.len()}
    fn active(&self)->Vec<(usize,&Observation)>{
        let old=self.history.iter().filter_map(|x|x.supersedes).collect::<BTreeSet<_>>();
        self.history.iter().enumerate().filter(|(i,_)|!old.contains(i)).collect()
    }
    fn labels(&self)->BTreeMap<usize,BTreeSet<Answer>>{
        let mut m=BTreeMap::<usize,BTreeSet<Answer>>::new();
        for(_,o)in self.active(){if let Some(a)=o.answer{m.entry(o.design).or_default().insert(a);}}m
    }
    fn remaining(&self)->Vec<usize>{
        let labels=self.labels();self.programs.iter().enumerate().filter(|(i,_)|
            labels.iter().all(|(d,answers)|answers.iter().all(|a|self.signatures[*i][*d]==*a))
        ).map(|(i,_)|i).collect()
    }
    fn classes(&self,r:&[usize])->Vec<usize>{
        let mut unique=BTreeMap::<&Vec<Answer>,usize>::new();
        for &i in r{unique.entry(&self.signatures[i]).or_insert(i);}
        unique.into_values().collect()
    }
    fn ready(&self,r:&[usize])->bool{
        if r.len()!=1{return false;}
        let l=self.labels();let answers=l.values().flat_map(|s|s.iter().copied()).collect::<BTreeSet<_>>();
        l.len()>=3&&answers.len()>=2&&l.keys().any(|d|independent_cell_count(self.designs[*d].cells,self.programs[r[0]].scope)==0)
    }
    pub fn status(&self)->Status{
        if self.labels().values().any(|s|s.len()>1){return Status::Conflict;}
        let r=self.remaining();if r.is_empty(){return Status::NoCompatible;}
        if self.ready(&r){Status::Ready}else{Status::Underdetermined{remaining:r.len(),classes:self.classes(&r).len()}}
    }
    pub fn next(&self)->Option<Selection>{
        if self.history.len()>=MAX_GROUPS||matches!(self.status(),Status::Ready|Status::Conflict|Status::NoCompatible){return None;}
        let r=self.remaining();let classes=self.classes(&r);let used=self.history.iter().map(|x|x.design).collect::<BTreeSet<_>>();
        let mut choices=vec![];
        for (i,d) in self.designs.iter().enumerate(){
            if d.reserved||used.contains(&i){continue;}
            let mut partitions=BTreeMap::new();
            for &j in &classes{*partitions.entry(self.signatures[j][i]).or_insert(0usize)+=1;}
            let elim=classes.len()-partitions.values().copied().max().unwrap_or(0);
            if elim>0{choices.push((0,elim,i,partitions,false));}
            else if r.len()==1 {
                // Unique behavior still needs evidence: favor missing zero,
                // then a distinct answer, then minimum three known groups.
                let l=self.labels();let ans=self.signatures[r[0]][i];
                let has_zero=l.keys().any(|x|independent_cell_count(self.designs[*x].cells,self.programs[r[0]].scope)==0);
                let is_zero=independent_cell_count(d.cells,self.programs[r[0]].scope)==0;
                let old=l.values().flat_map(|x|x.iter().copied()).collect::<BTreeSet<_>>();
                let priority=if !has_zero&&is_zero{3}else if old.len()<2&&!old.contains(&ans){2}else if l.len()<3{1}else{0};
                if priority>0{choices.push((priority,0,i,partitions,true));}
            }
        }
        choices.sort_by_key(|(p,e,id,_,_)|(std::cmp::Reverse(*e),std::cmp::Reverse(*p),*id));
        let (_,elim,i,partitions,is_corroboration)=choices.into_iter().next()?;
        Some(Selection{root_id:self.opaque_construction_id.clone(),mode:self.mode,history:self.history.clone(),design:i,cells:self.designs[i].cells,is_corroboration,
            behavior_classes:classes.len(),response_partitions:partitions,worst_case_elimination:elim})
    }
    fn valid_answer(&self,a:Option<Answer>)->bool{match (self.mode,a){
        (_,None)|(Mode::JointBool,Some(Answer::Bool(_)))=>true,
        (Mode::Count,Some(Answer::Count(n)))=>n<=4,_=>false}}
    pub fn observe(&mut self,w:Selection,a:Option<Answer>)->Res<()>{
        if !self.valid_answer(a)||self.next()!=Some(w.clone()){return Err("invalid selected witness or answer");}
        self.history.push(Observation{design:w.design,answer:a,supersedes:None,kind:EventKind::Acquisition});Ok(())
    }
    /// Independently challenged prior exact synthetic intervention: retain
    /// conflicting label as a separate observation, never inflate group count.
    pub fn challenge(&mut self,design:usize,a:Answer)->Res<()>{
        if self.history.len()>=MAX_GROUPS||!self.valid_answer(Some(a)) {return Err("challenge bound or answer invalid");}
        if !self.active().iter().any(|(_,o)|o.design==design&&o.answer.is_some_and(|x|x!=a))||
           self.active().iter().any(|(_,o)|o.design==design&&o.answer==Some(a)){return Err("challenge must contradict known exact design");}
        self.history.push(Observation{design,answer:Some(a),supersedes:None,kind:EventKind::SameDesignChallenge});Ok(())
    }
    /// New synthetic reserved counterexample, after activation only. It must
    /// be an exact unused sealed design and separately supplied contrary
    /// answer. Its reserve is now consumed; no subsequent verification claim
    /// may count it as an untouched challenge design.
    pub fn challenge_reserved(&mut self,policy:&Policy,design:usize,scene:&SealedAuthoredScene,a:Answer)->Res<()>{
        if self.history.len()>=MAX_GROUPS||!self.valid_answer(Some(a)){return Err("counterexample bound or answer invalid");}
        let d=self.designs.get(design).ok_or("unknown design")?;
        if !d.reserved||&d.scene!=scene||self.history.iter().any(|o|o.design==design){return Err("not an exact unused reserved challenge scene");}
        if self.apply(policy,scene)?==a{return Err("not a counterexample");}
        self.history.push(Observation{design,answer:Some(a),supersedes:None,kind:EventKind::ReservedCounterexample});Ok(())
    }
    /// Correction pins the exact original scene/design through its index.
    /// Never append a replacement different scene or silently overwrite.
    pub fn correct(&mut self,index:usize,a:Option<Answer>)->Res<()>{
        if self.history.len()>=MAX_GROUPS||!self.valid_answer(a){return Err("correction bound or answer invalid");}
        let old=self.active().into_iter().find(|(i,_)|*i==index).ok_or("supersede current observation only")?.1;
        if old.answer==a{return Err("correction must change answer");}
        let design=old.design;self.history.push(Observation{design,answer:a,supersedes:Some(index),kind:EventKind::Correction});Ok(())
    }
    pub fn activate(&self)->Res<Policy>{
        if self.status()!=Status::Ready{return Err("ambiguous, conflicting or insufficient evidence");}
        Ok(Policy{opaque_construction_id:self.opaque_construction_id.clone(),mode:self.mode,history:self.history.clone(),catalog:self.programs.clone(),domain:self.designs.iter().map(|d|d.cells).collect(),program:self.programs[self.remaining()[0]]})
    }
    pub fn apply_receipt(&self,p:&Policy,scene:&SealedAuthoredScene)->Res<ApplicationReceipt>{
        if self.activate().as_ref()!=Ok(p){return Err("stale or wrong scope policy");}
        if scene.literal!=FILTER{return Err("literal filter outside authored domain");}
        let members=scoped_ids(scene,p.program.scope).map_err(|_|"scope evidence incomplete or unresolved")?;
        let answer=p.program.execute(scene).map_err(|_|"scope evidence incomplete or unresolved")?;
        Ok(ApplicationReceipt{policy:p.clone(),scene:scene.clone(),members,answer})
    }
    pub fn verify_application(&self,p:&Policy,scene:&SealedAuthoredScene,receipt:&ApplicationReceipt)->Res<()>{
        if self.apply_receipt(p,scene).as_ref()!=Ok(receipt){return Err("exact current scoped receipt mismatch");}Ok(())
    }
    pub fn apply(&self,p:&Policy,scene:&SealedAuthoredScene)->Result<Answer,&'static str>{
        Ok(self.apply_receipt(p,scene)?.answer)
    }
    pub fn policy_scope(&self,p:&Policy)->Res<Scope>{
        if self.activate().as_ref()!=Ok(p){return Err("stale scope policy");}Ok(p.program.scope)
    }
}

#[cfg(test)]
#[path="scope_authored_tests.rs"]
mod authored_tests;
