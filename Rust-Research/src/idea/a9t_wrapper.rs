//! Exact TRAIN-derived finite literal wrapper transducers. No corpus reader,
//! guessed segmentation, source-text export, generalized spelling or semantics.
use super::{Book, Record, Res, Store, rec};
use serde::{Deserialize, Serialize};
use serde_json::{Value,json};
use sha2::{Sha256,Digest};
use std::{collections::BTreeSet, fs::{self, File, OpenOptions}, io::{self,Read,Write},path::{Path,PathBuf}};
#[cfg(unix)] use std::os::unix::fs::{MetadataExt,PermissionsExt,OpenOptionsExt,DirBuilderExt};

pub(crate) const SOURCE_SHA:&str="d68e06122a702464c613076523d56740f047e5bbe89dd90ec32737e04d952143";
pub(crate) const LICENSE_SHA:&str="b3d1b0f4c6ae151f7eb78738f46ebd5ee140f8a7f76501ba26af123140d35ae7";
pub(crate) const PREREG_SHA:&str="98d19e197b75e62d7464021f27a07172f48b5344fdde8258579f3fe3e0acda8f";
pub(crate) const SCANNER_SHA:&str="2c20b04bb74c78b849940392e33c4eb399bc69d49eb5f3c67ad6924b503740aa";
pub(crate) const PAYLOAD_SHA:&str="9925aaa57006323d845f2a01382eab496590bead480d3e988f546581defd8eeb";
const PAYLOAD_LEN:u64=3_696_206;
const LICENSE_LEN:u64=20_014;
const KEY:&str="a9t:private-wrapper-catalog:ewt-r2.18-train-v1";
const KIND:&str="IdeaA9tPrivateWrapperCatalog";
const SCHEMA:&str="idea-a9t-wrapper-catalog-v1";
const JSON_NAME:&str="PRIVATE-WRAPPERS.json";
const LICENSE_NAME:&str="EWT-LICENSE.txt";
const SIDECAR:&str=".a9t-wrapper-private";

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct ByteRange{pub(crate) start:usize,pub(crate) end:usize}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Component{
    pub(crate) form:String,pub(crate) lemma:String,pub(crate) upos:String,pub(crate) xpos:String,pub(crate) feats:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Alignment {
    ExactPartition{ranges:Vec<ByteRange>},
    /// A finite literal parent --> normalized ordered component tuple.
    /// It consumes the entire parent exactly once. No fabricated raw offsets,
    /// no unique local edit alignment, and no context-level syntax admission.
    VirtualReplaceWhole,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct WrapperWitness{
    pub(crate) id:String,pub(crate) group:String,pub(crate) sentence_id_sha256:String,
    pub(crate) sentence_sha256:String,pub(crate) block_sha256:String,pub(crate) parent_row_sha256:String,
    pub(crate) span:ByteRange,pub(crate) component_rows:Vec<String>,pub(crate) component_ids:Vec<u32>,pub(crate) complete_tree_sha256:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct WrapperVariant{
    pub(crate) id:String,pub(crate) kind:String,pub(crate) surface:String,pub(crate) components:Vec<Component>,
    pub(crate) alignment:Alignment,pub(crate) witnesses:Vec<WrapperWitness>,pub(crate) reusable:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct WrapperCatalog{
    pub(crate) schema:String,pub(crate) source_sha256:String,pub(crate) license_sha256:String,pub(crate) prereg_sha256:String,
    pub(crate) variants:Vec<WrapperVariant>,
}
fn sha(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|c| c.is_ascii_digit()||matches!(c,b'a'..=b'f'))}
fn req(ok:bool,msg:&str)->Result<(),String>{if ok{Ok(())}else{Err(msg.into())}}
fn hash_fields<T:Serialize>(v:&T,omit:&[&str])->Result<String,String>{
    let mut value=serde_json::to_value(v).map_err(|e|e.to_string())?;
    for &field in omit { value.as_object_mut().ok_or("wrapper digest requires object")?.remove(field); }
    // Explicit sorting rather than depending on serde_json's preserve_order feature.
    fn canonical(v:&Value,out:&mut Vec<u8>)->Result<(),String>{
        match v{
            Value::Object(map)=>{
                let mut entries:Vec<_>=map.iter().collect();entries.sort_by(|a,b|a.0.cmp(b.0));out.push(b'{');
                for (i,(k,value)) in entries.into_iter().enumerate(){if i>0{out.push(b',');}serde_json::to_writer(&mut *out,k).map_err(|e|e.to_string())?;out.push(b':');canonical(value,out)?;}
                out.push(b'}');
            },
            Value::Array(values)=>{out.push(b'[');for(i,v)in values.iter().enumerate(){if i>0{out.push(b',');}canonical(v,out)?;}out.push(b']');},
            _=>serde_json::to_writer(out,v).map_err(|e|e.to_string())?,
        }
        Ok(())
    }
    let mut bytes=Vec::new();canonical(&value,&mut bytes)?;Ok(sha(&bytes))
}
impl WrapperVariant {
    /// Replay exact byte ownership / whole-parent literal normalization. This
    /// is an executable finite literal check, not a dependency-tree witness.
    pub(crate) fn verify_alignment(&self)->Result<(),String>{
        let n=self.components.len();
        req(match self.kind.as_str(){"plain"=>n==1,"wrapper"=>(2..=4).contains(&n),_=>false},"invalid wrapper kind/arity")?;
        req(!self.surface.is_empty()&&self.surface.chars().count()<=32,"parent exceeds literal domain")?;
        req(self.components.iter().all(|c|[&c.form,&c.lemma,&c.upos,&c.xpos].iter().all(|s|!s.is_empty()&&s.as_str()!="_")&&!c.feats.is_empty()),"missing typed component field")?;
        req(self.components.iter().map(|c|c.form.len()).sum::<usize>()<=128,"normalized replacement bound")?;
        for c in &self.components{
            if c.feats!="_"{
                let mut seen=BTreeSet::new();
                for item in c.feats.split('|'){
                    let (k,v)=item.split_once('=').ok_or("malformed feature pair")?;
                    req(!k.is_empty()&&!v.is_empty()&&seen.insert(k),"invalid duplicate/empty feature")?;
                }
            }
        }
        match &self.alignment{
            Alignment::ExactPartition{ranges}=>{
                req(ranges.len()==n,"wrong exact partition arity")?;
                let mut cursor=0;
                for (r,c) in ranges.iter().zip(&self.components){
                    req(r.start==cursor&&r.end>r.start&&self.surface.get(r.start..r.end)==Some(c.form.as_str()),"component does not own exact partition bytes")?;
                    cursor=r.end;
                }
                req(cursor==self.surface.len(),"unowned parent tail")?;
            }
            Alignment::VirtualReplaceWhole=>{
                req(self.kind=="wrapper"&&self.components.iter().map(|c|c.form.as_str()).collect::<String>()!=self.surface,"noncanonical virtual replacement")?;
            }
        }
        Ok(())
    }
    pub(crate) fn verify_witnesses(&self)->Result<(),String>{
        self.verify_alignment()?;
        req(self.id==hash_fields(self,&["id","witnesses","reusable"])?&&hex(&self.id),"wrapper variant digest mismatch")?;
        req(!self.witnesses.is_empty(),"wrapper lacks source witnesses")?;
        let mut last="";let mut groups=BTreeSet::new();let mut occurrences=BTreeSet::new();
        for w in &self.witnesses{
            req(w.id.as_str()>last&&w.id==hash_fields(w,&["id"])?&&hex(&w.id),"duplicate or altered wrapper witness")?;last=&w.id;
            req([&w.group,&w.sentence_id_sha256,&w.sentence_sha256,&w.block_sha256,&w.parent_row_sha256,&w.complete_tree_sha256].iter().all(|h|hex(h))&&w.component_rows.iter().all(|h|hex(h)),"malformed witness fingerprint")?;
            req(w.span.end.checked_sub(w.span.start)==Some(self.surface.len()),"source parent byte length mismatch")?;
            let n=self.components.len();
            req(w.component_ids.len()==n&&w.component_rows.len()==n&&w.component_ids.first().is_some_and(|x|*x>0)&&w.component_ids.windows(2).all(|p|p[0].checked_add(1)==Some(p[1])),"component source ID proof mismatch")?;
            req(w.component_rows.iter().collect::<BTreeSet<_>>().len()==n,"duplicate component source rows")?;
            if self.kind=="plain"{req(w.component_rows.first()==Some(&w.parent_row_sha256),"plain parent source row mismatch")?;}
            else{req(!w.component_rows.contains(&w.parent_row_sha256),"wrapper parent duplicated as basic row")?;}
            req(occurrences.insert((&w.sentence_id_sha256,w.span.start,w.span.end)),"duplicate source occurrence in variant")?;
            groups.insert(&w.group);
        }
        req(self.reusable==(groups.len()>=2),"distinct group support mismatch")
    }
}
impl WrapperCatalog {
    /// All exact observed variants, weak and plain included. No top-k or cap
    /// here: the consumer must refuse if its independently frozen cap hits.
    pub(crate) fn propose(&self,surface:&str)->Vec<&WrapperVariant>{self.variants.iter().filter(|v|v.surface==surface).collect()}
    pub(crate) fn verify_structure(&self)->Result<(),String>{
        req(self.schema==SCHEMA&&self.source_sha256==SOURCE_SHA&&self.license_sha256==LICENSE_SHA&&self.prereg_sha256==PREREG_SHA,"catalog source or protocol mismatch")?;
        let mut last="";
        let mut wrappers=BTreeSet::new();
        let mut occurrences=BTreeSet::new();
        for v in &self.variants{
            req(v.id.as_str()>last,"variant inventory unsorted or duplicate")?;last=&v.id;
            v.verify_witnesses()?;
            if v.kind=="wrapper"{wrappers.insert(v.surface.as_str());}
            for w in &v.witnesses{
                req(occurrences.insert((&w.sentence_id_sha256,w.span.start,w.span.end)),"duplicate physical occurrence across variant inventory")?;
            }
        }
        req(self.variants.iter().all(|v|v.kind!="plain"||wrappers.contains(v.surface.as_str())),"plain observations not linked to wrapper surface")
    }
    fn from_pinned_bytes(bytes:&[u8])->Res<Self>{
        req(bytes.len() as u64==PAYLOAD_LEN&&sha(bytes)==PAYLOAD_SHA,"wrong pinned wrapper catalogue sha or length")?;
        let c:Self=serde_json::from_slice(bytes)?;
        c.verify_structure()?;
        let count_wrapper=c.variants.iter().filter(|v|v.kind=="wrapper").count();
        let n_reuse=|kind:&str|c.variants.iter().filter(|v|v.kind==kind&&v.reusable).count();
        let n_obs=|kind:&str|c.variants.iter().filter(|v|v.kind==kind).map(|v|v.witnesses.len()).sum::<usize>();
        req(c.variants.len()==688&&count_wrapper==630&&n_reuse("wrapper")==170&&n_reuse("plain")==38&&n_obs("wrapper")==2597&&n_obs("plain")==1920,"frozen aggregate denominator mismatch")?;
        Ok(c)
    }
    pub(crate) fn read_pinned(path:&Path)->Res<Self>{Self::from_pinned_bytes(&read_exact_private(path,PAYLOAD_LEN,PAYLOAD_SHA)?)}
}
fn private_meta(m:&fs::Metadata,dir:bool)->bool{
    #[cfg(unix)] { if m.permissions().mode()&0o7777!=(if dir{0o700}else{0o600}) {return false;} }
    if dir{m.is_dir()}else{m.is_file()}
}
fn same_file(a:&fs::Metadata,b:&fs::Metadata)->bool{
    #[cfg(unix)] { if a.dev()!=b.dev()||a.ino()!=b.ino() {return false;} }
    a.len()==b.len()
}
fn read_exact_private(path:&Path,len:u64,digest:&str)->Res<Vec<u8>>{
    let pre=fs::symlink_metadata(path)?;
    req(private_meta(&pre,false)&&pre.len()==len,"private wrapper input mode/type/length mismatch")?;
    let f=File::open(path)?;
    let opened=f.metadata()?;
    req(private_meta(&opened,false)&&same_file(&pre,&opened),"wrapper file identity mismatch")?;
    let mut bytes=Vec::with_capacity(len as usize);f.take(len+1).read_to_end(&mut bytes)?;
    let current=fs::symlink_metadata(path)?;
    req(private_meta(&current,false)&&same_file(&pre,&current)&&bytes.len() as u64==len&&sha(&bytes)==digest,"wrapper current byte or mode mismatch")?;
    Ok(bytes)
}
fn checked_sidecar(dir:&Path)->Res<WrapperCatalog>{
    let before=fs::symlink_metadata(dir)?;req(private_meta(&before,true),"private wrapper directory mode/type mismatch")?;
    let names=fs::read_dir(dir)?.map(|e|e.map(|e|e.file_name())).collect::<io::Result<BTreeSet<_>>>()?;
    req(names==BTreeSet::from([JSON_NAME.into(),LICENSE_NAME.into()]),"private wrapper sidecar exact member set mismatch")?;
    let c=WrapperCatalog::read_pinned(&dir.join(JSON_NAME))?;
    read_exact_private(&dir.join(LICENSE_NAME),LICENSE_LEN,LICENSE_SHA)?;
    let after=fs::symlink_metadata(dir)?;
    let names_after=fs::read_dir(dir)?.map(|e|e.map(|e|e.file_name())).collect::<io::Result<BTreeSet<_>>>()?;
    req(private_meta(&after,true)&&same_file(&before,&after)&&names_after==names,"private wrapper directory identity/member set changed")?;
    Ok(c)
}
fn source_record()->Record{
    rec(KIND,json!({"schema":SCHEMA,"source_sha256":SOURCE_SHA,"license_sha256":LICENSE_SHA,"prereg_sha256":PREREG_SHA,"scanner_sha256":SCANNER_SHA,"payload_sha256":PAYLOAD_SHA,"payload_bytes":PAYLOAD_LEN,"wrapper_variants":630,"plain_variants":58,"wrapper_distinct_group_reusable":170,"plain_distinct_group_reusable":38,"wrapper_observations":2597,"plain_observations":1920,"literal_only":true,"source_corpus_private":true,"generalization_claim":false,"human_semantics_acquired":false,"world_commitment":false}),&[])
}
fn create_private_file(path:&Path,bytes:&[u8])->Res<()> {
    let mut opts=OpenOptions::new();opts.write(true).create_new(true);
    #[cfg(unix)] {opts.mode(0o600);}
    let mut f=opts.open(path)?;f.write_all(bytes)?;f.sync_all()?;Ok(())
}
impl Store {
    fn a9t_wrapper_dir(&self)->PathBuf {let mut p=self.db_path.as_os_str().to_os_string();p.push(SIDECAR);PathBuf::from(p)}
    pub(crate) fn a9t_wrapper_load(&self)->Res<Option<WrapperCatalog>>{
        let Some(record)=self.book.get(KEY)else{return Ok(None)};
        req(record==&source_record(),"immutable wrapper registry differs")?;
        Ok(Some(checked_sidecar(&self.a9t_wrapper_dir())?))
    }
    /// Local-only explicit registration of exact pinned TRAIN derivation and
    /// matching private license. Unregistered sidecar is never trusted.
    pub fn a9t_wrapper_register(&mut self,input:&Path,license:&Path)->Res<Value>{
        if let Some(record)=self.book.get(KEY){req(record==&source_record(),"conflicting immutable wrapper source record")?;}
        let bytes=read_exact_private(input,PAYLOAD_LEN,PAYLOAD_SHA)?;
        WrapperCatalog::from_pinned_bytes(&bytes)?;
        let license_bs=read_exact_private(license,LICENSE_LEN,LICENSE_SHA)?;
        let dest=self.a9t_wrapper_dir();
        match fs::symlink_metadata(&dest){
            Ok(_)=>{checked_sidecar(&dest)?;},
            Err(e) if e.kind()==io::ErrorKind::NotFound=>{
                let mut nonce=[0u8;16];getrandom::fill(&mut nonce).map_err(|e|e.to_string())?;
                let mut p=dest.as_os_str().to_os_string();p.push(format!(".build-{}",sha(&nonce)));let temp=PathBuf::from(p);
                let mut builder=fs::DirBuilder::new();
                #[cfg(unix)] {builder.mode(0o700);}
                builder.create(&temp)?;
                let build=(||->Res<()>{
                    create_private_file(&temp.join(JSON_NAME),&bytes)?;create_private_file(&temp.join(LICENSE_NAME),&license_bs)?;
                    checked_sidecar(&temp)?;
                    req(fs::symlink_metadata(&dest).is_err_and(|e|e.kind()==io::ErrorKind::NotFound),"wrapper sidecar destination changed")?;
                    #[cfg(unix)] {File::open(&temp)?.sync_all()?;}
                    fs::rename(&temp,&dest)?;
                    #[cfg(unix)] {if let Some(parent)=dest.parent().filter(|p|!p.as_os_str().is_empty()){File::open(parent)?.sync_all()?;}}
                    Ok(())
                })();
                if build.is_err()&&temp.exists(){let _=fs::remove_dir_all(&temp);}
                build?;
            },
            Err(e)=>return Err(e.into()),
        }
        let inserted=self.append(Book::from([(KEY.into(),source_record())]))?;
        let mut status=self.a9t_wrapper_status()?;status["inserted"]=json!(inserted);Ok(status)
    }
    pub fn a9t_wrapper_status(&self)->Res<Value>{
        let Some(_)=self.a9t_wrapper_load()?else{return Ok(json!({"status":"a9t_wrapper_not_registered","source_replay_verified":false,"human_semantics_acquired":false,"world_commitment":false}))};
        let mut v=source_record().value;v["status"]=json!("registered_private_wrapper_catalog");v["runtime_exact_payload_and_witness_layout_verified"]=json!(true);v["runtime_original_corpus_replayed"]=json!(false);Ok(v)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn c(form:&str)->Component{Component{form:form.into(),lemma:form.into(),upos:"X".into(),xpos:"XX".into(),feats:"_".into()}}
    fn witness(group:&str,sentence:&str,bytes:usize)->WrapperWitness{
        let d=|x:&str|sha(x.as_bytes());
        let mut w=WrapperWitness{id:String::new(),group:d(group),sentence_id_sha256:d(sentence),sentence_sha256:d(&format!("raw-{sentence}")),block_sha256:d(&format!("block-{sentence}")),parent_row_sha256:d(&format!("parent-{sentence}")),span:ByteRange{start:1,end:1+bytes},component_rows:vec![d(&format!("a-{sentence}")),d(&format!("b-{sentence}"))],component_ids:vec![5,6],complete_tree_sha256:d(&format!("tree-{sentence}"))};
        w.id=hash_fields(&w,&["id"]).unwrap();w
    }
    fn variant()->WrapperVariant{
        let mut v=WrapperVariant{id:String::new(),kind:"wrapper".into(),surface:"éx".into(),components:vec![c("é"),c("x")],alignment:Alignment::ExactPartition{ranges:vec![ByteRange{start:0,end:2},ByteRange{start:2,end:3}]},witnesses:vec![witness("doc-a","sent-1",3),witness("doc-b","sent-2",3)],reusable:true};
        v.witnesses.sort_by(|a,b|a.id.cmp(&b.id));v.id=hash_fields(&v,&["id","witnesses","reusable"]).unwrap();v
    }
    #[test] fn exact_multibyte_partition_and_tamper(){
        let mut v=variant();assert!(v.verify_witnesses().is_ok());
        let Alignment::ExactPartition{ranges}= &mut v.alignment else{panic!()}; ranges[0].end=1;ranges[1].start=1;
        assert!(v.verify_alignment().is_err());
    }
    #[test] fn support_is_distinct_group_not_occurrence_frequency(){
        let mut v=variant();v.witnesses=vec![witness("same","sent-1",3),witness("same","sent-2",3)];v.witnesses.sort_by(|a,b|a.id.cmp(&b.id));
        assert!(v.verify_witnesses().is_err());v.reusable=false;assert!(v.verify_witnesses().is_ok());
        v.witnesses.push(v.witnesses[0].clone());v.witnesses.sort_by(|a,b|a.id.cmp(&b.id));assert!(v.verify_witnesses().is_err());
    }
    #[test] fn whole_parent_literal_virtual_keeps_no_component_offsets(){
        let mut v=variant();v.components[0]=c("zz");v.alignment=Alignment::VirtualReplaceWhole;
        v.id=hash_fields(&v,&["id","witnesses","reusable"]).unwrap();assert!(v.verify_witnesses().is_ok());
        // Cannot misrepresent exact source text partition as virtual.
        v.components[0]=c("é");assert!(v.verify_alignment().is_err());
    }
    #[test] fn tampered_witness_and_unknown_source_refuse(){
        let mut v=variant();v.witnesses[0].span.end+=1;assert!(v.verify_witnesses().is_err());
        assert!(WrapperCatalog::from_pinned_bytes(b"{}").is_err());
    }
    #[test] fn full_inventory_does_not_rank_or_prune(){
        let a=variant();let mut b=variant();b.components[0].lemma="different".into();b.witnesses=vec![witness("doc-c","sent-3",3)];b.reusable=false;b.id=hash_fields(&b,&["id","witnesses","reusable"]).unwrap();
        let mut variants=vec![a,b];variants.sort_by(|a,b|a.id.cmp(&b.id));
        let catalog=WrapperCatalog{schema:SCHEMA.into(),source_sha256:SOURCE_SHA.into(),license_sha256:LICENSE_SHA.into(),prereg_sha256:PREREG_SHA.into(),variants};
        assert!(catalog.verify_structure().is_ok());assert_eq!(catalog.propose("éx").len(),2);assert!(catalog.propose("Éx").is_empty());
    }
}
