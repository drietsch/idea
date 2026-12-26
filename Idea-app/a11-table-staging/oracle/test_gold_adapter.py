#!/usr/bin/env python3
"""Authored symbolic SQL token controls only, no source data or questions."""
import json,copy
from gold_token_adapter import translate_authored
from table_oracle import execute,Refusal,typed,digest
from sql_crosscheck import crosscheck
from test_authored import table,agg,project,pred,cmp_
K=lambda v:{"kind":"Keyword","value":v}
C=lambda v:{"kind":"Column","value":v}
S=lambda v:{"kind":"Symbol","value":v}
T=lambda v:{"kind":"Table","value":v}
L=lambda v,k="int":{"kind":"Literal","value":typed(v,k)}
def pack(tokens):return {"schema":"idea-a11-authored-gold-tokens-v1","authored_synthetic_only":True,"tokens":tokens}
FROM=[K("FROM"),T("toy-table")]

def main():
 t=table([(1,"a"),(None,"a"),(3,"b"),(1,None)])
 examples=[
  ([K("SELECT"),C("tag"),*FROM],project("tag")),
  ([K("SELECT"),K("DISTINCT"),C("tag"),*FROM],project("tag",distinct=True)),
  ([K("SELECT"),K("COUNT"),S("("),S("*"),S(")"),*FROM],agg("count_rows")),
  ([K("SELECT"),K("COUNT"),S("("),K("DISTINCT"),C("num"),S(")"),*FROM],agg("count_distinct","num")),
  ([K("SELECT"),K("SUM"),S("("),C("num"),S(")"),*FROM,K("WHERE"),C("num"),S(">"),L(0)],agg("sum","num",where=cmp_("gt","num",0))),
  ([K("SELECT"),K("AVG"),S("("),C("num"),S(")"),*FROM,K("WHERE"),C("tag"),S("="),L("a","text")],agg("mean","num",where=cmp_("eq","tag","a","text"))),
  ([K("SELECT"),C("tag"),C("num"),*FROM],None), # deliberately malformed missing comma
  ([K("SELECT"),C("tag"),S(","),C("num"),*FROM,K("WHERE"),K("NOT"),S("("),C("num"),S("="),L(1),K("OR"),C("tag"),K("IS"),K("NULL"),S(")")],
    project("tag","num",where=pred("not",pred("or",cmp_("eq","num",1),{"op":"is_null","column":"tag"}))))
 ]
 passed=refused=0
 for tokens,ast in examples:
  try:g=translate_authored(t,pack(tokens))
  except Refusal:
   assert ast is None;refused+=1;continue
  assert g["typed_ast"]==ast and g["all_tokens_consumed"]
  r=execute(t,g["typed_ast"]);s=crosscheck(t,ast)
  assert r["result"]==s["result"];passed+=1
 attacks=[
   pack([K("SELECT"),C("tag"),*FROM,K("DROP"),K("TABLE")]),
   pack([K("SELECT"),C("tag"),K("FROM"),T("other-table")]),
   pack([K("SELECT"),C("tag"),*FROM,K("WHERE"),C("tag"),S("="),L(7)]),
   pack([K("SELECT"),C("tag"),*FROM,K("ORDER"),K("BY"),C("num")]), # no silent unsupported sorting
   {"schema":"actual_squall","authored_synthetic_only":False,"tokens":[K("SELECT"),C("tag"),*FROM]},
   pack([K("SELECT"),K("SUM"),S("("),K("DISTINCT"),C("num"),S(")"),*FROM]),
   pack([K("SELECT"),C("tag"),*FROM,K("WHERE"),C("num"),S("="),L(True)]),
 ]
 for p in attacks:
  try:translate_authored(t,p)
  except (Refusal,ValueError,TypeError):refused+=1
  else:raise AssertionError("unsupported/malformed gold translation accepted")
 print(json.dumps({"schema":"idea-a11-authored-gold-translation-preflight-v1","exact_ast_and_dual_execution":passed,
   "unsupported_or_malformed_gold_controls_refused":refused,"actual_dataset_accessed":False,"actual_store_invocations":0,
   "candidate_invocations":0,"human_question_count":0,"actual_squall_schema_compatibility_claimed":False},sort_keys=True))
if __name__=="__main__":main()
