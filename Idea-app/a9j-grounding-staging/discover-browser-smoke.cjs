const {chromium}=require('playwright-core'), sparticuz=require('@sparticuz/chromium').default;
const cp=require('node:child_process'),fs=require('node:fs');
(async()=>{
 const engine=process.argv[2],db=process.argv[3],out=process.argv[4],server=cp.spawn(engine,[db,'web','8773'],{stdio:['ignore','pipe','pipe']});
 let browser,page,trace=[],pending=[];try{
  await new Promise(r=>setTimeout(r,1500));
  browser=await chromium.launch({executablePath:await sparticuz.executablePath(),args:sparticuz.args.filter(x=>x!=='--disable-web-security'),headless:true});
  page=await browser.newPage({viewport:{width:430,height:900}});
  const errors=[];page.on('pageerror',e=>errors.push(String(e)));
  page.on('response',r=>{pending.push((async()=>{if(r.status()>=400)console.error(r.status(),r.url(),(await r.text()).slice(0,250));
   if(!r.url().endsWith('/api'))return;
   const q=r.request().postDataJSON();if(!q||!(/^(grounded-|procedural-)/.test(q.op)))return;
   trace.push({request:q,response:await r.json()});
  })().catch(e=>{errors.push(String(e))}))});
  await page.goto('http://127.0.0.1:8773');
  const ready=()=>page.waitForFunction(()=>document.getElementById('status').textContent.includes('Ready'),{},{timeout:360000});
  const contains=async(id,t)=>{await page.waitForFunction(({id,t})=>document.getElementById(id).textContent.includes(t),{id,t},{timeout:360000});await ready();console.log(t)};
  const overflow=async(tag)=>{if(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth))throw Error(tag+' mobile page overflow')};
  await ready();await page.locator('button[data-tab=learn-operator]').click();
  await page.locator('#procedural-catalog').click();await ready();
  if(!(await page.locator('#procedural-result').innerText()).includes('17,496')&&!(await page.locator('#procedural-result').textContent()).includes('17496'))throw Error('catalog count missing');
  await page.locator('#procedural-id').fill('browser-ast-inquiry');await page.locator('#procedural-symbol').fill('browser-opaque-ast');await page.locator('#procedural-closed').check();
  await page.locator('#procedural-form button[value=start]').click();await contains('procedural-result','inquiry');
  await page.locator('#procedural-next').click();await contains('procedural-result','Distinguishing world');
  await page.locator('#procedural-measurement').fill('browser-ast-observation');await page.locator('#procedural-true').click();await ready();
  await page.locator('#procedural-id').fill('browser-ast-composite');await page.locator('#procedural-symbol').fill('browser-opaque-composite');await page.locator('#procedural-form details summary').click();await page.locator('#procedural-profile').selectOption('mixed_required');await page.locator('#procedural-form button[value=simulate]').click();await contains('procedural-result','Executable procedure');
  await page.locator('#procedural-world').fill(JSON.stringify({universe:['a','b'],restrictor:['a','b'],scope:['a'],complete_membership:true}));await page.locator('#procedural-apply-form button[type=submit]').click();await contains('procedural-apply-result','conditional bounded operational prediction');
  await page.locator('#procedural-verify').click();await contains('procedural-apply-result','Current finite operational receipt verified');await overflow('procedural');
  await page.locator('#procedural-result').scrollIntoViewIfNeeded();await page.screenshot({path:out+'-procedure-mobile.png'});
  // Fresh different syntactic construction, one real active caller-attested
  // development observation. No human annotation is simulated.
  await page.locator('#grounded-operator-sentence').fill('All pilots are artists.');await page.locator('#grounded-operator-form button[type=submit]').click();await contains('grounded-operator-result','syntactic candidates require attestation');
  await page.locator('#grounded-operator-result .sense-card button').first().click();await page.locator('#grounded-start-consent').check();await page.locator('#grounded-start').click();await contains('grounded-learning-result','inquiry no active operational program');
  await page.locator('#grounded-next').click();await contains('grounded-learning-result','The next distinguishing world');
  const r=(await page.locator('#grounded-restrictor').inputValue()).split(',').map(x=>x.trim()).filter(Boolean),s=(await page.locator('#grounded-scope').inputValue()).split(',').map(x=>x.trim()).filter(Boolean);
  await page.locator('#grounded-judgment').selectOption(String(r.every(x=>s.includes(x))));
  await page.locator('#grounded-source-kind').selectOption('authored_development_control');await page.locator('#grounded-source-id').fill('browser-dev-source');await page.locator('#grounded-measurement-id').fill('browser-grounded-measurement');await page.locator('#grounded-attestation').check();await page.locator('#grounded-persist').check();
  await page.locator('#grounded-operator-evidence-form button[value=observe]').click();await contains('grounded-learning-result','1 active development labels');
  await contains('grounded-status-result','1 active judgments');
  await overflow('grounding');
  // The graph copy contains the separate completed CLI development inquiry
  // on Every dog is an animal; exercise its bounded UI application and replay.
  await page.locator('#grounded-operator-sentence').fill('Every dog is an animal.');await page.locator('#grounded-operator-form button[type=submit]').click();await contains('grounded-operator-result','syntactic candidates require attestation');
  await page.locator('#grounded-operator-result .sense-card button').first().click();
  await page.locator('#grounded-universe').fill('a, b');await page.locator('#grounded-restrictor').fill('a, b');await page.locator('#grounded-scope').fill('a');
  await page.locator('#grounded-attestation').check();await page.locator('#grounded-apply-mode').selectOption('controlled_development');
  await page.locator('#grounded-apply').click();await contains('grounded-apply-result','conditional development prediction');
  await page.locator('#grounded-apply-verify').click();await contains('grounded-apply-result','Grounding and operational receipt replayed');
  await page.locator('#grounded-apply-mode').selectOption('caller_attested_scoped');await page.locator('#grounded-apply').click();await contains('grounded-apply-result','abstain unverified binding');
  await overflow('grounded-apply');
  await Promise.all(pending);if(errors.length)throw Error(errors.join('; '));
  await page.locator('#grounded-learning-result').scrollIntoViewIfNeeded();await page.screenshot({path:out+'-grounded-mobile.png'});
  const report={completeCatalog:true,interactiveProceduralFeedback:true,composedProcedureActivated:true,conditionalProgramApplication:true,currentProgramReceiptReplay:true,explicitRawCandidateSelection:true,groundedInteractiveActiveFeedback:true,controlledGroundedApplication:true,groundedOperationalReplay:true,developmentNotHumanBinding:true,mobileNoOverflow:true,pageErrors:errors};
  fs.writeFileSync(out+'.json',JSON.stringify(report,null,2));fs.writeFileSync(out+'-trace-private.json',JSON.stringify(trace,null,2));console.log('PASS actual A9j procedure and grounded-language Discover browser flow');
 }catch(e){if(page){console.error('UI state',(await page.locator('#status').innerText()),(await page.locator('#procedural-result').innerText()).slice(0,1200),(await page.locator('#grounded-learning-result').innerText()).slice(0,1200));await page.screenshot({path:out+'-failure.png'});fs.writeFileSync(out+'-trace-private.json',JSON.stringify(trace,null,2));}throw e}
 finally{if(browser)await browser.close();server.kill()}
})().catch(e=>{console.error(e);process.exit(1)});
