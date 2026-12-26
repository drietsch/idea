#!/usr/bin/env python3
"""F0 freeze only, no candidate output or corpus body."""
import argparse
from common import *
def main():
    a=argparse.ArgumentParser()
    for x in ("binary","graph","ledger","metadata_delta","right_review","output"):a.add_argument(x,type=Path)
    p=a.parse_args();pin=read(BASE/"SOURCE-ONLY-PIN.json");verify_candidate(pin,p.binary,p.graph)
    rights=read(p.right_review);delta=read(p.metadata_delta)
    require(isinstance(delta["text_sha256"],list)and len(delta["text_sha256"])==delta["count"],"metadata_exposure_delta_shape")
    require(rights["hyblogic_qualified"]is True and rights["wikilogic_qualified"]is False,"unresolved_rights")
    require(rights["validation_only"]is True and rights["private_diagnostic_only"]is True and rights["version_commit"]==pin["official_validation"]["commit"],"rights_scope")
    require(isinstance(rights["provenance_basis"],list)and bool(rights["provenance_basis"]),"missing_rights_provenance_basis")
    require(rights["known_exposed_topics"]==["wild turkey"],"known_metadata_topic_pin")
    f={"schema":"folio-private-f0-v1","source_only_prior_pin_sha256":sha(BASE/"SOURCE-ONLY-PIN.json"),
      "source":actual_source(),"candidate_binary_sha256":sha(p.binary),"graph_manifest_sha256":pin["graph_manifest_sha256"],
      "graph_logical_sha256":pin["graph_previous_sealed_logical_sha256"],"graph_records":pin["graph_records"],
      "validation":pin["official_validation"],"cumulative_ledger_sha256":sha(p.ledger),
      "folio_metadata_delta_sha256":sha(p.metadata_delta),"right_review_sha256":sha(p.right_review),"right_review":rights,"no_raw_access_before_freeze":True,
      "data_acquisition_authorized":True,"no_training":True,"private_only":True}
    put(p.output,f);print(sha(p.output))
if __name__=="__main__":main()
