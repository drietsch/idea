//! Read-only adapter from the current, independently verified finite A9u
//! syntax inventory to exact source-local reader hypotheses. This does not
//! replace the historical A7b/Phase33 path, assign thematic roles, attest a
//! human parse, or assert a fact. Every verified tree candidate, its selected lexical class/member alternatives,
//! and each blocking path are retained; unselected class inventory is pinned by the parent receipt; no selection by scores or surface heuristics.
use super::{Res,Store,sha};
use super::a9u_compose::{Candidate,ComposeResult,PathAlternative};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::collections::{BTreeMap,BTreeSet};

const SCHEMA:&str="idea-a9u-reader-syntax-evidence-v1";
const MAX_SOURCE_BYTES:usize=1024;
const MAX_BRIDGE_RECEIPT_BYTES:usize=1024*1024;
fn raw_sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn require(ok:bool,msg:&str)->Res<()>{if ok{Ok(())}else{Err(msg.to_owned().into())}}
fn seal(mut value:Value)->Res<Value>{value["receipt_sha256"]=json!(sha(&value)?);Ok(value)}
fn verify_seal(v:&Value,key:&str)->Res<()>{let mut b=v.clone();let removed=b.as_object_mut().ok_or("syntax receipt must be object")?.remove(key).ok_or("syntax receipt absent seal")?;require(removed==sha(&b)?,"syntax receipt digest mismatch")}
fn base(text:&str,status:&str)->Value{json!({
    "schema":SCHEMA,"status":status,"source_sha256":raw_sha(text),
    "parent_receipt_sha256":Value::Null,"independent_verification_sha256":Value::Null,
    "known_catalogue_candidate_set_verified":false,"all_physical_paths_supported":false,
    "every_candidate_has_reusable_cover_and_admitted_classes":false,"all_candidates_have_physical_components":false,
    "usable_for_conditional_syntax_hypothesis":false,"unique_syntax_within_catalogue":false,
    "alternatives":[],"physical_path_inventory":[],"candidate_count":Value::Null,
    "human_parse_attested":false,"human_semantics_acquired":false,"semantic_roles_assigned":false,
    "scope_verified":false,"sense_resolved":false,"world_commitment":false,
    "complete_answer_verified":false,"measurement_written":false,"raw_text_persisted":false,"classic_weights":false
})}
fn finish(mut v:Value,text:&str)->Res<Value>{
    let bytes=serde_json::to_vec(&v)?.len();
    if bytes.saturating_add(100)>MAX_BRIDGE_RECEIPT_BYTES{
        let mut b=base(text,"abstain_projection_resource_limit");
        for k in ["parent_receipt_sha256","independent_verification_sha256","candidate_count","upstream_status","upstream_parser_status"]{
            b[k]=v[k].clone();
        }
        b["required_projection_bytes"]=json!(bytes);b["receipt_byte_limit"]=json!(MAX_BRIDGE_RECEIPT_BYTES);v=b;
    }
    seal(v)
}
fn no_nonspace_gap(text:&str,a:usize,b:usize)->bool{
    a<=b&&text.get(a..b).is_some_and(|s|s.chars().all(char::is_whitespace))
}
/// Exact path/component ownership. A virtual component's parent raw span is
/// retained, but its own start/end stay null, never invented from its lemma.
fn physical_components(text:&str,path:&PathAlternative)->Res<Vec<Value>>{
    require(!path.unresolved&&!path.components.is_empty(),"unresolved path has no complete candidate projection")?;
    let mut at=0;let mut ordinal=0;let mut out=Vec::new();
    for parent in &path.choices{
        require(no_nonspace_gap(text,at,parent.start)&&parent.start<parent.end&&text.get(parent.start..parent.end).is_some(),"invalid physical parent coverage")?;
        require(parent.unresolved_reason.is_none()&&!parent.ownership.is_empty(),"unresolved or empty owner")?;
        let mut p=parent.start;
        for (i,owner) in parent.ownership.iter().enumerate(){
            require(owner.ordinal==i,"invalid component ordinal")?;
            let classes=path.components.get(ordinal).ok_or("missing owned component")?;
            require(!classes.is_empty()&&classes.iter().all(|c|c.span_index==parent.span_index),"component owner/class mismatch")?;
            let surface=match (owner.raw_start,owner.raw_end,owner.virtual_component){
                (Some(a),Some(b),false)=>{
                    require(parent.alignment=="plain"||parent.alignment=="exact_partition","invalid exact owner mode")?;
                    require(a==p&&a<b&&b<=parent.end,"noncontiguous exact physical ownership")?;
                    let raw=text.get(a..b).ok_or("component UTF8 cut")?;
                    require(classes.iter().all(|c|c.form==raw),"component surface is not exact source")?;
                    p=b;Some(raw)
                }
                (None,None,true)=>{
                    require(parent.alignment=="virtual_replace_whole","invalid virtual owner mode")?;None
                }
                _=>return Err("mixed virtual and exact component offsets".into()),
            };
            out.push(json!({"component_index":ordinal,"source_start_byte":owner.raw_start,"source_end_byte":owner.raw_end,
                "source_surface":surface,"virtual_component":owner.virtual_component,
                "parent_start_byte":parent.start,"parent_end_byte":parent.end,"parent_source_surface":text.get(parent.start..parent.end),
                "parent_span_index":parent.span_index,"parent_variant_id":parent.variant_id,
                "parent_component_ordinal":owner.ordinal,"parent_alignment":parent.alignment}));
            ordinal+=1;
        }
        if parent.alignment!="virtual_replace_whole"{require(p==parent.end,"component ownership does not cover parent")?;}
        at=parent.end;
    }
    require(ordinal==path.components.len()&&no_nonspace_gap(text,at,text.len()),"incomplete owned component partition")?;
    Ok(out)
}
fn project_candidate(text:&str,path:&PathAlternative,c:&Candidate)->Res<Value>{
    let owned=physical_components(text,path)?;
    let n=owned.len();
    require(c.tree.path_id==path.path_id&&n>0&&n<=16&&c.tree.root<n&&c.tree.span_indices.iter().copied().eq(0..n)&&c.tree.class_ids.len()==n&&c.class_evidence.len()==n&&c.tree.edges.len()+1==n,"invalid tree/physical component alignment")?;
    require(c.candidate_id==format!("a9uc-{}",sha(&c.tree)?),"candidate content identity mismatch")?;
    let mut parents=vec![None;n];
    for e in &c.tree.edges{
        require(e.child<n&&e.head<n&&e.child!=e.head&&e.child!=c.tree.root&&!e.relation.is_empty()&&e.relation!="root","invalid dependency edge")?;
        require(parents[e.child].replace(e.head).is_none(),"duplicate incoming dependency")?;
    }
    for i in 0..n{
        let mut j=i;let mut seen=BTreeSet::new();
        while j!=c.tree.root{require(seen.insert(j),"cyclic projected dependency")?;j=parents[j].ok_or("disconnected projected dependency")?;}
    }
    let mut tokens=Vec::new();
    for (i,mut location) in owned.into_iter().enumerate(){
        let class=path.components[i].iter().find(|r|r.class_id==c.tree.class_ids[i]).ok_or("tree-selected class missing from complete path inventory")?;
        let e=&c.class_evidence[i];
        require(e.span_index==i&&e.class_id==class.class_id&&e.member_ids==class.member_ids&&e.admitted_member_ids==class.admitted_member_ids,"projected class member proof mismatch")?;
        location["selected_class"]=serde_json::to_value(class)?;
        location["class_evidence"]=serde_json::to_value(e)?;
        tokens.push(location);
    }
    // Project every direct dependent of the root, not just argument-looking
    // positions. Preserve all descendants so scope, negation, case and
    // modifiers can be examined rather than silently discarded.
    let mut root_children=Vec::new();
    for e in c.tree.edges.iter().filter(|e|e.head==c.tree.root){
        let members=(0..n).filter(|i|{
            let mut j=*i;
            while j!=c.tree.root{
                if j==e.child{return true}
                let Some(p)=parents[j]else{return false};j=p;
            }
            false
        }).collect::<Vec<_>>();
        let mut contiguous=members.windows(2).all(|p|p[0]+1==p[1])&&members.iter().all(|i|tokens[*i]["virtual_component"]==false);
        if contiguous{
            for p in members.windows(2){
                let a=tokens[p[0]]["source_end_byte"].as_u64().unwrap() as usize;
                let b=tokens[p[1]]["source_start_byte"].as_u64().unwrap() as usize;
                contiguous &= no_nonspace_gap(text,a,b);
            }
        }
        let subtree_span=if contiguous{
            let a=tokens[*members.first().ok_or("empty dependency subtree")?]["source_start_byte"].as_u64().ok_or("missing subtree start")? as usize;
            let b=tokens[*members.last().ok_or("empty dependency subtree")?]["source_end_byte"].as_u64().ok_or("missing subtree end")? as usize;
            json!({"start_byte":a,"end_byte":b,"surface":text.get(a..b).ok_or("invalid subtree range")?})
        }else{Value::Null};
        root_children.push(json!({"child_component_index":e.child,"dependency_relation":e.relation,
            "subtree_components":members,"exact_contiguous_source_span":subtree_span,"semantic_role":Value::Null}));
    }
    Ok(json!({"candidate_id":c.candidate_id,"path_id":path.path_id,"root_component_index":c.tree.root,
        "components":tokens,"dependency_edges":c.tree.edges,"root_children":root_children,
        "all_compatible_fragment_instances":c.instances,"all_admitting_fragment_instances":c.proof_instances,
        "reusable_cover":c.reusable_cover,"all_selected_lexical_classes_admitted":c.lexical_admitted,
        "protected_syntax":c.protected,"human_parse_attested":false,"semantic_roles_assigned":false,
        "world_commitment":false,"conditional_not_answer":true}))
}
/// Not exposed to caller-supplied JSON. The public Store method below invokes
/// the actual registered composer and independent verifier at request time.
/// Hashes checked here pin the compact projection to that exact receipt.
pub(super) fn project_verified(text:&str,parent:&Value)->Res<Value>{
    require(parent["schema"]=="idea-a9u-app-syntax-receipt-v1"&&parent["source_sha256"]==raw_sha(text)
        &&parent["human_parse_attested"]==false&&parent["human_semantics_acquired"]==false
        &&parent["scope_verified"]==false&&parent["world_commitment"]==false&&parent["measurement_written"]==false
        &&parent["classic_weights"]==false&&parent["lexical_semantic_equivalence_claimed"]==false,"unexpected parent syntax envelope")?;
    verify_seal(parent,"receipt_sha256")?;
    let mut out=base(text,"abstain_upstream_syntax_unavailable");
    out["parent_receipt_sha256"]=parent["receipt_sha256"].clone();out["upstream_status"]=parent["status"].clone();
    if parent["parser"].is_null()&&parent["independent_verification"].is_null(){
        require(parent["syntax_candidate_admitted"]==false,"parent refusal claims syntax admission")?;
        return finish(out,text)
    }
    let parser:&Value=&parent["parser"];let ind:&Value=&parent["independent_verification"];
    require(ind["schema"]=="idea-a9u-independent-verification-v1"&&ind["source_sha256"]==raw_sha(text)&&ind["parser_result_sha256"]==sha(parser)?
        &&ind["human_parse_attested"]==false&&ind["human_semantics_acquired"]==false&&ind["scope_verified"]==false
        &&ind["world_commitment"]==false&&ind["sense_resolved"]==false&&ind["semantic_equivalence_claimed"]==false,"unexpected or mismatched independent syntax envelope")?;
    verify_seal(ind,"verification_sha256")?;
    out["independent_verification_sha256"]=ind["verification_sha256"].clone();out["upstream_parser_status"]=parser["status"].clone();
    let result:ComposeResult=serde_json::from_value(parser.clone())?;
    require(result.source_sha256==raw_sha(text),"parser source mismatch")?;
    if !result.complete_search||ind["complete_independent_enumeration"]!=true||ind["candidate_soundness_and_completeness_verified"]!=true
        ||ind["complete_component_path_inventory_verified"]!=true||ind["propagation_trace_soundness_verified"]!=true||ind["complete_source_lattice"]!=true{
        require(parent["syntax_candidate_admitted"]==false,"incomplete parent claims syntax admission")?;
        out["status"]=json!("abstain_incomplete_independent_inventory");
        return finish(out,text)
    }
    require(ind["status"]=="verified_exact_complete_candidate_set"&&ind["component_path_count"]==result.path_inventory.len()&&ind["component_path_inventory_sha256"]==sha(&parser["path_inventory"])?
        &&ind["verified_candidate_count"]==result.candidates.len()&&result.path_count==result.path_inventory.len(),"independent inventory denominator mismatch")?;
    let mut candidates=BTreeMap::new();
    for mut c in result.candidates.clone(){c.instances.sort();c.proof_instances.sort();require(candidates.insert(c.candidate_id.clone(),c).is_none(),"duplicate syntax candidate")?;}
    require(ind["candidate_set_sha256"]==sha(&serde_json::to_value(&candidates)?)?,"independent candidate set digest mismatch")?;
    let mut paths=BTreeMap::new();
    for p in &result.path_inventory{require(paths.insert(p.path_id.as_str(),p).is_none(),"duplicate syntax path")?;}
    let mut alternatives=Vec::new();let mut counts=BTreeMap::<&str,usize>::new();
    for c in &result.candidates{
        let p=paths.get(c.tree.path_id.as_str()).ok_or("syntax candidate without path")?;
        alternatives.push(project_candidate(text,p,c)?);
        *counts.entry(p.path_id.as_str()).or_default()+=1;
    }
    let inventory=result.path_inventory.iter().map(|p|{
        json!({"path_id":p.path_id,"unresolved":p.unresolved,"has_wrapper":p.has_wrapper,"component_count":p.components.len(),
            "component_class_count":p.components.iter().map(Vec::len).sum::<usize>(),
            "known_candidate_count":counts.get(p.path_id.as_str()).copied().unwrap_or(0),
            "parent_choices":p.choices})
    }).collect::<Vec<_>>();
    let all_paths=!paths.is_empty()&&paths.values().all(|p|!p.unresolved&&counts.contains_key(p.path_id.as_str()))
        &&matches!(result.status.as_str(),"abstain_ambiguous_syntax"|"abstain_unadmitted_syntax"|"syntax_candidate_requires_independent_verification");
    let all_admitted=!alternatives.is_empty()&&result.candidates.iter().all(|c|c.reusable_cover&&c.lexical_admitted);
    let all_physical=!alternatives.is_empty()&&alternatives.iter().all(|c|
        c["components"].as_array().is_some_and(|cs|cs.iter().all(|x|x["virtual_component"]==false)));
    let unique=parent["syntax_candidate_admitted"]==true&&ind["uniqueness_verified_within_bounded_catalogue"]==true&&result.candidates.len()==1;
    let usable=all_paths&&all_admitted&&all_physical;
    let new_status=if alternatives.is_empty(){"abstain_no_known_syntax_tree"}else if !usable{"syntax_diagnostic_only_unresolved_or_weak_inventory"}
        else if unique{"conditional_unique_bounded_syntax"}else{"conditional_alternative_bounded_syntax"};
    out["status"]=json!(new_status);out["known_catalogue_candidate_set_verified"]=json!(true);
    out["all_physical_paths_supported"]=json!(all_paths&&all_physical);out["every_candidate_has_reusable_cover_and_admitted_classes"]=json!(all_admitted);
    out["all_candidates_have_physical_components"]=json!(all_physical);out["usable_for_conditional_syntax_hypothesis"]=json!(usable);
    out["unique_syntax_within_catalogue"]=json!(unique&&usable);out["candidate_count"]=json!(alternatives.len());
    out["alternatives"]=json!(alternatives);out["physical_path_inventory"]=json!(inventory);
    out["candidate_set_sha256"]=ind["candidate_set_sha256"].clone();out["component_path_inventory_sha256"]=ind["component_path_inventory_sha256"].clone();
    out["upstream_catalog_sha256"]=parser["catalog_sha256"].clone();out["upstream_source_lattice_receipt_id"]=parser["source_lattice_receipt_id"].clone();
    out["note"]=json!("Exact source-local syntactic hypotheses from the finite current catalogue only. Even one admitted syntax tree is not a human parse or semantic proof. Preserve every competing path and selected class; role mapping, reference, scope, discourse truth and independent English evaluation remain separate.");
    finish(out,text)
}
impl Store{
    /// Reader/semantic clients must consume these hypotheses alongside all
    /// blockers. This method never accepts a caller's verification receipt.
    pub fn a9u_reader_syntax_evidence(&self,text:&str)->Res<Value>{
        if text.is_empty()||text.len()>MAX_SOURCE_BYTES{return finish(base(text,"abstain_projection_resource_limit"),text)}
        let current=self.a9u_compose_propose(text)?;
        project_verified(text,&current)
    }
    /// Exact current replay; never trust a resealed or stale client projection.
    pub fn a9u_reader_syntax_replay(&self,text:&str,receipt:Value)->Res<Value>{
        require(serde_json::to_vec(&receipt)?.len()<=MAX_BRIDGE_RECEIPT_BYTES,"syntax projection replay receipt exceeds cap")?;
        let current=self.a9u_reader_syntax_evidence(text)?;
        require(current==receipt,"A9u reader syntax exact current projection mismatch")?;
        Ok(json!({"status":"verified_exact_current_reader_syntax_projection","receipt_sha256":current["receipt_sha256"],
            "proposal_status":current["status"],"semantic_roles_assigned":false,"human_parse_attested":false,"world_commitment":false}))
    }
}
