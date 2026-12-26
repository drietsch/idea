//! Source-attributed narrow VerbNet V7 hypotheses, isolated companion. No facts,
//! template execution, learned role assignment, cross-resource links or sense selection.
use super::{Book,Res,Store,rec,sha};
use grafeo::{GrafeoDB,Value as V};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,path::{Path,PathBuf}};
const KEY:&str="source:verbnet-3.4-narrow-v7";
const ARTIFACT:&str="8e5a3d4d90ee3d33d5a2f46e130d5eda71017a7f049ef828c5927bf91780fd25";
const AUDIT:&str="791df8356b88bf51f0ea798022f9cc4508bc378cc04914bf33bfbe26ffde695d";
const LICENSE:&str="57e8fc849e5b9e787768a81ecbfc92ed2906e1e1500f42900cd596a78d501c09";
const SCHEMA:&str="verbnet-v7-source-attributed-candidate-prior-v1";
const COMMIT:&str="ae8e9cfdc2c0d3414b748763612f1a0a34194cc1";
const FAMILIES:[(&str,&str,usize);4]=[("documents","VnPriorDocument",329),("classes","VnPriorClass",609),("members","VnPriorMember",6740),("direct_roles","VnPriorRole",559)];
fn digest(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn file_sha(p:&Path)->Res<String>{Ok(digest(&fs::read(p)?))}
fn req(b:bool,m:&str)->Res<()>{if b{Ok(())}else{Err(m.to_owned().into())}}
fn arr<'a>(v:&'a Value,k:&str)->Res<&'a Vec<Value>>{v[k].as_array().ok_or_else(||format!("VerbNet missing {k}").into())}
fn st<'a>(v:&'a Value,k:&str)->Res<&'a str>{v[k].as_str().ok_or_else(||format!("VerbNet string {k}").into())}
fn num(v:&Value,k:&str)->Res<usize>{Ok(v[k].as_u64().ok_or("VerbNet ordinal")?.try_into()?)}
fn hex(s:&str,n:usize)->bool{s.len()==n&&s.bytes().all(|b|b.is_ascii_digit()||matches!(b,b'a'..=b'f'))}
fn hashfield(v:&Value,k:&str)->Res<String>{let s=st(v,k)?;req(hex(s,64),"VerbNet hash field")?;Ok(s.into())}
fn keys(v:&Value,expected:&[&str])->Res<()>{let o=v.as_object().ok_or("VerbNet object")?;req(o.len()==expected.len()&&expected.iter().all(|k|o.contains_key(*k)),"VerbNet unexpected/missing field")}
fn false_flag(v:&Value,k:&str)->bool{v[k].as_bool()==Some(false)}
fn true_flag(v:&Value,k:&str)->bool{v[k].as_bool()==Some(true)}
fn canonical(v:&Value)->Res<Vec<u8>>{
    // Exact frozen artifact is ASCII and Python sort_keys compact JSON. Refuse
    // non-ASCII rather than guess Unicode casefold or serialization aliases.
    let b=serde_json::to_vec(v)?;req(b.is_ascii(),"VerbNet non-ASCII artifact")?;Ok(b)
}
fn validate(v:&Value)->Res<Value>{
    keys(v,&["schema","source_repo","commit","author_license_sha256","original_xsd_gate_passed","original_whole_source_authority_hold","source_unsupported_status_retained","world_commitment","sense_resolved","template_authority","complete_english_sense_coverage","documents","classes","members","direct_roles"])?;
    req(v["schema"]==SCHEMA&&v["source_repo"]=="cu-clear/verbnet"&&v["commit"]==COMMIT&&v["author_license_sha256"]==LICENSE,"VerbNet source provenance")?;
    req(true_flag(v,"original_whole_source_authority_hold")&&true_flag(v,"source_unsupported_status_retained")&&["original_xsd_gate_passed","world_commitment","sense_resolved","template_authority","complete_english_sense_coverage"].iter().all(|k|false_flag(v,k)),"VerbNet authority flags")?;
    req(digest(&canonical(v)?)==ARTIFACT,"VerbNet artifact pin mismatch")?;
    for (f,_,n) in FAMILIES{req(arr(v,f)?.len()==n,"VerbNet exact family census")?;}
    let mut docs=BTreeMap::new();let mut eligdocs=0;let mut xsd=0;
    for d in arr(v,"documents")?{
        keys(d,&["source_path_sha256","source_blob_sha1","raw_sha256","xsd_valid","dtd_declared","dtd_valid","structure_verified","prior_unsupported","candidate_metadata_eligible","world_commitment","sense_resolved"])?;
        let id=hashfield(d,"source_path_sha256")?;hashfield(d,"raw_sha256")?;
        req(hex(st(d,"source_blob_sha1")?,40)&&false_flag(d,"world_commitment")&&false_flag(d,"sense_resolved")&&true_flag(d,"prior_unsupported"),"VerbNet source hold")?;
        let e=true_flag(d,"dtd_declared")&&true_flag(d,"dtd_valid")&&true_flag(d,"structure_verified");
        req(d["candidate_metadata_eligible"].as_bool()==Some(e)&&docs.insert(id,e).is_none(),"VerbNet document eligibility")?;
        eligdocs+=usize::from(e);xsd+=usize::from(true_flag(d,"xsd_valid"));
    }
    let mut classes=BTreeMap::new();let mut parents=Vec::new();let mut eligclasses=0;
    for c in arr(v,"classes")?{
        let d=hashfield(c,"source_path_sha256")?;let id=hashfield(c,"class_id_sha256")?;
        let e=*docs.get(&d).ok_or("VerbNet absent class document")?;
        req(c["candidate_metadata_eligible"].as_bool()==Some(e),"VerbNet class eligibility")?;
        if e {keys(c,&["source_path_sha256","class_id_sha256","parent_id_sha256","candidate_metadata_eligible","class_id","parent_class_id"])?;req(digest(st(c,"class_id")?.as_bytes())==id,"VerbNet class identity")?;eligclasses+=1;}
        else{keys(c,&["source_path_sha256","class_id_sha256","parent_id_sha256","candidate_metadata_eligible"])?;}
        let parent=if c["parent_id_sha256"].is_null(){None}else{Some(hashfield(c,"parent_id_sha256")?)};
        if e{req(match &parent{None=>c["parent_class_id"].is_null(),Some(p)=>digest(st(c,"parent_class_id")?.as_bytes())==*p},"VerbNet parent label identity")?;}
        req(classes.insert(id.clone(),(d.clone(),e)).is_none(),"VerbNet duplicate class")?;
        parents.push((id,parent,d));
    }
    let parent_map:BTreeMap<_,_>=parents.iter().map(|(c,p,_)|(c.clone(),p.clone())).collect();
    for (c,p,d) in &parents{if let Some(p)=p{req(classes.get(p).is_some_and(|(owner,_)|owner==d)&&p!=c,"VerbNet invalid parent")?;}
        let mut seen=BTreeSet::new();let mut cursor=Some(c);
        while let Some(k)=cursor{req(seen.insert(k.clone()),"VerbNet class cycle")?;cursor=parent_map.get(k).ok_or("VerbNet absent class")?.as_ref();}
    }
    let mut member_ord:BTreeMap<String,BTreeSet<usize>>=BTreeMap::new();let mut role_ord:BTreeMap<String,BTreeSet<usize>>=BTreeMap::new();let mut visible=0;let mut held=0;let mut hashes:BTreeMap<String,(usize,usize)>=BTreeMap::new();
    for m in arr(v,"members")?{
        let d=hashfield(m,"source_path_sha256")?;let c=hashfield(m,"class_id_sha256")?;let l=hashfield(m,"lemma_casefold_sha256")?;
        let (owner,e)=classes.get(&c).ok_or("VerbNet unknown member class")?;
        req(owner==&d&&member_ord.entry(c).or_default().insert(num(m,"member_ordinal")?),"VerbNet duplicate member ordinal/owner")?;
        let counts=hashes.entry(l.clone()).or_default();
        if *e{keys(m,&["source_path_sha256","class_id_sha256","member_ordinal","lemma_casefold_sha256","member_name","status"])?;let name=st(m,"member_name")?;
            req(!name.is_empty()&&name.is_ascii()&&name.len()<=256&&digest(name.to_ascii_lowercase().as_bytes())==l&&m["status"]=="source_attributed_unresolved_candidate","VerbNet member candidate")?;visible+=1;counts.0+=1;
        }else{keys(m,&["source_path_sha256","class_id_sha256","member_ordinal","lemma_casefold_sha256","status"])?;req(m["status"]=="unresolved_held_source_candidate","VerbNet held shadow")?;held+=1;counts.1+=1;}
    }
    for r in arr(v,"direct_roles")?{
        keys(r,&["source_path_sha256","class_id_sha256","role_ordinal","class_local_role_label","status"])?;
        let d=hashfield(r,"source_path_sha256")?;let c=hashfield(r,"class_id_sha256")?;
        let (owner,e)=classes.get(&c).ok_or("VerbNet unknown role class")?;
        req(*e&&owner==&d&&r["status"]=="source_attributed_unresolved_candidate"&&!st(r,"class_local_role_label")?.is_empty()&&role_ord.entry(c).or_default().insert(num(r,"role_ordinal")?),"VerbNet role candidate ownership")?;
    }
    for ord in member_ord.values().chain(role_ord.values()){req(ord.iter().copied().eq(0..ord.len()),"VerbNet noncontiguous local ordinals")?;}
    let mixed=hashes.values().filter(|(a,b)|*a>0&&*b>0).count();let visible_only=hashes.values().filter(|(a,b)|*a>0&&*b==0).count();let held_only=hashes.values().filter(|(a,b)|*a==0&&*b>0).count();
    req((eligdocs,xsd,eligclasses,visible,held,hashes.len(),mixed,visible_only,held_only)==(188,5,339,3333,3407,4580,690,1885,2005),"VerbNet exact candidate/shadow inventory")?;
    Ok(json!({"schema":SCHEMA,"source_repo":"cu-clear/verbnet","commit":COMMIT,"artifact_sha256":ARTIFACT,"independent_audit_sha256":AUDIT,"license_sha256":LICENSE,"documents":329,"eligible_documents":188,"class_ids":609,"eligible_classes":339,"member_rows":6740,"eligible_member_rows":3333,"held_member_rows":3407,"direct_role_labels":559,"lookup_hashes":4580,"mixed":690,"eligible_only":1885,"held_only":2005,"original_xsd_gate_passed":false,"original_whole_source_authority_hold":true,"world_commitment":false,"sense_resolved":false,"template_authority":false,"complete_english_sense_coverage":false}))
}
fn artifact(p:&Path)->Res<(Value,Value)>{
    req(fs::metadata(p)?.len()<=4*1024*1024,"VerbNet artifact size cap")?;
    let b=fs::read(p)?;req(digest(&b)==ARTIFACT,"VerbNet exact artifact file hash")?;
    let v:Value=serde_json::from_slice(&b)?;req(canonical(&v)?==b,"VerbNet canonical artifact bytes")?;
    let s=validate(&v)?;Ok((v,s))
}
fn remove(v:&mut Value,k:&str)->Res<Value>{v.as_object_mut().ok_or("VerbNet root object")?.remove(k).ok_or_else(||format!("VerbNet missing {k}").into())}
fn build(dest:&Path,license:&Path,v:&Value,s:&Value)->Res<()>{
    fs::copy(license,dest.join("AUTHOR-LICENSE-NOTICE.txt"))?;
    let db=GrafeoDB::open(dest.join("prior.grafeo"))?;
    let mut header=v.clone();let mut family_rows=BTreeMap::new();
    for (f,_,_) in FAMILIES{family_rows.insert(f,remove(&mut header,f)?);}
    let payload=serde_json::to_string(&json!({"header":header,"summary":s}))?;
    let source=db.create_node_with_props(&["VnPriorRoot"],[("payload",V::from(payload.as_str()))])?;
    // Complete typed source rows, ordered and content-addressed. Source-local
    // owner/parent identifiers remain exact payload fields, never world edges.
    for (f,label,_) in FAMILIES{
        for (i,row) in family_rows[f].as_array().ok_or("VerbNet rows")?.iter().enumerate(){
            let p=serde_json::to_string(row)?;
            let n=db.create_node_with_props(&[label],[("ordinal",V::from(i as i64)),("payload",V::from(p.as_str()))])?;
            db.create_edge(source,n,"HAS_VN_PRIOR_ROW")?;
        }
    }
    db.close()?;Ok(())
}
fn cold(dir:&Path)->Res<(Value,Value)>{
    req(file_sha(&dir.join("AUTHOR-LICENSE-NOTICE.txt"))?==LICENSE,"VerbNet notice pin")?;
    let db=GrafeoDB::open_read_only(dir.join("prior.grafeo"))?;
    let (v,s)={
        let session=db.session();
        let roots=session.execute("MATCH (n:VnPriorRoot) RETURN n.payload")?.into_rows();
        req(roots.len()==1,"VerbNet root census")?;
        let root:Value=serde_json::from_str(roots[0][0].as_str().ok_or("VerbNet root payload")?)?;
        keys(&root,&["header","summary"])?;let mut v=root["header"].clone();
        for (f,label,n) in FAMILIES{
            let q=format!("MATCH (r:VnPriorRoot)-[:HAS_VN_PRIOR_ROW]->(x:{label}) RETURN x.ordinal,x.payload");
            let mut rows=BTreeMap::new();
            for row in session.execute(&q)?.into_rows(){
                let i:usize=row[0].as_int64().ok_or("VerbNet graph ordinal")?.try_into()?;
                let x:Value=serde_json::from_str(row[1].as_str().ok_or("VerbNet graph payload")?)?;
                req(rows.insert(i,x).is_none(),"VerbNet duplicate graph row")?;
            }
            req(rows.len()==n&&rows.keys().copied().eq(0..n),"VerbNet graph row census/order")?;
            let count=session.execute(&format!("MATCH (x:{label}) RETURN count(x)"))?.into_rows();
            req(count.first().and_then(|r|r[0].as_int64())==Some(n as i64),"VerbNet orphan graph row")?;
            v[f]=json!(rows.into_values().collect::<Vec<_>>());
        }
        let count=session.execute("MATCH (x) RETURN count(x)")?.into_rows();
        req(count.first().and_then(|r|r[0].as_int64())==Some(8238),"VerbNet extra graph nodes")?;
        let count=session.execute("MATCH (x)-[e]->(y) RETURN count(e)")?.into_rows();
        req(count.first().and_then(|r|r[0].as_int64())==Some(8237),"VerbNet extra graph edges")?;
        let s=validate(&v)?;req(s==root["summary"],"VerbNet cold summary mismatch")?;(v,s)
    };drop(db);Ok((v,s))
}
fn answers(v:&Value,key:&str,cap:usize)->Res<Value>{
    req(hex(key,64)&&cap>0&&cap<=6740,"VerbNet exact hash/cap")?;
    let rows:Vec<_>=arr(v,"members")?.iter().filter(|r|r["lemma_casefold_sha256"].as_str()==Some(key)).collect();
    if rows.len()>cap{return Ok(json!({"status":"incomplete_unresolved","match_count":rows.len(),"complete":false,"sense_resolved":false,"world_commitment":false,"template_authority":false,"candidates":[],"held_shadow":[],"held_shadow_veto":true,"source_artifact_sha256":ARTIFACT,"license_sha256":LICENSE}));}
    let mut good=Vec::new();let mut held=Vec::new();
    for r in rows{
        if r.get("member_name").is_some(){
            let c=arr(v,"classes")?.iter().find(|c|c["class_id_sha256"]==r["class_id_sha256"]).ok_or("VerbNet query class missing")?;
            let roles:Vec<_>=arr(v,"direct_roles")?.iter().filter(|x|x["class_id_sha256"]==r["class_id_sha256"]).collect();
            let d=arr(v,"documents")?.iter().find(|d|d["source_path_sha256"]==r["source_path_sha256"]).ok_or("VerbNet query source missing")?;
            good.push(json!({"member":r,"class":c,"direct_class_local_role_labels":roles,"source_document":d,"status":"source_attributed_unresolved_candidate","role_assignment":false,"sense_resolved":false,"world_commitment":false,"template_authority":false}));
        }else{held.push(r.clone());}
    }
    Ok(json!({"status":if good.is_empty(){"unresolved_held_or_unknown"}else{"source_attributed_unresolved_candidates"},"match_count":good.len()+held.len(),"complete":false,"sense_resolved":false,"world_commitment":false,"template_authority":false,"candidates":good,"held_shadow":held,"held_shadow_veto":!held.is_empty(),"source_artifact_sha256":ARTIFACT,"license_sha256":LICENSE}))
}
impl Store{
    fn verbnet_dir(&self)->PathBuf{let mut p=self.db_path.as_os_str().to_os_string();p.push(".verbnet-3.4-narrow-v7");PathBuf::from(p)}
    pub fn verbnet_open_read_only_locked(path:&Path)->Res<Self>{Self::open_read_only_locked(path)}
    pub fn verbnet_prior_register(&mut self,source:&Path,license:&Path,audit:&Path)->Res<Value>{
        req(!self.read_only,"VerbNet registration requires writable Store")?;
        req(file_sha(license)?==LICENSE&&file_sha(audit)?==AUDIT,"VerbNet exact license/independent audit pin")?;
        let(v,s)=artifact(source)?;let dest=self.verbnet_dir();
        if !dest.exists(){
            let tmp=dest.with_extension(format!("verbnet-prior-build-{}",std::process::id()));fs::create_dir(&tmp)?;
            let built=(||->Res<()>{build(&tmp,license,&v,&s)?;let (rv,rs)=cold(&tmp)?;req(rv==v&&rs==s,"VerbNet cold reconstruction differs")?;fs::rename(&tmp,&dest)?;Ok(())})();
            if built.is_err(){let _=fs::remove_dir_all(&tmp);}built?;
        }
        let(rv,rs)=cold(&dest)?;req(rv==v&&rs==s,"VerbNet existing companion differs")?;
        let record=json!({"prior":s,"physical_sha256":file_sha(&dest.join("prior.grafeo"))?,"license_sha256":LICENSE,"world_commitment":false});
        let mut b=Book::new();b.insert(KEY.into(),rec("IdeaVerbNetLexicalPrior",record.clone(),&[]));
        let n=self.append(b)?;Ok(json!({"inserted":n,"verified":true,"metadata":record}))
    }
    fn verbnet_read(&self)->Res<Option<(Value,Value)>>{
        let Some(r)=self.book.get(KEY)else{return Ok(None)};
        let p=self.verbnet_dir();req(r.kind=="IdeaVerbNetLexicalPrior"&&r.links.is_empty()&&r.value["license_sha256"]==LICENSE&&r.value["world_commitment"]==false&&r.value["physical_sha256"]==file_sha(&p.join("prior.grafeo"))?,"VerbNet registered fingerprint mismatch")?;
        let(v,s)=cold(&p)?;req(s==r.value["prior"],"VerbNet registered summary mismatch")?;Ok(Some((v,s)))
    }
    pub fn verbnet_prior_summary(&self)->Res<Value>{Ok(match self.verbnet_read()?{Some((_,s))=>json!({"status":"registered_source_attributed_unresolved_prior","metadata":s,"world_commitment":false,"sense_resolved":false,"template_authority":false}),None=>json!({"status":"not_registered","world_commitment":false,"sense_resolved":false,"template_authority":false})})}
    pub fn verbnet_prior_lookup_hash(&self,key:&str)->Res<Value>{
        req(hex(key,64),"VerbNet invalid exact hash")?;
        match self.verbnet_read()?{Some((v,_))=>answers(&v,key,6740),None=>Ok(json!({"status":"not_registered","complete":false,"world_commitment":false,"sense_resolved":false,"template_authority":false}))}
    }
    pub fn verbnet_prior_lookup(&self,lemma:&str)->Res<Value>{
        if lemma.is_empty()||lemma.len()>256||!lemma.is_ascii()||lemma.bytes().any(|b|b.is_ascii_control()){
            return Ok(json!({"status":"unsupported_exact_ascii_lemma","complete":false,"sense_resolved":false,"world_commitment":false,"template_authority":false}));
        }
        self.verbnet_prior_lookup_hash(&digest(lemma.to_ascii_lowercase().as_bytes()))
    }
    pub fn verbnet_prior_verify(&self,key:&str,receipt:Value)->Res<Value>{
        req(hex(key,64),"VerbNet invalid exact hash")?;
        let Some((v,_))=self.verbnet_read()?else{return Err("VerbNet prior not registered".into())};
        let expected=answers(&v,key,6740)?;req(expected==receipt,"VerbNet lookup receipt mismatch")?;
        Ok(json!({"verified":true,"source_artifact_sha256":ARTIFACT,"receipt_sha256":sha(&expected)?,"world_commitment":false,"sense_resolved":false,"template_authority":false}))
    }
    pub fn verbnet_prior_audit(&self)->Res<Value>{
        let Some((v,s))=self.verbnet_read()?else{return Err("VerbNet not registered".into())};
        let keys:BTreeSet<_>=arr(&v,"members")?.iter().map(|m|st(m,"lemma_casefold_sha256")).collect::<Res<_>>()?;
        let mut receipts=BTreeMap::new();
        for key in keys{let r=answers(&v,key,6740)?;receipts.insert(key,sha(&r)?);}
        req(receipts.len()==4580,"VerbNet full query census")?;
        Ok(json!({"summary":s,"lookup_receipt_hashes":receipts,"lookup_count":4580,"world_commitment":false,"sense_resolved":false,"template_authority":false}))
    }
}
