//! A9s exact syntax-level quotient of A9r's full source-replayed lexical
//! lattice. A9r remains immutable. Class identity is exact typed syntax, not
//! a word sense, semantics, selected lexical observation or world fact.
//! Every original member, wrapper and morphology receipt remains once in the
//! embedded full source lattice; class/proof references bind their exact IDs.
use super::{Res,Store,a9r_lattice::{A9rLattice,A9rReading,A9rToken}};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9s-class-lattice-v1";
const SOURCE_SCHEMA:&str="idea-a9r-raw-lexical-lattice-v1";
pub(super) const FIXED_CLASS_CAP:usize=8; // Existing A9r syntax cap; not raised.
const SOURCE_MAX_BYTES:usize=1024;
const SOURCE_MAX_SPANS:usize=256;
const SOURCE_MAX_BASE:usize=64;
const SOURCE_MAX_ALTERNATIVES:usize=2048;
const SOURCE_MAX_SEALED_BYTES:usize=3*1024*1024+128;
// JSON endpoint only: preserve the entire internal lattice or explicitly
// refuse transport. A typed internal composer never receives a truncated one.
const MAX_JSON_RECEIPT_BYTES:usize=3*1024*1024;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9sReadingClass{
    pub(super) class_id:String,
    pub(super) start:usize,
    pub(super) end:usize,
    pub(super) surface:String,
    pub(super) lemma:String,
    pub(super) lemma_sha256:String,
    pub(super) upos:String,
    pub(super) xpos:String,
    pub(super) feats:BTreeMap<String,String>,
    pub(super) member_ids:Vec<String>,
    pub(super) admitted_member_ids:Vec<String>,
    pub(super) admitted:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9sToken{
    pub(super) start:usize,
    pub(super) end:usize,
    pub(super) text:String,
    pub(super) kind:String,
    pub(super) orthographic:bool,
    pub(super) classes:Vec<A9sReadingClass>,
    /// Compact references only. Every exact original wrapper (including
    /// members, evidence and unresolved component alignment) is preserved
    /// unmodified at the same span index in source_lattice.tokens.
    pub(super) wrappers:Vec<Value>,
    pub(super) morphology_receipt_sha256:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct A9sLattice{
    pub(super) schema:String,
    pub(super) status:String,
    pub(super) text_sha256:String,
    pub(super) source_lattice_receipt_id:String,
    pub(super) source_lattice_sha256:String,
    pub(super) source_artifact_sha256:Option<String>,
    pub(super) source_lattice:A9rLattice,
    pub(super) source_replay:Value,
    pub(super) tokens:Vec<A9sToken>,
    pub(super) diagnostics:Vec<Value>,
    pub(super) fixed_class_cap:usize,
    pub(super) fixed_class_cap_satisfied:bool,
    pub(super) source_lattice_complete:bool,
    pub(super) provenance_member_count:usize,
    pub(super) syntax_class_count:usize,
    pub(super) admitted_member_count:usize,
    pub(super) admitted_class_count:usize,
    pub(super) reusable_wrapper_count:usize,
    pub(super) weak_wrapper_count:usize,
    pub(super) receipt_id:String,
    pub(super) classic_weights:bool,
    pub(super) human_semantics_acquired:bool,
    pub(super) world_commitment:bool,
    pub(super) semantic_equivalence_claimed:bool,
    pub(super) sense_resolved:bool,
}
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn canonical_sha(v:&impl Serialize)->Res<String>{let v=serde_json::to_value(v)?;Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(&v)?)))}
fn seal_id(v:&impl Serialize,k:&str,prefix:&str)->Res<String>{let mut j=serde_json::to_value(v)?;j.as_object_mut().ok_or("A9s ID requires object")?.remove(k);Ok(format!("{prefix}{}",canonical_sha(&j)?))}
fn digest_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f'))}
fn wrapper_bool(v:&Value,k:&str)->Res<bool>{v[k].as_bool().ok_or_else(||format!("A9s missing wrapper flag {k}").into())}
fn wrapper_id(v:&Value)->Res<&str>{v["id"].as_str().ok_or_else(||"A9s wrapper ID absent".into())}

/// Canonical syntax-class key; no provenance, support, or admission flag is
/// part of equivalence, but every such distinction remains in source members.
fn producer_key(r:&A9rReading)->Value{json!({"start":r.start,"end":r.end,"surface":r.surface,"lemma":r.lemma,"lemma_sha256":r.lemma_sha256,"upos":r.upos,"xpos":r.xpos,"feats":r.feats})}
/// Exact class digest helper for syntax composer mechanics (not a member-set
/// proof; the independent partition checker below verifies original members).
pub(super) fn a9s_class_id(c:&A9sReadingClass)->Res<String>{Ok(format!("a9s-class-{}",canonical_sha(&json!({"start":c.start,"end":c.end,"surface":c.surface,"lemma":c.lemma,"lemma_sha256":c.lemma_sha256,"upos":c.upos,"xpos":c.xpos,"feats":c.feats}))?))}
fn replay_value(source:&A9rLattice,complete:bool)->Value{json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":source.receipt_id,"text_sha256":source.text_sha256,"source_artifact_sha256":source.source_artifact_sha256,"exact_source_replay_verified":true,"complete_lattice":complete,"world_commitment":false,"human_semantics_acquired":false})}
fn producer_source_validate(raw:&str,source:&A9rLattice,replay:&Value)->Res<bool>{
    if source.schema!=SOURCE_SCHEMA||source.text_sha256!=raw_sha(raw)||source.classic_weights||source.human_semantics_acquired||source.world_commitment||source.receipt_id!=seal_id(source,"receipt_id","a9r-lattice-")?{return Err("A9s invalid exact A9r source envelope".into())}
    let complete=source.status=="lexical_lattice_candidates";
    if !complete&&!matches!(source.status.as_str(),"abstain_resource_limit"|"abstain_missing_lexical_prior"|"abstain_empty_input"){return Err("A9s unrecognized A9r refusal".into())}
    if *replay!=replay_value(source,complete){return Err("A9s A9r source replay linkage mismatch".into())}
    if !complete{if !source.tokens.is_empty(){return Err("A9s A9r refusal contains partial tokens".into())}return Ok(false)}
    if !source.source_artifact_sha256.as_deref().is_some_and(digest_ok)||raw.len()>SOURCE_MAX_BYTES||!raw.chars().any(|c|!c.is_whitespace())||source.tokens.is_empty()||source.tokens.len()>SOURCE_MAX_SPANS||serde_json::to_vec(source)?.len()>SOURCE_MAX_SEALED_BYTES{return Err("A9s invalid/over-cap complete A9r source".into())}
    let mut previous=None;let mut bases=Vec::new();let mut alternatives=0usize;let mut ids=BTreeSet::new();
    for t in &source.tokens{
        let span=(t.start,t.end);
        if t.start>=t.end||raw.get(t.start..t.end)!=Some(t.text.as_str())||t.text.chars().any(char::is_whitespace)||previous.is_some_and(|p|p>=span)||!matches!(t.kind.as_str(),"word"|"punctuation"|"symbol"|"mixed"){return Err("A9s invalid exact A9r span".into())}
        previous=Some(span);if t.orthographic{bases.push(span)}
        alternatives=alternatives.checked_add(t.readings.len()+t.wrappers.len()).ok_or("A9s source alternative count overflow")?;
        if alternatives>SOURCE_MAX_ALTERNATIVES||bases.len()>SOURCE_MAX_BASE{return Err("A9s source exceeds fixed A9r inventory limits".into())}
        for r in &t.readings{
            if r.start!=t.start||r.end!=t.end||r.surface!=t.text||r.lemma.is_empty()||r.lemma_sha256!=raw_sha(&r.lemma)||r.upos.is_empty()||r.xpos.is_empty()||r.provenance.is_empty()||!r.evidence.is_object()||r.id!=seal_id(r,"id","a9r-read-")?||!ids.insert(r.id.as_str()){return Err("A9s invalid/duplicate exact A9r reading member".into())}
        }
        let mut wrapper_ids=BTreeSet::new();for w in &t.wrappers{
            let id=wrapper_id(w)?;if id!=seal_id(w,"id","a9r-wrapper-")?||!wrapper_ids.insert(id)||w["start"]!=t.start||w["end"]!=t.end||w["surface"]!=t.text{return Err("A9s source wrapper path span/ID mismatch".into())}
            let _=(wrapper_bool(w,"reusable")?,wrapper_bool(w,"admitted")?,wrapper_bool(w,"exact_component_alignment")?);
        }
    }
    let mut p=0;for &(a,b) in &bases{if a<p||!raw.get(p..a).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("A9s source orthographic partition incomplete".into())}p=b;}
    if !raw.get(p..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("A9s source orthographic partition omitted input".into())}
    for t in source.tokens.iter().filter(|t|!t.orthographic){let mut p=t.start;for &(a,b) in bases.iter().filter(|(a,_)|*a>=t.start&&*a<t.end){if a!=p||b>t.end{return Err("A9s source merged span misaligned".into())}p=b;}if p!=t.end||t.readings.is_empty()&&t.wrappers.is_empty(){return Err("A9s unjustified merged span".into())}}
    Ok(true)
}
fn producer_wrapper_refs(t:&A9rToken)->Res<Vec<Value>>{t.wrappers.iter().map(|w|Ok(json!({"id":wrapper_id(w)?,"reusable":wrapper_bool(w,"reusable")?,"admitted":wrapper_bool(w,"admitted")?,"exact_component_alignment":wrapper_bool(w,"exact_component_alignment")?}))).collect()}

/// Internal pure partition. Actual Store caller computes exact source replay
/// first. Mechanics-only test fixtures must not be exposed as source facts.
pub(super) fn a9s_partition(raw:&str,source_lattice:A9rLattice,source_replay:Value)->Res<A9sLattice>{
    let complete=producer_source_validate(raw,&source_lattice,&source_replay)?;
    let mut tokens=Vec::new();let mut counts=[0usize;6];let mut cap=complete;
    // All source diagnostics remain exactly intact, including prior refusals;
    // no new selected path or lexical interpretation is introduced.
    let mut diagnostics=source_lattice.diagnostics.clone();
    for t in &source_lattice.tokens{
        let mut groups=BTreeMap::<String,(Value,A9sReadingClass)>::new();
        for r in &t.readings{
            let key=producer_key(r);let id=format!("a9s-class-{}",canonical_sha(&key)?);
            let (old,c)=groups.entry(id.clone()).or_insert_with(||(key.clone(),A9sReadingClass{class_id:id,start:r.start,end:r.end,surface:r.surface.clone(),lemma:r.lemma.clone(),lemma_sha256:r.lemma_sha256.clone(),upos:r.upos.clone(),xpos:r.xpos.clone(),feats:r.feats.clone(),member_ids:vec![],admitted_member_ids:vec![],admitted:false}));
            if *old!=key{return Err("A9s exact class key digest collision".into())}
            c.member_ids.push(r.id.clone());if r.admitted{c.admitted_member_ids.push(r.id.clone());}
        }
        let mut classes=Vec::new();
        for (_,(_,mut c)) in groups{c.member_ids.sort();c.admitted_member_ids.sort();c.admitted=!c.admitted_member_ids.is_empty();counts[2]+=c.admitted_member_ids.len();counts[3]+=usize::from(c.admitted);classes.push(c)}
        let wrappers=producer_wrapper_refs(t)?;let reusable=wrappers.iter().filter(|w|w["reusable"]==true).count();counts[4]+=reusable;counts[5]+=wrappers.len()-reusable;
        counts[0]+=t.readings.len();counts[1]+=classes.len();cap&=classes.len()<=FIXED_CLASS_CAP;
        if t.readings.len()!=classes.len()||classes.len()>FIXED_CLASS_CAP{diagnostics.push(json!({"reason":"exact_syntax_class_partition","start":t.start,"end":t.end,"provenance_member_count":t.readings.len(),"syntax_class_count":classes.len(),"fixed_class_cap":FIXED_CLASS_CAP,"fixed_class_cap_satisfied":classes.len()<=FIXED_CLASS_CAP,"all_original_members_preserved":true}));}
        tokens.push(A9sToken{start:t.start,end:t.end,text:t.text.clone(),kind:t.kind.clone(),orthographic:t.orthographic,classes,wrappers,morphology_receipt_sha256:canonical_sha(&t.morphology)?});
    }
    let mut out=A9sLattice{schema:SCHEMA.into(),status:if complete{"lexical_class_lattice_candidates"}else{"abstain_source_lexical_lattice"}.into(),text_sha256:source_lattice.text_sha256.clone(),source_lattice_receipt_id:source_lattice.receipt_id.clone(),source_lattice_sha256:canonical_sha(&source_lattice)?,source_artifact_sha256:source_lattice.source_artifact_sha256.clone(),source_lattice,source_replay,tokens,diagnostics,fixed_class_cap:FIXED_CLASS_CAP,fixed_class_cap_satisfied:cap,source_lattice_complete:complete,provenance_member_count:counts[0],syntax_class_count:counts[1],admitted_member_count:counts[2],admitted_class_count:counts[3],reusable_wrapper_count:counts[4],weak_wrapper_count:counts[5],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false,semantic_equivalence_claimed:false,sense_resolved:false};
    out.receipt_id=seal_id(&out,"receipt_id","a9s-lattice-")?;Ok(out)
}

// Independent finite checker: does not call producer_source_validate,
// producer_key, producer_wrapper_refs, a9s_class_id, or a9s_partition. It
// independently reconstructs canonical key identities and proves exact total
// disjoint source membership and all pairwise field equalities. Source replay
// itself is generated/checked by actual Store before this pure function.
fn independent_hash(v:&Value)->Res<String>{let bytes=serde_json::to_vec(v)?;let mut h=Sha256::new();h.update(bytes);Ok(format!("{:x}",h.finalize()))}
fn check_id(v:&Value,k:&str,expected:&str,prefix:&str)->Res<()>{let mut obj=v.as_object().cloned().ok_or("A9s checker expected receipt object")?;let id=obj.remove(k).ok_or("A9s checker ID absent")?;if id!=expected||expected!=format!("{prefix}{}",independent_hash(&Value::Object(obj))?){return Err("A9s independent receipt ID mismatch".into())}Ok(())}
fn independent_class_key(r:&A9rReading)->Res<Value>{let v=serde_json::to_value(r)?;let mut m=serde_json::Map::new();for field in ["start","end","surface","lemma","lemma_sha256","upos","xpos","feats"]{m.insert(field.into(),v.get(field).ok_or("A9s checker missing source key field")?.clone());}Ok(Value::Object(m))}
fn same_key(a:&A9rReading,b:&A9rReading)->bool{a.start==b.start&&a.end==b.end&&a.surface==b.surface&&a.lemma==b.lemma&&a.lemma_sha256==b.lemma_sha256&&a.upos==b.upos&&a.xpos==b.xpos&&a.feats==b.feats}
fn class_matches(c:&A9sReadingClass,r:&A9rReading)->bool{c.start==r.start&&c.end==r.end&&c.surface==r.surface&&c.lemma==r.lemma&&c.lemma_sha256==r.lemma_sha256&&c.upos==r.upos&&c.xpos==r.xpos&&c.feats==r.feats}

pub(super) fn a9s_verify_partition(raw:&str,lattice:&A9sLattice)->Res<Value>{
    let source=&lattice.source_lattice;let lv=serde_json::to_value(lattice)?;let sv=serde_json::to_value(source)?;
    check_id(&lv,"receipt_id",&lattice.receipt_id,"a9s-lattice-")?;check_id(&sv,"receipt_id",&source.receipt_id,"a9r-lattice-")?;
    let mut h=Sha256::new();h.update(raw.as_bytes());let raw_digest=format!("{:x}",h.finalize());
    if source.schema!=SOURCE_SCHEMA||source.text_sha256!=raw_digest||source.classic_weights||source.human_semantics_acquired||source.world_commitment||lattice.schema!=SCHEMA||lattice.text_sha256!=raw_digest||lattice.source_lattice_receipt_id!=source.receipt_id||lattice.source_lattice_sha256!=independent_hash(&sv)?||lattice.source_artifact_sha256!=source.source_artifact_sha256||lattice.fixed_class_cap!=FIXED_CLASS_CAP||lattice.classic_weights||lattice.human_semantics_acquired||lattice.world_commitment||lattice.semantic_equivalence_claimed||lattice.sense_resolved{return Err("A9s checker invalid source/quotient envelope".into())}
    let complete=source.status=="lexical_lattice_candidates";
    if !complete&&!matches!(source.status.as_str(),"abstain_resource_limit"|"abstain_missing_lexical_prior"|"abstain_empty_input"){return Err("A9s checker invalid source refusal status".into())}
    if lattice.source_lattice_complete!=complete||lattice.status!=if complete{"lexical_class_lattice_candidates"}else{"abstain_source_lexical_lattice"}{return Err("A9s checker source completeness status mismatch".into())}
    let replay=&lattice.source_replay;
    let keys=replay.as_object().ok_or("A9s checker missing source replay object")?.keys().map(String::as_str).collect::<BTreeSet<_>>();
    if keys!=BTreeSet::from(["status","receipt_id","text_sha256","source_artifact_sha256","exact_source_replay_verified","complete_lattice","world_commitment","human_semantics_acquired"])||replay["status"]!="verified_exact_lexical_lattice_receipt"||replay["receipt_id"]!=source.receipt_id||replay["text_sha256"]!=raw_digest||replay["source_artifact_sha256"]!=serde_json::to_value(&source.source_artifact_sha256)?||replay["complete_lattice"]!=complete||replay["exact_source_replay_verified"]!=true||replay["world_commitment"]!=false||replay["human_semantics_acquired"]!=false{return Err("A9s checker A9r replay linkage mismatch".into())}
    if source.tokens.len()!=lattice.tokens.len()||!complete&&!source.tokens.is_empty(){return Err("A9s checker source span inventory omitted".into())}
    if complete{
        if source.source_artifact_sha256.as_deref().is_none_or(|x|!digest_ok(x))||raw.len()>SOURCE_MAX_BYTES||!raw.chars().any(|c|!c.is_whitespace())||source.tokens.is_empty()||source.tokens.len()>SOURCE_MAX_SPANS||serde_json::to_vec(&sv)?.len()>SOURCE_MAX_SEALED_BYTES{return Err("A9s checker invalid/over-cap complete source".into())}
        let n=source.tokens.iter().map(|t|t.readings.len()).sum::<usize>();let w=source.tokens.iter().map(|t|t.wrappers.len()).sum::<usize>();let b=source.tokens.iter().filter(|t|t.orthographic).count();if n.saturating_add(w)>SOURCE_MAX_ALTERNATIVES||b>SOURCE_MAX_BASE{return Err("A9s checker source exceeds fixed A9r inventory limits".into())}
    }
    let mut src_ids=BTreeSet::new();let mut prev=None;let mut bases=Vec::new();let mut aggregates=[0usize;6];let mut cap=complete;let mut pairs=0usize;let mut diagnostics=source.diagnostics.clone();
    for (s,q) in source.tokens.iter().zip(&lattice.tokens){
        if q.start!=s.start||q.end!=s.end||q.text!=s.text||q.kind!=s.kind||q.orthographic!=s.orthographic||q.morphology_receipt_sha256!=independent_hash(&s.morphology)?{return Err("A9s checker source token/morphology changed".into())}
        if s.start>=s.end||raw.get(s.start..s.end)!=Some(s.text.as_str())||s.text.chars().any(char::is_whitespace)||prev.is_some_and(|p|p>=(s.start,s.end))||!matches!(s.kind.as_str(),"word"|"punctuation"|"symbol"|"mixed"){return Err("A9s checker invalid raw UTF-8 span".into())}
        prev=Some((s.start,s.end));if s.orthographic{bases.push((s.start,s.end))}
        let mut members=BTreeMap::<&str,&A9rReading>::new();for r in &s.readings{
            let rv=serde_json::to_value(r)?;check_id(&rv,"id",&r.id,"a9r-read-")?;
            let mut h=Sha256::new();h.update(r.lemma.as_bytes());if r.lemma_sha256!=format!("{:x}",h.finalize())||r.lemma.is_empty()||r.upos.is_empty()||r.xpos.is_empty()||r.provenance.is_empty()||!r.evidence.is_object()||r.start!=s.start||r.end!=s.end||r.surface!=s.text||!src_ids.insert(r.id.as_str())||members.insert(&r.id,r).is_some(){return Err("A9s checker invalid/duplicate exact source member".into())}
        }
        let mut owner=BTreeMap::<&str,&str>::new();let mut prev_class=None;let mut admitted_n=0;let mut admitted_classes=0;
        for c in &q.classes{
            if c.member_ids.is_empty()||prev_class.is_some_and(|p:&str|p>=c.class_id.as_str())||!c.member_ids.windows(2).all(|p|p[0]<p[1]){return Err("A9s checker invalid class/member order".into())}prev_class=Some(c.class_id.as_str());
            let mut admitted=Vec::new();for mid in &c.member_ids{
                let m=members.get(mid.as_str()).ok_or("A9s checker missing source member")?;
                if owner.insert(mid.as_str(),c.class_id.as_str()).is_some()||!class_matches(c,m){return Err("A9s checker duplicate/mismatched member".into())}
                let key=independent_class_key(m)?;if c.class_id!=format!("a9s-class-{}",independent_hash(&key)?){return Err("A9s checker class ID doesn't bind exact key".into())}
                if m.admitted{admitted.push(mid.clone())}
            }
            if c.admitted_member_ids!=admitted||c.admitted!=!admitted.is_empty(){return Err("A9s checker class admission membership changed".into())}
            admitted_n+=admitted.len();admitted_classes+=usize::from(!admitted.is_empty());
        }
        if owner.len()!=members.len()||members.keys().any(|k|!owner.contains_key(k)){return Err("A9s checker quotient lacks exact source membership coverage".into())}
        let m=members.iter().collect::<Vec<_>>();for i in 0..m.len(){for j in i+1..m.len(){pairs+=1;let (a,x)=m[i];let (b,y)=m[j];if same_key(x,y)!=(owner[a]==owner[b]){return Err("A9s checker class partition is not exact field-equality relation".into())}}}
        if q.wrappers.len()!=s.wrappers.len(){return Err("A9s checker wrapper alternatives omitted".into())}
        let mut wrappers=BTreeSet::new();let mut reusable=0usize;
        for (w,reference) in s.wrappers.iter().zip(&q.wrappers){
            let id=w["id"].as_str().ok_or("A9s checker wrapper ID missing")?;check_id(w,"id",id,"a9r-wrapper-")?;
            let reusable_flag=w["reusable"].as_bool().ok_or("A9s checker wrapper reuse missing")?;let admitted=w["admitted"].as_bool().ok_or("A9s checker wrapper admission missing")?;let aligned=w["exact_component_alignment"].as_bool().ok_or("A9s checker wrapper alignment missing")?;
            let expected=json!({"id":id,"reusable":reusable_flag,"admitted":admitted,"exact_component_alignment":aligned});
            if !wrappers.insert(id)||w["start"]!=s.start||w["end"]!=s.end||w["surface"]!=s.text||*reference!=expected{return Err("A9s checker wrapper path reference changed".into())}reusable+=usize::from(reusable_flag);
        }
        cap&=q.classes.len()<=FIXED_CLASS_CAP;
        let counters=[members.len(),q.classes.len(),admitted_n,admitted_classes,reusable,s.wrappers.len()-reusable];for i in 0..6{aggregates[i]+=counters[i]}
        if members.len()!=q.classes.len()||q.classes.len()>FIXED_CLASS_CAP{diagnostics.push(json!({"reason":"exact_syntax_class_partition","start":s.start,"end":s.end,"provenance_member_count":members.len(),"syntax_class_count":q.classes.len(),"fixed_class_cap":FIXED_CLASS_CAP,"fixed_class_cap_satisfied":q.classes.len()<=FIXED_CLASS_CAP,"all_original_members_preserved":true}));}
    }
    if complete{
        let mut cursor=0;for &(a,b) in &bases{if raw.get(cursor..a).is_none_or(|s|s.chars().any(|c|!c.is_whitespace())){return Err("A9s checker incomplete orthographic source coverage".into())}cursor=b;}
        if raw.get(cursor..).is_none_or(|s|s.chars().any(|c|!c.is_whitespace())){return Err("A9s checker raw remainder omitted".into())}
        for s in source.tokens.iter().filter(|s|!s.orthographic){let mut at=s.start;for &(a,b) in &bases{if a>=s.start&&a<s.end{if a!=at||b>s.end{return Err("A9s checker unaligned merged source span".into())}at=b}}if at!=s.end||s.readings.is_empty()&&s.wrappers.is_empty(){return Err("A9s checker unjustified merged source span".into())}}
    }
    if lattice.diagnostics!=diagnostics||lattice.fixed_class_cap_satisfied!=cap||[lattice.provenance_member_count,lattice.syntax_class_count,lattice.admitted_member_count,lattice.admitted_class_count,lattice.reusable_wrapper_count,lattice.weak_wrapper_count]!=aggregates{return Err("A9s checker diagnostics/count/cap mismatch".into())}
    Ok(json!({"status":"verified_exact_syntax_partition","receipt_id":lattice.receipt_id,"source_lattice_receipt_id":source.receipt_id,"source_lattice_sha256":lattice.source_lattice_sha256,"source_artifact_sha256":source.source_artifact_sha256,"text_sha256":raw_digest,"source_replay_linkage_verified":true,"source_inventory_partition_verified":true,"all_original_members_preserved":true,"all_wrapper_alternatives_preserved":true,"pairwise_equivalence_checks":pairs,"provenance_member_count":aggregates[0],"syntax_class_count":aggregates[1],"admitted_member_count":aggregates[2],"admitted_class_count":aggregates[3],"reusable_wrapper_count":aggregates[4],"weak_wrapper_count":aggregates[5],"source_lattice_complete":complete,"fixed_class_cap":FIXED_CLASS_CAP,"fixed_class_cap_satisfied":cap,"semantic_equivalence_claimed":false,"sense_resolved":false,"human_semantics_acquired":false,"world_commitment":false,"classic_weights":false}))
}

impl Store{
    pub(super) fn a9s_lexical_lattice(&self,text:&str)->Res<A9sLattice>{
        let source=self.a9r_lexical_lattice(text)?;
        let replay=self.a9r_lexical_lattice_verify(text,&source)?;
        let lattice=a9s_partition(text,source,replay)?;
        a9s_verify_partition(text,&lattice)?;Ok(lattice)
    }
    /// Actual current source recomputation, not external authentication or
    /// belief in a caller-supplied receipt. Returns partition verification
    /// only after the entire typed class lattice matches exact replay.
    pub(super) fn a9s_lexical_lattice_verify(&self,text:&str,receipt:&A9sLattice)->Res<Value>{
        let exact=self.a9s_lexical_lattice(text)?;if exact!=*receipt{return Err("A9s exact lexical class lattice replay mismatch".into())}
        let mut v=a9s_verify_partition(text,receipt)?;v["status"]=json!("verified_exact_lexical_class_lattice_receipt");v["exact_current_source_replay_verified"]=json!(true);Ok(v)
    }
    /// Whole transport refusal if exact original evidence and quotient do not
    /// fit. No class or original member is pruned or presented as complete.
    pub fn a9s_lexical_lattice_json(&self,text:&str)->Res<Value>{
        let l=self.a9s_lexical_lattice(text)?;let v=serde_json::to_value(&l)?;let size=serde_json::to_vec(&v)?.len();
        if size<=MAX_JSON_RECEIPT_BYTES{return Ok(v)}
        let mut r=json!({"schema":"idea-a9s-class-lattice-transport-refusal-v1","status":"abstain_lexical_class_lattice_receipt_limit","text_sha256":l.text_sha256,"source_lattice_receipt_id":l.source_lattice_receipt_id,"untransported_lattice_receipt_id":l.receipt_id,"observed_receipt_bytes":size,"receipt_byte_limit":MAX_JSON_RECEIPT_BYTES,"complete_lattice_returned":false,"classes_pruned":false,"source_members_pruned":false,"classic_weights":false,"human_semantics_acquired":false,"semantic_equivalence_claimed":false,"world_commitment":false});r["receipt_id"]=json!(seal_id(&r,"receipt_id","a9s-transport-refusal-")?);Ok(r)
    }
    pub fn a9s_lexical_lattice_verify_json(&self,text:&str,receipt:Value)->Res<Value>{
        if receipt["schema"]=="idea-a9s-class-lattice-transport-refusal-v1"{let exact=self.a9s_lexical_lattice_json(text)?;if exact!=receipt{return Err("A9s exact lexical transport refusal mismatch".into())}return Ok(json!({"status":"verified_exact_lexical_class_lattice_transport_refusal","receipt_id":receipt["receipt_id"],"complete_lattice_returned":false,"exact_current_source_replay_verified":true,"world_commitment":false}))}
        self.a9s_lexical_lattice_verify(text,&serde_json::from_value(receipt)?)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    // These are invented source-shaped fixtures for partition mechanics only,
    // not observations from EWT or an actually registered/replayed Store.
    fn member(a:usize,b:usize,s:&str,lemma:&str,upos:&str,xpos:&str,feats:Value,tag:&str,admitted:bool,exact:bool)->A9rReading{
        let mut r=A9rReading{id:String::new(),start:a,end:b,surface:s.into(),lemma:lemma.into(),lemma_sha256:raw_sha(lemma),upos:upos.into(),xpos:xpos.into(),feats:serde_json::from_value(feats).unwrap(),provenance:tag.into(),admitted,source_attested_exact_form:exact,evidence:json!({"fixture_only":true,"tag":tag,"source":"invented-not-EWT"})};r.id=seal_id(&r,"id","a9r-read-").unwrap();r
    }
    fn wrapper(a:usize,b:usize,s:&str,tag:&str,reusable:bool)->Value{let mut v=json!({"start":a,"end":b,"surface":s,"reusable":reusable,"admitted":false,"exact_component_alignment":false,"source_record":{"fixture_only":true,"tag":tag},"components":[{"fixture":"unresolved-split"}]});v["id"]=json!(seal_id(&v,"id","a9r-wrapper-").unwrap());v}
    fn token(a:usize,b:usize,s:&str,kind:&str,orthographic:bool,mut readings:Vec<A9rReading>,mut wrappers:Vec<Value>)->A9rToken{readings.sort_by(|x,y|x.id.cmp(&y.id));wrappers.sort_by(|x,y|x["id"].as_str().cmp(&y["id"].as_str()));A9rToken{start:a,end:b,text:s.into(),kind:kind.into(),orthographic,readings,wrappers,morphology:json!({"status":"invented-mechanics-only"})}}
    fn source(raw:&str,status:&str,tokens:Vec<A9rToken>)->(A9rLattice,Value){let mut l=A9rLattice{schema:SOURCE_SCHEMA.into(),status:status.into(),text_sha256:raw_sha(raw),source_artifact_sha256:Some(raw_sha("fake-a9s-artifact-not-registered")),tokens,diagnostics:vec![json!({"fixture_only":true})],receipt_id:String::new(),classic_weights:false,human_semantics_acquired:false,world_commitment:false};l.receipt_id=seal_id(&l,"receipt_id","a9r-lattice-").unwrap();let replay=replay_value(&l,status=="lexical_lattice_candidates");(l,replay)}
    fn fixtures()->(String,A9rLattice,Value){
        let raw="Kelim!";let mut r=vec![];
        for n in 0..12{let (lemma,upos,xpos,feats)=match n{0..=2=>("kelim","NOUN","NN",json!({"Number":"Sing"})),3..=5=>("kelim","NOUN","NNS",json!({"Number":"Plur"})),6..=7=>("kelima","NOUN","NN",json!({"Number":"Sing"})),8..=9=>("kelim","VERB","VB",json!({})),_=>("kelim","PROPN","NNP",json!({"Number":"Sing"}))};r.push(member(0,5,"Kelim",lemma,upos,xpos,feats,&format!("invented-member-{n}"),n<9,n%2==0));}
        let punct=member(5,6,"!","!","PUNCT",".",json!({}),"invented-punctuation",true,true);let (l,replay)=source(raw,"lexical_lattice_candidates",vec![token(0,5,"Kelim","word",true,r,vec![wrapper(0,5,"Kelim","invented-wrapper-A",true),wrapper(0,5,"Kelim","invented-wrapper-B",false)]),token(5,6,"!","punctuation",true,vec![punct],vec![])]);(raw.into(),l,replay)
    }
    fn reseal(v:&mut A9sLattice){v.receipt_id=seal_id(v,"receipt_id","a9s-lattice-").unwrap();}
    fn exposure(raw:&str,l:&A9sLattice){eprintln!("A9S_RUNTIME_AUTHORED_EXPOSURE {}",json!({"raw":raw,"fake_class_lattice":l}));}
    #[test]fn a9s_exact_class_members_and_admissions_retained(){
        let (raw,source,replay)=fixtures();let q=a9s_partition(&raw,source.clone(),replay.clone()).unwrap();assert_eq!(q.source_lattice,source);assert_eq!(q.source_replay,replay);assert_eq!(q.status,"lexical_class_lattice_candidates");assert_eq!(q.tokens[0].classes.len(),5);assert_eq!(q.tokens[0].classes.iter().map(|c|c.member_ids.len()).sum::<usize>(),12);assert_eq!(q.tokens[0].classes.iter().map(|c|c.admitted_member_ids.len()).sum::<usize>(),9);assert_eq!(q.tokens[0].classes.iter().filter(|c|c.admitted).count(),4);assert_eq!(q.tokens[0].wrappers.len(),2);assert_eq!(q.reusable_wrapper_count,1);assert_eq!(q.weak_wrapper_count,1);assert!(!q.semantic_equivalence_claimed);assert!(q.fixed_class_cap_satisfied);
        assert_eq!(q.provenance_member_count,13);assert_eq!(q.syntax_class_count,6);assert_eq!(q.admitted_member_count,10);assert_eq!(q.admitted_class_count,5);for c in &q.tokens[0].classes{assert_eq!(c.class_id,a9s_class_id(c).unwrap());}
        let v=a9s_verify_partition(&raw,&q).unwrap();assert_eq!(v["status"],"verified_exact_syntax_partition");assert_eq!(v["pairwise_equivalence_checks"],66);assert_eq!(q,a9s_partition(&raw,source,replay).unwrap());exposure(&raw,&q);
    }
    #[test]fn a9s_distinct_nine_classes_no_raising_or_pruning(){
        let raw="miv";let members=(0..9).map(|i|member(0,3,raw,"miv","NOUN","NN",json!({"InventedFeature":format!("v{i}")}),"invented-cap-control",true,true)).collect();let (s,r)=source(raw,"lexical_lattice_candidates",vec![token(0,3,raw,"word",true,members,vec![])]);let q=a9s_partition(raw,s,r).unwrap();assert_eq!(q.status,"lexical_class_lattice_candidates");assert_eq!(q.tokens[0].classes.len(),9);assert_eq!(q.syntax_class_count,9);assert_eq!(q.provenance_member_count,9);assert_eq!(q.fixed_class_cap,8);assert!(!q.fixed_class_cap_satisfied);assert_eq!(a9s_verify_partition(raw,&q).unwrap()["fixed_class_cap_satisfied"],false);exposure(raw,&q);
    }
    #[test]fn a9s_independent_checker_rejects_resealed_mutations(){
        let (raw,s,r)=fixtures();let q=a9s_partition(&raw,s,r).unwrap();
        let mut x=q.clone();x.tokens[0].classes.pop();reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();let duplicate=x.tokens[0].classes[0].member_ids[0].clone();x.tokens[0].classes[1].member_ids.push(duplicate);x.tokens[0].classes[1].member_ids.sort();reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.tokens[0].classes[0].admitted=!x.tokens[0].classes[0].admitted;reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.tokens[0].classes[0].lemma="other".into();reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.tokens[0].wrappers.pop();reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.tokens[0].morphology_receipt_sha256=raw_sha("invented-forged");reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.human_semantics_acquired=true;reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        let mut x=q.clone();x.source_lattice.tokens[0].readings[0].evidence=json!({"fixture_only":true,"tag":"invented-tampered-source"});reseal(&mut x);exposure(&raw,&x);assert!(a9s_verify_partition(&raw,&x).is_err());
        assert!(a9s_verify_partition("Kelam!",&q).is_err());
    }
    #[test]fn a9s_utf8_case_distinct_lemma_repeated_spans_and_missing_punct(){
        let raw="Élan Élan?";let first=member(0,5,"Élan","élan","NOUN","NN",json!({}),"invented-utf8-1",true,false);let rival=member(0,5,"Élan","Élan","NOUN","NN",json!({}),"invented-utf8-2",true,true);let second=member(6,11,"Élan","élan","NOUN","NN",json!({}),"invented-utf8-3",true,false);let (s,r)=source(raw,"lexical_lattice_candidates",vec![token(0,5,"Élan","word",true,vec![first,rival],vec![]),token(6,11,"Élan","word",true,vec![second],vec![]),token(11,12,"?","punctuation",true,vec![],vec![])]);let q=a9s_partition(raw,s,r).unwrap();assert_eq!(q.syntax_class_count,3);assert!(q.tokens[2].classes.is_empty());assert_ne!(q.tokens[0].classes[0].class_id,q.tokens[1].classes[0].class_id);a9s_verify_partition(raw,&q).unwrap();exposure(raw,&q);
    }
    #[test]fn a9s_prior_refusal_preserved_and_stale_or_duplicate_source_rejected(){
        let raw="unresolved";let (s,r)=source(raw,"abstain_resource_limit",vec![]);let q=a9s_partition(raw,s,r).unwrap();assert_eq!(q.status,"abstain_source_lexical_lattice");assert!(!q.source_lattice_complete);assert!(!q.fixed_class_cap_satisfied);assert!(q.tokens.is_empty());a9s_verify_partition(raw,&q).unwrap();exposure(raw,&q);
        let too_long="q".repeat(SOURCE_MAX_BYTES+1);let (s,r)=source(&too_long,"lexical_lattice_candidates",vec![]);assert!(a9s_partition(&too_long,s,r).is_err());
        let (raw,mut s,r)=fixtures();assert!(a9s_partition(&raw,s.clone(),json!({"status":"invented-wrong-replay"})).is_err());let member=s.tokens[0].readings[0].clone();s.tokens[0].readings.push(member);s.receipt_id=seal_id(&s,"receipt_id","a9r-lattice-").unwrap();let mut r=r;r["receipt_id"]=json!(s.receipt_id);assert!(a9s_partition(&raw,s,r).is_err());
    }
}
