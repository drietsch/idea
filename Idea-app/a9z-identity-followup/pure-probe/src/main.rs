//! Separate pure probe, no Store, no learned proof inventory, no mutation.
use idea_a9z_evidence_staging::{project_verified_view, ArtifactRecord};
use idea_a9z_interval_core::{Operator, quantified_completion};
use serde_json::{Value,json};
use std::io::{self,BufRead};

fn main() {
    for line in io::stdin().lock().lines() {
        let q: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let ledger = q["id"].as_str().unwrap();
        let r = project_verified_view(ledger, ledger, None, q["view"].clone(), |d|
            serde_json::from_value::<ArtifactRecord>(q["artifacts"][d].clone()).map_err(|e| e.to_string()));
        match r {
            Err(e) => println!("{}", json!({"ok":false,"error":e})),
            Ok(scene) => {
                let class = q["class"].as_str().unwrap();
                let place = q["place"].as_str().unwrap();
                let interval = q["interval"].as_str().unwrap();
                let members = scene.evaluate(class,place,interval,&[false,true]).unwrap();
                let values = members.iter().filter(|x|x.member).map(|x|x.answer).collect::<Vec<_>>();
                let known = values.iter().filter(|x|**x==Some(true)).count();
                let unknown = values.iter().filter(|x|x.is_none()).count();
                // Isolated educational Boolean tables; no claim these ids are
                // the actual A9z acquired proof linked operators.
                let tables = [
                    (1..=4).flat_map(|r|(0..=r).map(move |n|n==r)).collect::<Vec<_>>(),
                    (1..=4).flat_map(|r|(0..=r).map(|n|n>0)).collect::<Vec<_>>(),
                    (1..=4).flat_map(|r|(0..=r).map(|n|n==0)).collect::<Vec<_>>(),
                ];
                let quantifiers = tables.into_iter().enumerate().map(|(i,table)| {
                    let op = Operator { id: format!("pure-count-{i}"), evidence_id:"toy-only".into(),table };
                    quantified_completion(&op,values.len(),known,unknown).unwrap()
                }).collect::<Vec<_>>();
                println!("{}",json!({"ok":true,"scene":scene,"members":members,"quantifiers":quantifiers}));
            }
        }
    }
}
