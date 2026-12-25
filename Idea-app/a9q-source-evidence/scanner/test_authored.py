#!/usr/bin/env python3
"""A9q authored mechanics only: never opens a source archive/train member."""
import pathlib,json,hashlib
import scan
R=pathlib.Path(__file__).resolve().parent
def tok(i,form,lemma,upos,xpos,feats,head,dep):
    return "\t".join(map(str,(i,form,lemma,upos,xpos,feats,head,dep,"_","_")))
def doc(d,s,text,tokens,new=True):
    return ("# newdoc id = "+d+"\n" if new else "")+"# sent_id = "+s+"\n# text = "+text+"\n"+"\n".join(tokens)+"\n\n"
HOW=tok(1,"How","how","ADV","WRB","PronType=Int",2,"advmod")
MANY=tok(2,"many","many","ADJ","JJ","Degree=Pos",3,"amod")
BE=tok(4,"are","be","VERB","VBP","Mood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin",0,"root")
THERE=tok(5,"there","there","PRON","EX","PronType=Dem",4,"expl")
QUESTION=tok(6,"?","?","PUNCT",".","_",4,"punct")
def simple(d,s,noun,lemma,new=True):
    return doc(d,s,"How many "+noun+" are there?",[HOW,MANY,tok(3,noun,lemma,"NOUN","NNS","Number=Plur",4,"nsubj"),BE,THERE,QUESTION],new)
def fixture():
    # Entirely invented syntax rows (not copied from EWT or independent sources).
    f=simple("a9q-doc-alpha","a9q-row-01","zògs","zòg")
    f+=simple("a9q-doc-alpha","a9q-row-02","zèls","zèl",False)
    f+=simple("a9q-doc-beta","a9q-row-03","vïms","vïm")
    f+=doc("a9q-doc-embedded","a9q-row-04","We ponder how many zògs arrived.",[
        tok(1,"We","we","PRON","PRP","Number=Plur|Person=1|PronType=Prs",2,"nsubj"),
        tok(2,"ponder","ponder","VERB","VBP","Mood=Ind|Tense=Pres|VerbForm=Fin",0,"root"),
        tok(3,"how","how","ADV","WRB","PronType=Int",4,"advmod"),
        tok(4,"many","many","ADJ","JJ","Degree=Pos",5,"amod"),
        tok(5,"zògs","zòg","NOUN","NNS","Number=Plur",6,"nsubj"),
        tok(6,"arrived","arrive","VERB","VBD","Mood=Ind|Tense=Past|VerbForm=Fin",2,"ccomp"),
        tok(7,".",".","PUNCT",".","_",2,"punct")])
    f+=doc("a9q-doc-gap","a9q-row-05","How surprisingly many zògs?",[
        tok(1,"How","how","ADV","WRB","PronType=Int",3,"advmod"),
        tok(2,"surprisingly","surprisingly","ADV","RB","_",3,"advmod"),
        tok(3,"many","many","ADJ","JJ","Degree=Pos",4,"amod"),
        tok(4,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),
        tok(5,"?","?","PUNCT",".","_",4,"punct")])
    f+=doc("a9q-doc-negative","a9q-row-06","Many zògs ponder how.",[
        tok(1,"Many","many","ADJ","JJ","Degree=Pos",2,"amod"),
        tok(2,"zògs","zòg","NOUN","NNS","Number=Plur",3,"nsubj"),
        tok(3,"ponder","ponder","VERB","VBP","Mood=Ind|Tense=Pres|VerbForm=Fin",0,"root"),
        tok(4,"how","how","ADV","WRB","PronType=Int",3,"advmod"),
        tok(5,".",".","PUNCT",".","_",3,"punct")])
    f+=doc("a9q-doc-negative","a9q-row-07","How?",[
        tok(1,"How","how","ADV","WRB","PronType=Int",0,"root"),
        tok(2,"?","?","PUNCT",".","_",1,"punct")],False)
    f+=doc("a9q-doc-negative","a9q-row-08","Many zògs.",[
        tok(1,"Many","many","ADJ","JJ","Degree=Pos",2,"amod"),
        tok(2,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),
        tok(3,".",".","PUNCT",".","_",2,"punct")],False)
    f+=doc("a9q-doc-quote","a9q-row-09",'How many zògs?"',[HOW,MANY,
        tok(3,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),
        tok(4,"?","?","PUNCT",".","_",3,"punct"),tok(5,'"','"',"PUNCT","''","_",3,"punct")])
    mwt="4-5\tcan't\t_\t_\t_\t_\t_\t_\t_\t_"
    f+=doc("a9q-doc-wrapper","a9q-row-10","How many zògs can't leave?",[HOW,MANY,
        tok(3,"zògs","zòg","NOUN","NNS","Number=Plur",6,"nsubj"),mwt,
        tok(4,"ca","can","AUX","MD","VerbForm=Fin",6,"aux"),tok(5,"n't","not","PART","RB","Polarity=Neg",6,"advmod"),
        tok(6,"leave","leave","VERB","VB","VerbForm=Inf",0,"root"),tok(7,"?","?","PUNCT",".","_",6,"punct")])
    emp="3.1\tleave\tleave\tVERB\tVB\tVerbForm=Inf\t_\t_\t3:dep\t_"
    f+=doc("a9q-doc-wrapper","a9q-row-11","How many zògs?",[HOW,MANY,tok(3,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),emp,
        tok(4,"?","?","PUNCT",".","_",3,"punct")],False)
    # Exact annotation/text mismatch must not be repaired for typed packet.
    f+=doc("a9q-doc-refusal","a9q-row-12","How many vïms?",[HOW,MANY,tok(3,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),
        tok(4,"?","?","PUNCT",".","_",3,"punct")])
    f+=doc("a9q-doc-refusal","a9q-row-13","How many zògs and how many vïms?",[HOW,MANY,
        tok(3,"zògs","zòg","NOUN","NNS","Number=Plur",0,"root"),tok(4,"and","and","CCONJ","CC","_",7,"cc"),
        tok(5,"how","how","ADV","WRB","PronType=Int",6,"advmod"),
        tok(6,"many","many","ADJ","JJ","Degree=Pos",7,"amod"),
        tok(7,"vïms","vïm","NOUN","NNS","Number=Plur",3,"conj"),
        tok(8,"?","?","PUNCT",".","_",3,"punct")],False)
    return f.encode("utf-8")
def main():
    data=fixture();pin={"classification":"authored invented mechanics only"}
    a=scan.aggregate(data,pin,True);b=scan.independent_pass(data);proof=scan.compare_independent(a,b)
    d=a["denominator"];assert d["sentences"]==13 and d["documents"]==8 and d["multiword_rows"]==1 and d["empty_node_rows"]==1
    assert d["sentences_how_only"]==1 and d["sentences_many_only"]==1
    assert d["sentences_forward_pairs"]==10 and d["forward_pairs"]==12 and d["reversed_pairs"]==2
    assert a["strict_layout_counts"]["exact_expletive_verbal_existential"]==3
    assert a["packet_reasons"]=={"eligible_exact_private_typed_packet":5,"multiple_or_no_forward_target_pairs":1,
        "not_exact_adjacent_pair":1,"unresolved_exact_utf8_token_spans":1,"wrapper_or_empty_node":2}
    assert d["question_mark_tokens"]>d["sentences_terminal_question_mark"]
    exact=[p for p in a["patterns"] if p["family"]=="complete_basic_dependency_skeleton" and p["pattern"]["layout_class"]=="exact_expletive_verbal_existential"]
    assert len(exact)==1 and exact[0]["support"]["occurrences"]==3 and exact[0]["support"]["document_count"]==2 and exact[0]["support"]["reusable_two_document_support"]
    assert any(p["family"]=="many_argument_projected" and p["support"]["reusable_two_document_support"] and p["pattern"]["head"]["upos"]=="ADJ" for p in a["patterns"])
    assert any(t["two_documents_and_each_slot_two_lemmas"] and t["observations"]==3 for t in a["typed_topology_diversity"])
    for packet in a["packets"]:
        obs=packet["observation"];raw=obs["sentence"].encode("utf-8")
        for t in obs["tokens"]:assert raw[t["start_byte"]:t["end_byte"]].decode("utf-8")==t["surface"]
        assert obs["scope"]=="unresolved" and sum(t["role"]=="restrictor_head" for t in obs["tokens"])==1
        assert obs["observation_id"]=="a9q-ewt-"+obs["source"]["row_sha256"] and obs["persist_observation"] is True
        assert packet["observation_written"] is False
        assert scan.digest(packet["source_receipt"])==obs["source"]["source_receipt_sha256"]
    # Aggregate output may never contain source text or unrelated source lemma.
    pub=scan.canon({k:a[k] for k in ("denominator","pair_flags","patterns","packet_reasons","typed_topology_diversity")})
    for forbidden in ("zògs","vïms","zòg","vïm","ponder","a9q-row-01","a9q-doc-alpha"):
        assert forbidden.encode("utf-8") not in pub
    for bad in [data.replace(b"1\tHow",b"2\tHow",1),data.replace(b"4\tare\tbe\tVERB\tVBP\tMood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin\t0\troot",
                b"4\tare\tbe\tVERB\tVBP\tMood=Ind|Number=Plur|Person=3|Tense=Pres|VerbForm=Fin\t3\tdep",1),
                data.replace(b"# newdoc id = a9q-doc-alpha\n",b"",1)]:
        try:list(scan.parse_train(bad))
        except ValueError:pass
        else:raise AssertionError("invalid graph admitted")
    receipt={"status":"passed","classification":"invented authored mechanics only, no raw train/label/corpus accessed",
        "scanner_sha256":scan.file_sha(R/"scan.py"),"preregistration_sha256":scan.file_sha(R/"PREREGISTRATION.md"),
        "authored_fixture_sha256":scan.sha(data),"authored_fixture_bytes":len(data),"test_source_sha256":scan.file_sha(R/"test_authored.py"),
        "denominator":d,"independent_proof":proof,"packet_reasons":a["packet_reasons"],"strict_compatible_count":3,
        "negative_malformed_cases_refused":3,"aggregate_no_raw_source_text_or_ids":True,"tests":"all exact fixture assertions passed"}
    scan.write_json(R/"AUTHORED-MECHANICS.json",receipt)
    print(json.dumps(receipt,sort_keys=True))
if __name__=="__main__":main()
