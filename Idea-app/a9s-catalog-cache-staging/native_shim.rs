//! Standalone authored-test shim: exact public(crate) A9r typed schema and canonical body digest helper copied from source, no Store, source loader, DB or original data.
//! A9r catalogue source SHA 57340d14efac6b47b8961fee41c18cec1906fe7593fd3560053e3cd1c40d1d87
pub type Res<T> = Result<T,Box<dyn std::error::Error>>;
mod a9r_catalog {
use super::Res;
use serde::{Deserialize,Serialize};
use serde_json::Value;
use sha2::{Digest,Sha256};
use std::collections::BTreeMap;
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Shape {
    pub(crate) upos:String,
    pub(crate) xpos:String,
    pub(crate) feats:BTreeMap<String,String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(untagged,deny_unknown_fields)]
pub(crate) enum Lexical {
    Literal {lemma_sha256:String},
    Slot {slot:usize},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="state",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Incoming {
    Consumed {head_vertex:usize,relation:String},
    Root {relation:String},
    Open {relation:String,endpoint_shape:Shape,child_before_head:bool,adjacent:bool},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenPort {
    pub(crate) state:String,
    pub(crate) relation:String,
    pub(crate) endpoint_shape:Shape,
    pub(crate) child_before_head:bool,
    pub(crate) adjacent:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Vertex {
    pub(crate) vertex:usize,
    pub(crate) shape:Shape,
    pub(crate) lexical:Lexical,
    pub(crate) protected:bool,
    pub(crate) incoming:Incoming,
    pub(crate) outbound_open:Vec<OpenPort>,
    pub(crate) outbound_state:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct Edge {
    pub(crate) child:usize,
    pub(crate) head:usize,
    pub(crate) relation:String,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct OrderPair {
    pub(crate) before:usize,
    pub(crate) after:usize,
    pub(crate) adjacent:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(deny_unknown_fields)]
pub(crate) struct FragmentBody {
    pub(crate) kind:String,
    pub(crate) vertices:Vec<Vertex>,
    pub(crate) edges:Vec<Edge>,
    pub(crate) order_pairs:Vec<OrderPair>,
    pub(crate) abstraction:String,
    pub(crate) scope:String,
    pub(crate) semantic_claim:bool,
    pub(crate) complete_basic_stars_only:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotSupport {
    pub(crate) doc_count:usize,
    pub(crate) lemma_count:usize,
    pub(crate) cross_doc_distinct:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Support {
    pub(crate) document_count:usize,
    pub(crate) witness_count:usize,
    pub(crate) slots:BTreeMap<String,SlotSupport>,
    pub(crate) reusable:bool,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct CatalogEntry {
    pub(crate) body:FragmentBody,
    pub(crate) support:Support,
    pub(crate) witness_sha256:Vec<String>,
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(deny_unknown_fields)]
pub(crate) struct FragmentCatalog {
    pub(crate) catalog_sha256:String,
    pub(crate) aggregate_sha256:String,
    pub(crate) receipt_sha256:String,
    pub(crate) entries:BTreeMap<String,CatalogEntry>,
}

fn raw(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
// The custodian uses sorted-key canonical JSON, UTF-8, no insignificant
// whitespace. Serialize recursively in BTreeMap order independently of the
// serde_json Map's feature-dependent insertion order.
fn canon(v:&Value,out:&mut Vec<u8>)->Res<()>{
 match v {
    Value::Object(m)=>{
      out.push(b'{');
      let mut pairs=m.iter().collect::<Vec<_>>();pairs.sort_by(|a,b|a.0.cmp(b.0));
      for (i,(k,v)) in pairs.into_iter().enumerate(){if i>0 {out.push(b',')}serde_json::to_writer(&mut *out,k)?;out.push(b':');canon(v,out)?;}
      out.push(b'}');
    }
    Value::Array(a)=>{out.push(b'[');for (i,v) in a.iter().enumerate(){if i>0{out.push(b',')}canon(v,out)?;}out.push(b']');}
    _=>serde_json::to_writer(out,v)?,
 }
 Ok(())
}
fn canonical_digest(v:&Value)->Res<String>{let mut b=Vec::new();canon(v,&mut b)?;Ok(raw(&b))}
pub(crate) fn fragment_body_sha(body:&FragmentBody)->Res<String>{canonical_digest(&serde_json::to_value(body)?)}

}
#[path="index.rs"]
mod index;
