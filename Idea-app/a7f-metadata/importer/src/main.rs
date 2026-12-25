//! Official PropBank v3.1 frame metadata only. No examples, notes, annotation
//! task labels, or training/dev/test corpus rows are retained. The XML archive
//! and its license are checked before parsing; no DTD/network resolver.
use flate2::read::GzDecoder;
use roxmltree::{Document,Node,ParsingOptions};
use serde_json::{Value,json};
use sha2::{Digest,Sha256};
use std::{collections::{BTreeMap,BTreeSet},fs,io::{Cursor,Read,Write},path::Path};
type Res<T>=Result<T,Box<dyn std::error::Error>>;
const SOURCE:&str="propbank/propbank-frames";
const TAG:&str="v3.1";
const COMMIT:&str="ccafedadc65bbb73e8b0dfff47ade8bf4ae7db3e";
const ARCHIVE:&str="2d48f102061e6c270632763bf6b9660f8c15f4e3fa0422966e5fe084bfa13198";
const LICENSE:&str="9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2";
const SCHEMA:&str="idea-a7f-propbank-frames-v3.1-metadata-v1";
fn sha(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn sha_value(v:&Value)->Res<String>{Ok(sha(&serde_json::to_vec(v)?))}
fn attr<'a,'input>(n:Node<'a,'input>,key:&str)->Res<&'a str>{n.attribute(key).ok_or_else(||format!("missing {} on {}",key,n.tag_name().name()).into())}
fn attrs(n:Node<'_, '_>)->BTreeMap<String,String>{n.attributes().map(|a|(a.name().to_owned(),a.value().to_owned())).collect()}
fn child_elements<'a,'input>(n:Node<'a,'input>,tag:&'static str)->impl Iterator<Item=Node<'a,'input>> {n.children().filter(move|e|e.has_tag_name(tag))}
fn role_id(n:&str,f:&str)->Res<String>{if n.bytes().all(|c|c.is_ascii_digit())&&!n.is_empty(){Ok(format!("ARG{n}"))}else if n.eq_ignore_ascii_case("m"){Ok(if f.is_empty(){"ARGM".into()}else{format!("ARGM-{}",f.to_uppercase())})}else{Err(format!("unsupported role n={n}").into())}}
fn mapping_status(links:&[Value])->&'static str{
    if links.is_empty(){return "unmapped"}
    let complete:Vec<_>=links.iter().filter(|l|l["mapping_complete"]==true).collect();
    let roles:BTreeSet<_>=complete.iter().filter_map(|l|l["role"].as_str().map(str::to_lowercase)).collect();
    if complete.len()!=links.len(){"incomplete_mapping_evidence"}
    else if roles.len()>1{"multiple_thematic_label_candidates"}
    else if links.len()>1{"multiple_explicit_links"}
    else{"one_explicit_link"}
}
fn parse_frame(path:&str,bytes:&[u8])->Res<Vec<Value>>{
    let text=std::str::from_utf8(bytes)?;
    // roxmltree is an in-memory parser: no external entity/network resolver.
    // Permit the release's external DOCTYPE declaration, not entity expansion.
    if text.contains("<!ENTITY"){return Err("unexpected XML entity definition".into())}
    let doc=Document::parse_with_options(text,ParsingOptions{allow_dtd:true,..Default::default()})?;
    let root=doc.root_element();if !root.has_tag_name("frameset"){return Err("not a PropBank frameset".into())}
    let source=json!({"path":path,"sha256":sha(bytes)});
    let mut out=Vec::new();
    for pred in child_elements(root,"predicate"){
        let predicate_lemma=attr(pred,"lemma")?;if predicate_lemma.trim().is_empty(){return Err("empty predicate lemma".into())}
        for rs in child_elements(pred,"roleset"){
            let roleset_id=attr(rs,"id")?;let name=attr(rs,"name")?;if roleset_id.trim().is_empty()||name.trim().is_empty(){return Err("empty roleset ID/name".into())}
            let mut aliases=Vec::new();let mut roles=Vec::new();let mut ids=BTreeSet::new();
            // v3.1 uses alias-level verbnet/framenet attributes, and role-level
            // vnrole links. Keep attrs exactly; no inferred VerbNet versions.
            for aliases_node in child_elements(rs,"aliases"){
                for a in child_elements(aliases_node,"alias"){
                    let lemma=a.text().ok_or("empty alias")?.trim();let pos=attr(a,"pos")?;
                    if lemma.is_empty()||pos.is_empty(){return Err("invalid alias".into())}
                    aliases.push(json!({"ordinal":aliases.len(),"lemma":lemma,"pos":pos,"verbnet":a.attribute("verbnet"),"framenet":a.attribute("framenet"),"source_attrs":attrs(a)}));
                }
            }
            for roles_node in child_elements(rs,"roles"){
                for r in child_elements(roles_node,"role"){
                    let n=attr(r,"n")?;let f=attr(r,"f")?;let description=attr(r,"descr")?;let id=role_id(n,f)?;
                    if description.trim().is_empty()||!ids.insert(id.clone()){return Err(format!("empty or duplicate role {roleset_id}:{id}").into())}
                    let mut links=Vec::new();
                    for l in r.children().filter(|x|x.is_element()){
                        if l.has_tag_name("vnrole"){
                            let class=attr(l,"vncls")?;let role=attr(l,"vntheta")?;
                            links.push(json!({"ordinal":links.len(),"resource":"VerbNet","class":class,"version":Value::Null,"role":role,"source_element":"vnrole","source_attrs":attrs(l),"mapping_complete":!class.trim().is_empty()&&!role.trim().is_empty()}));
                        }else if l.has_tag_name("rolelinks"){
                            // Same parser can preserve explicit modern rolelink
                            // metadata, but the pinned v3.1 artifact contains none.
                            for x in child_elements(l,"rolelink"){
                                let resource=attr(x,"resource")?;let class=attr(x,"class")?;let role=x.text().unwrap_or("").trim();
                                links.push(json!({"ordinal":links.len(),"resource":resource,"class":class,"version":x.attribute("version"),"role":role,"source_element":"rolelink","source_attrs":attrs(x),"mapping_complete":!resource.trim().is_empty()&&!class.trim().is_empty()&&!role.is_empty()}));
                            }
                        }else if !l.has_tag_name("note"){return Err(format!("unrecognized role metadata element {}",l.tag_name().name()).into())}
                    }
                    roles.push(json!({"ordinal":roles.len(),"id":id,"n":n,"description":description,"function_tag":f,"source_attrs":attrs(r),"links":links,"mapping_status":mapping_status(&links)}));
                }
            }
            let mut lexlinks=Vec::new();
            for x in child_elements(rs,"lexlinks").flat_map(|l|child_elements(l,"lexlink")) {lexlinks.push(json!({"ordinal":lexlinks.len(),"source_attrs":attrs(x)}));}
            // No example/annotation/notes are consulted here. The detailed
            // metadata text remains private pending attribution/license review.
            out.push(json!({"roleset_id":roleset_id,"predicate_lemma":predicate_lemma,"name":name,"aliases":aliases,"roles":roles,"lexlinks":lexlinks,"source_document":source}));
        }
    }
    Ok(out)
}
fn load_archive(path:&Path,license:&Path)->Res<(Value,Value)>{
    let raw=fs::read(path)?;if sha(&raw)!=ARCHIVE||sha(&fs::read(license)?)!=LICENSE{return Err("pinned release archive or license fingerprint mismatch".into())}
    let prefix=format!("propbank-frames-{COMMIT}/");let mut ar=tar::Archive::new(GzDecoder::new(Cursor::new(raw)));let mut frames=BTreeMap::<String,Vec<u8>>::new();let mut archived_license=false;
    for ent in ar.entries()?{
        let mut ent=ent?;let path=ent.path()?.to_str().ok_or("non-UTF8 archive path")?.to_owned();if path=="pax_global_header"||path==prefix.trim_end_matches('/'){continue}let Some(name)=path.strip_prefix(&prefix)else{return Err(format!("unexpected archive root: {path}").into())};
        if name=="LICENSE"{
            if archived_license||!ent.header().entry_type().is_file(){return Err("invalid archive license entry".into())}
            let mut b=Vec::new();ent.read_to_end(&mut b)?;if sha(&b)!=LICENSE{return Err("archive license mismatch".into())}archived_license=true;
        }else if let Some(file)=name.strip_prefix("frames/"){
            if file.is_empty(){continue}if file.contains('/')||!file.ends_with(".xml"){continue}
            if !ent.header().entry_type().is_file()||ent.size()>4*1024*1024{return Err("unsafe frame archive member".into())}
            let mut b=Vec::new();ent.read_to_end(&mut b)?;if frames.insert(name.into(),b).is_some(){return Err("duplicate frame archive member".into())}
        }
    }
    if !archived_license||frames.len()!=7311{return Err(format!("unexpected pinned frame inventory {}",frames.len()).into())}
    let mut documents=Vec::new();let mut rolesets=Vec::new();let mut seen=BTreeSet::new();
    for (name,bytes) in frames{
        documents.push(json!({"path":name,"sha256":sha(&bytes)}));
        for r in parse_frame(&name,&bytes)?{let id=r["roleset_id"].as_str().ok_or("roleset ID")?.to_owned();if !seen.insert(id){return Err("duplicate roleset ID in archive".into())}rolesets.push(r);}
    }
    rolesets.sort_by(|a,b|a["roleset_id"].as_str().cmp(&b["roleset_id"].as_str()));
    let (roles,aliases,links,incomplete,ambiguous)=inventory(&rolesets)?;
    if rolesets.len()!=10687||roles!=27084||aliases!=15575||links!=13554||incomplete!=1{return Err(format!("unexpected canonical frame inventory {} {roles} {aliases} {links} {incomplete}",rolesets.len()).into())}
    let manifest_sha=sha_value(&json!(documents))?;
    let metadata=json!({"schema":SCHEMA,"source":SOURCE,"tag":TAG,"commit":COMMIT,"archive_sha256":ARCHIVE,"license_sha256":LICENSE,"license":"CC-BY-SA-4.0","source_manifest_sha256":manifest_sha,"scope":"roleset lexical metadata only; no examples or annotation corpus rows","documents":documents,"rolesets":rolesets});
    let summary=json!({"schema":SCHEMA,"source":SOURCE,"tag":TAG,"commit":COMMIT,"archive_sha256":ARCHIVE,"license_sha256":LICENSE,"source_manifest_sha256":manifest_sha,"documents":7311,"rolesets":10687,"roles":roles,"aliases":aliases,"external_role_links":links,"incomplete_role_links":incomplete,"roles_with_multiple_thematic_label_candidates":ambiguous,"artifact_sha256":sha_value(&metadata)?,"examples_retained":0,"asserted_world_facts":0});
    Ok((metadata,summary))
}
fn inventory(frames:&[Value])->Res<(usize,usize,usize,usize,usize)>{let mut r=0;let mut a=0;let mut l=0;let mut i=0;let mut ambiguity=0;for f in frames{a+=f["aliases"].as_array().ok_or("aliases")?.len();for role in f["roles"].as_array().ok_or("roles")?{r+=1;let links=role["links"].as_array().ok_or("links")?;l+=links.len();i+=links.iter().filter(|x|x["mapping_complete"]==false).count();ambiguity+=usize::from(role["mapping_status"]=="multiple_thematic_label_candidates");}}Ok((r,a,l,i,ambiguity))}
fn main()->Res<()>{let a:Vec<_>=std::env::args().skip(1).collect();if a.len()!=3{return Err("usage: importer ARCHIVE LICENSE OUTPUT".into())}let (m,s)=load_archive(Path::new(&a[0]),Path::new(&a[1]))?;let bytes=serde_json::to_vec(&m)?;let mut f=fs::OpenOptions::new().create_new(true).write(true).open(&a[2])?;f.write_all(&bytes)?;f.sync_all()?;println!("{}",serde_json::to_string_pretty(&s)?);Ok(())}
#[cfg(test)]mod tests{use super::*;
    #[test]fn keeps_roleset_roles_and_explicit_mapping_ambiguity_only(){let xml=br#"<!DOCTYPE frameset SYSTEM 'frameset.dtd'><frameset><predicate lemma='probe'><roleset id='probe.01' name='authored lexical probe'><aliases><alias pos='v' verbnet='' framenet=''>probe</alias></aliases><roles><role n='0' f='pag' descr='participant'><vnrole vncls='1' vntheta='Agent'/><vnrole vncls='2' vntheta='Experiencer'/></role><role n='1' f='ppt' descr='object'/><role n='m' f='mnr' descr='manner'/><role n='m' f='loc' descr='location'/></roles><example><text>AUTHORED EXAMPLE MUST NOT BE IMPORTED</text></example></roleset></predicate></frameset>"#;let f=parse_frame("frames/probe.xml",xml).unwrap();assert_eq!(f[0]["roles"][0]["id"],"ARG0");assert_eq!(f[0]["roles"][0]["mapping_status"],"multiple_thematic_label_candidates");assert_eq!(f[0]["roles"][1]["mapping_status"],"unmapped");assert_eq!(f[0]["roles"][2]["id"],"ARGM-MNR");assert_eq!(f[0]["roles"][3]["id"],"ARGM-LOC");assert!(f[0]["roles"][0]["links"][0]["version"].is_null());assert!(!f[0].to_string().contains("AUTHORED EXAMPLE"));}
    #[test]fn incomplete_link_is_not_inferred(){let xml=b"<frameset><predicate lemma='probe'><roleset id='probe.02' name='probe'><roles><role n='2' f='ppt' descr='thing'><vnrole vncls='' vntheta='theme'/></role></roles></roleset></predicate></frameset>";let f=parse_frame("frames/probe.xml",xml).unwrap();assert_eq!(f[0]["roles"][0]["links"][0]["mapping_complete"],false);assert_eq!(f[0]["roles"][0]["mapping_status"],"incomplete_mapping_evidence");}
}
