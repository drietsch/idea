//! A9s source-only preflight: exact syntax-level quotient of the complete
//! A9r lexical receipt. This is not integrated into a Store or parser. The
//! real future caller MUST recompute A9r registered-source replay itself;
//! an untrusted JSON receipt is not an authenticated source observation.
//! No scores, no semantic/sense equivalence, no removal of provenance.
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

type R<T>=Result<T,String>;
const SOURCE_SCHEMA:&str="idea-a9r-raw-lexical-lattice-v1";
const QUOTIENT_SCHEMA:&str="idea-a9s-exact-syntax-lexical-quotient-v1";
const FIXED_CLASS_CAP:usize=8; // Existing A9r syntax reading cap; never raised.
// Complete source envelopes must satisfy the already-fixed A9r limits. The
// staging checker refuses invalid source input, never truncates source rows.
const SOURCE_MAX_BYTES:usize=1024;
const SOURCE_MAX_SPANS:usize=256;
const SOURCE_MAX_BASE:usize=64;
const SOURCE_MAX_ALTERNATIVES:usize=2048;
const SOURCE_MAX_SEALED_BYTES:usize=3*1024*1024+128;
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn canonical_sha(v:&Value)->R<String>{Ok(format!("{:x}",Sha256::digest(serde_json::to_vec(v).map_err(|e|e.to_string())?)))}
fn hash_ok(s:&str)->bool{s.len()==64&&s.bytes().all(|c|c.is_ascii_digit()||matches!(c,b'a'..=b'f'))}
fn strv<'a>(v:&'a Value,k:&str)->R<&'a str>{v[k].as_str().ok_or_else(||format!("missing string {k}"))}
fn usizev(v:&Value,k:&str)->R<usize>{v[k].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or_else(||format!("missing integer {k}"))}
fn boolv(v:&Value,k:&str)->R<bool>{v[k].as_bool().ok_or_else(||format!("missing boolean {k}"))}
fn arr<'a>(v:&'a Value,k:&str)->R<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("missing array {k}"))}
fn keys(v:&Value,expected:&[&str])->R<()>{let got=v.as_object().ok_or("expected receipt object")?.keys().map(String::as_str).collect::<BTreeSet<_>>();if got!=expected.iter().copied().collect(){return Err("unexpected/missing receipt fields".into())}Ok(())}
fn seal_id(v:&Value,field:&str,prefix:&str)->R<String>{let mut c=v.clone();c.as_object_mut().ok_or("ID needs object")?.remove(field);Ok(format!("{prefix}{}",canonical_sha(&c)?))}
fn exact_id(v:&Value,field:&str,prefix:&str)->R<()>{if strv(v,field)?!=seal_id(v,field,prefix)?{return Err(format!("noncanonical {field}"))}Ok(())}

// Producer only: validate upstream structural binding. The source replay is
// deliberately not accepted as external authentication. A future adapter
// calls actual Store::a9r_lexical_lattice_verify on the canonical raw input.
fn source_envelope(raw:&str,lattice:&Value,replay:&Value)->R<bool>{
 keys(lattice,&["schema","status","text_sha256","source_artifact_sha256","tokens","diagnostics","receipt_id","classic_weights","human_semantics_acquired","world_commitment"])?;
 if lattice["schema"]!=SOURCE_SCHEMA||lattice["text_sha256"]!=raw_sha(raw)||lattice["classic_weights"]!=false||lattice["human_semantics_acquired"]!=false||lattice["world_commitment"]!=false{return Err("invalid lexical source envelope".into())}
 exact_id(lattice,"receipt_id","a9r-lattice-")?;
 let complete=lattice["status"]=="lexical_lattice_candidates";
 if !complete&&!matches!(strv(lattice,"status")?,"abstain_resource_limit"|"abstain_missing_lexical_prior"|"abstain_empty_input"){return Err("unsupported source status".into())}
 if complete&&!lattice["source_artifact_sha256"].as_str().is_some_and(hash_ok){return Err("source artifact pin absent".into())}
 if complete&&(raw.len()>SOURCE_MAX_BYTES||arr(lattice,"tokens")?.len()>SOURCE_MAX_SPANS||serde_json::to_vec(lattice).map_err(|e|e.to_string())?.len()>SOURCE_MAX_SEALED_BYTES){return Err("source complete envelope exceeds fixed A9r limits".into())}
 if complete{let mut n=0usize;let mut base=0;for t in arr(lattice,"tokens")?{n=n.checked_add(arr(t,"readings")?.len()+arr(t,"wrappers")?.len()).ok_or("source alternative count overflow")?;base+=usize::from(boolv(t,"orthographic")?);}if n>SOURCE_MAX_ALTERNATIVES||base>SOURCE_MAX_BASE{return Err("source complete inventory exceeds fixed A9r limits".into())}}
 if !complete&&!arr(lattice,"tokens")?.is_empty(){return Err("refusal has partial source tokens".into())}
 arr(lattice,"diagnostics")?;
 let expected=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":lattice["receipt_id"],"text_sha256":lattice["text_sha256"],"source_artifact_sha256":lattice["source_artifact_sha256"],"exact_source_replay_verified":true,"complete_lattice":complete,"world_commitment":false,"human_semantics_acquired":false});
 if *replay!=expected{return Err("source lexical replay linkage mismatch".into())}Ok(complete)
}
fn token_shape(raw:&str,t:&Value)->R<(usize,usize)>{
 keys(t,&["start","end","text","kind","orthographic","readings","wrappers","morphology"])?;
 let a=usizev(t,"start")?;let b=usizev(t,"end")?;let s=strv(t,"text")?;
 if a>=b||raw.get(a..b)!=Some(s)||s.chars().any(char::is_whitespace)||!matches!(strv(t,"kind")?,"word"|"punctuation"|"mixed"|"symbol"){return Err("invalid exact source span".into())}
 boolv(t,"orthographic")?;arr(t,"readings")?;arr(t,"wrappers")?;Ok((a,b))
}
fn producer_key(r:&Value,t:&Value)->R<Value>{
 keys(r,&["id","start","end","surface","lemma","lemma_sha256","upos","xpos","feats","provenance","admitted","source_attested_exact_form","evidence"])?;
 exact_id(r,"id","a9r-read-")?;
 if r["start"]!=t["start"]||r["end"]!=t["end"]||r["surface"]!=t["text"]||strv(r,"lemma")?.is_empty()||r["lemma_sha256"]!=raw_sha(strv(r,"lemma")?)||strv(r,"upos")?.is_empty()||strv(r,"xpos")?.is_empty()||strv(r,"provenance")?.is_empty()||!r["evidence"].is_object(){return Err("source lexical member is not bound to exact syntactic reading".into())}
 let feats: BTreeMap<String,String>=serde_json::from_value(r["feats"].clone()).map_err(|e|e.to_string())?;
 boolv(r,"admitted")?;boolv(r,"source_attested_exact_form")?;
 Ok(json!({"start":r["start"],"end":r["end"],"surface":r["surface"],"lemma":r["lemma"],"lemma_sha256":r["lemma_sha256"],"upos":r["upos"],"xpos":r["xpos"],"feats":feats}))
}
fn token_wrapper_counts(w:&[Value],t:&Value)->R<(usize,usize)>{let mut reusable=0;let mut weak=0;let mut seen=BTreeSet::new();for v in w{
 exact_id(v,"id","a9r-wrapper-")?;if !seen.insert(strv(v,"id")?)||v["start"]!=t["start"]||v["end"]!=t["end"]||v["surface"]!=t["text"]{return Err("wrapper path not bound to exact source span".into())}
 if boolv(v,"reusable")?{reusable+=1}else{weak+=1}
 }Ok((reusable,weak))}

/// Produce exact partition. All full source members remain present. IDs bind
/// only syntax-level identity, not a selected sense or semantic equivalence.
pub fn quotient_propose(raw:&str,lattice:&Value,source_replay:&Value)->R<Value>{
 let complete=source_envelope(raw,lattice,source_replay)?;
 let mut tokens=Vec::new();let mut seen_members=BTreeSet::new();let mut last_span=None;let mut base=Vec::new();
 let mut totals=[0usize;6];let mut cap_ok=true;
 for t in arr(lattice,"tokens")?{
  let (a,b)=token_shape(raw,t)?;if last_span.is_some_and(|x|x>=(a,b)){return Err("source spans not strictly ordered".into())}last_span=Some((a,b));if boolv(t,"orthographic")?{base.push((a,b));}
  let mut groups:BTreeMap<String,(Value,Vec<Value>)>=BTreeMap::new();
  for r in arr(t,"readings")?{
   if !seen_members.insert(strv(r,"id")?.to_owned()){return Err("duplicate source lexical member ID".into())}
   let key=producer_key(r,t)?;let id=format!("a9s-class-{}",canonical_sha(&key)?);
   let (old,members)=groups.entry(id).or_insert((key.clone(),vec![]));if *old!=key{return Err("class key hash collision".into())}members.push(r.clone());
  }
  let mut classes=Vec::new();let mut admitted_members=0usize;let mut admitted_classes=0usize;
  for (id,(key,mut members)) in groups{
   members.sort_by(|x,y|x["id"].as_str().cmp(&y["id"].as_str()));
   let member_ids=members.iter().map(|m|m["id"].clone()).collect::<Vec<_>>();
   let admitted_ids=members.iter().filter(|m|m["admitted"]==true).map(|m|m["id"].clone()).collect::<Vec<_>>();let admitted=!admitted_ids.is_empty();
   admitted_members+=admitted_ids.len();admitted_classes+=usize::from(admitted);
   classes.push(json!({"class_id":id,"key":key,"member_ids":member_ids,"admitted_member_ids":admitted_ids,"members":members,"admitted":admitted,"semantic_equivalence_claimed":false}));
  }
  let member_count=arr(t,"readings")?.len();let class_count=classes.len();let fixed_cap_satisfied=class_count<=FIXED_CLASS_CAP;cap_ok&=fixed_cap_satisfied;
  let (reusable_wrappers,weak_wrappers)=token_wrapper_counts(arr(t,"wrappers")?,t)?;
  totals[0]+=member_count;totals[1]+=class_count;totals[2]+=admitted_members;totals[3]+=admitted_classes;totals[4]+=reusable_wrappers;totals[5]+=weak_wrappers;
  tokens.push(json!({"start":a,"end":b,"text":t["text"],"kind":t["kind"],"orthographic":t["orthographic"],"classes":classes,
    "provenance_member_count":member_count,"syntax_class_count":class_count,"admitted_member_count":admitted_members,"admitted_class_count":admitted_classes,
    "fixed_class_cap_satisfied":fixed_cap_satisfied,"wrappers":t["wrappers"],"morphology":t["morphology"],"reusable_wrapper_count":reusable_wrappers,"weak_wrapper_count":weak_wrappers}));
 }
 if complete{
  let mut p=0;for &(a,b) in &base{if a<p||!raw.get(p..a).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("source base partition incomplete".into())}p=b;}
  if !raw.get(p..).is_some_and(|s|s.chars().all(char::is_whitespace)){return Err("source base partition omits input".into())}
  for t in &tokens{if t["orthographic"]==false{let a=usizev(t,"start")?;let b=usizev(t,"end")?;let mut p=a;for &(x,y) in base.iter().filter(|(x,_)|*x>=a&&*x<b){if x!=p||y>b{return Err("source merged edge misaligned".into())}p=y;}if p!=b||arr(t,"classes")?.is_empty()&&arr(t,"wrappers")?.is_empty(){return Err("source merged edge unjustified".into())}}}
 }
 let mut out=json!({"schema":QUOTIENT_SCHEMA,"status":if !complete{"quotient_source_refusal"}else if !cap_ok{"quotient_complete_class_cap_exceeded"}else{"quotient_complete_within_fixed_class_cap"},
   "source_lattice_receipt_id":lattice["receipt_id"],"source_lattice_sha256":canonical_sha(lattice)?,"source_text_sha256":lattice["text_sha256"],"source_artifact_sha256":lattice["source_artifact_sha256"],"source_status":lattice["status"],
   "source_replay":source_replay,"source_diagnostics":lattice["diagnostics"],"tokens":tokens,"fixed_class_cap":FIXED_CLASS_CAP,"fixed_class_cap_satisfied":complete&&cap_ok,
   "provenance_member_count":totals[0],"syntax_class_count":totals[1],"admitted_member_count":totals[2],"admitted_class_count":totals[3],"reusable_wrapper_count":totals[4],"weak_wrapper_count":totals[5],
   "reusable_wrapper_composition_blocker":totals[4]>0,"source_lattice_complete":complete,"all_source_members_preserved":true,"all_wrapper_alternatives_preserved":true,"syntax_equivalence_only":true,"semantic_equivalence_claimed":false,"sense_resolved":false,"human_semantics_acquired":false,"world_commitment":false,"classic_weights":false,"external_source_authenticated":false});
 out["receipt_id"]=json!(seal_id(&out,"receipt_id","a9s-quotient-")?);Ok(out)
}

// Independent checker: it does not call producer_key, source_envelope,
// token_shape, token_wrapper_counts or quotient_propose. It starts with the
// original source inventory, reconstructs exact typed keys independently,
// verifies every claimed member and checks the pairwise equivalence relation.
// A complete read-only Store replay remains an external precondition.
fn checker_hash(v:&Value)->R<String>{let bytes=serde_json::to_vec(v).map_err(|e|e.to_string())?;let mut h=Sha256::new();h.update(bytes);Ok(format!("{:x}",h.finalize()))}
fn checker_id(v:&Value,k:&str,prefix:&str)->R<()> {let mut obj=v.as_object().cloned().ok_or("checker object")?;let id=obj.remove(k).ok_or("checker absent receipt ID")?;let expected=format!("{prefix}{}",checker_hash(&Value::Object(obj))?);if id!=expected{return Err("checker ID mismatch".into())}Ok(())}
fn checker_key(r:&Value)->R<Value>{
 let fields=["start","end","surface","lemma","lemma_sha256","upos","xpos","feats"];
 let ro=r.as_object().ok_or("checker reading object")?;let mut m=serde_json::Map::new();for name in fields{m.insert(name.into(),ro.get(name).ok_or("checker missing exact key field")?.clone());}
 let mut h=Sha256::new();h.update(strv(r,"lemma")?.as_bytes());if r["lemma_sha256"]!=format!("{:x}",h.finalize()){return Err("checker lemma digest mismatch".into())}
 let f=r["feats"].as_object().ok_or("checker feature map")?;if f.values().any(|v|!v.is_string())||strv(r,"lemma")?.is_empty()||strv(r,"upos")?.is_empty()||strv(r,"xpos")?.is_empty(){return Err("checker malformed lexical key".into())}
 Ok(Value::Object(m))
}
fn same_key(a:&Value,b:&Value)->bool{["start","end","surface","lemma","lemma_sha256","upos","xpos","feats"].iter().all(|k|a[*k]==b[*k])}

/// Verify exact source inventory partition independently. No parser or
/// semantic interpretation is verified here; all member evidence stays
/// attached to the original source-replayed record.
pub fn quotient_verify(raw:&str,lattice:&Value,replay:&Value,claim:&Value)->R<Value>{
 checker_id(lattice,"receipt_id","a9r-lattice-")?;checker_id(claim,"receipt_id","a9s-quotient-")?;
 let mut h=Sha256::new();h.update(raw.as_bytes());let raw_digest=format!("{:x}",h.finalize());
 if lattice["schema"]!=SOURCE_SCHEMA||lattice["text_sha256"]!=raw_digest||lattice["world_commitment"]!=false||lattice["human_semantics_acquired"]!=false||lattice["classic_weights"]!=false{return Err("checker source envelope mismatch".into())}
 keys(lattice,&["schema","status","text_sha256","source_artifact_sha256","tokens","diagnostics","receipt_id","classic_weights","human_semantics_acquired","world_commitment"])?;
 let complete=lattice["status"]=="lexical_lattice_candidates";if complete&&!lattice["source_artifact_sha256"].as_str().is_some_and(hash_ok){return Err("checker source artifact missing".into())}
 if !complete&&!matches!(strv(lattice,"status")?,"abstain_resource_limit"|"abstain_missing_lexical_prior"|"abstain_empty_input"){return Err("checker invalid source refusal".into())}
 keys(replay,&["status","receipt_id","text_sha256","source_artifact_sha256","exact_source_replay_verified","complete_lattice","world_commitment","human_semantics_acquired"])?;
 if replay["status"]!="verified_exact_lexical_lattice_receipt"||replay["receipt_id"]!=lattice["receipt_id"]||replay["text_sha256"]!=raw_digest||replay["source_artifact_sha256"]!=lattice["source_artifact_sha256"]||replay["complete_lattice"]!=complete||replay["exact_source_replay_verified"]!=true||replay["world_commitment"]!=false||replay["human_semantics_acquired"]!=false{return Err("checker source replay linkage mismatch".into())}
 keys(claim,&["schema","status","source_lattice_receipt_id","source_lattice_sha256","source_text_sha256","source_artifact_sha256","source_status","source_replay","source_diagnostics","tokens","fixed_class_cap","fixed_class_cap_satisfied","provenance_member_count","syntax_class_count","admitted_member_count","admitted_class_count","reusable_wrapper_count","weak_wrapper_count","reusable_wrapper_composition_blocker","source_lattice_complete","all_source_members_preserved","all_wrapper_alternatives_preserved","syntax_equivalence_only","semantic_equivalence_claimed","sense_resolved","human_semantics_acquired","world_commitment","classic_weights","external_source_authenticated","receipt_id"])?;
 if claim["schema"]!=QUOTIENT_SCHEMA||claim["source_lattice_receipt_id"]!=lattice["receipt_id"]||claim["source_lattice_sha256"]!=checker_hash(lattice)?||claim["source_text_sha256"]!=raw_digest||claim["source_artifact_sha256"]!=lattice["source_artifact_sha256"]||claim["source_status"]!=lattice["status"]||claim["source_replay"]!=*replay||claim["source_diagnostics"]!=lattice["diagnostics"]||claim["source_lattice_complete"]!=complete||claim["fixed_class_cap"]!=FIXED_CLASS_CAP{return Err("checker quotient source binding mismatch".into())}
 for k in ["all_source_members_preserved","all_wrapper_alternatives_preserved","syntax_equivalence_only"]{if claim[k]!=true{return Err("checker required quotient invariants absent".into())}}
 for k in ["semantic_equivalence_claimed","sense_resolved","human_semantics_acquired","world_commitment","classic_weights","external_source_authenticated"]{if claim[k]!=false{return Err("checker prohibited semantic/authentication claim".into())}}
 let src=arr(lattice,"tokens")?;let dst=arr(claim,"tokens")?;if src.len()!=dst.len()||!complete&&!src.is_empty(){return Err("checker source token inventory changed".into())}
 if complete{let bytes=serde_json::to_vec(lattice).map_err(|e|e.to_string())?.len();if raw.len()>SOURCE_MAX_BYTES||src.len()>SOURCE_MAX_SPANS||bytes>SOURCE_MAX_SEALED_BYTES{return Err("checker source envelope exceeds fixed A9r limits".into())}
  let nr=src.iter().map(|t|arr(t,"readings").map(Vec::len)).collect::<R<Vec<_>>>()?.into_iter().sum::<usize>();let nw=src.iter().map(|t|arr(t,"wrappers").map(Vec::len)).collect::<R<Vec<_>>>()?.into_iter().sum::<usize>();let nbase=src.iter().filter(|t|t["orthographic"]==true).count();if nr.saturating_add(nw)>SOURCE_MAX_ALTERNATIVES||nbase>SOURCE_MAX_BASE{return Err("checker source inventory exceeds fixed A9r limits".into())}}
 let mut all_ids=BTreeSet::new();let mut source_spans=BTreeSet::new();let mut base=Vec::new();let mut prev=None;let mut totals=[0usize;6];let mut cap=true;let mut pair_checks=0usize;
 for (s,q) in src.iter().zip(dst){
  keys(s,&["start","end","text","kind","orthographic","readings","wrappers","morphology"])?;
  keys(q,&["start","end","text","kind","orthographic","classes","provenance_member_count","syntax_class_count","admitted_member_count","admitted_class_count","fixed_class_cap_satisfied","wrappers","morphology","reusable_wrapper_count","weak_wrapper_count"])?;
  for k in ["start","end","text","kind","orthographic","wrappers","morphology"]{if s[k]!=q[k]{return Err(format!("checker source token field changed: {k}"))}}
  let a=usizev(s,"start")?;let b=usizev(s,"end")?;if a>=b||raw.get(a..b)!=Some(strv(s,"text")?)||strv(s,"text")?.chars().any(char::is_whitespace)||!source_spans.insert((a,b))||prev.is_some_and(|p|p>=(a,b)){return Err("checker exact source span invalid".into())}prev=Some((a,b));if boolv(s,"orthographic")?{base.push((a,b));}
  if !matches!(strv(s,"kind")?,"word"|"punctuation"|"symbol"|"mixed"){return Err("checker token kind invalid".into())}
  let mut members=BTreeMap::<String,&Value>::new();for r in arr(s,"readings")?{
   keys(r,&["id","start","end","surface","lemma","lemma_sha256","upos","xpos","feats","provenance","admitted","source_attested_exact_form","evidence"])?;
   checker_id(r,"id","a9r-read-")?;checker_key(r)?;boolv(r,"admitted")?;boolv(r,"source_attested_exact_form")?;
   if r["start"]!=s["start"]||r["end"]!=s["end"]||r["surface"]!=s["text"]||!r["evidence"].is_object()||strv(r,"provenance")?.is_empty(){return Err("checker source reading span/evidence mismatch".into())}
   let id=strv(r,"id")?.to_owned();if !all_ids.insert(id.clone())||members.insert(id,r).is_some(){return Err("checker duplicate source member".into())}
  }
  let mut owner=BTreeMap::<String,String>::new();let mut admitted_member_count=0;let mut admitted_class_count=0;let mut last_id=None::<String>;
  let classes=arr(q,"classes")?;
  for c in classes{
   keys(c,&["class_id","key","member_ids","admitted_member_ids","members","admitted","semantic_equivalence_claimed"])?;
   let id=strv(c,"class_id")?.to_owned();if last_id.as_ref().is_some_and(|x|x>=&id)||c["semantic_equivalence_claimed"]!=false{return Err("checker duplicate/unordered/semantic class".into())}last_id=Some(id.clone());
   let class_members=arr(c,"members")?;if class_members.is_empty(){return Err("checker empty class".into())}
   let mut seen=Vec::new();let mut admitted=Vec::new();let mut prior=None::<String>;
   for m in class_members{
    let mid=strv(m,"id")?.to_owned();if prior.as_ref().is_some_and(|p|p>=&mid){return Err("checker unordered/duplicate class member".into())}prior=Some(mid.clone());
    let original=members.get(&mid).ok_or("checker member not in source")?;if *original!=m||owner.insert(mid.clone(),id.clone()).is_some(){return Err("checker member changed or repeated".into())}
    let key=checker_key(original)?;let expected_id=format!("a9s-class-{}",checker_hash(&key)?);
    if c["key"]!=key||id!=expected_id{return Err("checker class key differs from exact source identity".into())}
    seen.push(json!(mid));if boolv(original,"admitted")?{admitted.push(json!(mid));}
   }
   if c["member_ids"]!=json!(seen)||c["admitted_member_ids"]!=json!(admitted)||c["admitted"]!=!admitted.is_empty(){return Err("checker class membership/admission changed".into())}
   admitted_member_count+=admitted.len();admitted_class_count+=usize::from(!admitted.is_empty());
  }
  if owner.len()!=members.len()||members.keys().any(|k|!owner.contains_key(k)){return Err("checker quotient fails exact source coverage".into())}
  // Independent equivalence-relation check: every source pair belongs to the
  // same class iff all exact syntactic fields are identical, not just hash.
  let pairs=members.iter().collect::<Vec<_>>();for i in 0..pairs.len(){for j in i+1..pairs.len(){pair_checks+=1;let (a,x)=pairs[i];let (b,y)=pairs[j];if same_key(x,y)!=(owner[a]==owner[b]){return Err("checker partition not exact equivalence relation".into())}}}
  let mut rw=0;let mut ww=0;let mut wraps=BTreeSet::new();for w in arr(s,"wrappers")?{checker_id(w,"id","a9r-wrapper-")?;if !wraps.insert(strv(w,"id")?)||w["start"]!=s["start"]||w["end"]!=s["end"]||w["surface"]!=s["text"]{return Err("checker wrapper changed/duplicated".into())}if boolv(w,"reusable")?{rw+=1}else{ww+=1}}
  // All wrapper paths and their components, evidence, admission and exact
  // alignment are compared as full original Values, not quotient members.
  let n=members.len();let k=classes.len();let within=k<=FIXED_CLASS_CAP;cap&=within;
  for (field,expected) in [("provenance_member_count",n),("syntax_class_count",k),("admitted_member_count",admitted_member_count),("admitted_class_count",admitted_class_count),("reusable_wrapper_count",rw),("weak_wrapper_count",ww)]{if usizev(q,field)?!=expected{return Err("checker per-token count mismatch".into())}}
  if q["fixed_class_cap_satisfied"]!=within{return Err("checker class cap flag mismatch".into())}
  for (j,v) in [n,k,admitted_member_count,admitted_class_count,rw,ww].into_iter().enumerate(){totals[j]+=v}
 }
 if complete{
  let mut cursor=0;for &(a,b) in &base{if raw.get(cursor..a).is_none_or(|s|s.chars().any(|c|!c.is_whitespace())){return Err("checker incomplete/overlapping source orthographic partition".into())}cursor=b;}
  if raw.get(cursor..).is_none_or(|s|s.chars().any(|c|!c.is_whitespace())){return Err("checker source coverage remainder".into())}
  for t in src.iter().filter(|t|t["orthographic"]==false){let a=usizev(t,"start")?;let b=usizev(t,"end")?;let mut here=a;for &(x,y) in &base{if x>=a&&x<b{if x!=here||y>b{return Err("checker merged source span invalid".into())}here=y}}if here!=b||arr(t,"readings")?.is_empty()&&arr(t,"wrappers")?.is_empty(){return Err("checker unjustified merged source span".into())}}
 }
 for (i,k) in ["provenance_member_count","syntax_class_count","admitted_member_count","admitted_class_count","reusable_wrapper_count","weak_wrapper_count"].into_iter().enumerate(){if usizev(claim,k)?!=totals[i]{return Err("checker aggregate count mismatch".into())}}
 let status=if !complete{"quotient_source_refusal"}else if cap{"quotient_complete_within_fixed_class_cap"}else{"quotient_complete_class_cap_exceeded"};
 if claim["status"]!=status||claim["fixed_class_cap_satisfied"]!=(complete&&cap)||claim["reusable_wrapper_composition_blocker"]!=(totals[4]>0){return Err("checker quotient status/cap/wrapper blocker mismatch".into())}
 Ok(json!({"status":"verified_exact_syntax_partition","quotient_receipt_id":claim["receipt_id"],"source_lattice_receipt_id":lattice["receipt_id"],"source_lattice_sha256":checker_hash(lattice)?,"source_replay_linkage_verified":true,"source_inventory_partition_verified":true,"pairwise_equivalence_checks":pair_checks,"provenance_member_count":totals[0],"syntax_class_count":totals[1],"fixed_class_cap_satisfied":complete&&cap,"all_wrapper_alternatives_preserved":true,"semantic_equivalence_claimed":false,"sense_resolved":false,"human_semantics_acquired":false,"world_commitment":false,"external_source_authenticated":false}))
}

#[cfg(test)]
mod tests{
 use super::*;
 // Completely invented source-shaped fixtures. These receipts are sealed
 // solely to exercise the pure partition mechanics; they do not represent
 // actual EWT observations, actual A9r replay or authenticated provenance.
 fn member(a:usize,b:usize,s:&str,lemma:&str,upos:&str,xpos:&str,feats:Value,tag:&str,admitted:bool,exact:bool)->Value{
  let mut v=json!({"start":a,"end":b,"surface":s,"lemma":lemma,"lemma_sha256":raw_sha(lemma),"upos":upos,"xpos":xpos,"feats":feats,"provenance":tag,"admitted":admitted,"source_attested_exact_form":exact,"evidence":{"fixture_only":true,"tag":tag,"source":"invented-not-EWT"}});v["id"]=json!(seal_id(&v,"id","a9r-read-").unwrap());v
 }
 fn wrap(a:usize,b:usize,s:&str,tag:&str,reusable:bool)->Value{let mut x=json!({"start":a,"end":b,"surface":s,"reusable":reusable,"admitted":false,"exact_component_alignment":false,"source_record":{"fixture_only":true,"tag":tag},"components":[{"fixture":"unresolved-split"}]});x["id"]=json!(seal_id(&x,"id","a9r-wrapper-").unwrap());x}
 fn token(a:usize,b:usize,s:&str,kind:&str,orthographic:bool,mut readings:Vec<Value>,wrappers:Vec<Value>)->Value{readings.sort_by(|x,y|x["id"].as_str().cmp(&y["id"].as_str()));json!({"start":a,"end":b,"text":s,"kind":kind,"orthographic":orthographic,"readings":readings,"wrappers":wrappers,"morphology":{"status":"invented-mechanics-only"}})}
 fn source(raw:&str,status:&str,tokens:Vec<Value>)->(Value,Value){let mut l=json!({"schema":SOURCE_SCHEMA,"status":status,"text_sha256":raw_sha(raw),"source_artifact_sha256":raw_sha("fake-a9s-artifact-not-registered"),"tokens":tokens,"diagnostics":[{"fixture_only":true}],"classic_weights":false,"human_semantics_acquired":false,"world_commitment":false});l["receipt_id"]=json!(seal_id(&l,"receipt_id","a9r-lattice-").unwrap());let r=json!({"status":"verified_exact_lexical_lattice_receipt","receipt_id":l["receipt_id"],"text_sha256":l["text_sha256"],"source_artifact_sha256":l["source_artifact_sha256"],"exact_source_replay_verified":true,"complete_lattice":status=="lexical_lattice_candidates","world_commitment":false,"human_semantics_acquired":false});(l,r)}
 fn fixtures()->(String,Value,Value){
  let raw="Kelim!";let mut r=vec![];
  // Five syntax classes, twelve distinct provenance members, different
  // source-attestation and admission flags. Same features alone does not
  // merge a different lemma; same lemma alone does not merge a feature.
  for n in 0..12{let (lemma,upos,xpos,feats)=match n{0..=2=>("kelim","NOUN","NN",json!({"Number":"Sing"})),3..=5=>("kelim","NOUN","NNS",json!({"Number":"Plur"})),6..=7=>("kelima","NOUN","NN",json!({"Number":"Sing"})),8..=9=>("kelim","VERB","VB",json!({})),_=>("kelim","PROPN","NNP",json!({"Number":"Sing"}))};r.push(member(0,5,"Kelim",lemma,upos,xpos,feats,&format!("invented-member-{n}"),n<9,n%2==0));}
  let punct=member(5,6,"!","!","PUNCT",".",json!({}),"invented-punctuation",true,true);
  let (l,replay)=source(raw,"lexical_lattice_candidates",vec![token(0,5,"Kelim","word",true,r,vec![wrap(0,5,"Kelim","invented-wrapper-A",true),wrap(0,5,"Kelim","invented-wrapper-B",false)]),token(5,6,"!","punctuation",true,vec![punct],vec![])]);(raw.into(),l,replay)
 }
 fn reseal(v:&mut Value){v["receipt_id"]=json!(seal_id(v,"receipt_id","a9s-quotient-").unwrap())}
 fn exposure(raw:&str,l:&Value,r:&Value,q:&Value){eprintln!("A9S_AUTHORED_EXPOSURE {}",json!({"raw":raw,"fake_source":l,"fake_replay":r,"quotient":q}));}
 #[test]fn a9s_exact_partition_retains_members_flags_and_wrappers(){
  let (raw,l,r)=fixtures();let q=quotient_propose(&raw,&l,&r).unwrap();assert_eq!(q["status"],"quotient_complete_within_fixed_class_cap");assert_eq!(q["tokens"][0]["provenance_member_count"],12);assert_eq!(q["tokens"][0]["syntax_class_count"],5);assert_eq!(q["tokens"][0]["admitted_member_count"],9);assert_eq!(q["tokens"][0]["admitted_class_count"],4);assert_eq!(q["tokens"][0]["wrappers"],l["tokens"][0]["wrappers"]);assert_eq!(q["reusable_wrapper_composition_blocker"],true);assert_eq!(q["semantic_equivalence_claimed"],false);assert_eq!(q["external_source_authenticated"],false);
  exposure(&raw,&l,&r,&q);let v=quotient_verify(&raw,&l,&r,&q).unwrap();assert_eq!(v["pairwise_equivalence_checks"],66);assert_eq!(v["source_inventory_partition_verified"],true);assert_eq!(q,quotient_propose(&raw,&l,&r).unwrap());
 }
 #[test]fn a9s_nine_distinct_classes_keep_all_and_refuse_fixed_budget(){
  let raw="miv";let members=(0..9).map(|i|member(0,3,raw,"miv","NOUN","NN",json!({"InventedFeature":format!("v{i}")}),"invented-cap-control",true,true)).collect();
  let (l,r)=source(raw,"lexical_lattice_candidates",vec![token(0,3,raw,"word",true,members,vec![])]);let q=quotient_propose(raw,&l,&r).unwrap();assert_eq!(q["syntax_class_count"],9);assert_eq!(q["provenance_member_count"],9);assert_eq!(q["status"],"quotient_complete_class_cap_exceeded");assert_eq!(q["fixed_class_cap_satisfied"],false);assert_eq!(arr(&q["tokens"][0],"classes").unwrap().len(),9);exposure(raw,&l,&r,&q);assert_eq!(quotient_verify(raw,&l,&r,&q).unwrap()["fixed_class_cap_satisfied"],false);
 }
 #[test]fn a9s_independent_checker_rejects_resealed_tampering(){
  let (raw,l,r)=fixtures();let q=quotient_propose(&raw,&l,&r).unwrap();
  let mut x=q.clone();x["tokens"][0]["classes"].as_array_mut().unwrap().pop();reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();let orig=x["tokens"][0]["classes"][0]["members"][0].clone();x["tokens"][0]["classes"][1]["members"].as_array_mut().unwrap().push(orig);reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();let b=x["tokens"][0]["classes"][0]["admitted"].as_bool().unwrap();x["tokens"][0]["classes"][0]["admitted"]=json!(!b);reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();x["tokens"][0]["classes"][0]["key"]["lemma"]=json!("other");reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();x["tokens"][0]["wrappers"].as_array_mut().unwrap().pop();reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();x["tokens"][0]["morphology"]["status"]=json!("invented-forged");reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  let mut x=q.clone();x["human_semantics_acquired"]=json!(true);reseal(&mut x);exposure(&raw,&l,&r,&x);assert!(quotient_verify(&raw,&l,&r,&x).is_err());
  assert!(quotient_verify("Kelam!",&l,&r,&q).is_err());
 }
 #[test]fn a9s_exact_span_identity_utf8_case_and_repeat(){
  let raw="Élan Élan?";let first=member(0,5,"Élan","élan","NOUN","NN",json!({}),"invented-utf8-1",true,false);let rival=member(0,5,"Élan","Élan","NOUN","NN",json!({}),"invented-utf8-2",true,true);let second=member(6,11,"Élan","élan","NOUN","NN",json!({}),"invented-utf8-3",true,false);
  let (l,r)=source(raw,"lexical_lattice_candidates",vec![token(0,5,"Élan","word",true,vec![first,rival],vec![]),token(6,11,"Élan","word",true,vec![second],vec![]),token(11,12,"?","punctuation",true,vec![],vec![])]);
  let q=quotient_propose(raw,&l,&r).unwrap();assert_eq!(q["syntax_class_count"],3);assert_eq!(q["tokens"][2]["classes"],json!([]));assert_ne!(q["tokens"][0]["classes"][0]["class_id"],q["tokens"][1]["classes"][0]["class_id"]);exposure(raw,&l,&r,&q);quotient_verify(raw,&l,&r,&q).unwrap();
 }
 #[test]fn a9s_source_refusal_and_stale_or_duplicate_members_fail_closed(){
  let raw="unresolved";let (l,r)=source(raw,"abstain_resource_limit",vec![]);let q=quotient_propose(raw,&l,&r).unwrap();assert_eq!(q["status"],"quotient_source_refusal");assert_eq!(q["fixed_class_cap_satisfied"],false);assert_eq!(q["tokens"],json!([]));exposure(raw,&l,&r,&q);quotient_verify(raw,&l,&r,&q).unwrap();
  let too_long="q".repeat(SOURCE_MAX_BYTES+1);let (oversize,over_replay)=source(&too_long,"lexical_lattice_candidates",vec![]);assert!(quotient_propose(&too_long,&oversize,&over_replay).is_err());eprintln!("A9S_AUTHORED_EXPOSURE {}",json!({"raw":too_long,"fake_source":oversize,"fake_replay":over_replay}));
  let (raw,mut l,r)=fixtures();let bad_replay=json!({"status":"invented-wrong-replay"});assert!(quotient_propose(&raw,&l,&bad_replay).is_err());
  let duplicate=l["tokens"][0]["readings"][0].clone();l["tokens"][0]["readings"].as_array_mut().unwrap().push(duplicate);l["receipt_id"]=json!(seal_id(&l,"receipt_id","a9r-lattice-").unwrap());let mut x=r;x["receipt_id"]=l["receipt_id"].clone();assert!(quotient_propose(&raw,&l,&x).is_err());eprintln!("A9S_AUTHORED_EXPOSURE {}",json!({"raw":raw,"fake_source":l,"fake_replay":x}));
 }
}
