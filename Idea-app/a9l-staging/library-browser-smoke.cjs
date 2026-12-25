const {chromium}=require('playwright-core'), sparticuz=require('@sparticuz/chromium').default;
const cp=require('node:child_process'),fs=require('node:fs');
(async()=>{
 const engine=process.argv[2],db=process.argv[3],out=process.argv[4],server=cp.spawn(engine,[db,'web','8774'],{stdio:['ignore','pipe','pipe']});
 let browser,page,trace=[],pending=[];try{
  await new Promise(r=>setTimeout(r,1500));
  browser=await chromium.launch({executablePath:await sparticuz.executablePath(),args:sparticuz.args.filter(x=>x!=='--disable-web-security'),headless:true});
  page=await browser.newPage({viewport:{width:430,height:900}});
  const errors=[];page.on('pageerror',e=>errors.push(String(e)));
  page.on('response',r=>{pending.push((async()=>{if(r.status()>=400)console.error(r.status(),r.url(),(await r.text()).slice(0,250));
   if(!r.url().endsWith('/api'))return;
   const q=r.request().postDataJSON();if(!q||!(/^(procedure-|procedural-status|grounded-operator-propose)/.test(q.op)))return;
   trace.push({request:q,response:await r.json()});
  })().catch(e=>{errors.push(String(e))}))});
  await page.goto('http://127.0.0.1:8774');const ready=()=>page.waitForFunction(()=>document.getElementById('status').textContent.includes('Ready'),{},{timeout:180000});
  const contains=async(id,t)=>{await page.waitForFunction(({id,t})=>document.getElementById(id).textContent.includes(t),{id,t},{timeout:180000});await ready();console.log(t)};
  const overflow=async(tag)=>{if(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth))throw Error(tag+' page overflow')};
  await ready();await page.locator('button[data-tab=learn-operator]').click();
  await page.locator('#procedural-id').fill('a9j-canonical-comp-a');await page.locator('#procedural-status').click();await contains('procedural-result','Executable procedure');
  const formula=await page.locator('#procedural-result .math-expression').innerText();if(!formula.includes('∩')||formula.includes('"op"'))throw Error('mathematical formula not rendered');
  await page.locator('#library-inquiries-refresh').click();await contains('library-inquiry-inventory','a9j-canonical-comp-a');
  for(const id of ['a9j-canonical-comp-a','a9j-canonical-comp-b']){
   const card=page.locator('#library-inquiry-inventory .sense-card').filter({hasText:id});await card.locator('button').click()
  }
  await page.locator('#library-discover-form button[type=submit]').click();await contains('library-discover-result','repeated exact typed subtrees');
  const cards=page.locator('#library-discover-result .sense-card');let candidate=null;
  for(let i=0;i<await cards.count();i++){
   const x=cards.nth(i),f=await x.locator('.math-expression').innerText();
   if(f.startsWith('|')&&f.includes('∩')){candidate=x;break}
  }
  if(!candidate)throw Error('shared Nat proper subtree absent');
  await candidate.locator('button').click();await contains('library-status-result','Reusable definition');
  let root=await page.locator('#library-id').inputValue();if(!root.startsWith('proc-'))throw Error('promoted procedure ID absent');
  await page.locator('#library-template').click();await ready();
  let expr=JSON.parse(await page.locator('#library-expression').inputValue());if(expr.op!=='greater_than'||expr.left.id!==root)throw Error('typed wrapper template wrong');
  await page.locator('#library-compose-form button[type=submit]').click();await contains('library-status-result','Expanded expression');
  let first=await page.locator('#library-id').inputValue();if(first===root)throw Error('expected distinct content-addressed wrapper');
  await page.locator('#library-template').click();await ready();expr=JSON.parse(await page.locator('#library-expression').inputValue());if(expr.op!=='not'||expr.arg.id!==first)throw Error('transitive wrapper template wrong');
  await page.locator('#library-compose-form button[type=submit]').click();await contains('library-status-result','Expanded expression');
  let second=await page.locator('#library-id').inputValue();if(second===first||second===root)throw Error('expected distinct transitive wrapper');
  await page.locator('#library-world').fill(JSON.stringify({universe:['a','b','c'],restrictor:['a','b'],scope:['b','c'],complete_membership:true}));await page.locator('#library-apply-form button[type=submit]').click();await contains('library-apply-result','conditional bounded procedure result');
  if(!(await page.locator('#library-apply-result h3').innerText()).includes('False'))throw Error('wrong transitive negated result');
  await page.locator('#library-verify').click();await contains('library-apply-result','Current typed substitution receipt replayed');
  await page.locator('#library-world').fill(JSON.stringify({universe:['a','b','c','d','e'],restrictor:['a','b'],scope:['b'],complete_membership:true}));await page.locator('#library-apply-form button[type=submit]').click();await contains('library-apply-result','abstain outside verified finite domain');
  await page.locator('#library-verify').click();await contains('library-apply-result','Current typed substitution receipt replayed');
  await page.locator('#library-list-refresh').click();await contains('library-list-result','stored definitions');
  if(await page.locator('#library-list-result .sense-card').count()<3)throw Error('library inventory missing definitions');
  await overflow('library mobile');await page.locator('#library-status-result').scrollIntoViewIfNeeded();await page.screenshot({path:out+'-library-mobile.png'});
  await page.locator('#grounded-operator-sentence').fill('Every dog is an animal.');await page.locator('#grounded-operator-form button[type=submit]').click();await contains('grounded-operator-result','syntactic candidates require attestation');
  await page.locator('#grounded-operator-result .sense-card button').first().click();if(!(await page.locator('#grounded-construction-id').inputValue()).startsWith('gop-'))throw Error('grounded selector not set');
  await page.locator('#grounded-operator-sentence').fill('All pilots are artists.');
  if(await page.locator('#grounded-construction-id').inputValue())throw Error('stale construction was not cleared');
  if(!(await page.locator('#grounded-learning-result').innerText()).includes('Select a construction and load its current inquiry'))throw Error('stale status not cleared');
  await overflow('grounding mobile');
  await page.setViewportSize({width:1280,height:900});await page.locator('#library-status-result').scrollIntoViewIfNeeded();await overflow('library desktop');await page.screenshot({path:out+'-library-desktop.png'});
  await Promise.all(pending);if(errors.length)throw Error(errors.join('; '));
  const report={actualMathExpressionRendered:true,activeInquiryInventory:true,repeatedTypedSubtreeDiscovered:true,explicitPromotion:true,typedWrapperTemplate:true,transitiveWrapper:true,conditionalExactResult:true,currentReceiptReplay:true,outsideDomainAbstentionAndReplay:true,procedureInventory:true,staleGroundingSelectionCleared:true,mobileDesktopNoOverflow:true,pageErrors:errors};
  fs.writeFileSync(out+'.json',JSON.stringify(report,null,2));fs.writeFileSync(out+'-trace-private.json',JSON.stringify(trace,null,2));console.log('PASS actual A9l reusable library browser flow');
 }catch(e){if(page){console.error('UI state',(await page.locator('#status').innerText()),(await page.locator('#library-discover-result').innerText()).slice(0,900),(await page.locator('#library-status-result').innerText()).slice(0,900));await page.screenshot({path:out+'-failure.png'});fs.writeFileSync(out+'-trace-private.json',JSON.stringify(trace,null,2));}throw e}
 finally{if(browser)await browser.close();server.kill()}
})().catch(e=>{console.error(e);process.exit(1)});
