'use strict';
const $=id=>document.getElementById(id);
const marker=document.querySelector('meta[name=idea-session]').content;
let model={worlds:[],concepts:[],edges:[],lessons:[]},selectedWorld='',lessonId='',lastNode='',busy=false;
const el=(tag,cls,text)=>{const n=document.createElement(tag);if(cls)n.className=cls;if(text!==undefined)n.textContent=text;return n};
const svg=(tag,attrs={})=>{const n=document.createElementNS('http://www.w3.org/2000/svg',tag);Object.entries(attrs).forEach(([k,v])=>n.setAttribute(k,String(v)));return n};
const status=(text,error=false)=>{$('status').textContent=text;$('status').classList.toggle('error',error)};
async function api(op,args={}){
 const res=await fetch('/api',{method:'POST',headers:{'Content-Type':'application/json','X-IDEA-Token':marker},body:JSON.stringify({op,...args})});
 const data=await res.json();if(!res.ok||!data.ok)throw Error(data.error||'Request failed');return data.result;
}
async function run(fn){
 if(busy)return;busy=true;status('Working with the local graph…');
 document.querySelectorAll('button[type=submit],.feedback-buttons button').forEach(b=>b.disabled=true);
 try{await fn();status('Ready · changes are committed locally.')}catch(e){status(e.message,true)}
 finally{busy=false;document.querySelectorAll('button[type=submit],.feedback-buttons button').forEach(b=>b.disabled=b.dataset.locked==='true')}
}
function switchTab(name){
 document.querySelectorAll('.tab').forEach(b=>{const active=b.dataset.tab===name;b.classList.toggle('selected',active);b.setAttribute('aria-selected',active)});
 document.querySelectorAll('.panel').forEach(p=>p.classList.toggle('shown',p.id===name+'-panel'));
}
document.querySelectorAll('.tab').forEach(b=>b.addEventListener('click',()=>switchTab(b.dataset.tab)));
$('new-world').onclick=()=>switchTab('observe');
$('refresh').onclick=()=>run(refresh);
function options(select,items,value){
 select.replaceChildren();
 if(!items.length){select.append(el('option',null,'No observations yet'));select.disabled=true;return}
 select.disabled=false;
 for(const x of items){const option=el('option',null,x.label);option.value=x.value;select.append(option)}
 select.value=items.some(x=>x.value===value)?value:items[0].value;
}
function worldSelect(id){
 selectedWorld=id;for(const k of ['ask-world','teach-world'])$(k).value=id;
 document.querySelectorAll('#world-list button').forEach(b=>b.classList.toggle('selected',b.dataset.world===id));
 suggestions();
 if($('world-detail').open)run(loadWorld);
}
function suggestions(){
 const n=$('suggestions');n.replaceChildren();
 const picks=[];
 for(const e of model.edges.slice(0,3))picks.push('Is every '+e.child+' a '+e.parent+'?');
 if(model.lexical_corpus)picks.push('What does cabin mean?');if(!picks.length)picks.push('What does this world contain?');
 for(const q of picks){const b=el('button',null,q);b.onclick=()=>{$('question').value=q;$('question').focus()};n.append(b)}
}
function formatAtom(atom){
 const [kind,p]=Object.entries(atom)[0];
 return p.field+' '+(kind==='Eq'?'=':kind==='AtMost'?'≤':'>')+' '+(kind==='Eq'?p.value:p.bound);
}
function definitionView(def){
 const ul=el('ul','definition');if(!def.length)ul.append(el('li',null,'Unrestricted conjunction (all entities)'));
 for(const a of def)ul.append(el('li',null,formatAtom(a)));return ul;
}
async function refresh(){
 model=await api('overview');
 $('records').textContent=model.memory.records.toLocaleString();
 $('programs').textContent=['IdeaConceptProgram','IdeaQuantifierProgramPolicy','IdeaProceduralAcquisitionPolicy','IdeaReusableProcedureDefinition'].map(k=>model.memory.types[k]||0).reduce((a,b)=>a+b,0).toLocaleString();
 $('evidence').textContent=['IdeaConceptFeedback','IdeaQuantifierProgramObservation','IdeaProceduralAcquisitionObservation','IdeaGroundedOperatorEvidence'].map(k=>model.memory.types[k]||0).reduce((a,b)=>a+b,0).toLocaleString();
 $('prior').textContent=model.lexical_corpus?('Pre-taught WordNet · '+model.lexical_corpus.lexemes.toLocaleString()+' lexemes and '+model.lexical_corpus.synsets.toLocaleString()+' dictionary senses. Grounding remains evidence-based.'):model.lexical_prior?'Separate WordNet lexical prior · '+model.lexical_prior.synsets.toLocaleString()+' senses. Not asserted as grounded knowledge.':'No separate lexical prior registered.';
 if(!model.worlds.some(w=>w.id===selectedWorld))selectedWorld=model.worlds.find(w=>w.id==='a3-unavailable')?.id||model.worlds[0]?.id||'';
 const wList=$('world-list');wList.replaceChildren();
 for(const w of model.worlds){const b=el('button',w.id===selectedWorld?'selected':'');b.dataset.world=w.id;b.append(el('strong',null,w.id),el('small',null,w.entities+' entities'+(w.complete_objects?' · complete':'')));b.onclick=()=>worldSelect(w.id);wList.append(b)}
 if(!model.worlds.length)wList.append(el('div','empty','Start by observing a world.'));
 const ws=model.worlds.map(w=>({label:w.id,value:w.id}));
 options($('ask-world'),ws,selectedWorld);options($('teach-world'),ws,selectedWorld);
 const lessons=$('lesson-list');lessons.replaceChildren();
 const recent=model.lessons.slice().reverse();
 for(const l of recent.slice(0,12)){const b=el('button',l.id===lessonId?'selected':'');b.append(el('strong',null,l.label),el('small',null,l.feedback_count+' labels · '+(l.activated?'activated':'lesson')));b.onclick=()=>run(async()=>{lessonId=l.id;switchTab('teach');renderLesson(await api('concept-next',{id:l.id}));$('resume-lesson').value=l.id});lessons.append(b)}
 if(!recent.length)lessons.append(el('div','empty','No lessons yet.'));
 options($('resume-lesson'),recent.map(l=>({label:l.label+' · '+l.id,value:l.id})),lessonId);
 drawGraph();
 suggestions();
}
$('ask-world').onchange=e=>worldSelect(e.target.value);
$('teach-world').onchange=e=>worldSelect(e.target.value);
function showMessage(q,a){
 const list=$('conversation');list.append(el('div','message user',q));
 const item=el('div','message idea');item.append(el('div','answer-status','IDEA · '+(a.status||'result').replaceAll('_',' ')));
 const answer=a.senses&&a.sense_count>0?a.sense_count+' dictionary sense'+(a.sense_count===1?'':'s'):(a.answer===null||a.answer===undefined?'Unknown / not established':typeof a.answer==='boolean'?(a.answer?'Yes':'No'):String(a.answer));
 item.append(el('div','answer-title'+(a.answer==null?' unknown':''),answer));
 if(a.senses&&a.senses.length){item.append(el('p',null,'WordNet lexical candidates; context and observations must justify a meaning.'));for(const sense of a.senses.slice(0,12)){const box=el('div','sense-card');box.append(el('strong',null,sense.lemmas.map(x=>x[0].replaceAll('_',' ')).join(', ')+' · '+sense.part_of_speech),el('p',null,sense.gloss));item.append(box)}}
 if(a.conditional)item.append(el('p',null,'Conditional on the current learned model, not an unrestricted real-world assertion.'));
 if(a.definition)item.append(definitionView(a.definition));
 const d=el('details');d.append(el('summary',null,'Executable reading and evidence'));const pre=el('pre','explain-data',JSON.stringify(a,null,2));d.append(pre);item.append(d);
 if(typeof a.provenance==='string'&&!a.provenance.includes(';')){
   const b=el('button','outline provenance','Inspect provenance');b.onclick=()=>run(async()=>{const r=await api('explain',{key:a.provenance});pre.textContent=JSON.stringify(r,null,2);d.open=true});item.append(b)
 }
 list.append(item);list.scrollTop=list.scrollHeight;
}
$('ask-form').onsubmit=e=>{e.preventDefault();const q=$('question').value.trim();const world=$('ask-world').value;if(!world&&!/^(what does |what is |define )/i.test(q)){status('Observe a world first.',true);return}if(!q)return;run(async()=>{const a=await api('ask',{world,question:q});showMessage(q,a);$('question').value=''})};
$('attention-train-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'status';run(async()=>{const id=$('attention-train-id').value.trim();const r=await api(mode==='status'?'a9-attention-status':'a9-attention-train',mode==='status'?{id}:{id,spec:JSON.parse($('attention-train-spec').value)});const n=$('attention-train-result');n.replaceChildren();const card=el('div','question-card');card.append(el('h3',null,String(r.status).replaceAll('_',' ')),el('p','hint','Ranking is operational scheduling, not answer correctness or a world fact.'));const cells=r.policy?.table||[];for(const c of cells.slice(0,30))card.append(el('p',null,`${c.priority?.replaceAll('_',' ')||'neutral'} · ${c.useful||0} useful / ${c.not_useful||0} not useful / ${c.unknown||0} unknown`));const d=el('details');d.append(el('summary',null,'Exact training policy receipt'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card);if(mode==='train'&&r.status==='attention_policy_registered')$('attention-policy').value=id;})};
$('read-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'a9';run(async()=>{
 if(['windows','attention','attention-plan'].includes(mode)){
   const payload={passage:$('read-context').value,question:$('read-question').value};
   if(mode!=='windows'){
     const m=$('attention-mode').value,b=Number($('attention-budget').value),id=$('attention-policy').value.trim();
     if(!Number.isInteger(b)||b<1||b>32)throw Error('Choose a local call budget from 1 to 32.');
     if(m==='learned'&&!id)throw Error('Choose a registered attention policy ID.');
     payload.request={mode:m,call_budget:b,...(m==='learned'?{attention_policy_id:id}:{})};
   }
   const r=await api(mode==='windows'?'a9-read-evidence-windows':mode==='attention-plan'?'a9-attention-plan':'a9-read-evidence-windows-attention',payload);
   const n=$('read-result');n.replaceChildren();const card=el('div','question-card');card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
   card.append(el('p','hint',`${r.planned_window_count||0} local windows; ${r.unresolved_window_count||0} unresolved; ${r.withheld_block_count||0} withheld blocks. No cross-window identity or document-global proof.`));
   if(r.attention){
     const a=r.attention;card.append(el('h3',null,`Window order: ${String(a.applied_mode).replaceAll('_',' ')}`),el('p','hint',`Requested ${a.requested_mode} · ${r.scheduled_local_calls??r.reader_calls??0}/${a.call_budget} local calls · order ${(r.evaluation_order||[]).map(x=>x+1).join(', ')||'none'}.`));
     if(a.fallback_reason)card.append(el('p','warning','Explicit fallback: '+a.fallback_reason.replaceAll('_',' ')));
     for(const w of (r.windows||[]).slice(0,40)){const row=el('div','sense-card');row.append(el('strong',null,`Window ${Number(w.window_index)+1}`),el('p','hint',`${mode==='attention-plan'?'Planned only':w.attempted?'Attempt '+w.attempt_sequence:'Unresolved / skipped'} · ${String(w.attention_priority||'neutral').replaceAll('_',' ')} · source bytes ${w.original_range?.start_byte??'?'}–${w.original_range?.end_byte??'?'}`));card.append(row);}
   }
   for(const a of r.local_evidence_candidates||[]){for(const sp of a.answer_spans||[])card.append(el('h3',null,sp.text||sp.surface),el('p','hint',`Original source bytes ${sp.start_byte}–${sp.end_byte} · local window candidate`));for(const w of (a.witnesses||[]).slice(0,8))if(w.whole)card.append(el('p',null,'Window witness: '+(w.whole.text||w.whole.surface)));}
   if(!r.local_evidence_candidates?.length)card.append(el('h3',null,mode==='attention-plan'?'Plan only: no reader calls or proof':'No supported local candidate established'));
   card.append(el('p','hint','A local checked passage witness does not establish a world fact, cross-window identity, or a complete answer.'));
   const d=el('details');d.append(el('summary',null,'Window boundaries, source evidence and original local receipts'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card);return;
 }
 if(mode!=='candidate'){
   const r=await api('a9-read-evidence',{passage:$('read-context').value,question:$('read-question').value});
   const n=$('read-result');n.replaceChildren();const card=el('div','question-card');
   card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
   for(const a of r.verified_answers||[]){
     for(const span of a.answer_spans||[])card.append(el('h3',null,span.text),el('p','hint',`Exact answer bytes ${span.start_byte}–${span.end_byte}`));
     for(const w of (a.witnesses||[]).slice(0,8))if(w.whole)card.append(el('p',null,'Passage witness: '+w.whole.text));
   }
   for(const h of r.conditional_alternatives||[]){
     const g=(h.original_reference_grounds||[]).map(x=>x.text).join(' / ');
     card.append(el('h4',null,'Unconfirmed identity: '+g),el('p','hint','Conditional hypothesis only; not a verified answer.'));
     for(const x of h.executions||[])for(const a of x.original_coordinate_answers||[])for(const s of a.answer_spans||[])card.append(el('p',null,'If confirmed: '+s.text));
   }
   if(!r.verified_answers?.length&&!r.conditional_alternatives?.length)card.append(el('h3',null,'No supported answer established'));
   card.append(el('p','hint',`${r.admitted_fragments?.length||0} admitted fragments; ${r.rejected_blocks?.length||0} rejected blocks. A verified passage witness does not establish a world fact or prove answer completeness.`));
   const d=el('details');d.append(el('summary',null,'Exact typed question, source offsets and proof receipts'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card);return;
 }
 const r=await api('read',{context:$('read-context').value,question:$('read-question').value});
 const n=$('read-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',r.status.replaceAll('_',' ')),el('h3',null,r.answer??'No evidence proposed'));
 if(r.evidence)card.append(el('p',null,'Passage evidence: '+r.evidence));
 card.append(el('p','hint','A proposed phrase from the supplied passage, not a verified fact.'));
 const d=el('details');d.append(el('summary',null,'Executable procedure and byte offsets'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
let lastEnglishLogic=null,lastTypedLogic=null;
const logicTitles={
 proposed_only:'Candidate literal interpretation only',
 conditional_entailed:'The conclusion follows under the literal assumptions.',
 conditional_refuted:'The negation follows under the literal assumptions.',
 conditional_underdetermined:'Two checked models disagree; the premises do not settle it.',
 conditional_inconsistent_premises:'Premises are inconsistent; no conclusion asserted.',
 entailed:'The conclusion follows from the typed premises.',
 refuted:'The typed premises refute the conclusion.',
 underdetermined:'Two checked models disagree; the premises do not settle it.',
 inconsistent_premises:'The typed premises are inconsistent.',
 unknown_resource_limit:'Resource limit; no necessary proof established.',
 unsupported_fragment:'Unsupported logical fragment.',
 abstain:'No complete supported reading established.'
};
function showLogicResult(id,result){
 const n=$(id);n.replaceChildren();const card=el('div','question-card');
 const state=result.status||result.formal_status||'unknown';const formal=result.formal_result||(!result.compilation?result:null);
 card.append(el('div','learn-label',String(state).replaceAll('_',' ')),el('h3',null,logicTitles[state]||'No verified conclusion established.'));
 if(result.compilation){
  const c=result.compilation;
  card.append(el('p','hint','Language status: '+String(c.language_status||c.status||'unknown').replaceAll('_',' ')));
  if(c.typed_request){const a=el('details');a.append(el('summary',null,'Controlled typed candidate'),el('pre','explain-data',JSON.stringify(c.typed_request,null,2)));card.append(a);}
 }
 if(formal?.branches){
  const box=el('div','facts');for(const b of formal.branches){const x=el('div');x.append(el('strong',null,String(b.branch||b.name||'branch')),el('span',null,String(b.status||'unknown').replaceAll('_',' ')));box.append(x)}card.append(box);
  if(formal.proof_verification)card.append(el('p','hint','The separate formal checker validated emitted certificates and computed status. Raw meaning and external facts are not certified.'));
 }
 const d=el('details');d.append(el('summary',null,'Full source provenance, formulas, certificates and receipts'),el('pre','explain-data',JSON.stringify(result,null,2)));card.append(d);
 card.append(el('p','hint','No world fact asserted. The graph and original source text remain unchanged by this read-only check.'));n.append(card)
}
function enableReplay(id,obj){
 const b=$(id);b.dataset.locked=String(!obj);if(!busy)b.disabled=!obj;
}
$('logic-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'propose_only';run(async()=>{
 const request={premises:$('logic-premises').value.split(/\r?\n/).map(x=>x.trim()).filter(Boolean),conclusion:$('logic-conclusion').value,mode};
 const r=await api('a9e-logic-infer',{request});lastEnglishLogic={request,receipt:r};showLogicResult('logic-result',r);enableReplay('logic-replay',lastEnglishLogic)
})};
$('logic-replay').onclick=()=>run(async()=>{
 if(!lastEnglishLogic)return;const r=await api('a9e-logic-verify-english',lastEnglishLogic);
 const x=el('div','question-card');x.append(el('h3',null,'Exact candidate replay verified'),el('p','hint','The admitted interpretation was reconstructed; a present proof was independently replayed. This does not certify external truth.'),el('pre','explain-data',JSON.stringify(r,null,2)));$('logic-result').append(x)
});
$('logic-typed-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const request=JSON.parse($('logic-typed-json').value);const r=await api('a9e-logic-check-typed',{request});lastTypedLogic={request,receipt:r};showLogicResult('logic-typed-result',r);enableReplay('logic-typed-replay',lastTypedLogic)
})};
$('logic-typed-replay').onclick=()=>run(async()=>{
 if(!lastTypedLogic)return;const r=await api('a9e-logic-verify',lastTypedLogic);
 const x=el('div','question-card');x.append(el('h3',null,'Formal receipt independently verified'),el('pre','explain-data',JSON.stringify(r,null,2)));$('logic-typed-result').append(x)
});
let quantifierExperiment=null,lastQuantifierReceipt=null;
function quantifierId(){const id=$('quantifier-id').value.trim();if(!id)throw Error('Enter an inquiry ID first.');return id}
function quantifierSpec(){if(!$('quantifier-closed').checked)throw Error('Confirm the closed operational candidate domain.');return {schema:'idea-a9h-quantifier-spec-v1',operator_symbol:$('quantifier-symbol').value.trim(),closed_hypothesis_domain_attested:true,operational_domain:'finite_complete_set_world_v1'}}
function quantifierButtons(enabled){for(const id of ['quantifier-true','quantifier-false','quantifier-unknown']){const b=$(id);b.dataset.locked=String(!enabled);b.disabled=busy||!enabled}}
function quantifierResult(result){
 const n=$('quantifier-result');n.replaceChildren();const card=el('div','question-card');const r=typeof result.status==='object'?result.status:result;
 card.append(el('div','learn-label',String(r.status||'inquiry').replaceAll('_',' ')));
 if(Number.isInteger(r.survivor_count))card.append(el('h3',null,r.survivor_count+' remaining programs'));
 const survivors=r.surviving_programs||[];if(survivors.length)card.append(el('p',null,survivors.map(x=>typeof x==='string'?x:JSON.stringify(x)).join(' · ')));
 if(r.active_policy)card.append(el('p','hint','Active version '+r.active_policy.version+'; exact operational evidence, not language truth.'));
 const selection=r.selection;
 if(selection?.experiment){quantifierExperiment={id:quantifierId(),experiment:selection.experiment};card.append(el('h3',null,'Distinguishing world'),el('pre','explain-data',JSON.stringify(selection.experiment.world,null,2)),el('p','hint','Minimum eliminated alternatives after a resolved true/false label: '+String(selection.guaranteed_elimination??'not stated')));quantifierButtons(true)}
 else{quantifierExperiment=null;quantifierButtons(false)}
 const d=el('details');d.append(el('summary',null,'Exact acquisition and evidence receipts'),el('pre','explain-data',JSON.stringify(result,null,2)));card.append(d);n.append(card)
}
$('quantifier-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'start';run(async()=>{
 const id=quantifierId(),spec=quantifierSpec();
 const r=await api(mode==='simulate'?'quantifier-simulate':'quantifier-start',{id,spec,profile:$('quantifier-profile').value});
 quantifierResult(r);await refresh()
})};
$('quantifier-status').onclick=()=>run(async()=>quantifierResult(await api('quantifier-status',{id:quantifierId()})));
$('quantifier-next').onclick=()=>run(async()=>quantifierResult(await api('quantifier-next',{id:quantifierId()})));
$('quantifier-activate').onclick=()=>run(async()=>{quantifierResult(await api('quantifier-activate',{id:quantifierId()}));await refresh()});
async function quantifierFeedback(truth){if(!quantifierExperiment||quantifierExperiment.id!==quantifierId())throw Error('Load the current distinguishing world first.');const measurement_id=$('quantifier-measurement').value.trim();if(!measurement_id)throw Error('Enter a unique caller-attested measurement ID.');const r=await api('quantifier-feedback',{id:quantifierExperiment.id,feedback:{experiment_id:quantifierExperiment.experiment.id,truth,source:{kind:'caller_attested',measurement_id,complete_world_attested:true}}});quantifierResult(r);$('quantifier-measurement').value='';await refresh()}
$('quantifier-true').onclick=()=>run(()=>quantifierFeedback(true));$('quantifier-false').onclick=()=>run(()=>quantifierFeedback(false));$('quantifier-unknown').onclick=()=>run(()=>quantifierFeedback(null));
$('quantifier-apply-form').onsubmit=e=>{e.preventDefault();run(async()=>{const id=quantifierId(),world=JSON.parse($('quantifier-world').value),r=await api('quantifier-apply',{id,world});lastQuantifierReceipt={id,world,receipt:r};semanticResult('quantifier-apply-result',r);enableReplay('quantifier-verify',lastQuantifierReceipt)})};
$('quantifier-verify').onclick=()=>run(async()=>{if(!lastQuantifierReceipt)return;const r=await api('quantifier-verify',lastQuantifierReceipt);const card=el('div','question-card');card.append(el('h3',null,'Current operational receipt verified'),el('pre','explain-data',JSON.stringify(r,null,2)));$('quantifier-apply-result').append(card)});
$('quantifier-challenge-form').onsubmit=e=>{e.preventDefault();run(async()=>{const r=await api('quantifier-challenge',{id:quantifierId(),feedback:JSON.parse($('quantifier-challenge-json').value)});quantifierResult(r);await refresh()})};
function semanticResult(id,result){
 const n=$(id);n.replaceChildren();const card=el('div','question-card');
 const state=result.status||result.formal_candidate_entailment||(Number.isInteger(result.accepted)?'document recorded':'candidate');
 card.append(el('div','learn-label',String(state).replaceAll('_',' ')));
 if(result.answer!==null&&result.answer!==undefined)card.append(el('h3',null,typeof result.answer==='object'?JSON.stringify(result.answer):String(result.answer)));
 if(result.proposed_answer!==null&&result.proposed_answer!==undefined)card.append(el('h3',null,'Possible answer: '+String(result.proposed_answer)));
 if(result.witness?.entity_id!==undefined)card.append(el('h3',null,result.witness.role+' · entity '+result.witness.entity_id));
 if(Number.isInteger(result.accepted))card.append(el('p',null,result.accepted+' sentence claims projected; '+result.abstained+' withheld.'));
 const groups=[['Candidate graph',result.meaning_graph||result.atoms],['Premise graph',result.premise_parse?.meaning_graph],['Hypothesis graph',result.hypothesis_parse?.meaning_graph],['Query graph',result.query_parse?.meaning_graph]];
 for(const [label,atoms] of groups){if(!Array.isArray(atoms)||!atoms.length)continue;card.append(el('h4',null,label));const list=el('div','facts');for(const a of atoms){
 const x=el('div');x.append(el('strong',null,String(a.p||a.predicate||'atom')+' '+String(a.suffix||a.role||'')),el('span',null,JSON.stringify(a.args||a)));list.append(x)
 }card.append(list)}
 card.append(el('p','hint','This is a candidate reading or text-derived claim, not a verified world fact.'));
 const d=el('details');d.open=true;d.append(el('summary',null,'Typed representation and evidence'),el('pre','explain-data',JSON.stringify(result,null,2)));card.append(d);n.append(card)
}


function mathExpression(x,depth=0){
 if(depth>32||x==null)return '?';
 if(typeof x==='string')return ({universe:'U',restrictor:'R',scope:'S'})[x]||x;
 const sub=y=>mathExpression(y,depth+1);
 if(x.op==='variable')return sub(x.var);
 if(x.op==='constant')return String(x.value);
 if(x.op==='cardinality')return '|'+sub(x.set)+'|';
 if(x.op==='literal')return sub(x.literal);
 if(x.op==='atom')return sub(x.atom);
 if(x.op==='not')return '¬('+sub(x.arg??x.atom)+')';
 if(x.op==='ref')return '@'+String(x.id||'?').slice(0,12)+'…';
 const op={intersection:'∩',union:'∪',difference:'∖',equal:'=',greater_than:'>',and:'∧',or:'∨'}[x.op];
 if(op)return '('+sub(x.left)+' '+op+' '+sub(x.right)+')';
 return '?';
}
function mathCard(ast){return el('code','math-expression',mathExpression(ast))}
let proceduralExperiment=null,lastProceduralReceipt=null;
function proceduralId(){const id=$('procedural-id').value.trim();if(!id)throw Error('Enter a persistent inquiry ID first.');return id}
function proceduralSpec(){
 if(!$('procedural-closed').checked)throw Error('Confirm the declared complete finite grammar.');
 return {schema:'idea-a9j-procedural-spec-v1',operator_symbol:$('procedural-symbol').value.trim(),closed_grammar_domain_attested:true,operational_domain:'finite_complete_set_world_1_to_4_v1',grammar_version:'a9j-complete-two-literal-set-grammar-v1'};
}
function proceduralButtons(enabled){for(const id of ['procedural-true','procedural-false','procedural-unknown']){const b=$(id);b.dataset.locked=String(!enabled);b.disabled=busy||!enabled}}
function proceduralResult(result){
 const n=$('procedural-result');n.replaceChildren();const r=typeof result.status==='object'?result.status:result,card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status||'finite search space').replaceAll('_',' ')));
 if(r.survivor_count!==undefined)card.append(el('p',null,`${Number(r.survivor_count).toLocaleString()} finite behavior alternatives · ${r.event_count??'—'} observations.`));
 if(r.complete_initial_finite_behaviors!==undefined)card.append(el('p','hint',`Complete initial finite behavior catalog: ${Number(r.complete_initial_finite_behaviors).toLocaleString()}.`));
 const p=r.active_policy?.candidate||r.unique_candidate;
 if(p){card.append(el('h3',null,'Executable procedure'),mathCard(p.representative_ast??p),el('p','hint','Bounded finite equivalence only; this is not a theorem about unbounded inputs or human language. Exact AST is in the receipt below.'))}
 const sel=r.selection;
 if(sel?.experiment){
  proceduralExperiment={id:proceduralId(),experiment:sel.experiment};proceduralButtons(true);
  card.append(el('h3',null,'Distinguishing world'),el('pre','explain-data',JSON.stringify(sel.experiment.world,null,2)),
   el('p','hint',`Minimum eliminated alternatives after a resolved label: ${sel.guaranteed_elimination??'not stated'}.`));
  if(sel.true_witness_behavior_id)$('procedural-left').value=sel.true_witness_behavior_id;
  if(sel.false_witness_behavior_id)$('procedural-right').value=sel.false_witness_behavior_id
 }else{proceduralExperiment=null;proceduralButtons(false)}
 const d=el('details');d.append(el('summary',null,'Exact acquisition and finite proof receipts'),el('pre','explain-data',JSON.stringify(result,null,2)));card.append(d);n.append(card)
}
$('procedural-catalog').onclick=()=>run(async()=>proceduralResult(await api('procedural-catalog')));
$('procedural-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'start';run(async()=>{
 const id=proceduralId(),spec=proceduralSpec(),r=await api(mode==='simulate'?'procedural-simulate':'procedural-start',{id,spec,profile:$('procedural-profile').value});
 proceduralResult(r);await refresh()
})};
$('procedural-status').onclick=()=>run(async()=>proceduralResult(await api('procedural-status',{id:proceduralId()})));
$('procedural-next').onclick=()=>run(async()=>proceduralResult(await api('procedural-next',{id:proceduralId()})));
$('procedural-activate').onclick=()=>run(async()=>{proceduralResult(await api('procedural-activate',{id:proceduralId()}));await refresh()});
async function proceduralFeedback(truth){
 if(!proceduralExperiment||proceduralExperiment.id!==proceduralId())throw Error('Load the current distinguishing world first.');
 const measurement_id=$('procedural-measurement').value.trim();if(!measurement_id)throw Error('Enter a unique caller-attested measurement ID.');
 proceduralResult(await api('procedural-observe',{id:proceduralExperiment.id,feedback:{experiment_id:proceduralExperiment.experiment.id,truth,source:{kind:'caller_attested',measurement_id,complete_world_attested:true}}}));
 $('procedural-measurement').value='';await refresh()
}
$('procedural-true').onclick=()=>run(()=>proceduralFeedback(true));$('procedural-false').onclick=()=>run(()=>proceduralFeedback(false));$('procedural-unknown').onclick=()=>run(()=>proceduralFeedback(null));
$('procedural-apply-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=proceduralId(),world=JSON.parse($('procedural-world').value),r=await api('procedural-apply',{id,world});
 lastProceduralReceipt={id,world,receipt:r};semanticResult('procedural-apply-result',r);enableReplay('procedural-verify',lastProceduralReceipt)
})};
$('procedural-verify').onclick=()=>run(async()=>{
 if(!lastProceduralReceipt)throw Error('Apply a current program first.');
 const r=await api('procedural-verify',lastProceduralReceipt),card=el('div','question-card');
 card.append(el('strong',null,'Current finite operational receipt verified'),el('pre','explain-data',JSON.stringify(r,null,2)));$('procedural-apply-result').append(card)
});
$('procedural-counterexample-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('procedural-counterexample',{left:$('procedural-left').value.trim(),right:$('procedural-right').value.trim()});semanticResult('procedural-counterexample-result',r)
})};
$('procedural-challenge-form').onsubmit=e=>{e.preventDefault();run(async()=>{proceduralResult(await api('procedural-challenge',{id:proceduralId(),feedback:JSON.parse($('procedural-challenge-json').value)}));await refresh()})};


let libraryDiscovery=null,libraryLastStatus=null,libraryLastReceipt=null;
function libraryId(){const id=$('library-id').value.trim();if(!id)throw Error('Enter or promote a reusable procedure ID first.');return id}
function libraryInquiryIds(){
 const ids=$('library-inquiries').value.split(',').map(s=>s.trim()).filter(Boolean);
 if(ids.length<2||new Set(ids).size!==ids.length)throw Error('Enter at least two distinct acquired inquiry IDs.');
 return ids
}
function astType(ast,signature){
 const sig=JSON.stringify(signature??'').toLowerCase();
 if(ast&&['variable','intersection','union','difference'].includes(ast.op))return 'set';
 if(ast&&['cardinality','constant'].includes(ast.op))return 'nat';
 if(ast&&['equal','greater_than','and','or','not','literal','atom'].includes(ast.op))return 'bool';
 const result=signature?.result_type??signature?.return_type??signature?.output_type??signature?.result??signature;
 if(typeof result==='string'){const t=result.toLowerCase();if(t==='set'||t==='nat'||t==='bool')return t}
 if(sig.includes('"result":"set"')||sig.includes('"output":"set"'))return 'set';
 if(sig.includes('"result":"nat"')||sig.includes('"output":"nat"'))return 'nat';
 if(sig.includes('"result":"bool"')||sig.includes('"output":"bool"'))return 'bool';
 return null
}
function libraryStatus(r){
 libraryLastStatus=r;libraryLastReceipt=null;enableReplay('library-verify',null);
 if(r.procedure_id)$('library-id').value=r.procedure_id;
 const n=$('library-status-result');n.replaceChildren();const c=el('div','question-card');
 c.append(el('div','learn-label',String(r.status??'procedure status').replaceAll('_',' ')));
 const expr=r.compact_ast??r.typed_expression;
 if(expr)c.append(el('h3',null,'Reusable definition'),mathCard(expr));
 if(r.expanded_ast)c.append(el('p','hint','Expanded expression'),mathCard(r.expanded_ast));
 if(r.compact_nodes!==undefined&&r.expanded_nodes!==undefined)c.append(el('p',null,String(r.compact_nodes)+' compact nodes · '+String(r.expanded_nodes)+' expanded nodes. This is structural compression, not a measured search benefit.'));
 c.append(el('p','hint',r.current_valid===true?'Current typed definition and transitive dependencies verified for complete finite worlds of size 1–4.':'This definition is not currently valid for execution. Inspect source and dependency reasons.'));
 if(r.direct_dependencies||r.transitive_dependencies)c.append(el('p','hint',`${r.direct_dependencies?.length??0} direct · ${r.transitive_dependencies?.length??0} transitive dependencies.`));
 if(r.stale_reasons?.length)for(const reason of r.stale_reasons.slice(0,8))c.append(el('p',null,typeof reason==='string'?reason:JSON.stringify(reason)));
 const d=el('details');d.append(el('summary',null,'Exact typed signature, expansion, proof and source versions'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)
}
function libraryDiscoverResult(r,ids){
 libraryDiscovery={ids,candidates:r.candidates??[]};const n=$('library-discover-result');n.replaceChildren();
 const card=el('div','question-card');card.append(el('div','learn-label',String(r.status??'discovery').replaceAll('_',' ')),
 el('p','hint',`${libraryDiscovery.candidates.length} repeated proper subexpression candidates from distinct current programs. Select one to persist.`));
 for(const c of libraryDiscovery.candidates){
  const box=el('div','sense-card');box.append(mathCard(c.typed_expression??c.exact_source_subtree),el('p','hint',`${c.distinct_inquiries??'—'} distinct inquiries · ${c.distinct_behaviors??'—'} distinct behaviors · ${c.occurrence_count??'—'} occurrences.`));
  const b=el('button','outline','Promote this verified subexpression');b.type='button';
  b.onclick=()=>run(async()=>{
   if(!libraryDiscovery||JSON.stringify(libraryInquiryIds())!==JSON.stringify(ids))throw Error('The inquiry list changed. Discover again.');
   const v=await api('procedure-promote',{request:{inquiry_ids:ids,candidate_id:c.candidate_id}});
   libraryStatus(v);await refresh()
  });box.append(b);
  const d=el('details');d.append(el('summary',null,'Exact source paths and typed candidate'),el('pre','explain-data',JSON.stringify(c,null,2)));box.append(d);card.append(box)
 }
 if(!libraryDiscovery.candidates.length)card.append(el('p','hint','No proper repeated verified subexpression is currently eligible.'));
 const d=el('details');d.append(el('summary',null,'Discovery domain and provenance'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
}

$('library-inquiries-refresh').onclick=()=>run(async()=>{
 const r=await api('procedure-inquiries'),n=$('library-inquiry-inventory');n.replaceChildren();
 const card=el('div','question-card');card.append(el('h3',null,'Current procedural inquiries'),el('p','hint',String(r.total_inquiries??0)+' inquiries · '+(r.truncated?'bounded list shown; enter another ID if needed':'complete visible list')+'. Source policies are independently replayed.'));
 for(const item of r.inquiries||[]){
  const box=el('div','sense-card');box.append(el('strong',null,item.inquiry_id),el('p','hint',item.current_active?'Current active finite behavior':'Not currently active'));
  if(item.current_active){
   const b=el('button','outline','Select inquiry');b.type='button';b.onclick=()=>{
    const ids=$('library-inquiries').value.split(',').map(s=>s.trim()).filter(Boolean);
    if(!ids.includes(item.inquiry_id))ids.push(item.inquiry_id);$('library-inquiries').value=ids.join(', ');
    libraryDiscovery=null;$('library-discover-result').replaceChildren(el('div','empty','Inquiry list selected. Discover repeated subexpressions.'));
    b.textContent='Selected'
   };box.append(b);
  }card.append(box)
 }n.append(card)
});
$('library-list-refresh').onclick=()=>run(async()=>{
 const r=await api('procedure-list'),n=$('library-list-result');n.replaceChildren();
 const card=el('div','question-card');card.append(el('h3',null,'Remembered reusable definitions'),el('p','hint',String(r.total_procedures??0)+' stored definitions · '+(r.truncated?'bounded list shown':'complete visible list')+'.'));
 for(const item of r.procedures||[]){
  const box=el('div','sense-card');box.append(el('strong',null,String(item.kind||'definition')+' · '+(item.current_valid?'current':'stale')),mathCard(item.compact_ast));
  const b=el('button','outline','Inspect definition');b.type='button';b.onclick=()=>run(async()=>libraryStatus(await api('procedure-status',{id:item.procedure_id})));box.append(b);card.append(box)
 }if(!(r.procedures||[]).length)card.append(el('p','hint','No reusable definitions promoted yet.'));n.append(card)
});
$('library-discover-form').onsubmit=e=>{e.preventDefault();run(async()=>{const ids=libraryInquiryIds();libraryDiscoverResult(await api('procedure-discover',{inquiry_ids:ids}),ids)})};
$('library-inquiries').oninput=()=>{libraryDiscovery=null;$('library-discover-result').replaceChildren(el('div','empty','Inquiry list changed. Discover candidates again.'))};
$('library-id').oninput=()=>{libraryLastStatus=null;libraryLastReceipt=null;enableReplay('library-verify',null);$('library-status-result').replaceChildren(el('div','empty','Load the current status for this definition.'))};
$('library-status').onclick=()=>run(async()=>libraryStatus(await api('procedure-status',{id:libraryId()})));
$('library-template').onclick=()=>run(async()=>{
 const id=libraryId();let r=libraryLastStatus;
 if(!r||r.procedure_id!==id){r=await api('procedure-status',{id});libraryStatus(r)}
 if(r.current_valid!==true)throw Error('The definition is not currently valid for reuse.');
 const ref={op:'ref',id},t=astType(r.expanded_ast??r.compact_ast,r.signature);
 const expr=t==='set'?{op:'cardinality',set:ref}:t==='nat'?{op:'greater_than',left:ref,right:{op:'constant',value:0}}:t==='bool'?{op:'not',arg:ref}:ref;
 $('library-expression').value=JSON.stringify(expr,null,2);$('library-expression').focus();
});
$('library-compose-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const expression=JSON.parse($('library-expression').value);
 const r=await api('procedure-compose',{request:{expression}});libraryStatus(r);await refresh()
})};
function libraryResult(r){
 const n=$('library-apply-result');n.replaceChildren();const c=el('div','question-card');c.append(el('div','learn-label',String(r.status??'procedure result').replaceAll('_',' ')));
 const v=r.result??r.typed_result;
 if(v?.type==='set')c.append(el('h3',null,'{'+(v.members||[]).join(', ')+'}'));
 else if(v?.type==='nat')c.append(el('h3',null,String(v.value)));
 else if(v?.type==='bool')c.append(el('h3',null,v.value?'True':'False'));
 else if(typeof r.answer==='boolean')c.append(el('h3',null,r.answer?'True':'False'));
 else c.append(el('h3',null,'No current typed result established'));
 c.append(el('p','hint','Conditional on the exact current definition, complete finite membership and transitive domain proof. Not unrestricted equivalence or human-language truth.'));
 const d=el('details');d.append(el('summary',null,'Exact typed execution and substitution receipt'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)
}
$('library-apply-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=libraryId(),world=JSON.parse($('library-world').value),r=await api('procedure-apply',{id,world});
 libraryLastReceipt={id,world,receipt:r};libraryResult(r);enableReplay('library-verify',libraryLastReceipt)
})};
$('library-verify').onclick=()=>run(async()=>{
 if(!libraryLastReceipt)throw Error('Apply an exact reusable definition first.');
 const r=await api('procedure-verify',libraryLastReceipt),c=el('div','question-card');c.append(el('strong',null,'Current typed substitution receipt replayed'),el('pre','explain-data',JSON.stringify(r,null,2)));$('library-apply-result').append(c)
});

let groundedSelection=null,groundedLastReceipt=null,groundedExperiment=null,groundedLastApply=null;
function groundedClearSelection(){
 groundedSelection=null;groundedExperiment=null;groundedLastReceipt=null;groundedLastApply=null;
 $('grounded-operator-selection').replaceChildren(el('p','hint','No reading selected.'));
 $('grounded-learning-result').replaceChildren(el('div','empty','Select a construction and load its current inquiry.'));
 $('grounded-evidence-result').replaceChildren(el('div','empty','Prepare evidence for the selected reading.'));
 $('grounded-status-result').replaceChildren(el('div','empty','Load the stored judgments for the new selection.'));
 $('grounded-apply-result').replaceChildren(el('div','empty','Apply only an eligible current binding.'));
 $('grounded-construction-id').value='';
 enableReplay('grounded-replay',null);enableReplay('grounded-apply-verify',null);
}
$('grounded-operator-sentence').oninput=()=>{groundedClearSelection();$('grounded-operator-result').replaceChildren(el('div','empty','The sentence changed. Find candidates again.'))};
function groundedSelect(c,sentence){
 if(groundedSelection?.candidate?.candidate_id!==c.candidate_id)groundedClearSelection();
 groundedSelection={candidate:c,sentence};
 $('grounded-construction-id').value=c.construction_id||'';
 const m=c.projection?.span_map||{},roles=c.projection?.role_spans||{},n=$('grounded-operator-selection');n.replaceChildren();
 n.append(el('strong',null,'Selected exact reading'),el('p',null,
  `Operator: ${m.operator?.surface||roles.operator?.surface||'?'} · restrictor: ${m.restrictor_phrase?.surface||roles.restrictor_head?.surface||'?'} · predicate: ${m.predicate_phrase?.surface||roles.predicate?.surface||'?'}`),
  el('p','hint','The syntactic reading is a candidate, not an acquired meaning. The finite world and judgment must be explicitly attested.'));
}
$('grounded-operator-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const sentence=$('grounded-operator-sentence').value;groundedClearSelection();
 const r=await api('grounded-operator-propose',{sentence});
 const n=$('grounded-operator-result');n.replaceChildren();
 const card=el('div','question-card');card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')),
  el('p','hint',r.candidate_count?`${r.candidate_count} exact source-backed alternatives. Choose one; no semantic program selected.`:'No supported construction. Unknown is not falsehood.'));
 for(const c of r.candidates||[]){
  const m=c.projection?.span_map||{},box=el('div','sense-card');
  box.append(el('strong',null,`${m.operator?.surface||'?'} · ${m.restrictor_phrase?.surface||'?'} → ${m.predicate_phrase?.surface||'?'}`));
  const b=el('button','outline','Choose this exact reading');b.type='button';b.onclick=()=>groundedSelect(c,sentence);box.append(b);
  const d=el('details');d.append(el('summary',null,'Exact lexical and syntax evidence'),el('pre','explain-data',JSON.stringify(c,null,2)));box.append(d);card.append(box);
 }
 if(!(r.candidates||[]).length)card.append(el('pre','explain-data',JSON.stringify(r.source_diagnostic||r,null,2)));
 n.append(card)
})};
let sceneReading=null;
function sceneClear(){sceneReading=null;enableReplay('structured-scene-project',null);$('structured-scene-result').replaceChildren(el('div','empty','The input changed. Find an exact scene reading again.'));}
$('structured-scene-json').oninput=sceneClear;
$('grounded-operator-sentence').addEventListener('input',sceneClear);
$('structured-scene-propose').onclick=()=>run(async()=>{const sentence=$('grounded-operator-sentence').value;sceneClear();groundedClearSelection();const r=await api('structured-scene-propose',{sentence,source:'nlvr_v1'});const n=$('structured-scene-result');n.replaceChildren();const c=el('div','question-card');c.append(el('h3',null,String(r.status).replaceAll('_',' ')),el('p','hint',`${(r.candidates||[]).length} raw source-backed candidates. Only a single unique reading is eligible for projection.`));const d=el('details');d.append(el('summary',null,'Exact raw syntax and supplied local predicate contract'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c);if(r.candidates?.length===1){sceneReading={sentence,candidate:r.candidates[0]};enableReplay('structured-scene-project',sceneReading);}});
$('structured-scene-project').onclick=()=>run(async()=>{if(!sceneReading||sceneReading.sentence!==$('grounded-operator-sentence').value)throw Error('Find the current scene reading first.');const structured_rep=JSON.parse($('structured-scene-json').value);const request={sentence:sceneReading.sentence,source:'nlvr_v1',candidate_id:sceneReading.candidate.candidate_id,structured_rep};const r=await api('structured-scene-project',{request});const n=$('structured-scene-result');n.replaceChildren();const c=el('div','question-card');c.append(el('h3',null,String(r.status).replaceAll('_',' ')),el('p','hint','Projection is conditional on the supplied scene and independently attested local reading. It is not a human judgment.'));if(r.world){c.append(el('p',null,`Universe: ${r.world.universe.join(', ')} · Restrictor: ${r.world.restrictor.join(', ')} · Scope: ${r.world.scope.join(', ')}`));const b=el('button','outline','Use this reading and projected membership');b.type='button';b.onclick=()=>{groundedSelect(sceneReading.candidate,sceneReading.sentence);$('grounded-universe').value=r.world.universe.join(', ');$('grounded-restrictor').value=r.world.restrictor.join(', ');$('grounded-scope').value=r.world.scope.join(', ');$('grounded-attestation').checked=false;$('grounded-judgment').value='';};c.append(b)}const d=el('details');d.append(el('summary',null,'Exact scene projection receipt'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)});
const groundedIds=id=>$(id).value.split(',').map(s=>s.trim()).filter(Boolean);
function groundedRequest(){
 if(!groundedSelection||groundedSelection.sentence!==$('grounded-operator-sentence').value)throw Error('Choose an exact candidate for the current sentence first.');
 if(!$('grounded-attestation').checked)throw Error('Attest the exact interpretation and complete argument memberships.');
 const j=$('grounded-judgment').value;
 if(!['true','false','null'].includes(j))throw Error('Choose a judgment, including unknown if appropriate.');
 const source_kind=$('grounded-source-kind').value,source_id=$('grounded-source-id').value.trim(),measurement_id=$('grounded-measurement-id').value.trim();
 if(!source_kind||!source_id||!measurement_id)throw Error('Declare the source type, source ID and a unique measurement ID.');
 const sup=$('grounded-supersedes').value.trim();
 return {sentence:groundedSelection.sentence,candidate_id:groundedSelection.candidate.candidate_id,
  world:{universe:groundedIds('grounded-universe'),restrictor:groundedIds('grounded-restrictor'),scope:groundedIds('grounded-scope'),complete_membership:true},
  judgment:JSON.parse(j),attestation:{source_id,measurement_id,source_kind,interpretation_attested:true,exact_raw_construction_attested:true,restrictor_scope_membership_attested:true,complete_world_attested:true},
  persist_attested_evidence:$('grounded-persist').checked,...(sup?{supersedes_measurement_id:sup}:{})};
}
function groundedEvidenceResult(r){
 const n=$('grounded-evidence-result');n.replaceChildren();const c=el('div','question-card');
 c.append(el('div','learn-label',String(r.status).replaceAll('_',' ')),el('p','hint','The exact projection and caller attestation are checkable; the judgment truth and human meaning are not independently verified. Raw sentence not stored.'));
 const d=el('details');d.append(el('summary',null,'Evidence receipt and provenance'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)
}
$('grounded-operator-evidence-form').onsubmit=e=>{e.preventDefault();const mode=e.submitter?.value||'prepare';run(async()=>{
 const request=groundedRequest();
 if(mode!=='prepare'&&!request.persist_attested_evidence)throw Error('Confirm local evidence persistence first.');
 if(mode==='observe'||mode==='challenge'){
  const id=groundedSelection.candidate.construction_id;
  if(mode==='observe'&&(!groundedExperiment||groundedExperiment.id!==id))throw Error('Load the current exact distinguishing world first.');
  const args={id,request,...(mode==='observe'?{experiment_id:groundedExperiment.experiment.id}:{})};
  const r=await api(mode==='observe'?'grounded-procedural-observe':'grounded-procedural-challenge',args);
  groundedExperiment=null;groundedLearningResult(r);await refresh();await groundedLoadStatus();return
 }
 const r=await api(mode==='record'?'grounded-operator-record':'grounded-operator-prepare',{request});
 groundedLastReceipt={request,receipt:r};enableReplay('grounded-replay',groundedLastReceipt);groundedEvidenceResult(r);
 if(mode==='record'){await refresh();await groundedLoadStatus()}
})};
$('grounded-replay').onclick=()=>run(async()=>{
 if(!groundedLastReceipt)throw Error('Prepare an evidence receipt first.');
 const r=await api('grounded-operator-verify',groundedLastReceipt);
 const card=el('div','question-card');card.append(el('strong',null,'Exact source projection and attestation replayed'),el('pre','explain-data',JSON.stringify(r,null,2)));$('grounded-evidence-result').append(card)
});
async function groundedLoadStatus(){
 const id=$('grounded-construction-id').value.trim();if(!id)throw Error('Enter or select a construction ID.');
 const r=await api('grounded-operator-status',{id}),n=$('grounded-status-result');n.replaceChildren();
 const c=el('div','question-card');c.append(el('div','learn-label',String(r.status).replaceAll('_',' ')),
  el('p',null,`${r.active_record_count??0} active judgments · ${r.record_count??0} historical records · ${r.potential_conflicts?.length??0} potential conflicts.`),
  el('p','hint','No activated language meaning from attestation alone.'));
 const d=el('details');d.append(el('summary',null,'Stored record and revision history'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)
}
$('grounded-status').onclick=()=>run(groundedLoadStatus);

function groundedInquiryId(){const id=$('grounded-construction-id').value.trim();if(!id)throw Error('Select or enter a construction ID first.');return id}
function groundedLearningResult(r){
 const n=$('grounded-learning-result');n.replaceChildren();const c=el('div','question-card');
 c.append(el('div','learn-label',String(r.status||r.binding_status||r.operational_next?.status||'grounded inquiry').replaceAll('_',' ')),
  el('p','hint','The operational program and caller-attested interpretation are separately checked; human semantics is not independently proven.'));
 if(r.active_authored_development_judgments!==undefined)c.append(el('p',null,`${r.active_authored_development_judgments} active development labels · ${r.active_declared_non_development_judgments} active declared non-development labels · ${r.distinct_declared_resolved_non_development_sources} declared resolved sources.`));
 if(r.active_policy?.candidate?.representative_ast)c.append(el('h3',null,'Current executable program'),mathCard(r.active_policy.candidate.representative_ast));
 const sel=r.operational_next?.selection;
 if(sel?.experiment){
  groundedExperiment={id:groundedInquiryId(),experiment:sel.experiment};const w=sel.experiment.world;
  for(const [field,values] of [['grounded-universe',w.universe],['grounded-restrictor',w.restrictor],['grounded-scope',w.scope]])$(field).value=(values||[]).join(', ');
  c.append(el('h3',null,'The next distinguishing world'),el('pre','explain-data',JSON.stringify(w,null,2)),el('p','hint','The engine has filled the exact finite sets below. Select the intended English construction and attest the linguistic judgment.'));
 }
 const d=el('details');d.append(el('summary',null,'Exact grounding and operational history'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c)
}
$('grounded-start').onclick=()=>run(async()=>{
 if(!groundedSelection)throw Error('Choose an exact syntactic reading first.');
 if(!$('grounded-start-consent').checked)throw Error('Confirm finite grammar and persistent construction inquiry.');
 const request={sentence:groundedSelection.sentence,candidate_id:groundedSelection.candidate.candidate_id,closed_grammar_domain_attested:true,persist_construction:true};
 groundedExperiment=null;groundedLearningResult(await api('grounded-procedural-start',{request}));await refresh()
});
$('grounded-next').onclick=()=>run(async()=>groundedLearningResult(await api('grounded-procedural-next',{id:groundedInquiryId()})));
$('grounded-learning-status').onclick=()=>run(async()=>groundedLearningResult(await api('grounded-procedural-status',{id:groundedInquiryId()})));
$('grounded-activate').onclick=()=>run(async()=>{groundedExperiment=null;groundedLearningResult(await api('grounded-procedural-activate',{id:groundedInquiryId()}));await refresh()});
$('grounded-apply').onclick=()=>run(async()=>{
 if(!groundedSelection||groundedSelection.sentence!==$('grounded-operator-sentence').value||!$('grounded-attestation').checked)throw Error('Choose and attest the exact interpretation and complete argument memberships first.');
 const request={sentence:groundedSelection.sentence,candidate_id:groundedSelection.candidate.candidate_id,
  world:{universe:groundedIds('grounded-universe'),restrictor:groundedIds('grounded-restrictor'),scope:groundedIds('grounded-scope'),complete_membership:true},
  interpretation_attested:true,restrictor_scope_membership_attested:true,complete_world_attested:true,mode:$('grounded-apply-mode').value};
 const r=await api('grounded-procedural-apply',{request});groundedLastApply={request,receipt:r};semanticResult('grounded-apply-result',r);enableReplay('grounded-apply-verify',groundedLastApply)
});
$('grounded-apply-verify').onclick=()=>run(async()=>{
 if(!groundedLastApply)throw Error('Apply the acquired construction first.');
 const r=await api('grounded-procedural-verify',groundedLastApply),c=el('div','question-card');
 c.append(el('strong',null,'Grounding and operational receipt replayed'),el('pre','explain-data',JSON.stringify(r,null,2)));$('grounded-apply-result').append(c)
});


$('meaning-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const premise=$('meaning-sentence').value.trim(),hypothesis=$('meaning-hypothesis').value.trim();
 const r=hypothesis?await api('chart-compare',{premise,hypothesis}):await api('chart-parse',{sentence:premise});
 semanticResult('meaning-result',r)
})};
$('document-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=$('document-id').value.trim(),sentences=$('document-sentences').value.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
 const r=await api('document-observe',{id,sentences});$('document-query-id').value=id;semanticResult('document-result',r);await refresh()
})};
$('document-query-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('document-query',{id:$('document-query-id').value.trim(),question:$('document-question').value.trim()});semanticResult('document-result',r)
})};
$('syntax-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('syntax-probe',{sentence:$('syntax-sentence').value});
 const n=$('syntax-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 for(const p of r.probes||[]){
   card.append(el('h4',null,p.token.surface+' · '+p.total_candidates+' observed patterns'));
   for(const c of p.candidates.slice(0,4)){
     card.append(el('p',null,c.pattern.family.replaceAll('_',' ')+' · '+c.support_documents+' source documents · '+c.occurrences+' occurrences'));
   }
 }
 card.append(el('p','hint','Syntax evidence does not establish semantic scope, role or reference.'));
 const d=el('details');d.append(el('summary',null,'Exact syntax evidence'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('lexicon-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('ewt-lexicon-lookup',{sentence:$('lexicon-sentence').value});
 const n=$('lexicon-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 for(const p of r.span_lattice||[]){
   const exact=p.exact_readings||[],variants=p.case_variant_readings||[],wrappers=p.observed_wrapper_paths||[];
   card.append(el('h4',null,p.surface+' · '+p.start_byte+'–'+p.end_byte+' bytes'));
   for(const e of [...exact,...variants].slice(0,12)){
      card.append(el('p',null,e.reading.lemma+' · '+e.reading.upos+' '+e.reading.xpos+' · '+(e.support.document_ids||[]).length+' documents'));
   }
   if(!exact.length&&!variants.length&&!wrappers.length)card.append(el('p','hint','Unseen spelling; no lexical reading selected.'));
   if(exact.length+variants.length>12)card.append(el('p','hint',(exact.length+variants.length)+' readings total.'));
   if(wrappers.length)card.append(el('p',null,wrappers.length+' observed segmentation paths.'));
 }
 card.append(el('p','hint','All observed alternatives remain candidates. A spelling does not establish a sense, referent or fact.'));
 n.append(card)
})};
$('evidence-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('evidence-view',{id:$('evidence-id').value.trim()});
 const n=$('evidence-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label','Evidence revision '+r.revision),el('p','hint','Source authenticity is caller-attested. Passage claims remain separate.'));
 for(const [i,v] of (r.records||[]).entries())card.append(el('p',null,'#'+i+' · '+Object.keys(v)[0]));
 const d=el('details');d.append(el('summary',null,'Immutable records and provenance'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('evidence-assess-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('evidence-assess',{id:$('evidence-id').value.trim(),event:JSON.parse($('evidence-event').value)});
 const n=$('evidence-assess-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',r.assessment.status),el('p','hint','Only active independent observations are counted.'));
 const d=el('details');d.open=true;d.append(el('summary',null,'Evidence assessment'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('role-prior-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('role-prior-probe',{lemma:$('role-prior-lemma').value});
 const n=$('role-prior-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 for(const [family,items] of Object.entries(r.families||{})){
   card.append(el('h4',null,family.replaceAll('_',' ')+' · '+items.length+' candidates'));
   for(const a of items.slice(0,8)){
      card.append(el('p',null,a.record.roleset+' · '+a.record.voice+' · '+a.support_documents+' source documents'));
   }
 }
 card.append(el('p','hint','ARG labels are roleset-specific. No sense or generic semantic role is selected, and no world fact is established.'));
 const d=el('details');d.append(el('summary',null,'Exact frame candidates and evidence fingerprints'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('a7b-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('a7b-decode',{sentence:$('a7b-sentence').value});
 const n=$('a7b-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 if(r.reason)card.append(el('p','hint',String(r.reason).replaceAll('_',' ')));
 for(const a of r.meaning_graph||[])card.append(el('p',null,a.p+' '+a.suffix+' '+JSON.stringify(a.args)));
 for(const h of r.a7b_decoder?.name_hypotheses||[])card.append(el('p','hint',h.surface+' · local name candidate; identity unresolved'));
 const d=el('details');d.append(el('summary',null,'Exact acquired grammar and semantic provenance'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('a7f-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('a7f-semantics',{sentence:$('a7f-sentence').value});
 const n=$('a7f-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 for(const c of r.candidates||[]){
   card.append(el('h4',null,c.roleset+' · '+(c.roleset_metadata?.name||c.predicate.lemma)+' · '+c.voice.replaceAll('_',' ')),
     el('p','hint',c.evidence.support_documents+' source documents'));
   for(const a of c.arguments||[]){
     const desc=(a.role_description_candidates||[]).map(x=>x.description).filter(Boolean).join(' / ');
     const themes=(a.thematic_labels||[]).join(' / ');
     card.append(el('p',null,a.qualified_role+' · '+a.mention.surface+(desc?' · '+desc:'')+(themes?' · '+themes+' (candidate)':'')));
   }
 }
 card.append(el('p','hint','Alternative senses, thematic labels and mention IDs remain candidates. None establishes a world fact.'));
 const d=el('details');d.append(el('summary',null,'Exact acquired roleset and lexical metadata evidence'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
function showRoleDocument(r){
 const s=r.snapshot||r,n=$('role-document-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',s.events.length+' candidate event nodes · '+s.mentions.length+' local mentions'));
 for(const ev of s.events.slice(0,20)){
    card.append(el('h4',null,ev.roleset+' · '+ev.decoder_status.replaceAll('_',' ')));
    for(const a of ev.arguments)card.append(el('p',null,a.qualified_role+' · '+a.phrase.surface));
 }
 card.append(el('p','hint','Same spelling never merges mentions. Each compatible event mapping is preserved.'));
 const d=el('details');d.append(el('summary',null,'Persistent graph snapshot'),el('pre','explain-data',JSON.stringify(s,null,2)));card.append(d);n.append(card);setReferenceDocument(s)
}
$('role-document-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=$('role-document-id').value.trim(),sentences=$('role-document-sentences').value.split(/\r?\n/).filter(x=>x.trim());
 showRoleDocument(await api('role-document-observe',{id,sentences}));await refresh()
})};
$('role-document-restore').onclick=()=>run(async()=>showRoleDocument(await api('role-document-view',{id:$('role-document-id').value.trim()})));
let referenceDoc=null,referenceState=null;
const mentionLabel=m=>`Sentence ${m.sentence_index+1} · ${m.phrase.surface} (${m.phrase.start_byte}–${m.phrase.end_byte})`;
function lockReferenceFeedback(locked){for(const id of ['reference-same','reference-distinct']){$(id).dataset.locked=String(locked);$(id).disabled=locked||busy}}
function setReferenceDocument(s){
 referenceDoc=s;referenceState=null;options($('reference-target'),s.mentions.map(m=>({label:mentionLabel(m),value:m.id})),s.mentions.at(-1)?.id||'');
 options($('reference-candidate'),[],null);options($('reference-correction'),[{label:'New attestation',value:''}],'');$('reference-correction').disabled=true;lockReferenceFeedback(true);
 $('reference-result').replaceChildren(el('div','empty','Choose a mention, then ask for the next distinguishing question.'));
}
function showReference(s,next){
 referenceState=s;const n=$('reference-result');n.replaceChildren();const card=el('div','question-card');card.append(el('div','learn-label',String(s.status).replaceAll('_',' ')));
 if(next.status==='ask_reference_confirmation')card.append(el('h3',null,next.question),el('p','hint',next.distinguishable_prior_mentions+' earlier mention alternative(s) distinguished by this answer.'));
 else card.append(el('p',null,next.note||next.reason?.replaceAll('_',' ')||'No further prior-mention question is available.'));
 const list=el('div','facts');for(const c of s.prior_mentions){const row=el('div');row.append(el('strong',null,c.span.surface+' · byte '+c.span.start_byte),el('span',null,c.status.replaceAll('_',' ')));list.append(row)}card.append(list);
 card.append(el('p','hint','Local caller attestations only; not a world fact. Missing candidates are not proof of a new identity. Conflicting attestations block the reference until revised.'));
 const d=el('details');d.append(el('summary',null,'Immutable observations and path witnesses'),el('pre','explain-data',JSON.stringify({status:s,next},null,2)));card.append(d);n.append(card);
 const t=s.target.id;options($('reference-candidate'),referenceDoc.mentions.filter(m=>m.id!==t).map(m=>({label:mentionLabel(m),value:m.id})),next.candidate?.id||$('reference-candidate').value);
 options($('reference-correction'),[{label:'New attestation',value:''},...s.active_observations.filter(o=>o.record.feedback.target===t).map(o=>({label:(o.record.feedback.same?'Same':'Different')+' · '+(referenceDoc.mentions.find(m=>m.id===o.record.feedback.candidate)?.phrase.surface||o.record.feedback.candidate),value:o.id}))],'');
 lockReferenceFeedback(!referenceDoc.mentions.some(m=>m.id!==t));
}
async function refreshReference(){if(!referenceDoc||!$('reference-target').value)throw Error('Observe or restore a document with actual role mentions first.');const id=referenceDoc.document,target=$('reference-target').value;const s=await api('role-reference-status',{id,target}),q=await api('role-reference-next',{id,target});showReference(s,q)}
$('reference-form').onsubmit=e=>{e.preventDefault();run(refreshReference)};
$('reference-target').onchange=()=>run(refreshReference);
$('reference-correction').onchange=()=>{const o=referenceState?.active_observations.find(o=>o.id===$('reference-correction').value);if(o)$('reference-candidate').value=o.record.feedback.candidate;$('reference-candidate').disabled=Boolean(o)};
async function referenceFeedback(same){
 const id=referenceDoc?.document,target=$('reference-target').value,candidate=$('reference-candidate').value,attestation=$('reference-attestation').value.trim();
 if(!id||!target||!candidate||!attestation)throw Error('Select both exact mentions and supply the local identity evidence.');
 const correction=$('reference-correction').value||null;
 await api('role-reference-feedback',{id,feedback:{target,candidate,same,attestation,supersedes:correction}});
 $('reference-attestation').value='';await refreshReference();await refresh();
}
$('reference-same').onclick=()=>run(()=>referenceFeedback(true));$('reference-distinct').onclick=()=>run(()=>referenceFeedback(false));

$('negation-scope-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('negation-scope-simulate',{id:$('negation-scope-id').value.trim()});semanticResult('negation-scope-result',r);await refresh()
})};
$('negation-scope-inspect').onclick=()=>run(async()=>semanticResult('negation-scope-result',await api('negation-scope-status',{id:$('negation-scope-id').value.trim()})));
$('a7h-form').onsubmit=e=>{e.preventDefault();run(async()=>semanticResult('a7h-result',await api('a7h-scope-propose',{sentence:$('a7h-sentence').value})))};
$('a7h-apply-form').onsubmit=e=>{e.preventDefault();run(async()=>semanticResult('a7h-apply-result',await api('a7h-scope-apply',{id:$('a7h-binding').value.trim(),policy:$('a7h-policy').value.trim(),sentence:$('a7h-sentence').value,world:JSON.parse($('a7h-world').value)})))};
$('a7h-status').onclick=()=>run(async()=>semanticResult('a7h-apply-result',await api('a7h-scope-status',{id:$('a7h-binding').value.trim()})));
$('raw-question-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=$('discourse-query-id').value.trim(),question=$('raw-question-input').value;
 const confirmed=$('raw-question-confirmed').value.trim()||null;
 const r=await api('discourse-question',{id,question,confirmed});
 const n=$('raw-question-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 if(r.status==='reference_confirmation_required'){
    card.append(el('p','hint','Choose an explicit document-local identity candidate before execution.'));
    for(const c of r.grounding?.candidates||[]){
      const button=el('button','outline',c.entity);button.onclick=()=>{$('raw-question-confirmed').value=c.entity};card.append(button);
    }
 }
 for(const a of r.execution?.answers||[])card.append(el('p',null,'Candidate answer · '+a.selected.answer));
 for(const a of r.class_execution?.answer_entities||[])card.append(el('p',null,'Candidate answer · '+a));
 if(r.proof_verification?.verified_positive_witnesses!==undefined)card.append(el('p','hint',r.proof_verification.verified_positive_witnesses+' independently verified positive witness(es)'));
 card.append(el('p','hint','Passage claims only; unresolved references and unverified scope stay unresolved.'));
 const d=el('details');d.append(el('summary',null,'Compiled query, class evidence and witness receipts'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('boundary-form').onsubmit=e=>{e.preventDefault();run(async()=>semanticResult('boundary-result',await api('boundary-status',{id:$('boundary-id').value.trim()})))};
$('boundary-english-form').onsubmit=e=>{e.preventDefault();run(async()=>semanticResult('boundary-english-result',await api('boundary-ask-english',{id:$('boundary-id').value.trim(),question:$('boundary-english-question').value})))};
$('negation-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('a7c-negation',{sentence:$('negation-sentence').value});
 const n=$('negation-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',String(r.status).replaceAll('_',' ')));
 card.append(el('p','hint','Logical polarity: '+(r.logical_polarity||'unresolved')+'. This does not assert a negative fact.'));
 for(const c of r.cues||[])card.append(el('p',null,JSON.stringify(c.span)));
 const d=el('details');d.append(el('summary',null,'Attachment and scope candidates'),el('pre','explain-data',JSON.stringify(r,null,2)));card.append(d);n.append(card)
})};
$('deduction-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const r=await api('discourse-deduce',{id:$('discourse-query-id').value.trim(),query:JSON.parse($('deduction-query').value)});
 semanticResult('deduction-result',r)
})};
function showDiscourse(r){
 const s=r.snapshot||r,n=$('discourse-result');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label','Passage candidates only'),el('p',null,s.accepted_sentences+' accepted · '+s.conditional_sentences+' conditional · '+s.abstained_sentences+' withheld'));
 for(const e of s.entities||[])card.append(el('p',null,'Entity '+e.entity_id+' · '+e.aliases.map(x=>x.text).join(', ')));
 for(const c of s.claims||[]){
   const text=['agent','theme','recipient'].filter(k=>c[k]).map(k=>k+': '+(c[k].resolved!==null?c[k].resolved:'unresolved ['+c[k].candidates.join(', ')+']')).join(' · ');
   card.append(el('h4',null,c.predicate),el('p',null,text))
 }
 for(const r of s.rejections||[])card.append(el('p','hint','Withheld sentence '+(r.sentence_index+1)+': '+r.reason.replaceAll('_',' ')));
 const d=el('details');d.append(el('summary',null,'Persistent graph and byte spans'),el('pre','explain-data',JSON.stringify(s,null,2)));card.append(d);n.append(card)
}
$('discourse-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=$('discourse-id').value.trim(),sentences=$('discourse-sentences').value.split(/\r?\n/).filter(x=>x.trim());
 const op=e.submitter?.value==='a7b'?'discourse-observe-a7b':'discourse-observe';
 const r=await api(op,{id,sentences});$('discourse-query-id').value=id;showDiscourse(r);await refresh()
})};
$('discourse-restore').onclick=()=>run(async()=>{
 const id=$('discourse-id').value.trim();const r=await api('discourse-view',{id});$('discourse-query-id').value=id;showDiscourse(r)
});
$('discourse-query-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const slot=id=>{const s=$(id).value.trim();return /^\d+$/.test(s)?Number(s):(s||'any')};
 const r=await api('discourse-query',{id:$('discourse-query-id').value.trim(),query:{predicate:$('discourse-predicate').value.trim(),agent:slot('discourse-agent'),theme:slot('discourse-theme'),recipient:slot('discourse-recipient')}});
 semanticResult('discourse-query-result',r)
})};
function factView(f){
 const box=el('div','facts');for(const[k,v]of Object.entries(f||{})){const item=el('div');item.append(el('span',null,k),el('strong',null,v===null?'unknown':String(v)));box.append(item)}return box;
}
function renderLesson(r){
 const n=$('teach-state');n.replaceChildren();const card=el('div','question-card');
 card.append(el('div','learn-label',r.label+' · '+r.status.replaceAll('_',' ')));
 const counts=el('p',null,r.candidate_count+' of '+r.initial_candidates+' executable hypotheses remain · '+r.feedback_count+' observations labelled');
 if(r.status==='ask'&&r.experiment){
  const x=r.experiment;card.append(el('h3',null,'Is '+x.entity+' a '+r.label+'?'),counts,factView(x.facts));
  const split=el('div','split');for(const [name,k]of [['Predict yes','candidate_true'],['Predict no','candidate_false'],['Unknown','candidate_unknown']]){const v=el('div');v.append(el('strong',null,String(x[k])),el('span',null,name));split.append(v)}card.append(split);
  const buttons=el('div','feedback-buttons');for(const [label,answer,cls]of [['Yes',true,'primary'],['No',false,'negative']]){const b=el('button',cls,label);b.onclick=()=>run(async()=>{const next=await api('concept-feedback',{id:lessonId,world:x.world,entity:x.entity,answer});renderLesson(next);await refresh()});buttons.append(b)}card.append(buttons);
 }else if(r.status==='learned'){
  card.append(el('h3',null,'One definition survives.'),counts,definitionView(r.definition));
  const activated=model.lessons.some(l=>l.id===lessonId&&l.activated);
  const buttons=el('div','feedback-buttons');const b=el('button','primary',activated?'Already activated':'Activate learned definition');b.disabled=activated;if(activated)b.dataset.locked='true';
  if(!activated)b.onclick=()=>run(async()=>{const activated=await api('concept-activate',{id:lessonId});card.append(el('p',null,'Committed '+activated.new_conditional_edges+' conditional hierarchy edges.'));b.textContent='Activated';b.disabled=true;b.dataset.locked='true';await refresh()});buttons.append(b);card.append(buttons)
 }else{card.append(el('h3',null,r.status==='contradicted'?'The evidence contradicts the candidates.':'A unique definition is not established.'),counts,el('p',null,'IDEA will not activate a concept until external evidence identifies a unique executable definition.'))}
 n.append(card);
}
$('teach-form').onsubmit=e=>{e.preventDefault();const label=$('concept-name').value.trim(),world=$('teach-world').value;if(!world||!label){status('Choose a world and a concept.',true);return}run(async()=>{lessonId='lesson-'+Date.now();const r=await api('concept-start',{id:lessonId,label,world});await refresh();renderLesson(r)})};
$('resume').onclick=()=>{const id=$('resume-lesson').value;if(id)run(async()=>{lessonId=id;renderLesson(await api('concept-next',{id}));await refresh()})};
function addAttr(container,k='',v=''){
 const row=el('div','attribute-row');const key=el('input');key.placeholder='Attribute';key.value=k;key.className='attribute-key';key.setAttribute('aria-label','Attribute name');
 const value=el('input');value.placeholder='Value';value.value=v;value.className='attribute-value';value.setAttribute('aria-label','Attribute value');
 const unknown=el('label','check');const c=el('input');c.type='checkbox';c.className='attribute-unknown';c.onchange=()=>value.disabled=c.checked;unknown.append(c,document.createTextNode('Unknown'));
 const remove=el('button',null,'×');remove.type='button';remove.setAttribute('aria-label','Remove property');remove.onclick=()=>row.remove();row.append(key,value,unknown,remove);container.append(row);
}
function addEntity(name='',pairs=[]){
 const card=el('div','entity-card');const head=el('div','entity-head');const input=el('input');input.className='entity-name';input.value=name;input.placeholder='Entity name';input.setAttribute('aria-label','Entity name');
 const remove=el('button',null,'×');remove.type='button';remove.setAttribute('aria-label','Remove entity');remove.onclick=()=>card.remove();head.append(input,remove);card.append(head);
 const attrs=el('div');card.append(attrs);for(const[k,v]of pairs)addAttr(attrs,k,v);if(!pairs.length)addAttr(attrs);
 const plus=el('button','outline','＋ Add property');plus.type='button';plus.onclick=()=>addAttr(attrs);card.append(plus);$('entity-editor').append(card)
}
$('add-entity').onclick=()=>addEntity();
addEntity('cabin-one',[['enclosure','yes'],['purpose','home'],['material','timber'],['area','45']]);
$('observe-form').onsubmit=e=>{e.preventDefault();run(async()=>{
 const id=$('world-id').value.trim();let world;
 if($('world-json').value.trim()){world=JSON.parse($('world-json').value)}
 else{const objects=Object.create(null);for(const c of document.querySelectorAll('.entity-card')){
  const name=c.querySelector('.entity-name').value.trim();if(!name)continue;const f=Object.create(null);
  for(const row of c.querySelectorAll('.attribute-row')){const k=row.querySelector('.attribute-key').value.trim();if(!k)continue;f[k]=row.querySelector('.attribute-unknown').checked?null:row.querySelector('.attribute-value').value}
  if(Object.hasOwn(objects,name))throw Error('Entity names must be distinct');objects[name]=f
 }world={objects,complete_objects:$('complete').checked}}
 await api('observe',{id,world});selectedWorld=id;await refresh();switchTab('ask');$('world-id').value='';
})};
async function loadWorld(){
 const n=$('fact-table');n.replaceChildren();if(!selectedWorld){n.append(el('p','empty','No world selected.'));return}
 const w=await api('world',{id:selectedWorld});
 for(const[name,f]of Object.entries(w.objects)){
  const v=el('div','fact-object');v.append(el('strong',null,name),factView(f));n.append(v)
 }
 if(!Object.keys(w.objects).length)n.append(el('p','empty','No named attribute observations in this world.'));
}
$('world-detail').addEventListener('toggle',()=>{if($('world-detail').open)run(loadWorld)});
function drawGraph(){
 const n=$('graph-area');n.replaceChildren();$('edge-list').replaceChildren();
 const concepts=model.concepts.slice(0,20);
 if(!concepts.length){n.append(el('div','empty','No acquired concepts yet. Start a teaching lesson.'));return}
 const names=new Set(concepts.map(c=>c.label));const edges=model.edges.filter(e=>names.has(e.child)&&names.has(e.parent)&&e.child!==e.parent);
 const pair=(a,b)=>edges.some(e=>e.child===a&&e.parent===b);const immediate=edges.filter(e=>!edges.some(m=>m.child===e.child&&m.parent!==e.parent&&pair(m.parent,e.parent)&&!pair(m.parent,e.child)&&!pair(e.parent,m.parent)));
 const parents=new Map(concepts.map(c=>[c.label,immediate.filter(e=>e.child===c.label).map(e=>e.parent)]));
 let depths=new Map(concepts.map(c=>[c.label,0]));for(let i=0;i<5;i++){const snapshot=new Map(depths);for(const c of concepts)depths.set(c.label,Math.min(5,Math.max(0,...parents.get(c.label).map(p=>1+snapshot.get(p)))))}
 const levels=new Map();for(const c of concepts){const d=depths.get(c.label);if(!levels.has(d))levels.set(d,[]);levels.get(d).push(c)}
 const xy=new Map();let y=27;const width=280,nodeW=123,nodeH=28;
 for(const level of [...levels.keys()].sort((a,b)=>a-b)){const group=levels.get(level).sort((a,b)=>a.label.localeCompare(b.label));for(let i=0;i<group.length;i++){let x=group.length===1?width/2:i%2===0?73:207;xy.set(group[i].label,{x,y:y+Math.floor(i/2)*43})}y+=Math.ceil(group.length/2)*43+21}
 const graph=svg('svg',{viewBox:'0 0 '+width+' '+Math.max(y,245),role:'img','aria-label':'Conditional graph derived from active executable concepts'});
 const defs=svg('defs');const m=svg('marker',{id:'arrow',markerWidth:6,markerHeight:6,refX:4,refY:3,orient:'auto',markerUnits:'strokeWidth'});m.append(svg('path',{d:'M0 0 L6 3 L0 6 Z',fill:'#84a88d'}));defs.append(m);graph.append(defs);
 for(const e of immediate){const c=xy.get(e.child),p=xy.get(e.parent),sy=c.y-nodeH/2,ty=p.y+nodeH/2;graph.append(svg('path',{class:'edge',d:'M'+c.x+' '+sy+' C'+c.x+' '+((sy+ty)/2)+' '+p.x+' '+((sy+ty)/2)+' '+p.x+' '+ty,'marker-end':'url(#arrow)'}));}
 for(const c of concepts){const pos=xy.get(c.label);const g=svg('g',{class:'node '+(c.status==='challenged'?'challenged ':'')+(c.label===lastNode?'active':''),tabindex:0,role:'button','aria-label':'Inspect '+c.label});g.append(svg('rect',{x:pos.x-nodeW/2,y:pos.y-nodeH/2,width:nodeW,height:nodeH,rx:11}));const t=svg('text',{x:pos.x,y:pos.y+3.4,'text-anchor':'middle'});t.textContent=c.label.length>20?c.label.slice(0,18)+'…':c.label;g.append(t);const choose=()=>{lastNode=c.label;showConcept(c);drawGraph()};g.addEventListener('click',choose);g.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();choose()}});graph.append(g)}
 n.append(graph);
 for(const e of edges.slice(0,80)){const b=el('button',null,e.child+' → '+e.parent);b.onclick=()=>run(async()=>{const r=await api('concept-relation',{child:e.child,parent:e.parent});const detail=$('concept-detail');detail.replaceChildren(el('h3',null,e.child+' → '+e.parent),el('p','hint','Conditional implication, supported by active definitions.'),el('pre','explain-data',JSON.stringify(r,null,2)))});$('edge-list').append(b)}
}
function showConcept(c){
 const d=$('concept-detail');d.replaceChildren(el('h3',null,c.label),el('p','hint',c.status==='active'?'Active executable definition':'Challenged definition — inference disabled'),definitionView(c.definition));
 const b=el('button','outline','Inspect evidence');b.onclick=()=>run(async()=>{const evidence=await api('explain',{key:c.key});d.append(el('pre','explain-data',JSON.stringify(evidence,null,2)))});d.append(b);
}
run(refresh);

// A9n: read-only exact syntax and fully attested projection; no automatic evidence writes.
let natCountReading=null,natCountProjection=null;
function natCountShow(id,r,note){const n=$(id);n.replaceChildren();const c=el('div','question-card');c.append(el('h3',null,String(r.status||'receipt').replaceAll('_',' ')),el('p','hint',note));if(r.count!==undefined&&r.count!==null)c.append(el('p',null,`Matching objects: ${r.count} (local membership only; not a numeral meaning).`));const d=el('details');d.append(el('summary',null,'Exact receipt'),el('pre','explain-data',JSON.stringify(r,null,2)));c.append(d);n.append(c);}
$('nat-count-sentence').oninput=()=>{natCountReading=null;natCountProjection=null;enableReplay('nat-count-project-replay',null);$('nat-count-syntax-result').replaceChildren(el('div','empty','The sentence changed. Find an exact construction again.'));};
$('nat-count-scene-request').oninput=()=>{natCountProjection=null;enableReplay('nat-count-project-replay',null);$('nat-count-scene-result').replaceChildren(el('div','empty','The projection request changed. Verify it again.'));};
$('nat-count-propose').onclick=()=>run(async()=>{const sentence=$('nat-count-sentence').value;natCountReading=null;natCountProjection=null;enableReplay('nat-count-project-replay',null);const r=await api('nat-count-syntax-propose',{sentence});if($('nat-count-sentence').value!==sentence){$('nat-count-syntax-result').replaceChildren(el('div','empty','The sentence changed during the request. Find its exact construction again.'));return;}natCountShow('nat-count-syntax-result',r,`${(r.candidates||[]).length} candidate(s). Only an exact unique, attested whole-scene reading is eligible; numeral meaning remains unknown.`);if(r.status==='syntax_candidates_require_attestation'&&r.candidates?.length===1&&r.candidates[0].scope==='whole_scene')natCountReading={sentence,candidate:r.candidates[0]};});
$('nat-count-project').onclick=()=>run(async()=>{natCountProjection=null;enableReplay('nat-count-project-replay',null);const text=$('nat-count-scene-request').value;const request=JSON.parse(text);const reading=natCountReading;if(!reading||request.sentence!==reading.sentence||request.candidate_id!==reading.candidate.candidate_id)throw Error('Find and use the exact current unique count construction first.');const r=await api('nat-count-scene-project',{request});if($('nat-count-scene-request').value!==text||natCountReading!==reading){$('nat-count-scene-result').replaceChildren(el('div','empty','The source or request changed. Verify it again.'));return;}natCountShow('nat-count-scene-result',r,'Projection is label-blind and conditional on exact supplied source attestations. No judgment or semantic policy has been written.');natCountProjection={request,receipt:r};enableReplay('nat-count-project-replay',natCountProjection);});
$('nat-count-project-replay').onclick=()=>run(async()=>{if(!natCountProjection)throw Error('Verify a projection first.');const r=await api('nat-count-scene-verify',{request:natCountProjection.request,receipt:natCountProjection.receipt});natCountShow('nat-count-scene-result',r,'Exact replay of the current supplied scene or refusal. Not human semantic truth.');});

// A9p: read-only experiment planning, authored scenes and separate question projection.
let natPlan=null,natIntervention=null,natQuestion=null,natQuestionScene=null;
async function runNatReadOnly(fn){if(busy)return;busy=true;status('Checking the local graph without writing evidence…');try{await fn();status('Ready · read-only verification complete.')}catch(e){status(e.message,true)}finally{busy=false}}
function natInvalidate(result,replay,text){$(result).replaceChildren(el('div','empty',text));if(replay)enableReplay(replay,null);}
$('nat-feasibility-id').oninput=$('nat-feasibility-request').oninput=()=>{natPlan=null;natInvalidate('nat-feasibility-result','nat-feasibility-replay','Availability changed. Recompute the certificate.');};
$('nat-feasibility-run').onclick=()=>runNatReadOnly(async()=>{natPlan=null;enableReplay('nat-feasibility-replay',null);const id=$('nat-feasibility-id').value.trim(),text=$('nat-feasibility-request').value,request=JSON.parse(text);const r=await api('nat-count-feasibility',{id,request});if($('nat-feasibility-id').value.trim()!==id||$('nat-feasibility-request').value!==text)return;natCountShow('nat-feasibility-result',r,'A distinguishing-count certificate compares executable behaviors. No reserved label, measurement, or activation is performed.');natPlan={id,request,receipt:r};enableReplay('nat-feasibility-replay',natPlan);});
$('nat-feasibility-replay').onclick=()=>runNatReadOnly(async()=>{const p=natPlan;if(!p)throw Error('Find an availability certificate first.');const r=await api('nat-count-feasibility-verify',p);if(natPlan===p)natCountShow('nat-feasibility-result',r,'Exact replay of the current read-only feasibility certificate.');});
$('nat-intervention-request').oninput=()=>{natIntervention=null;natInvalidate('nat-intervention-result','nat-intervention-replay','Intervention request changed. Verify generated scenes again.');};
$('nat-intervention-run').onclick=()=>runNatReadOnly(async()=>{natIntervention=null;enableReplay('nat-intervention-replay',null);const text=$('nat-intervention-request').value,request=JSON.parse(text);const r=await api('nat-count-intervention-generate',{request});if($('nat-intervention-request').value!==text)return;natCountShow('nat-intervention-result',r,'Authored complete scenes only. The requested count is a supplied experiment design; the judgment and human meaning remain unknown.');natIntervention={request,receipt:r};enableReplay('nat-intervention-replay',natIntervention);});
$('nat-intervention-replay').onclick=()=>runNatReadOnly(async()=>{const p=natIntervention;if(!p)throw Error('Generate an authored intervention first.');const r=await api('nat-count-intervention-verify',p);if(natIntervention===p)natCountShow('nat-intervention-result',r,'Exact independent replay of authored scenes, not a human judgment.');});
$('nat-question-text').oninput=()=>{natQuestion=null;natQuestionScene=null;natInvalidate('nat-question-result',null,'Question changed. Find an exact construction again.');natInvalidate('nat-question-scene-result','nat-question-replay','Question changed. Projection must be repeated.');};
$('nat-question-scene-request').oninput=()=>{natQuestionScene=null;natInvalidate('nat-question-scene-result','nat-question-replay','Scene request changed. Reproject it.');};
$('nat-question-propose').onclick=()=>runNatReadOnly(async()=>{natQuestion=null;natQuestionScene=null;enableReplay('nat-question-replay',null);const question=$('nat-question-text').value;const r=await api('nat-count-question-syntax-propose',{question});if($('nat-question-text').value!==question)return;natCountShow('nat-question-result',r,`${(r.candidates||[]).length} candidate(s). No answer token or numerical meaning assigned.`);if(r.status==='syntax_candidates_require_attestation'&&r.candidates?.length===1)natQuestion={question,candidate:r.candidates[0]};});
$('nat-question-project').onclick=()=>runNatReadOnly(async()=>{natQuestionScene=null;enableReplay('nat-question-replay',null);const text=$('nat-question-scene-request').value,request=JSON.parse(text),q=natQuestion;if(!q||request.question!==q.question||request.candidate_id!==q.candidate.candidate_id)throw Error('Find the exact current question construction first.');const r=await api('nat-count-question-scene-project',{request});if($('nat-question-scene-request').value!==text||natQuestion!==q)return;natCountShow('nat-question-scene-result',r,'Count is computed from the conditional complete object scene, not interpreted answer text.');natQuestionScene={request,receipt:r};enableReplay('nat-question-replay',natQuestionScene);});
$('nat-question-replay').onclick=()=>runNatReadOnly(async()=>{const p=natQuestionScene;if(!p)throw Error('Project a complete question scene first.');const r=await api('nat-count-question-scene-verify',p);if(natQuestionScene===p)natCountShow('nat-question-scene-result',r,'Exact conditional question scene replay. No answer token learned.');});

// A9q: inspect learned morphology/grammar without turning candidate evidence into facts.
let a9qMorphology=null,a9qGrammar=null,a9qBridge=null;
$('a9q-morphology-surface').oninput=()=>{a9qMorphology=null;natInvalidate('a9q-morphology-result','a9q-morphology-replay','Word form changed. Recompute the candidate.');};
$('a9q-morphology-catalog').onclick=()=>runNatReadOnly(async()=>{a9qMorphology=null;enableReplay('a9q-morphology-replay',null);const r=await api('a9q-morphology-catalog',{});natCountShow('a9q-morphology-result',r,'Learned finite edit procedures and development-only held-lemma diagnostics, not independent language comprehension.');});
$('a9q-morphology-run').onclick=()=>runNatReadOnly(async()=>{a9qMorphology=null;enableReplay('a9q-morphology-replay',null);const surface=$('a9q-morphology-surface').value;const r=await api('a9q-morphology-propose',{surface});if($('a9q-morphology-surface').value!==surface)return;natCountShow('a9q-morphology-result',r,'Learned word-formation evidence and separate lexical senses; no observed form or meaning is asserted.');a9qMorphology={surface,receipt:r};enableReplay('a9q-morphology-replay',a9qMorphology);});
$('a9q-morphology-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9qMorphology;if(!p)throw Error('Inspect a form first.');const r=await api('a9q-morphology-verify',p);if(a9qMorphology===p)natCountShow('a9q-morphology-result',r,'Exact replay of current morphology proposal, not semantic truth.');});
$('a9q-grammar-id').oninput=$('a9q-grammar-question').oninput=()=>{a9qGrammar=null;a9qBridge=null;natInvalidate('a9q-grammar-result','a9q-grammar-replay','Inquiry or question changed. Propose again.');natInvalidate('a9q-bridge-result','a9q-bridge-replay','Inquiry or question changed. Recompose evidence.');};
$('a9q-grammar-status').onclick=()=>runNatReadOnly(async()=>{a9qGrammar=null;enableReplay('a9q-grammar-replay',null);const id=$('a9q-grammar-id').value.trim();const r=await api('question-grammar-status',{id});if($('a9q-grammar-id').value.trim()===id)natCountShow('a9q-grammar-result',r,'Current immutable typed teaching evidence and reusable grammar alternatives.');});
$('a9q-grammar-propose').onclick=()=>runNatReadOnly(async()=>{a9qGrammar=null;enableReplay('a9q-grammar-replay',null);const id=$('a9q-grammar-id').value.trim(),sentence=$('a9q-grammar-question').value;const r=await api('question-grammar-propose',{id,sentence});if($('a9q-grammar-id').value.trim()!==id||$('a9q-grammar-question').value!==sentence)return;natCountShow('a9q-grammar-result',r,'Conditional grammatical candidates from the selected acquired inquiry, with source distinctions preserved.');a9qGrammar={id,request:{kind:'proposal',sentence},receipt:r};enableReplay('a9q-grammar-replay',a9qGrammar);});
$('a9q-grammar-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9qGrammar;if(!p)throw Error('Propose a question first.');const r=await api('question-grammar-replay',p);if(a9qGrammar===p)natCountShow('a9q-grammar-result',r,'Exact replay of current acquired grammar candidate. No answer or world fact committed.');});

$('a9q-bridge-propose').onclick=()=>runNatReadOnly(async()=>{a9qBridge=null;enableReplay('a9q-bridge-replay',null);const grammar_inquiry_id=$('a9q-grammar-id').value.trim(),question=$('a9q-grammar-question').value;const request={question,grammar_inquiry_id};const r=await api('a9q-question-candidate-propose',{request});if($('a9q-grammar-id').value.trim()!==grammar_inquiry_id||$('a9q-grammar-question').value!==question)return;natCountShow('a9q-bridge-result',r,'Composition preserves exact and derived lexical provenance, grammar alternatives and scope constraints; no scene or answer interpreted.');a9qBridge={request,receipt:r};enableReplay('a9q-bridge-replay',a9qBridge);});
$('a9q-bridge-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9qBridge;if(!p)throw Error('Compose a question candidate first.');const r=await api('a9q-question-candidate-verify',p);if(a9qBridge===p)natCountShow('a9q-bridge-result',r,'Exact replay of current question candidate; no fact or meaning asserted.');});

$('a9q-local-propose').onclick=()=>runNatReadOnly(async()=>{const question=$('a9q-grammar-question').value;const r=await api('a9q-local-question-prior-propose',{question});if($('a9q-grammar-question').value!==question)return;natCountShow('a9q-local-result',r,'Observed local dependency patterns are partial syntax evidence only. They do not prove a complete question, scope, or answer.');});

// A9r app boundary: source registration remains an offline operator action.
let a9rLast=null;
$('a9r-compose-text').oninput=()=>{a9rLast=null;natInvalidate('a9r-compose-result','a9r-compose-replay','Raw text changed. Compose again.');};
$('a9r-catalog-status').onclick=()=>runNatReadOnly(async()=>{a9rLast=null;enableReplay('a9r-compose-replay',null);const r=await api('a9r-catalog-status');natCountShow('a9r-compose-result',r,'Registered reviewed fragment evidence and nonadmitting diagnostics. Source catalogue is private; no meaning or world fact acquired.');});
$('a9r-compose-propose').onclick=()=>runNatReadOnly(async()=>{a9rLast=null;enableReplay('a9r-compose-replay',null);const text=$('a9r-compose-text').value;const r=await api('a9r-compose-propose',{text});if($('a9r-compose-text').value!==text)return;a9rLast={text,receipt:r};natCountShow('a9r-compose-result',r,r.syntax_candidate_admitted?'A complete conditional syntax candidate survived independent checking; human attestation and grounded scope are still needed.':'No uniquely verified complete syntax candidate admitted. Exact diagnostics and competing evidence are retained.');enableReplay('a9r-compose-replay',a9rLast);});
$('a9r-compose-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9rLast;if(!p)throw Error('Compose source-backed syntax first.');const r=await api('a9r-compose-replay',p);if(a9rLast===p)natCountShow('a9r-compose-result',r,'Exact replay of current proof, not a human meaning or measurement.');});

// A9s: authenticated index build and full audit are offline operator actions only.
let a9sLast=null;
$('a9s-compose-text').oninput=()=>{a9sLast=null;natInvalidate('a9s-compose-result','a9s-compose-replay','Raw text changed. Compose again.');};
$('a9s-catalog-status').onclick=()=>runNatReadOnly(async()=>{a9sLast=null;enableReplay('a9s-compose-replay',null);const r=await api('a9s-catalog-status');natCountShow('a9s-compose-result',r,'Private catalogue index integrity; explicit offline full source audit is distinct.');});
$('a9s-compose-propose').onclick=()=>runNatReadOnly(async()=>{a9sLast=null;enableReplay('a9s-compose-replay',null);const text=$('a9s-compose-text').value;const r=await api('a9s-compose-propose',{text});if($('a9s-compose-text').value!==text)return;a9sLast={text,receipt:r};natCountShow('a9s-compose-result',r,r.syntax_candidate_admitted?'A complete conditional syntax candidate survived independent checking; no meaning or world assertion follows.':'No uniquely verified complete syntax candidate admitted. All lexical evidence stays in the source receipt.');enableReplay('a9s-compose-replay',a9sLast);});
$('a9s-compose-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9sLast;if(!p)throw Error('Compose source-backed syntax first.');const r=await api('a9s-compose-replay',p);if(a9sLast===p)natCountShow('a9s-compose-result',r,'Exact replay of current syntax receipt, not semantic or world evidence.');});

// A9u: read-only local proof inspection; acquisition and teacher evidence remain offline.
let a9uLast=null;
$('a9u-compose-text').oninput=()=>{a9uLast=null;natInvalidate('a9u-compose-result','a9u-compose-replay','Raw text changed. Compose again.');};
$('a9u-catalog-status').onclick=()=>runNatReadOnly(async()=>{a9uLast=null;enableReplay('a9u-compose-replay',null);const wrapper=await api('a9t-wrapper-status');const stars=await api('a9t-star-status');natCountShow('a9u-compose-result',{wrapper,stars},'Current registered component and complete-star evidence; no meaning or world fact acquired.');});
$('a9u-compose-propose').onclick=()=>runNatReadOnly(async()=>{a9uLast=null;enableReplay('a9u-compose-replay',null);const text=$('a9u-compose-text').value;const r=await api('a9u-compose-propose',{text});if($('a9u-compose-text').value!==text)return;a9uLast={text,receipt:r};natCountShow('a9u-compose-result',r,r.syntax_candidate_admitted?'A conditional syntax candidate survived independent checking; no meaning or world fact follows.':'No uniquely verified syntax candidate admitted. Exact propagation and source diagnostics are preserved.');enableReplay('a9u-compose-replay',a9uLast);});
$('a9u-compose-replay').onclick=()=>runNatReadOnly(async()=>{const p=a9uLast;if(!p)throw Error('Compose source-backed syntax first.');const r=await api('a9u-compose-replay',p);if(a9uLast===p)natCountShow('a9u-compose-result',r,'Exact replay of current proof, not a human meaning or measurement.');});
