"""Reconstruct fixed A10b graph generations and exact authored fixture evidence."""
import json,hashlib
from pathlib import Path
from descriptor_audit import ROOT,require,digest
from book_audit import BookAudit

HERE=Path(__file__).parent
PLAN=ROOT/'Idea-app/a10b-clarification-actual-plan'
EVAL=ROOT/'Idea-app/a10b-staging/evaluation'
PRIOR=ROOT/'graph-tools/a10-root/actual'
def load(p):return json.loads(Path(p).read_bytes())
def sha_file(p):
    h=hashlib.sha256()
    with Path(p).open('rb') as f:
        for chunk in iter(lambda:f.read(1024**2),b''):h.update(chunk)
    return h.hexdigest()
def prior_book(branch):
    pin=load(PRIOR/branch/'BOOK-PIN.json');path=PRIOR/pin['file'];require(sha_file(path)==pin['sha256'],'prior exact private Book file changed')
    return pin,BookAudit(load(path))

class FixtureOracle:
    def __init__(self):
        main=load(EVAL/'AUTHORED-INSTRUMENT-RECIPES.json');d2=load(EVAL/'AUTHORED-D2-RECIPES.json')
        self.spec=load(PLAN/'CHECK-SEQUENCE.json');self.scene_plan=load(PLAN/'AUTHORED-SCENE-PLAN.json')
        require(not self.spec['executed']and not main['actual_store_invoked']and not d2['actual_store_invoked']and not main['candidate_predictions_accessed']and not d2['candidate_predictions_accessed'],'prospective fixture is not pre-output')
        require(self.spec['measured_request_denominator']==54 and [x['index']for x in self.spec['checks']]==list(range(1,55)),'prospective 54-check denominator changed')
        self.stages={'D1_new_authored':main['D1'],'D2_alias_permutation':main['D2_alias_permutation']}
        for c in d2['controls']:self.stages['D2_'+c['name']]=c
        self.exposed={'C7_exposed':'ambiguous-scope','transport_issuance':'ambiguous-scope','A10_exposed_stale_source':'stale-source','A10_exposed_ungrounded_relevant':'main','A10_exposed_contradiction':'contradictory','A10_exposed_same_scope_semantic_ambiguity':'ambiguity'}
        self.prior_pins={};self.prior_books={}
        for branch in sorted(set(self.exposed.values())|{'main'}):
            pin,b=prior_book(branch);self.prior_pins[branch]=pin;self.prior_books[branch]=b
        require(self.prior_books['ambiguous-scope'].logical_sha256=='807cb2676a57b9c68d2d183c9e0c2a0e6a535ef372709442a593406496f8a1e6','C7 base graph exact digest changed')
        self.main=self.prior_books['main']
        self.stage_verified=set()
        c7=next(json.loads(x)for x in (PRIOR/'ambiguous-scope/RPC-RECORDS.jsonl').read_text().splitlines()if json.loads(x)['request']['op']=='question')
        self.c7_request=c7['request']['request'];self.c7_receipt=c7['response']['result']
        self.legacy_requests={}
        for group,branch in self.exposed.items():
            if group.startswith('A10_'):
                cid={'A10_exposed_stale_source':'C1','A10_exposed_ungrounded_relevant':'C10','A10_exposed_contradiction':'C6','A10_exposed_same_scope_semantic_ambiguity':'C5'}[group]
                r=next(json.loads(line)for line in (PRIOR/branch/'RPC-RECORDS.jsonl').open()if (x:=json.loads(line))['case']==cid and x['request']['op']=='question')
                q=r['request']['request'];q={**q,'scope':{**q['scope'],'extent':None}};self.legacy_requests[group]=q
    def stage_index(self,index,group):
        if group=='D1_new_authored':return 0 if index<=20 else 1 if index==21 else 3
        if group=='D2_alias_permutation':return 0 if index==29 else 1
        if group=='D2_valid_scope_change':return 0 if index==36 else 1
        return 0
    def request(self,check):
        group=check['group'];i=check['index'];q=None
        if group in ('C7_exposed','transport_issuance'):q=self.c7_request
        elif group in self.stages:
            ledger=self.stages[group]['ledger'];q={'question':self.c7_request['question'],'scope':{'ledger':ledger,'world':ledger,'extent':None}}
        elif group in self.legacy_requests:q=self.legacy_requests[group]
        require(q is not None,'unknown prospectively fixed question fixture group')
        if i in (8,9):
            old=[x for x in self.c7_receipt['scope_inventory']if [x['start'],x['end']]==check['choice']]
            require(len(old)==1,'archived C7 explicit extent missing')
            from query_audit import physical_extent
            q={**q,'scope':{**q['scope'],'extent':physical_extent(old[0])}}
        return q
    def verify_generation(self,check,book):
        group=check['group'];i=check['index']
        if group in self.exposed:
            branch=self.exposed[group];old=self.prior_books[branch]
            require(book.logical_sha256==old.logical_sha256 and book.book==old.book,'exposed branch not exact historical committed Book')
            return {'exposed':branch,'generation':book.logical_sha256,'records':book.record_count}
        return self.verify_stage(group,self.stage_index(i,group),book)
    def verify_stage(self,group,si,book):
        recipe=self.stages[group];stage=recipe['stages'][si];ld=recipe['ledger'];prefix='evidence:'+ld
        stagekey=(book.logical_sha256,group,si)
        if stagekey not in self.stage_verified:
            # The only authorized additions or changes in new authored branches
            # belong to exactly this fixture ledger. No policies/source learning.
            require({k:v for k,v in book.book.items()if k!=prefix and not k.startswith(prefix+':')}==self.main.book,'new fixture changed pre-existing Book records outside query ledger')
            view,arts=book.ledger(ld);require(view==stage['cumulative_view'],'actual authored ledger exact frozen cumulative view differs')
            expected_artifacts={}
            for s in recipe['stages'][:si+1]:
                require(digest(s['mutations'])==s['mutation_sha256'],'frozen exact authored mutation list changed')
                for mut in s['mutations']:
                    if 'artifact'in mut:
                        a=mut['artifact'];expected_artifacts[a['digest']]={'kind':'IdeaEvidenceArtifact','value':a,'links':{'LEDGER':prefix}}
            require(arts==expected_artifacts,'actual authored immutable artifact bytes differ from frozen fixture recipes')
            if stage['valid_projection']:
                scene=book.interval_scene(ld,ld);require(scene==stage['projected_scene'],'independent current fixture projection differs from frozen scene')
            else:
                from book_audit import InvalidEvidence
                try:book.interval_scene(ld,ld)
                except (InvalidEvidence,ValueError,TypeError,KeyError):pass
                else:require(False,'stale/incomplete certificate unexpectedly established a valid current projection')
            self.stage_verified.add(stagekey)
        return {'authored_stage':stage['name'],'generation':book.logical_sha256,'records':book.record_count,'projection_valid':stage['valid_projection'],'teacher':stage.get('teacher')}
