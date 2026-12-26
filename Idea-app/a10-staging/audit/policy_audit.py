"""Independent history/proof-pin replay of every committed A9x/y/z policy."""
from book_audit import *
from oracle_audit import (point_prediction,op_tables,trace_tables,finite_prediction,MASKS,
                          point_teacher,teacher as interval_teacher,actual_hypotheses,
                          hypothesis_wire,hypothesis_key,alias_inventory as interval_bindings,
                          grounded_aliases,verified_scope,complete_signature,interpretations,scope_evaluation)
from store_audit import (typed_root as z_typed_root,typed_entry as z_typed_entry,
                         typed_operator,typed_alternative,typed_extension,typed_model,
                         typed_point_candidate)  # replaced below
from store_audit import (refactor_model_product,reconstruct_extension,point_frames,
                          verify_operator_inventory,typed_scene_pin,typed_scope,typed_hypothesis,
                          typed_binding_inventory as z_typed_bindings,typed_binding as z_typed_binding)
from oracle_audit import TRAIN as ZTRAIN, POINT_TRAIN as XTRAIN
from collections import Counter
import itertools as I

def point_bindings(raw,scene):
    inv=prior.alias_inventory(raw,scene)
    def ak(a):return a['phrase'],0 if a['kind']=='class'else 1,a['identity'],a['evidence_id']
    inv['hits'].sort(key=lambda h:(ak(h['alias']),h['token_span'],h['byte_span']))
    def fk(f):return tuple((0,x['text'])if x['kind']=='raw'else(1,0 if x['anchor']=='class'else 1)for x in f)
    inv['bindings'].sort(key=lambda b:(fk(b['frame']),b['class_id'],b['place_id'],b['class_span'],b['place_span'],ak(b['class_alias']),ak(b['place_alias'])))
    return inv

def signature_point(scene,binding):
    c=scene['classes'][binding['class_id']];p=scene['occupancy'][binding['place_id']]
    if not c:return None
    return tuple(sorted(sum(1<<j for j in range(3)if o in p[j])+(8 if o in c else 0)for o in scene['manifest']['objects']))

def typed_y_root(r):
    return {'source_ids':r['source_ids'],'source_pins':value(r['source_pins']),
            'operators':[typed_operator(o)for o in r['operators']],'raw':r['raw'],'scene':prior.typed_scene(r['scene']),
            'binding_inventory':prior.typed_binding_inventory(r['binding_inventory']),'binding':prior.typed_binding(r['binding']),
            'structural':{'alternatives':[typed_alternative(a)for a in r['structural']['alternatives']],'models':[typed_model(m)for m in r['structural']['models']]},
            'extension':[typed_extension(e)for e in r['extension']],'pool_sha256':r['pool_sha256']}
def root_digest(r,fam):
    if fam=='x':return typed_hash({'raw':r['raw'],'scene':prior.typed_scene(r['scene']),'binding_inventory':prior.typed_binding_inventory(r['binding_inventory']),'binding':prior.typed_binding(r['binding']),'operators':[typed_operator(o)for o in r['operators']],'pool_sha256':r['pool_sha256']})
    if fam=='y':return typed_hash(typed_y_root(r))
    return typed_hash({'source_id':r['source_id'],'source_pin':value(r['source_pin']),'models':[typed_model(m)for m in r['models']],
                        'operators':[typed_operator(o)for o in r['operators']],'raw':r['raw'],'scene':typed_scene_pin(r['scene']),
                        'binding_inventory':z_typed_bindings(r['binding_inventory']),'binding':z_typed_binding(r['binding']),'scope':typed_scope(r['scope']),
                        'initial_signature':r['initial_signature'],'hypotheses':[typed_hypothesis(x)for x in r['hypotheses']],'pool_sha256':r['pool_sha256']})
def history_digest(entries,fam):return typed_hash([z_typed_entry(e)if fam=='z'else prior.typed_entry(e)for e in entries])

class HistoryAudit:
    def __init__(self,family,candidates,operators):
        self.family=family;self.candidates=candidates;self.ops=op_tables(operators);self.pool=ZTRAIN if family=='z'else XTRAIN
        require(0<len(candidates)<=4096 and len({digest(c)for c in candidates})==len(candidates),'duplicate raw history candidate')
        cache={};self.vectors=[]
        tr=trace_tables(4,0,3)if family=='z'else None
        for c in candidates:
            if family=='x':k=tuple(c['mask']),c['operator_id']
            elif family=='y':k=tuple(c['program']['mask']),c['program']['operator_id']
            else:k=hypothesis_key(c)[1],hypothesis_key(c)[3]
            if k not in cache:
                cache[k]=tuple(finite_prediction(w,k[0],k[1],self.ops,tr,4)for w in self.pool)if family=='z'else tuple(point_prediction(k,w,self.ops)for w in self.pool)
            self.vectors.append(cache[k])
    def state(self,entries):
        old={e['request'].get('supersedes')for e in entries} # lexical placeholder replaced below
        current=[e for e in entries if e['request']['teacher']['id']not in old];grouped={}
        for e in current:
            i=e['index'];y=e['request']['label']
            if i in grouped and grouped[i]is not None and y is not None and grouped[i]!=y:return None,'conflict'
            if y is not None or i not in grouped:grouped[i]=y
        require(len(grouped)<=64,'active distinct signature cap')
        alive=[i for i,v in enumerate(self.vectors)if all(y is None or v[j]==y for j,y in grouped.items())]
        if not alive:return None,'contradicted'
        classes={self.vectors[i]for i in alive};best=0;nxt=None
        if len(classes)>1 and len(grouped)<64 and (self.family=='x'or (len(current) if self.family=='y' else len(entries))<64):
            for i,column in enumerate(zip(*classes)):
                if i in grouped:continue
                yes=sum(column);score=min(yes,len(classes)-yes)
                if score>best:best=score;nxt=i
        l={'alive':[self.candidates[i]for i in alive],'next':nxt,'behavior_classes':len(classes),'raw_candidates':len(self.candidates),'measured':len(grouped)}
        if self.family=='z':
            both={True,False}<=set(grouped.values());l.update(both_polarities=both,eligible=both and len(classes)==1 and nxt is None)
        return l,None
    def digest(self,entries):
        l,e=self.state(entries)
        if l is not None:return digest({'learning':l})
        reason={
            ('x','conflict'):'conflicting active evidence labels',('x','contradicted'):'all candidates contradicted by active evidence',
            ('y','conflict'):'A9y conflicting active evidence labels',('y','contradicted'):'A9y all expansion models contradicted',
            ('z','conflict'):'A9z conflicting active evidence labels',('z','contradicted'):'A9z all raw hypotheses contradicted',
        }[self.family,e]
        return digest({'refusal':reason})
    def eligible(self,l,entries):
        if l is None or l['next']is not None or l['behavior_classes']!=1:return False
        inactive={e['request'].get('supersedes')for e in entries}
        return {True,False}<={e['request']['label']for e in entries if e['request']['teacher']['id']not in inactive}

class Policies:
    def __init__(self,book,operator_inventory):
        self.book=book
        self.inventory=operator_inventory
        if operator_inventory is not None:
            self.operators=verify_operator_inventory(operator_inventory)
            from procedure_audit import verify_procedures
            verify_procedures(book,operator_inventory)
            records=[(k,r)for k,r in book.book.items()if k.startswith('procedural-acquisition:')or k.startswith('procedure-library:')]
            require(typed_hash(records)==operator_inventory['dependency_record_generation_sha256'],'proof-inventory exact underlying committed record generation differs')
        else:self.operators=None
        self.loaded={};self.loading=set()
    def policy(self,k):
        if k not in self.loaded:
            require(k not in self.loading,'cyclic historical authority dependency')
            self.loading.add(k)
            try:self.loaded[k]=self._policy(k)
            finally:self.loading.remove(k)
        return self.loaded[k]
    def _scene(self,r,fam):
        raw=r['scene'];s=scene_of(r)
        if fam=='z':
            actual=self.book.interval_scene(raw['ledger'],raw['world'],raw['revision'])
            require(raw=={'ledger':actual['ledger'],'world':actual['manifest']['world'],'revision':actual['revision'],'revision_digest':actual['revision_digest'],'scene_digest':actual['scene_digest'],'projected':actual},'interval historical scene pin mismatch')
        else:
            actual=self.book.point_scene(s['ledger'],s['manifest']['world'],s['revision'])
            require(s==actual,'point historical scene pin mismatch')
        return actual
    def _bound(self,raw,scene,fam):
        if fam=='z':
            inv=interval_bindings(raw,grounded_aliases(scene));require(inv['refusal']is None and len(inv['bindings'])==1,'historical interval alias cover invalid')
        else:
            inv=point_bindings(raw,scene);require(len(inv['hits'])==2 and len(inv['bindings'])==1,'historical point alias cover invalid')
        return inv,inv['bindings'][0]
    def _source(self,pin,fam):
        key=pin['root_key'];r=self.policy(key)
        require(r['family']==fam and pin['id']==r['id'] and pin['root_record_sha256']==r['root_record_sha256'],'historical source root record pin differs')
        n=pin['activation_version'];require(type(n)is int and 0<=n<len(r['acts'])and pin['activation_key']==act_key(key,n),'historical source activation locator')
        act=r['acts'][n]['value'];root=r['record']['value']
        require(pin['activation_record_sha256']==record_sha(r['acts'][n])and pin['through_events']==act['through_events']and pin['operators']==root['operators']and pin['operator_sha256']==act['operator_sha256']and pin['history_sha256']==act['history_sha256']and pin['alive']==act['learning']['alive'],'historical source activation/procedure/history pin differs')
        scene=scene_of(root)
        require(pin['raw']==root['raw'] and pin['frame']==root['binding']['frame']and pin['root_scene_digest']==scene['scene_digest'],'historical source raw or root scene pin differs')
        actual=[]
        for i,v in enumerate(r['obs'][:act['through_events']]):
            e=v['value'];q=e['request'];s=scene_of(e)
            x={'record_key':entry_key(key,i),'record_sha256':record_sha(v),'raw':q['raw'],'ledger':q['ledger'],'world':q['world'],'index':e['index'],'world_signature':e['world_signature'],'label':q['label'],'teacher_id':q['teacher']['id'],'teacher_sha256':q['teacher']['sha256'],'scene_digest':s['scene_digest'],'supersedes':q.get('supersedes'),'challenge':e['challenge'],'prior_learning_sha256':e['prior_learning_sha256']}
            if fam=='x':x.update(scene_revision=s['revision'],scene_revision_digest=s['revision_digest'])
            actual.append(x)
        require(pin['history']==actual,'historical source complete compact history differs')
        if fam=='x':
            require(pin['training_pool_sha256']==root['pool_sha256']and pin['root_scene_ledger']==scene['ledger']and pin['root_scene_world']==scene['manifest']['world']and pin['root_scene_revision']==scene['revision']and pin['root_scene_revision_digest']==scene['revision_digest'],'historical point root scene locator pin differs')
        else:
            require(pin['root_sha256']==act['root_sha256']and pin['source_pins']==root['source_pins']and pin['source_pin_sha256']==digest(root['source_pins']) and pin['models']==[x['model']for x in act['learning']['alive']] and pin['structural_inventory_sha256']==typed_hash({'alternatives':[typed_alternative(a)for a in root['structural']['alternatives']],'models':[typed_model(m)for m in root['structural']['models']]}) and pin['initial_extension_sha256']==typed_hash([typed_extension(x)for x in root['extension']]),'historical composition source complete model commitments differ')
        current=r['active']and r['acts'][-1]['value']['version']==n and self.inventory is not None and pin['operator_inventory_sha256']==self.inventory['inventory_sha256']and pin['dependency_record_generation_sha256']==self.inventory['dependency_record_generation_sha256']
        return current
    def _policy(self,k):
        base=self.book.roots[k];r={**base};fam=base['family'];root=base['record']['value'];ops=root['operators'];tables=op_tables(ops)
        scene=self._scene(root,fam);inv,b=self._bound(root['raw'],scene,fam)
        require(inv==root['binding_inventory']and b==root['binding'],'historical root exact alias/factor binding differs')
        source_live=True
        if fam=='x':
            raw=[{'mask':list(m),'operator_id':o}for m,o in I.product(MASKS,sorted(tables))]
        elif fam=='y':
            pins=root['source_pins'];require(root['source_ids']==[p['id']for p in pins]and len(pins)==3,'A9y exact source identity inventory')
            for p in pins:source_live=self._source(p,'x')and source_live
            alt,models=refactor_model_product(pins,ops);expected={'alternatives':alt,'models':models}
            require(value(expected)==value(root['structural']),'A9y exact structural product differs')
            raw=reconstruct_extension(models,point_frames(b['frame']),ops)
            require(raw==root['extension'],'A9y raw extension product differs')
        else:
            pin=root['source_pin'];require(root['source_id']==pin['id']and root['models']==pin['models'],'A9z exact source model identities')
            source_live=self._source(pin,'y')
            raw=[hypothesis_wire(x)for x in actual_hypotheses(root['models'],b,ops)]
            require(raw==root['hypotheses']and root['scope']==verified_scope(scene,b)and root['initial_signature']==list(complete_signature(scene,b,4)),'A9z exact raw hypothesis/root scope product differs')
        hist=HistoryAudit(fam,raw,ops);require(digest(hist.pool)==root['pool_sha256'],'historical policy frozen pool mismatch')
        entries=[x['value']for x in base['obs']];verified=[];teachers={};superseded=set()
        for i,e in enumerate(entries):
            q=e['request'];s=self._scene(e,fam);ei,eb=self._bound(q['raw'],s,fam)
            require(ei==e['binding_inventory']and eb==e['binding']and q['ledger']==s['ledger']and q['world']==s['manifest']['world'],'historical teaching binding/locator differs')
            if fam=='z':
                require(q['raw']==root['raw']and all(b[x]==eb[x]for x in ('before_class','between_class_place','tail'))and e['scope']==verified_scope(s,eb),'interval historical scope changed')
                w=complete_signature(s,eb,4)
            else:
                require(eb['frame']==b['frame']and (fam=='x'or q['raw']==root['raw']),'historical point frame changed')
                w=signature_point(s,eb)
            require(w is not None and tuple(e['world_signature'])==w and hist.pool[e['index']]==w,'historical measured signature/index mismatch')
            p=q['teacher']['payload'];require(len(p.encode())<=16384 and hashlib.sha256(p.encode()).hexdigest()==q['teacher']['sha256']and json.loads(p)=={'schema':'a9z-simulator-label-v1'if fam=='z'else'a9y-simulator-label-v1'if fam=='y'else'a9x-simulator-label-v1','ledger':q['ledger'],'world':q['world'],'raw':q['raw'],'label':q['label'],'scene_artifact_sha256':s['scene_digest']},'historical teacher commitment differs')
            tid=q['teacher']['id'];require(valid_id(tid)and tid not in teachers and (q['label']is None or type(q['label'])is bool),'invalid teacher id/label')
            before,err=hist.state(verified);require(hist.digest(verified)==e['prior_learning_sha256'],'historical active prefix commitment differs')
            prev=q.get('supersedes')
            if not e['challenge']:require(prev is None and before is not None and before['next']==e['index'],'historical selected measurement not exact max-min choice')
            elif prev is not None:
                require(prev in teachers and prev not in superseded and teachers[prev]==e['index'],'historical supersession target or measurement identity changed')
                superseded.add(prev)
            teachers[tid]=e['index'];verified.append(e)
        for act in base['acts']:
            a=act['value'];prefix=entries[:a['through_events']];l,err=hist.state(prefix)
            require(hist.eligible(l,prefix)and a['learning']==l and a['history_sha256']==history_digest(prefix,fam)and a['operator_sha256']==typed_hash([typed_operator(o)for o in ops]),'historical activation exact program/history/proof replay differs')
            if fam=='x':require(a['unique_raw_program']==(len(l['alive'])==1),'historical raw uniqueness differs')
            else:require(a['root_sha256']==root_digest(root,fam),'historical root commitment differs')
        live=True
        for s in [scene]+[scene_of(e)for e in entries if e['request']['teacher']['id']not in superseded]:
            try:
                current=self.book.interval_scene(s['ledger'],s['manifest']['world'])if fam=='z'else self.book.point_scene(s['ledger'],s['manifest']['world'])
                if current!=s:live=False
            except (InvalidEvidence,ValueError,TypeError,KeyError):live=False
        current,err=hist.state(entries);act=base['acts'][-1]['value']if base['acts']else None
        proof_live=self.operators==ops
        active=bool(act and current is not None and act['through_events']==len(entries)and act['learning']==current and live and source_live and proof_live)
        r.update(raw_candidates=raw,learning=current,learning_error=err,activation=act,active=active,proof_live=proof_live,source_live=source_live,scene_live=live,typed_root_sha256=root_digest(root,fam),historical_history_sha256=history_digest(entries,fam))
        return r
    def all(self):return {k:self.policy(k)for k in self.book.roots}
