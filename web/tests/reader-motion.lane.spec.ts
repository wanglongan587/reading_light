import { test,expect,Page } from '@playwright/test';

// reader-motion lane: overlay enter/exit asymmetry, the scroll-driven ambient light, the
// discrete-step locate pulse and the reduced-motion page settle (DESIGN §6.3, R09 M2/M3/M7/M9).
const theme={paper:'#FAF6EA',text:'#353E35',accent:'#536A49',font:'serif',font_size:20,line_height:1.9,width:720,reduced_motion:false};
async function command(page:Page,value:object){await page.evaluate(value=>(window as any).glowReceive(value),value);}
async function open(page:Page,mode='scrolled',url='/book.epub',settings=theme){
 await page.goto('/index.html?session=test');
 // Same budget as the sibling lane specs (reader-css / reader-ts): a book with the embedded
 // 27.8 MB fonts under software GL can take well over the 5 s default before it reports `opened`.
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready')),{timeout:30000}).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url,theme:settings,mode});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened')),{timeout:60000}).toBeTruthy();
}
async function transitionsOf(page:Page,selector:string){
 return page.evaluate(sel=>{
  const cs=getComputedStyle(document.querySelector(sel)!);
  // cubic-bezier() values contain commas, so the list is split outside parentheses only.
  const splitList=(value:string)=>{
   const out:string[]=[];
   let depth=0;
   let current='';
   for(const ch of value){
    if(ch==='(')depth++;
    if(ch===')')depth--;
    if(ch===','&&depth===0){out.push(current.trim());current='';}
    else current+=ch;
   }
   if(current.trim())out.push(current.trim());
   return out;
  };
  const props=splitList(cs.transitionProperty);
  const durations=splitList(cs.transitionDuration);
  const easings=splitList(cs.transitionTimingFunction);
  const out:Record<string,{duration:string;easing:string}>={};
  props.forEach((prop,index)=>{
   out[prop]={duration:durations[index%durations.length],easing:easings[index%easings.length]};
  });
  return out;
 },selector);
}
async function metricsOf(page:Page){
 const cdp=await page.context().newCDPSession(page);
 await cdp.send('Performance.enable',{timeDomain:'timeTicks'});
 const read=async()=>Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m=>[m.name,m.value]));
 return read;
}
async function selectFirstParagraph(page:Page){
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const p=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(p);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
}

test('overlays declare exit parameters when closed and enter parameters when open',async({page})=>{
 await open(page);
 const tokens=await page.evaluate(()=>{
  const cs=getComputedStyle(document.documentElement);
  return {out:cs.getPropertyValue('--ease-out').trim(),move:cs.getPropertyValue('--ease-move').trim()};
 });
 expect(tokens.out).toBe('cubic-bezier(.22,1,.36,1)');
 expect(tokens.move).toBe('cubic-bezier(.2,0,.38,.9)');

 // Closed state = exit parameters: 100ms on an accelerating curve, transform/opacity only.
 for(const selector of ['#selection-pill','#footnote-card','#jump-back','#zen-bar','#zen-bottom-bar']){
  const closed=await transitionsOf(page,selector);
  expect(closed.opacity.duration,`${selector} closed opacity duration`).toBe('0.1s');
  expect(closed.opacity.easing,`${selector} closed opacity easing`).toBe('cubic-bezier(0.2, 0, 1, 0.9)');
  expect(closed.transform.duration,`${selector} closed transform duration`).toBe('0.1s');
  expect(closed.transform.easing,`${selector} closed transform easing`).toBe('cubic-bezier(0.2, 0, 1, 0.9)');
  for(const prop of Object.keys(closed)){
   expect(['opacity','transform','overlay','display'],`${selector} transitions ${prop}`).toContain(prop);
  }
 }

 // Open state = enter parameters: 140ms, opacity decelerates, displacement uses the move curve.
 await selectFirstParagraph(page);
 await expect(page.locator('#selection-pill')).toBeVisible();
 const pillOpen=await transitionsOf(page,'#selection-pill');
 expect(pillOpen.opacity.duration).toBe('0.14s');
 expect(pillOpen.opacity.easing).toBe('cubic-bezier(0.22, 1, 0.36, 1)');
 expect(pillOpen.transform.duration).toBe('0.14s');
 expect(pillOpen.transform.easing).toBe('cubic-bezier(0.2, 0, 0.38, 0.9)');
 await page.locator('#footnote-btn').click({force:true});
 await expect(page.locator('#footnote-card')).toBeVisible();
 const cardOpen=await transitionsOf(page,'#footnote-card');
 expect(cardOpen.opacity.duration).toBe('0.14s');
 expect(cardOpen.transform.easing).toBe('cubic-bezier(0.2, 0, 0.38, 0.9)');

 // The jump-back bar and the Zen bars take the same pair from their own visible state.
 await page.evaluate(()=>{
  const bar=document.querySelector<HTMLElement>('#jump-back')!;
  bar.hidden=false;
  bar.classList.add('is-visible');
  document.documentElement.dataset.focus='yes';
  document.documentElement.dataset.zenTop='yes';
  document.documentElement.dataset.zenBottom='yes';
 });
 const jumpBack=await transitionsOf(page,'#jump-back');
 expect(jumpBack.opacity.duration).toBe('0.14s');
 expect(jumpBack.transform.easing).toBe('cubic-bezier(0.2, 0, 0.38, 0.9)');
 for(const selector of ['#zen-bar','#zen-bottom-bar']){
  const shown=await transitionsOf(page,selector);
  expect(shown.opacity.duration,`${selector} shown opacity duration`).toBe('0.14s');
  expect(shown.transform.easing,`${selector} shown transform easing`).toBe('cubic-bezier(0.2, 0, 0.38, 0.9)');
 }
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('the ambient light is bound to a scroll timeline and does no work while the reader rests',async({page})=>{
 await open(page);
 const read=await metricsOf(page);
 const ambient=()=>page.evaluate(()=>{
  const el=document.querySelector('#ambient-light')!;
  const anims=document.getAnimations().filter(a=>(a.effect as any)?.target===el);
  const cs=getComputedStyle(el);
  return {
   count:anims.length,
   timelines:anims.map(a=>a.timeline?.constructor?.name??''),
   timeDriven:anims.filter(a=>a.timeline===document.timeline).length,
   animationName:cs.animationName,
   transform:cs.transform,
   branch:document.documentElement.dataset.ambient,
  };
 });
 const resting=await ambient();
 expect(resting.branch).toBe('scroll');
 expect(resting.count).toBe(1);
 expect(resting.timelines).toEqual(['ScrollTimeline']);
 expect(resting.timeDriven).toBe(0);
 const before=await read();
 await page.waitForTimeout(1500);
 const after=await read();
 expect(after.RecalcStyleCount-before.RecalcStyleCount).toBeLessThanOrEqual(2);
 expect(after.LayoutCount-before.LayoutCount).toBe(0);
 expect((await ambient()).transform).toBe(resting.transform);
 await page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  container.scrollTop=Math.round(container.scrollHeight*0.5);
 });
 await expect.poll(async()=>(await ambient()).transform).not.toBe(resting.transform);
});

test('a locate pulse costs a handful of style recalcs, not one per frame',async({page})=>{
 await open(page);
 const read=await metricsOf(page);
 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 const target=entries.at(-1)!;

 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:target.href,pulse:'希望像 一粒种子'});
 // The pulse lands only after the locate has displayed and rendered the target chapter, which
 // takes seconds under software GL with the embedded fonts (measured ~5.5s here), so it gets the
 // same budget as `opened` instead of the 5s default.
 await expect.poll(()=>page.evaluate(()=>(window as any).__glowDebug().pulse.count),{timeout:30000}).toBe(1);
 const applied=await read();
 await page.waitForTimeout(1700);
 const removed=await read();
 const timeline=await page.evaluate(()=>(window as any).__glowDebug().pulse as {mode:string;reason:string;appliedAt:number;removedAt:number|null;ticks:number;checks:number;steps:number});
 expect(timeline.mode).toBe('fade');
 expect(timeline.reason).toBe('animation-end');
 expect(timeline.ticks).toBeGreaterThan(0);
 expect(timeline.checks).toBeGreaterThan(0);
 expect((timeline.removedAt as number)-timeline.appliedAt).toBeGreaterThanOrEqual(1450);
 expect((timeline.removedAt as number)-timeline.appliedAt).toBeLessThanOrEqual(1600);
 // The whole pulse is five discrete changes (four alpha steps plus the removal), so the style
 // recalc count stays in single digits instead of following the ~90 frames it used to animate.
 const recalcs=removed.RecalcStyleCount-applied.RecalcStyleCount;
 const layouts=removed.LayoutCount-applied.LayoutCount;
 expect(recalcs,`pulse style recalcs ${recalcs}`).toBeLessThanOrEqual(12);
 expect(layouts,`pulse layouts ${layouts}`).toBeLessThanOrEqual(1);

 // The mark really does step down before it is removed (four discrete alpha steps).
 expect(timeline.steps,`steps applied ${timeline.steps}`).toBeGreaterThanOrEqual(2);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('the page settle is a small dissolve that survives reduced motion',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:false});
 const settle=()=>page.evaluate(()=>{
  const el=document.querySelector<HTMLElement>('#reader')!;
  const cs=getComputedStyle(el);
  return {settling:el.classList.contains('page-settling'),opacity:cs.opacity,duration:cs.transitionDuration,property:cs.transitionProperty,transform:cs.transform};
 });
 const resting=await settle();
 expect(resting.duration).toBe('0.06s');
 expect(resting.property).toBe('opacity');
 await page.evaluate(()=>document.querySelector('#reader')!.classList.add('page-settling'));
 const during=await settle();
 expect(Number(during.opacity)).toBeGreaterThanOrEqual(0.94);
 expect(during.transform).toBe(resting.transform);
 await page.evaluate(()=>document.querySelector('#reader')!.classList.remove('page-settling'));

 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,reduced_motion:true},mode:'scrolled'});
 await expect.poll(async()=>(await settle()).duration).toBe('0.05s');
 await page.evaluate(()=>document.querySelector('#reader')!.classList.add('page-settling'));
 const reduced=await settle();
 // The old settle was `transition:none` + opacity .88, i.e. one instant darkening of the page.
 expect(reduced.duration).toBe('0.05s');
 expect(Number(reduced.opacity)).toBeGreaterThanOrEqual(0.94);
 await page.evaluate(()=>document.querySelector('#reader')!.classList.remove('page-settling'));

 // A real page turn releases the class again instead of leaving the surface dimmed.
 await command(page,{version:1,session:'test',request_id:3,kind:'next'});
 await expect.poll(async()=>(await settle()).settling).toBe(false);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});
