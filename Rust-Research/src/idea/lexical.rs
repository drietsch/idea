//! The existing WordNet graph is a separately registered lexical prior,
//! never a source of asserted acquired concepts or proofs.
use super::{Book, Res, Store, rec};
use serde_json::{Value, json};
use std::path::Path;
#[allow(dead_code)]
#[path = "../bin/phase28_natural_logic.rs"]
mod phase28;
impl Store {
    pub fn wordnet_register(&mut self, dir: &Path) -> Res<Value> {
        let meta = phase28::app_wordnet(dir, None)?;
        let mut b = Book::new();
        b.insert(
            "source:wordnet3.0".into(),
            rec("IdeaLexicalPrior", meta.clone(), &[]),
        );
        let inserted = self.append(b)?;
        Ok(json!({"inserted":inserted,"prior":meta}))
    }
    pub fn wordnet_candidates(&self, dir: &Path, left: &str, right: &str) -> Res<Value> {
        let prior = self
            .book
            .get("source:wordnet3.0")
            .ok_or("register the separate lexical prior first")?;
        let proposal = phase28::app_wordnet(dir, Some((left, right)))?;
        if prior.value != proposal["prior"] {
            return Err("lexical prior fingerprint mismatch".into());
        }
        Ok(proposal)
    }
}
