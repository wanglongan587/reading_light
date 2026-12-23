import { test,expect,Page } from '@playwright/test';
const theme={paper:'#FAF6EA',text:'#353E35',accent:'#536A49',font:'serif',font_size:20,line_height:1.9,width:720,reduced_motion:true};
async function command(page:Page,value:object){await page.evaluate(value=>(window as any).glowReceive(value),value);}
async function open(page:Page,mode='scrolled',url='/book.epub',settings=theme){
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url,theme:settings,mode});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened'))).toBeTruthy();
}
async function eventCount(page:Page,kind:string){
 return page.evaluate(targetKind=>((window as any).__events??[]).filter((e:any)=>e.kind===targetKind).length,kind);
}
async function latestLocation(page:Page){
 return page.evaluate(()=>((window as any).__events??[]).filter((e:any)=>e.kind==='location').at(-1)??null);
}
async function waitForSettledAnimations(page:Page){
 await page.waitForFunction(()=>{
  if(document.querySelector('#reader.page-settling'))return false;
  const docs:Document[]=[document];
  for(const iframe of document.querySelectorAll('iframe')){
   try{
    if(iframe.contentDocument)docs.push(iframe.contentDocument);
   }catch{
    // Ignore detached or inaccessible frames
   }
  }
  return docs.every(doc=>{
   if(doc.fonts&&doc.fonts.status==='loading')return false;
   return doc
    .getAnimations()
    .filter(a=>a.timeline===doc.timeline&&a.effect?.getComputedTiming().endTime!==Infinity)
    .every(a=>a.playState!=='running');
  });
 });
}
async function resizeAndWaitForReflow(page:Page,width:number,height:number){
 await page.evaluate(({targetW,targetH})=>{
  const container=document.querySelector<HTMLElement>('.epub-container');
  (window as any).__glowResizeTargetLocCount=null;
  if(!container)throw new Error('Missing .epub-container before resize');
  const expectedW=`${targetW}px`;
  const expectedH=`${targetH}px`;
  const record=()=>{
   const count=((window as any).__events??[]).filter((e:any)=>e.kind==='location').length;
   (window as any).__glowResizeTargetLocCount=count+1;
  };
  if(container.style.width===expectedW&&container.style.height===expectedH){
   record();
   return;
  }
  const observer=new MutationObserver(()=>{
   if(container.style.width===expectedW&&container.style.height===expectedH){
    observer.disconnect();
    record();
   }
  });
  observer.observe(container,{attributes:true,attributeFilter:['style']});
 },{targetW:width,targetH:height});
 await page.setViewportSize({width,height});
 await expect.poll(()=>page.evaluate(()=>{
  const target=(window as any).__glowResizeTargetLocCount;
  if(typeof target!=='number')return false;
  return ((window as any).__events??[]).filter((e:any)=>e.kind==='location').length>=target;
 })).toBe(true);
 await waitForSettledAnimations(page);
}
// A bumped location-event count only proves that some relocation landed: the continuous view can
// still emit one more relocated event for the chapter it is leaving *after* the locate/restore
// relocation, so the newest event may carry the old chapter's CFI. Poll the emitted CFI itself
// (with a real progress value) so every assertion below reads the chapter the reader settled on.
async function waitForChapter4Location(page:Page,timeout=20000){
 await expect.poll(async()=>{
  const loc=await latestLocation(page);
  const progress=loc?.progress;
  const atChapter4=typeof loc?.cfi==='string'&&/^epubcfi\(\/6\/8!/.test(loc.cfi);
  const readable=typeof progress==='number'&&progress<1;
  return `cfi=${loc?.cfi??'<none>'} progress=${progress} atChapter4=${atChapter4} readable=${readable}`;
 },{timeout}).toContain('atChapter4=true readable=true');
 const loc=await latestLocation(page);
 expect(loc.cfi).toMatch(/^epubcfi\(\/6\/8!/);
 expect(loc.progress).toBeLessThan(1);
 return loc;
}
// A locate/configure is two-phase: the relocation event lands first, then the rendition finishes
// pinning the anchor (relocating/pendingReflow/pendingModeRemount). Ask for the restore verdict only
// once the reader reports it stopped settling, so the verdict below is the settled one.
async function waitForRestoreState(page:Page,preCfi:string,mode:string,timeout=20000){
 await expect.poll(async()=>{
  const check=await page.evaluate(([pre,m])=>(window as any).__glowCheckRestore(pre,m),[preCfi,mode]);
  return `settling=${check.settling} ok=${check.ok} sameChapter=${check.sameChapter} mode=${check.mode}/${check.expectedMode} manager=${check.manager} cfi=${check.cfi}`;
 },{timeout}).toContain('settling=false');
 return await page.evaluate(([pre,m])=>(window as any).__glowCheckRestore(pre,m),[preCfi,mode]);
}
test('real EPUB renders, exposes chapters, and selected text produces a located echo',async({page})=>{
 await open(page);
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(frame.locator('body')).toContainText('今天有些疲惫');
 await frame.evaluate(()=>{
  const p=document.querySelector('p')!;const range=document.createRange();range.selectNodeContents(p);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#echo')).toBeVisible();await page.locator('#echo').click();
 const event=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='echo'));
 expect(event.text).toContain('疲惫');expect(event.cfi).toMatch(/^epubcfi\(/);expect(event.session).toBe('test');
 expect(await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries.length)).toBe(2);
});
test('pagination, reflow and position restore keep the same passage',async({page})=>{
 await open(page,'paginated');
 const prevCfi=(await latestLocation(page))?.cfi;
 await command(page,{version:1,session:'test',request_id:2,kind:'next'});
 await expect.poll(async()=>(await latestLocation(page))?.cfi).toBeTruthy();
 await expect.poll(async()=>(await latestLocation(page))?.cfi).not.toBe(prevCfi);
 await waitForSettledAnimations(page);
 const cfi=await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1).cfi);
 expect(cfi).toMatch(/^epubcfi\(/);
 const locBeforeConfigure=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,font_size:24},mode:'scrolled'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeConfigure);
 const firstAfterConfigure=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(firstAfterConfigure.locator('body')).toHaveCSS('font-size','24px');
 await resizeAndWaitForReflow(page,570,680);
 const locBeforeLocate=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:4,kind:'locate',cfi});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeLocate);
 await waitForSettledAnimations(page);
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
 const ids=[...cfi.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]);
 const anchorId=ids.find(id=>/^p\d+$/.test(id));
 expect(anchorId).toBeTruthy();
 const first=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(first.locator('body')).toHaveCSS('font-size','24px');
 await expect.poll(async()=>{
  for(const frame of page.frames()){
   const visible=await frame.evaluate(id=>{
    const p=document.getElementById(id!);if(!p)return false;
    const rect=p.getBoundingClientRect();const outer=window.frameElement?.getBoundingClientRect();
    return !!outer&&outer.top+rect.bottom>0&&outer.top+rect.top<parent.innerHeight;
   },anchorId).catch(()=>false);
   if(visible)return true;
  }
  return false;
 }).toBe(true);
});
test('paged next crosses a chapter boundary after in-place reflow without blank frames',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:true});
 const locBefore=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,reduced_motion:true},mode:'paginated'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBefore);
 await waitForSettledAnimations(page);
 let crossed=false;
 for(let step=3;step<=62;step++){
  const locBeforeNext=await eventCount(page,'location');
  await command(page,{version:1,session:'test',request_id:step,kind:'next'});
  await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeNext);
  await waitForSettledAnimations(page);
  await expect(page.locator('#status')).toHaveText('');
  const info=await page.evaluate(()=>(window as any).__glowDebug());
  expect(info.failed).toBe(false);
  expect(info.iframeCount).toBeGreaterThan(0);
  let visible='';
  for(const frame of page.frames().filter(frame=>frame!==page.mainFrame())){
   visible=await frame.evaluate(()=>{
    const body=document.body;if(!body)return '';
    const rect=body.getBoundingClientRect();
    if(rect.width<=0||rect.height<=0)return '';
    return (body.textContent||'').trim();
   }).catch(()=> '');
   if(visible)break;
  }
  expect(visible.length).toBeGreaterThan(0);
  if(info.href.includes('c1.xhtml')||visible.includes('希望像一粒种子')){crossed=true;break;}
 }
 expect(crossed).toBe(true);
 expect(await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='error'))).toEqual([]);
});

test('resizing after a page turn does not jump back to the chapter start',async({page})=>{
 await open(page,'paginated');
 const prevCfi=(await latestLocation(page))?.cfi;
 await command(page,{version:1,session:'test',request_id:2,kind:'next'});
 await expect.poll(async()=>(await latestLocation(page))?.cfi).toBeTruthy();
 await expect.poll(async()=>(await latestLocation(page))?.cfi).not.toBe(prevCfi);
 await waitForSettledAnimations(page);
 const visible=async()=>{
  for(const frame of page.frames()){
   const text=await frame.evaluate(()=>{
    for(const p of document.querySelectorAll('p')){
     const rect=p.getBoundingClientRect();
     if(rect.bottom>0&&rect.top<innerHeight&&(p.textContent?.trim().length||0)>12)return p.textContent!.trim();
    }
    return '';
   }).catch(()=>'');
   if(text)return text;
  }
  return '';
 };
 const before=await visible();
 expect(before.length).toBeGreaterThan(12);
 await resizeAndWaitForReflow(page,820,640);
 expect(await visible()).toBe(before);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});
test('stale sessions and replayed commands cannot replace the current book',async({page})=>{
 await open(page);
 await command(page,{version:1,session:'old',request_id:999,kind:'open',url:'/missing.epub',theme});
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/missing.epub',theme});
 await command(page,{version:1,session:'test',request_id:2,kind:'search',query:'疲惫'});
 await expect.poll(()=>eventCount(page,'search')).toBe(1);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
 await expect(page.locator('#status')).toHaveText('');
});
test('closing and reopening restores a later page after initial layout settles',async({page})=>{
 await open(page,'paginated');
 for(let step=2;step<=5;step++){
  const previous=await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1)?.cfi);
  await command(page,{version:1,session:'test',request_id:step,kind:'next'});
  await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1)?.cfi)).not.toBe(previous);
 }
 await expect.poll(()=>latestLocation(page)).toMatchObject({cfi:expect.stringMatching(/^epubcfi\(/),progress:expect.any(Number)});
 await waitForSettledAnimations(page);
 const saved=await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1).cfi);
 const anchor=[...saved.matchAll(/\[(p\d+)\]/g)].at(-1)?.[1];
 expect(anchor).toBeTruthy();
 await page.reload();
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((event:any)=>event.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/book.epub',theme,mode:'paginated',cfi:saved});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((event:any)=>event.kind==='opened'))).toBeTruthy();
 await expect.poll(()=>latestLocation(page)).toMatchObject({cfi:expect.stringMatching(/^epubcfi\(/),progress:expect.any(Number)});
 await waitForSettledAnimations(page);
 const visible=await page.frames().find(frame=>frame.parentFrame()!==null)!.evaluate(id=>{
  const bounds=document.getElementById(id!)!.getBoundingClientRect();
  return bounds.right>0&&bounds.left<innerWidth&&bounds.bottom>0&&bounds.top<innerHeight;
 },anchor);
 expect(visible).toBe(true);
});
test('reader makes no external requests and reports a missing book',async({page,baseURL})=>{
 const allowedOrigin=new URL(baseURL!).origin;
 const external:string[]=[];page.on('request',r=>{if(/^https?:/.test(r.url())&&new URL(r.url()).origin!==allowedOrigin)external.push(r.url());});
 await open(page);expect(new URL(page.url()).origin).toBe(allowedOrigin);expect(external).toEqual([]);
 await command(page,{version:1,session:'test',request_id:2,kind:'open',url:'/missing.epub',theme});
 await expect(page.locator('#status')).toContainText('暂时没有打开');
});

test('clearing a selection prevents the keyboard shortcut from submitting old text',async({page})=>{
 await open(page);
 const frame=page.frames().find(frame=>frame.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const paragraph=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(paragraph);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  paragraph.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#echo')).toBeVisible();
 await page.keyboard.press('Escape');
 await expect.poll(()=>eventCount(page,'escape')).toBe(1);
 await expect(page.locator('#echo')).toBeHidden();
 await page.keyboard.press('Control+Enter');
 await waitForSettledAnimations(page);
 await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>resolve())));
 expect(await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='echo'))).toEqual([]);
});

test('a failed replacement book can be retried in the same reader session',async({page})=>{
 await open(page);
 await command(page,{version:1,session:'test',request_id:2,kind:'open',url:'/missing.epub',theme});
 await expect(page.locator('#status')).toContainText('暂时没有打开');
 await command(page,{version:1,session:'test',request_id:3,kind:'open',url:'/book.epub',theme});
 await expect(page.locator('#status')).toHaveText('');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='opened').length)).toBe(2);
 const frame=page.frames().find(frame=>frame.parentFrame()!==null)!;
 await expect(frame.locator('body')).toContainText('今天有些疲惫');
});

test('a valid chapter jump clears an earlier navigation failure',async({page})=>{
 await open(page);
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:'missing-chapter.xhtml'});
 await expect(page.locator('#status')).toContainText('暂时没有打开');
 await command(page,{version:1,session:'test',request_id:3,kind:'locate',href:'c0.xhtml'});
 await expect(page.locator('#status')).toHaveText('');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='opened').length)).toBe(2);
});

test('multi-chapter EPUB exposes its chapters and can navigate to a later chapter',async({page})=>{
 page.on('pageerror', error=>console.log('EXTERNAL_PAGE_ERROR',error.message));
 // Known Playwright frame-instrumentation artifact (issue #12): its injected
 // console/locator scripts are blocked by the sandboxed about:srcdoc book
 // frames. The app itself injects no scripts there; keep all other errors.
 page.on('console', message=>{if(message.type()==='error'&&!message.text().includes("Blocked script execution in 'about:srcdoc'"))console.log('EXTERNAL_CONSOLE',message.text());});
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/external.epub',theme,mode:'scrolled'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened'))).toBeTruthy();
 const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 expect(toc.length).toBeGreaterThan(3);
 const chapter=toc.find((entry:any)=>entry.label.includes('CHAPTER III')) || toc[3];
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:chapter.href});
 await expect.poll(async()=>{
  for(const frame of page.frames()){
   if(await frame.locator('body').textContent().then(text=>text?.replace(/\s+/g,' ').includes(chapter.label.replace(/\s+/g,' '))).catch(()=>false))return true;
  }
  return false;
 }).toBe(true);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('legacy full-screen spine EPUB opens and exposes its table of contents',async({page})=>{
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/external.epub',theme,mode:'scrolled'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened')),{timeout:15000}).toBeTruthy();
 await expect(page.locator('#status')).toHaveText('');
 const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc')?.entries||[]);
 expect(toc.length).toBeGreaterThan(3);
 await expect.poll(async()=>{
  for(const frame of page.frames()){
   const text=await frame.locator('body').textContent().catch(()=>null);
   if((text?.trim().length||0)>40)return true;
  }
  return false;
 }).toBe(true);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('a broken first spine item falls back to a readable navigation entry',async({page})=>{
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/broken-spine.epub',theme,mode:'scrolled'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened')),{timeout:15000}).toBeTruthy();
 const events=await page.evaluate(()=>(window as any).__events);
 expect(events.find((e:any)=>e.kind==='toc').entries.length).toBeGreaterThan(3);
 expect(events.filter((e:any)=>e.kind==='error')).toEqual([]);
 await expect(page.locator('#status')).toHaveText('');
});

test('theme changes are applied to existing chapter documents without losing text',async({page})=>{
 await open(page);
 const first=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(first.locator('body')).toContainText('今天有些疲惫');
 const night={...theme,paper:'#202923',text:'#E5E7D9',font_size:22,accent:'#B4C99D'};
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:night,mode:'paginated'});
 await expect.poll(async()=>{
  for(const frame of page.frames()){
   if(await frame.locator('body').evaluate((el,expected)=>{
    const paragraph=el.querySelector('p');
    return getComputedStyle(el).backgroundColor==='rgb(32, 41, 35)'
     &&getComputedStyle(el).fontSize==='22px'
     &&!!paragraph
     &&getComputedStyle(paragraph).color===expected;
   },`rgb(229, 231, 217)`).catch(()=>false))return true;
  }
  return false;
 }).toBe(true);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('front matter is skipped when no reading position has been saved',async({page})=>{
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/frontmatter.epub',theme,mode:'scrolled'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened'))).toBeTruthy();
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(frame.locator('body')).toContainText('正文从这里开始');
 await expect(frame.locator('body')).not.toContainText('前置页不应作为第一阅读页');
});

test('missing initial chapter recovers without reporting a fatal reader error',async({page})=>{
 await page.goto('/index.html?session=test');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((event:any)=>event.kind==='ready'))).toBeTruthy();
 await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/broken-chapter.epub',theme,mode:'paginated'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((event:any)=>event.kind==='opened')),{timeout:6000}).toBeTruthy();
 expect(await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='error'))).toEqual([]);
 await expect(page.locator('#status')).toHaveText('');
});

test('reduced motion setting controls animations inside the book',async({page})=>{
 await open(page,'scrolled','/animation.epub',{...theme,reduced_motion:false});
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 const paragraph=frame.locator('p').first();
 await expect.poll(()=>paragraph.evaluate(p=>getComputedStyle(p).animationName)).toBe('glow-pulse');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,reduced_motion:true},mode:'scrolled'});
 await expect.poll(()=>paragraph.evaluate(p=>getComputedStyle(p).animationName)).toBe('none');
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,reduced_motion:false},mode:'scrolled'});
 await expect.poll(()=>paragraph.evaluate(p=>getComputedStyle(p).animationName)).toBe('glow-pulse');
});

test('whole-book search returns a locatable excerpt',async({page})=>{
 await open(page);
 await command(page,{version:1,session:'test',request_id:2,kind:'search',query:'疲惫'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.find((event:any)=>event.kind==='search')?.results.length||0)).toBeGreaterThan(0);
 const hit=await page.evaluate(()=>(window as any).__events.find((event:any)=>event.kind==='search').results[0]);
 expect(hit.excerpt).toContain('疲惫');
 expect(hit.cfi).toMatch(/^epubcfi\(/);
 expect(hit.chapter.length).toBeGreaterThan(0);
 await command(page,{version:1,session:'test',request_id:3,kind:'locate',cfi:hit.cfi});
 await expect(page.locator('#status')).toHaveText('');
 expect(await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='error'))).toEqual([]);
});

test('highlights can be applied and removed without reloading the book',async({page})=>{
 page.on('pageerror',error=>console.log('HIGHLIGHT_PAGE_ERROR',error.message));
 await open(page);
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const paragraph=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(paragraph);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  paragraph.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await page.locator('#echo').click();
 const echo=await page.evaluate(()=>(window as any).__events.find((event:any)=>event.kind==='echo'));
 await command(page,{version:1,session:'test',request_id:2,kind:'highlight',highlight:{id:'highlight-1',cfi:echo.cfi,text:echo.text}});
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(1);
 await command(page,{version:1,session:'test',request_id:3,kind:'unhighlight',cfi:echo.cfi});
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(0);
});

test('saved highlights are restored when a book is reopened',async({page})=>{
 await open(page);
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const paragraph=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(paragraph);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  paragraph.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await page.locator('#echo').click();
 const echo=await page.evaluate(()=>(window as any).__events.find((event:any)=>event.kind==='echo'));
 await command(page,{version:1,session:'test',request_id:2,kind:'open',url:'/book.epub',theme,mode:'scrolled',highlights:[{id:'saved-1',cfi:echo.cfi,text:echo.text}]});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='opened').length)).toBe(2);
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(1);
});

test('reading progress advances as the reader moves to a later chapter',async({page})=>{
 await open(page,'scrolled','/external.epub');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1)?.progress),{timeout:20000}).toEqual(expect.any(Number));
 const before=await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1).progress);
 expect(await page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1).chapter.length)).toBeGreaterThan(0);
 expect(before).toBeGreaterThanOrEqual(0);
 const entries=await page.evaluate(()=>(window as any).__events.find((event:any)=>event.kind==='toc').entries);
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:entries.at(-1).href});
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((event:any)=>event.kind==='location').at(-1)?.progress)).toBeGreaterThan(before);
});

test('floating pill supports two-stage ink highlight, margin markers, 112-entry offline footnote, Ctrl+F and warm filter',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',reduced_motion:false,warm_filter:true});
 await expect(page.locator('html')).toHaveAttribute('data-warm-filter','yes');
 expect(await page.evaluate(()=>(window as any).__glowDebug().offlineDictCount)).toBe(112);
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 const selectFirst=()=>frame.evaluate(()=>{
  const p=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(p);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });

 // Tier 1 strictly exposes 3 groups: 4 ink dots, offline footnote, and margin echo (no #note-btn / #copy-btn)
 await selectFirst();
 await expect(page.locator('#selection-pill')).toBeVisible();
 await expect(page.locator('#note-btn')).toHaveCount(0);
 await expect(page.locator('#copy-btn')).toHaveCount(0);
 await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','true');
 await page.locator('.hl-dot[data-color="rose"]').click();
 await expect(page.locator('#selection-pill')).toBeHidden();
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(1);
 await expect(page.locator('#margin-markers .margin-mark[data-color="rose"]')).toHaveCount(1);
 const hlEvent=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='highlight'));
 expect(hlEvent.color).toBe('rose');
 expect(hlEvent.open_note).toBe(false);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='echo'))).toEqual([]);

 // Clicking the thin right-margin color marker enters Tier 2 (emits echo for persisted highlight)
 await page.locator('#margin-markers .margin-mark[data-color="rose"]').click();
 await expect.poll(()=>eventCount(page,'echo')).toBe(1);
 const markerEcho=await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='echo').at(-1));
 expect(markerEcho.cfi).toBe(hlEvent.cfi);
 expect(markerEcho.text).toContain('疲惫');

 // Offline 112-entry paper-margin footnote opens in-place with zero IPC and closes first on Escape
 await frame.evaluate(()=>{
  const span=document.createElement('p');
  span.id='fn-probe';
  span.textContent='复行数十步，豁然开朗。';
  document.body.prepend(span);
  const range=document.createRange();range.selectNodeContents(span);
  const sel=getSelection()!;sel.removeAllRanges();sel.addRange(range);
  span.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','false');
 const fnEventsBefore=await eventCount(page,'footnote');
 await page.locator('#footnote-btn').click();
 await expect(page.locator('#footnote-card')).toBeVisible();
 await expect(page.locator('#fn-headword')).toHaveText('豁然开朗');
 expect(await eventCount(page,'footnote')).toBe(fnEventsBefore);
 const escBefore=await eventCount(page,'escape');
 await page.keyboard.press('Escape');
 await expect(page.locator('#footnote-card')).toBeHidden();
 await expect(page.locator('#selection-pill')).toBeVisible();
 expect(await eventCount(page,'escape')).toBe(escBefore);
 await page.keyboard.press('Escape');
 await expect(page.locator('#selection-pill')).toBeHidden();

 // Ctrl+K and Ctrl+F inside book iframe forward palette and search commands to native host
 await frame.locator('p').first().click();
 await page.keyboard.press('Control+k');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.some((e:any)=>e.kind==='palette'))).toBe(true);
 await page.keyboard.press('Control+f');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.some((e:any)=>e.kind==='zen_action'&&e.action==='search'))).toBe(true);

 // Zen edge hysteresis: top trigger stays active across mouseleave onto toolbar, clears in center band
 await page.mouse.move(300, 18);
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='edge').at(-1)?.text)).toBe('top');
 await page.evaluate(()=>document.dispatchEvent(new MouseEvent('mouseleave')));
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='edge').at(-1)?.text)).toBe('top');
 await page.mouse.move(300, 260);
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='edge').at(-1)?.text)).toBe('none');

 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,reduced_motion:true,warm_filter:false},mode:'scrolled'});
 await expect(page.locator('html')).toHaveAttribute('data-reduced-motion','yes');
 await expect(page.locator('html')).toHaveAttribute('data-warm-filter','no');
});

test('slice3b: CSS-variable typography adjustments preserve iframe DOM without blank reflow frames or CFI drift',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,font_size:19,line_height:1.85,width:680,reduced_motion:true});
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await page.evaluate(()=>{
  const readerEl=document.querySelector('#reader')!;
  (window as any).__removedIframes=0;
  const obs=new MutationObserver((records)=>{
   for(const r of records){
    for(const n of r.removedNodes){
     if(n instanceof HTMLIFrameElement||(n instanceof HTMLElement&&n.querySelector('iframe'))){
      (window as any).__removedIframes++;
     }
    }
   }
  });
  obs.observe(readerEl,{childList:true,subtree:true});
 });
 const locBefore=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,font_size:24,line_height:2.1,width:760,reduced_motion:true},mode:'scrolled'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBefore);
 await expect(frame.locator('body')).toHaveCSS('font-size','24px');
 await expect(frame.locator('body')).toHaveCSS('max-width','760px');
 expect(await page.evaluate(()=>(window as any).__removedIframes)).toBe(0);
 const latest=await latestLocation(page);
 expect(latest?.cfi).toMatch(/^epubcfi\(/);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error'))).toEqual([]);
});

test('miyazaki themes apply healing palettes and dark lantern blending cleanly',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'totoro',paper:'#F9FCF6',text:'#1F3626',accent:'#3D7A52'});
 await expect(page.locator('html')).toHaveAttribute('data-theme','totoro');
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(frame.locator('body')).toHaveCSS('background-color','rgb(249, 252, 246)');
 await expect(frame.locator('p').first()).toHaveCSS('color','rgb(31, 54, 38)');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,id:'spirited',paper:'#FFF9F5',text:'#3B2427',accent:'#B84B42'},mode:'scrolled'});
 await expect(page.locator('html')).toHaveAttribute('data-theme','spirited');
 await expect(frame.locator('body')).toHaveCSS('background-color','rgb(255, 249, 245)');
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,id:'lantern',paper:'#201B26',text:'#F5E9D6',accent:'#E69F52',warm_filter:true},mode:'scrolled'});
 await expect(page.locator('html')).toHaveAttribute('data-theme','lantern');
 await expect(page.locator('html')).toHaveAttribute('data-warm-filter','yes');
 await expect(frame.locator('body')).toHaveCSS('background-color','rgb(32, 27, 38)');
 await expect(frame.locator('p').first()).toHaveCSS('color','rgb(245, 233, 214)');
 await expect.poll(()=>page.locator('#paper-vignette').evaluate(el=>getComputedStyle(el).boxShadow)).toContain('inset');
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error'))).toEqual([]);
});

test('zen bars are inert outside focus mode, keyboard accessible in focus mode, and only buttons intercept pointers',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',focus_mode:false,book_title:'测试样书',locale:'zh-CN'});
 // Outside focus mode, Zen bars must be hidden & inert so Tab+Enter cannot fire hidden Zen actions
 await expect(page.locator('#zen-bar')).toBeHidden();
 await expect(page.locator('#zen-bar')).toHaveAttribute('inert','');
 await expect(page.locator('#zen-bottom-bar')).toBeHidden();
 await expect(page.locator('#zen-bottom-bar')).toHaveAttribute('inert','');
 await page.keyboard.press('Tab');
 await page.keyboard.press('Enter');
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='zen_action'))).toEqual([]);

 // Enter focus mode: reader box size stays identical (zero reflow)
 const sizeBefore=await page.locator('#reader').boundingBox();
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,id:'forest',focus_mode:true,book_title:'测试样书',locale:'zh-CN'},mode:'scrolled'});
 await expect(page.locator('html')).toHaveAttribute('data-focus','yes');
 await expect(page.locator('#zen-bar')).not.toHaveAttribute('inert','');
 await expect(page.locator('#zen-bottom-bar')).not.toHaveAttribute('inert','');

 // Keyboard Tab / F6 reveals the Zen bar via :focus-within and Enter emits a valid zen_action
 await page.keyboard.press('F6');
 await expect.poll(()=>page.evaluate(()=>(document.activeElement as HTMLElement)?.dataset.zenAction)).toBe('toc');
 await expect.poll(()=>page.locator('#zen-bar').evaluate(el=>getComputedStyle(el).opacity)).toBe('1');
 await page.keyboard.press('Enter');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='zen_action').at(-1)?.action)).toBe('toc');
 await page.evaluate(()=>(document.activeElement as HTMLElement)?.blur());

 // Hover top edge: buttons are hit-testable/clickable, while metadata (#zen-title) passes pointer through to EPUB iframe
 await page.mouse.move(300,18);
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','yes');
 const sizeAfter=await page.locator('#reader').boundingBox();
 expect(sizeAfter).toEqual(sizeBefore);

 const topHit=await page.evaluate(()=>{
  const titleRect=document.querySelector('#zen-title')!.getBoundingClientRect();
  const btn=document.querySelector<HTMLButtonElement>('#zen-bar .zen-btn[data-zen-action="search"]')!;
  const btnRect=btn.getBoundingClientRect();
  const atTitle=document.elementFromPoint(titleRect.left+titleRect.width/2,titleRect.top+titleRect.height/2);
  const atBtn=document.elementFromPoint(btnRect.left+btnRect.width/2,btnRect.top+btnRect.height/2);
  return {
   titleHitId:atTitle?.id||'',
   titleHitTag:atTitle?.tagName||'',
   btnHitAction:(atBtn as HTMLElement|null)?.dataset.zenAction||'',
  };
 });
 expect(topHit.titleHitId).not.toBe('zen-title');
 expect(topHit.titleHitId).not.toBe('zen-bar');
 expect(topHit.btnHitAction).toBe('search');
 await page.locator('#zen-bar .zen-btn[data-zen-action="search"]').click();
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='zen_action').at(-1)?.action)).toBe('search');

 // Bottom edge: #zen-pct passes through while prev/next buttons remain clickable
 const vp=page.viewportSize()!;
 await page.mouse.move(300,vp.height-16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-bottom','yes');
 const bottomHit=await page.evaluate(()=>{
  const pctRect=document.querySelector('#zen-pct')!.getBoundingClientRect();
  const nextBtn=document.querySelector<HTMLButtonElement>('#zen-bottom-bar .zen-btn[data-zen-action="next"]')!;
  const btnRect=nextBtn.getBoundingClientRect();
  const atPct=document.elementFromPoint(pctRect.left+pctRect.width/2,pctRect.top+pctRect.height/2);
  const atBtn=document.elementFromPoint(btnRect.left+btnRect.width/2,btnRect.top+btnRect.height/2);
  return {
   pctHitId:atPct?.id||'',
   btnHitAction:(atBtn as HTMLElement|null)?.dataset.zenAction||'',
  };
 });
 expect(bottomHit.pctHitId).not.toBe('zen-pct');
 expect(bottomHit.pctHitId).not.toBe('zen-bottom-bar');
 expect(bottomHit.btnHitAction).toBe('next');
});

test('zen edge re-entry works after mouseleave and focus toggle, reduced-motion disables zen-btn transitions, and locale updates aria-labels',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',focus_mode:true,reduced_motion:true,locale:'en-US'});
 const vp=page.viewportSize()!;

 // Bilingual accessible names & visible labels (EN -> ZH -> EN)
 await expect(page.locator('#zen-bar')).toHaveAttribute('aria-label','Focus mode toolbar');
 await expect(page.locator('#zen-bottom-bar')).toHaveAttribute('aria-label','Focus navigation bar');
 await expect(page.locator('#zen-bar .zen-btn[data-zen-action="toc"]')).toHaveText('TOC');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,id:'forest',focus_mode:true,reduced_motion:true,locale:'zh-CN'},mode:'scrolled'});
 await expect(page.locator('#zen-bar')).toHaveAttribute('aria-label','专注模式工具栏');
 await expect(page.locator('#zen-bottom-bar')).toHaveAttribute('aria-label','专注翻页栏');
 await expect(page.locator('#zen-bar .zen-btn[data-zen-action="toc"]')).toHaveText('目录');

 // Top edge -> mouseleave -> re-enter same top edge must re-reveal the bar
 await page.mouse.move(300,16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','yes');
 await page.evaluate(()=>document.dispatchEvent(new MouseEvent('mouseleave')));
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','no');
 await page.mouse.move(300,16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','yes');

 // Reduced motion disables .zen-btn transition duration & press scale transform
 const btnAnim=await page.locator('#zen-bar .zen-btn[data-zen-action="toc"]').evaluate(el=>{
  const cs=getComputedStyle(el);
  return {transitionDuration:cs.transitionDuration};
 });
 expect(btnAnim.transitionDuration).toBe('0s');

 // Bottom edge -> mouseleave -> re-enter same bottom edge
 await page.mouse.move(300,vp.height-16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-bottom','yes');
 await page.evaluate(()=>document.dispatchEvent(new MouseEvent('mouseleave')));
 await expect(page.locator('html')).toHaveAttribute('data-zen-bottom','no');
 await page.mouse.move(300,vp.height-16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-bottom','yes');

 // Exit focus -> re-enter focus -> re-enter top edge
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,id:'forest',focus_mode:false,reduced_motion:true,locale:'en-US'},mode:'scrolled'});
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','no');
 await expect(page.locator('html')).toHaveAttribute('data-zen-bottom','no');
 await command(page,{version:1,session:'test',request_id:4,kind:'configure',theme:{...theme,id:'forest',focus_mode:true,reduced_motion:true,locale:'en-US'},mode:'scrolled'});
 await page.mouse.move(300,16);
 await expect(page.locator('html')).toHaveAttribute('data-zen-top','yes');
});

test('cancelling a whole-book search via configure or keyboard notifies host with search_id and avoids stale results',async({page})=>{
 await open(page,'paginated','/external.epub');
 const beforeCfi=(await latestLocation(page))?.cfi;
 const tocCount=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc')?.entries.length||0);
 expect(tocCount).toBeGreaterThan(3);

 // 1. Host configure command cancels an in-flight search synchronously and emits cancelled:true with matching search_id
 const parsedOnConfigure=await page.evaluate(async(t)=>{
  let count=0;
  const orig=DOMParser.prototype.parseFromString;
  DOMParser.prototype.parseFromString=function(str:string,type:DOMParserSupportedType){
   count++;
   return orig.call(this,str,type);
  };
  try{
   const recv=(window as any).glowReceive;
   recv({version:1,session:'test',request_id:2,kind:'search',query:'zzzz-never-present-token-999',search_id:101});
   await Promise.resolve();
   recv({version:1,session:'test',request_id:3,kind:'configure',theme:{...t,font_size:22},mode:'paginated'});
   await new Promise(r=>setTimeout(r,200));
   return count;
  }finally{
   DOMParser.prototype.parseFromString=orig;
  }
 },theme);
 expect(parsedOnConfigure).toBeLessThan(tocCount);
 const cancel101=await page.evaluate(()=>((window as any).__events??[]).filter((e:any)=>e.kind==='search'&&e.search_id===101));
 expect(cancel101).toHaveLength(1);
 expect(cancel101[0].cancelled).toBe(true);
 expect(cancel101[0].results).toEqual([]);

 // 2. Keyboard ArrowRight inside reader also cancels an in-flight search, notifies host, and turns page
 await page.evaluate(async()=>{
  const recv=(window as any).glowReceive;
  recv({version:1,session:'test',request_id:4,kind:'search',query:'zzzz-never-present-token-888',search_id:102});
  await Promise.resolve();
  document.dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowRight',bubbles:true,cancelable:true}));
 });
 await expect.poll(async()=>(await latestLocation(page))?.cfi,{timeout:5000}).not.toBe(beforeCfi);
 await waitForSettledAnimations(page);
 const cancel102=await page.evaluate(()=>((window as any).__events??[]).filter((e:any)=>e.kind==='search'&&e.search_id===102));
 expect(cancel102).toHaveLength(1);
 expect(cancel102[0].cancelled).toBe(true);
 expect(cancel102[0].results).toEqual([]);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error'))).toEqual([]);
});

test('hidden reflow mid-chapter verifies real WebView mode, manager, CFI range, and anchor preservation',async({page})=>{
 await open(page,'paginated','/book.epub');
 // Advance 3 pages into the chapter so preCfi is well past page 1
 for(let req=2;req<=4;req++){
  const prev=(await latestLocation(page))?.cfi;
  await command(page,{version:1,session:'test',request_id:req,kind:'next'});
  await expect.poll(async()=>(await latestLocation(page))?.cfi).not.toBe(prev);
 }
 await waitForSettledAnimations(page);
 const preCfi=(await latestLocation(page))?.cfi;
 expect(preCfi).toMatch(/\[p\d+\]/);

 // Simulate SW_HIDE (document.hidden === true), switch paginated -> scrolled + font_size 22
 await page.evaluate(()=>{
  Object.defineProperty(document,'hidden',{configurable:true,get:()=>true});
 });
 const locBeforeHidden=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:5,kind:'configure',theme:{...theme,font_size:22},mode:'scrolled'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__glowDebug())).toMatchObject({
  hidden:true,
  pendingReflow:true,
  pendingModeRemount:true,
 });
 expect(await eventCount(page,'location')).toBe(locBeforeHidden);

 // Restore visibility and verify real WebView mode, manager, CFI range, and passage anchor
 await page.evaluate(()=>{
  Object.defineProperty(document,'hidden',{configurable:true,get:()=>false});
  document.dispatchEvent(new Event('visibilitychange'));
 });
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeHidden);
 await waitForSettledAnimations(page);
 const restoreScrolled=await page.evaluate(cfi=>(window as any).__glowCheckRestore(cfi,'scrolled'),preCfi);
 expect(restoreScrolled.ok).toBe(true);
 expect(restoreScrolled.mode).toBe('scrolled');
 expect(restoreScrolled.manager).toBe('continuous');
 expect(restoreScrolled.endCfi).toMatch(/^epubcfi\(/);
 expect(restoreScrolled.anchorVisible||restoreScrolled.inCfiRange||restoreScrolled.adjacentPage).toBe(true);

 // Now verify the reverse direction (scrolled -> paginated) while hidden preserves the anchor too
 const preCfi2=(await latestLocation(page))?.cfi;
 await page.evaluate(()=>{
  Object.defineProperty(document,'hidden',{configurable:true,get:()=>true});
 });
 const locBeforeHidden2=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:6,kind:'configure',theme:{...theme,font_size:20},mode:'paginated'});
 await expect.poll(()=>page.evaluate(()=>(window as any).__glowDebug())).toMatchObject({
  hidden:true,
  pendingReflow:true,
  pendingModeRemount:true,
 });
 expect(await eventCount(page,'location')).toBe(locBeforeHidden2);
 await page.evaluate(()=>{
  Object.defineProperty(document,'hidden',{configurable:true,get:()=>false});
  document.dispatchEvent(new Event('visibilitychange'));
 });
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeHidden2);
 await waitForSettledAnimations(page);
 const restorePaginated=await page.evaluate(cfi=>(window as any).__glowCheckRestore(cfi,'paginated'),preCfi2);
 expect(restorePaginated.ok).toBe(true);
 expect(restorePaginated.mode).toBe('paginated');
 expect(restorePaginated.manager).toBe('default');
 expect(restorePaginated.endCfi).toMatch(/^epubcfi\(/);
 expect(restorePaginated.anchorVisible||restorePaginated.inCfiRange||restorePaginated.adjacentPage).toBe(true);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error'))).toEqual([]);
});

test('phase4: color-scheme sync, semantic progress, tabular-nums, popover keyboard selection, hit targets, toolbar roving focus, and blockquote preservation',async({page})=>{
 await open(page,'paginated','/book.epub',{...theme,id:'paper',paper:'#F4ECE0',text:'#261F18',accent:'#8E4F24',focus_mode:true,reduced_motion:true,locale:'zh-CN',book_title:'测试书名'});

 // 1. Meta color-scheme + light/dark sync on :root and EPUB iframe
 await expect(page.locator('meta[name="color-scheme"]')).toHaveAttribute('content','light dark');
 expect(await page.evaluate(()=>getComputedStyle(document.documentElement).colorScheme)).toBe('light');
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 expect(await frame.evaluate(()=>getComputedStyle(document.documentElement).colorScheme)).toBe('light');

 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,id:'night',paper:'#14161A',text:'#E4DDD3',accent:'#D97745',focus_mode:true,reduced_motion:true,locale:'zh-CN',book_title:'测试书名'},mode:'paginated'});
 expect(await page.evaluate(()=>document.documentElement.style.colorScheme)).toBe('dark');
 expect(await frame.evaluate(()=>document.documentElement.style.colorScheme)).toBe('dark');

 // 2. Semantic <progress> + tabular-nums + localized iframe title + pre/code/blockquote background preservation
 // The whole-book progress has exactly one home: the host footer. The reading surface keeps no
 // second indicator (DESIGN §1.2 / AGENTS §5.2).
 await expect(page.locator('progress#reading-progress')).toHaveCount(0);
 const pctNum=await page.locator('#zen-pct').evaluate(el=>getComputedStyle(el).fontVariantNumeric);
 expect(pctNum).toContain('tabular-nums');
 await expect(page.locator('#reader iframe').first()).toHaveAttribute('title',/测试书名/);
 const codeBgPreserved=await frame.evaluate(()=>{
  const bq=document.createElement('blockquote');
  bq.style.backgroundColor='rgb(36, 48, 60)';
  bq.textContent='Quoted code block';
  document.body.appendChild(bq);
  return getComputedStyle(bq).backgroundColor;
 });
 expect(codeBgPreserved).toBe('rgb(36, 48, 60)');

 // 3. Popover #selection-pill opens from debounced selectionchange (no mouseup), separator ARIA, >= 28px dot targets, polite live feedback
 await expect(page.locator('#selection-pill')).toHaveAttribute('popover','manual');
 await expect(page.locator('#selection-pill')).toHaveAttribute('focusgroup','toolbar wrap');
 await expect(page.locator('#selection-pill .pill-sep')).toHaveAttribute('role','separator');
 await expect(page.locator('#selection-pill .pill-sep')).toHaveAttribute('aria-orientation','vertical');

 await frame.evaluate(()=>{
  const p=document.querySelector('p')!;
  const range=document.createRange();
  range.selectNodeContents(p);
  const sel=getSelection()!;
  sel.removeAllRanges();
  sel.addRange(range);
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 const dotBox=await page.locator('.hl-dot').first().boundingBox();
 expect(dotBox).not.toBeNull();
 expect(dotBox!.width).toBeGreaterThanOrEqual(28);
 expect(dotBox!.height).toBeGreaterThanOrEqual(28);

 await page.locator('.hl-dot[data-color="amber"]').click();
 await expect(page.locator('#selection-pill')).toBeHidden();
 await expect(page.locator('#live-feedback')).toHaveText('已留下划线');

 // 4. Role="toolbar" roving focus inside #zen-bar does not flip paginated pages
 const beforeCfi=(await latestLocation(page))?.cfi;
 const tocBtn=page.locator('#zen-bar .zen-btn[data-zen-action="toc"]');
 await tocBtn.focus();
 await expect(tocBtn).toBeFocused();
 await page.keyboard.press('ArrowRight');
 await expect(page.locator('#zen-bar .zen-btn[data-zen-action="search"]')).toBeFocused();
 await page.keyboard.press('ArrowLeft');
 await expect(tocBtn).toBeFocused();
 expect((await latestLocation(page))?.cfi).toBe(beforeCfi);
});

test('phase4: en-US locale exposes localized progress, iframe title, live feedback, and zero Chinese in error alerts',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',locale:'en-US',reduced_motion:true,book_title:'Test Book'});
 await expect(page.locator('html')).toHaveAttribute('lang','en-US');
 await expect(page.locator('progress')).toHaveCount(0);
 await expect(page.locator('#reader iframe').first()).toHaveAttribute('title',/Test Book/);

 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const p=document.querySelector('p')!;
  const range=document.createRange();
  range.selectNodeContents(p);
  const sel=getSelection()!;
  sel.removeAllRanges();
  sel.addRange(range);
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 await expect(page.locator('#echo')).toHaveText('Echo');
 await expect(page.locator('#footnote-btn')).toHaveText('Footnote');
 await page.locator('.hl-dot[data-color="sage"]').click();
 await expect(page.locator('#live-feedback')).toHaveText('Highlight saved');

 await command(page,{version:1,session:'test',request_id:2,kind:'open',url:'/missing.epub',theme:{...theme,id:'forest',locale:'en-US',reduced_motion:true},mode:'scrolled'});
 await expect(page.locator('#status')).toHaveAttribute('role','alert');
 await expect(page.locator('#status')).toContainText('Could not open this page right now');
 const statusText=await page.locator('#status').innerText();
 expect(statusText).not.toMatch(/[\u4e00-\u9fff]/);
});

async function startFrameProbe(page:Page){
 await page.evaluate(()=>{
  const reader=document.querySelector('#reader')!;
  const iframes=Array.from(reader.querySelectorAll('iframe'));
  iframes.forEach((f,idx)=>{if(!f.dataset.probeUid)f.dataset.probeUid=`orig-${idx}`;});
  (window as any).__s04Probe={
   initialUids:iframes.map(f=>f.dataset.probeUid),
   removedIframes:0,
   frames:[] as Array<{t:number;iframeCount:number;uids:string[];visibleTextRects:number}>,
   running:true,
  };
  const obs=new MutationObserver(recs=>{
   for(const r of recs){
    for(const n of r.removedNodes){
     if(n instanceof HTMLIFrameElement||(n instanceof HTMLElement&&n.querySelector('iframe'))){
      (window as any).__s04Probe.removedIframes++;
     }
    }
   }
  });
  obs.observe(reader,{childList:true,subtree:true});
  (window as any).__s04Obs=obs;
  const sample=()=>{
   const p=(window as any).__s04Probe;
   if(!p?.running)return;
   const curFrames=Array.from(reader.querySelectorAll('iframe'));
   const rr=reader.getBoundingClientRect();
   let visibleTextRects=0;
   const uids:string[]=[];
   for(const f of curFrames){
    uids.push(f.dataset.probeUid||f.id||'new');
    const fr=f.getBoundingClientRect();
    if(fr.width<=0||fr.height<=0||getComputedStyle(f).visibility==='hidden')continue;
    try{
     const doc=f.contentDocument;
     if(!doc?.body)continue;
     for(const el of doc.querySelectorAll('p,h1,h2,h3')){
      if(!(el.textContent||'').trim())continue;
      const r=el.getBoundingClientRect();
      if(r.width>0&&r.height>0&&fr.top+r.bottom>rr.top&&fr.top+r.top<rr.bottom&&fr.left+r.right>rr.left&&fr.left+r.left<rr.right){
       visibleTextRects++;
      }
     }
    }catch{}
   }
   p.frames.push({t:Math.round(performance.now()),iframeCount:curFrames.length,uids,visibleTextRects});
   requestAnimationFrame(sample);
  };
  requestAnimationFrame(sample);
 });
}
async function stopFrameProbe(page:Page){
 return page.evaluate(()=>{
  const p=(window as any).__s04Probe;
  p.running=false;
  (window as any).__s04Obs?.disconnect();
  const blankFrames=p.frames.filter((f:any)=>f.iframeCount===0||f.visibleTextRects===0);
  return {
   initialUids:p.initialUids as string[],
   removedIframes:p.removedIframes as number,
   totalFrames:p.frames.length as number,
   blankFrameCount:blankFrames.length as number,
   lastUids:(p.frames.at(-1)?.uids||[]) as string[],
  };
 });
}

test('stage04 P1-03: frame-by-frame reflow preserves iframe identity, highlights, selection, and zero blank frames',async({page})=>{
 await page.setViewportSize({width:1280,height:820});
 await open(page,'paginated','/book.epub');
 const prevCfi=(await latestLocation(page))?.cfi;
 await command(page,{version:1,session:'test',request_id:2,kind:'next'});
 await expect.poll(async()=>(await latestLocation(page))?.cfi).not.toBe(prevCfi);
 await waitForSettledAnimations(page);

 // Create a highlight and keep an active selection before switching mode + typography
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const p=document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(p);
  const sel=getSelection()!;sel.removeAllRanges();sel.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 await page.locator('.hl-dot[data-color="amber"]').click();
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(1);

 // Re-select a visible paragraph so we verify selection survives reflow without loss
 const selectedSnippet=await frame.evaluate(()=>{
  const ps=Array.from(document.querySelectorAll('p')).filter(p=>{
   const r=p.getBoundingClientRect();
   return r.right>0&&r.left<innerWidth&&r.bottom>0&&r.top<innerHeight&&(p.textContent||'').trim().length>8;
  });
  const target=ps[0]||document.querySelector('p')!;
  const range=document.createRange();range.selectNodeContents(target);
  const sel=getSelection()!;sel.removeAllRanges();sel.addRange(range);
  target.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
  return (target.textContent||'').trim().slice(0,20);
 });
 await expect(page.locator('#selection-pill')).toBeVisible();

 // Start frame-by-frame probe BEFORE paginated -> scrolled + 24px + resize
 await startFrameProbe(page);
 const locBefore=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,font_size:24,line_height:2.0,width:760},mode:'scrolled'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBefore);
 await resizeAndWaitForReflow(page,1024,720);
 await resizeAndWaitForReflow(page,1280,820);
 const locBeforeBack=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:4,kind:'configure',theme:{...theme,font_size:20,line_height:1.9,width:720},mode:'paginated'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeBack);
 await waitForSettledAnimations(page);
 const probe=await stopFrameProbe(page);

 expect(probe.totalFrames).toBeGreaterThan(2);
 expect(probe.blankFrameCount).toBe(0);
 expect(probe.lastUids).toContain(probe.initialUids[0]);
 // Selection and highlight survived in-place reflow
 const liveSel=await frame.evaluate(()=>getSelection()?.toString().trim()||'');
 expect(liveSel).toContain(selectedSnippet.slice(0,8));
 await expect(page.locator('[ref="glow-highlight"]')).toHaveCount(1);

 // Out-of-order request_id is ignored and failed locate retains last stable readable iframe & anchor
 const stableCfi=(await latestLocation(page))?.cfi;
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:'missing-chapter.xhtml'});
 await command(page,{version:1,session:'test',request_id:5,kind:'locate',href:'missing-chapter.xhtml'});
 await expect(page.locator('#status')).toContainText('暂时没有打开');
 expect((await latestLocation(page))?.cfi).toBe(stableCfi);
 expect(page.frames().filter(f=>f.parentFrame()!==null).length).toBeGreaterThan(0);
 await command(page,{version:1,session:'test',request_id:6,kind:'locate',cfi:stableCfi});
 await expect(page.locator('#status')).toHaveText('');
});

test('stage04 P0-14: short-chapter sample stays on chapter 4 across wide/narrow, mode switches, typography, and reopen',async({page})=>{
 for(const startSize of [{width:1280,height:820},{width:1024,height:720}]){
  await page.setViewportSize(startSize);
  await open(page,'scrolled','/sample-short.epub');
  await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
  const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
  expect(toc.length).toBe(6);

  // Locate to chapter 4 (index 3 -> c3.xhtml, /6/8)
  await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:toc[3].href});
  await waitForSettledAnimations(page);
  const atCh4=await waitForChapter4Location(page);

  // Plant a stale selection inside an off-screen earlier chapter iframe (c0.xhtml)
  // to verify reflow NEVER teleports back to an off-screen chapter (P0-14 native repro).
  await page.evaluate(()=>{
   const rr=document.querySelector('#reader')!.getBoundingClientRect();
   for(const f of document.querySelectorAll('iframe')){
    const fr=f.getBoundingClientRect();
    if(fr.bottom<=rr.top&&f.contentDocument?.body?.textContent?.includes('把今天放在门外')){
     const p=f.contentDocument.querySelector('p');
     if(p){
      const r=f.contentDocument.createRange();
      r.selectNodeContents(p);
      const s=f.contentDocument.getSelection();
      s?.removeAllRanges();
      s?.addRange(r);
      break;
     }
    }
   }
  });

  await startFrameProbe(page);
  // Bidirectional mode switches + typography + wide<->narrow resize
  const seq=[
   {req:3,mode:'paginated',font_size:22,line_height:2.0,width:700},
   {req:4,mode:'scrolled',font_size:24,line_height:2.1,width:760},
   {req:5,mode:'scrolled',font_size:36,line_height:1.9,width:640},
   {req:6,mode:'paginated',font_size:20,line_height:1.9,width:720},
   {req:7,mode:'scrolled',font_size:20,line_height:1.9,width:720},
  ];
  for(const step of seq){
   await command(page,{version:1,session:'test',request_id:step.req,kind:'configure',theme:{...theme,font_size:step.font_size,line_height:step.line_height,width:step.width},mode:step.mode});
   await waitForSettledAnimations(page);
   const cur=await waitForChapter4Location(page);
   expect(cur.cfi).toMatch(/^epubcfi\(\/6\/8!/);
   expect(cur.progress).toBeLessThan(1);
   const check=await waitForRestoreState(page,atCh4.cfi,step.mode);
   expect(check.ok,`restore ${JSON.stringify(check)}`).toBe(true);
   expect(check.sameChapter).toBe(true);
   expect(check.atBookEnd).toBe(false);
  }
  const otherSize=startSize.width===1280?{width:1024,height:720}:{width:1280,height:820};
  await resizeAndWaitForReflow(page,otherSize.width,otherSize.height);
  await resizeAndWaitForReflow(page,startSize.width,startSize.height);
  const afterResize=await waitForChapter4Location(page);
  expect(afterResize.cfi).toMatch(/^epubcfi\(\/6\/8!/);
  expect(afterResize.progress).toBeLessThan(1);
  const frameProbe=await stopFrameProbe(page);
  expect(frameProbe.blankFrameCount).toBe(0);

  // Reopen at saved CFI restores chapter 4 cleanly
  await page.reload();
  await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
  await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/sample-short.epub',theme,mode:'scrolled',cfi:afterResize.cfi});
  await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened'))).toBeTruthy();
  await waitForSettledAnimations(page);
  const reopened=await waitForChapter4Location(page);
  expect(reopened.cfi).toMatch(/^epubcfi\(\/6\/8!/);
 }
});

test('stage04 P0-14: long-chapter mid-passage, backward multi-line selection active-end, and strict end-of-book gate',async({page})=>{
 await page.setViewportSize({width:1280,height:820});
 await open(page,'scrolled','/sample-long.epub');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
 const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 expect(toc.length).toBe(3);

 // 1. Jump to chapter 2 mid-chapter (with image) and test backward multi-line selection active-end preservation
 const locCh2=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:toc[1].href});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locCh2);
 await waitForSettledAnimations(page);

 // Scroll to mid-chapter paragraph p10 and create a BACKWARD multi-line selection (anchor on p12 -> focus on p10)
 const activeAnchorText=await page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const p10=doc.getElementById('p10');
   const p12=doc.getElementById('p12');
   if(!p10||!p12)continue;
   const fr=f.getBoundingClientRect();
   const cr=container.getBoundingClientRect();
   container.scrollTop=Math.max(0,container.scrollTop+(fr.top-cr.top)+p10.getBoundingClientRect().top-40);
   const sel=doc!.getSelection()!;
   sel.setBaseAndExtent(p12.firstChild!,10,p10.firstChild!,4);
   p10.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
   return p10.textContent!.trim();
  }
  return '';
 });
 expect(activeAnchorText).toContain('S2P10');
 await expect.poll(()=>page.evaluate(()=>(window as any).__glowDebug().activeSelectionReversed)).toBe(true);

 await startFrameProbe(page);
 const locBeforeMode=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,font_size:24},mode:'paginated'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeMode);
 await waitForSettledAnimations(page);
 const afterPag=await latestLocation(page);
 expect(afterPag.cfi).toMatch(/^epubcfi\(\/6\/4!/);
 expect(afterPag.progress).toBeLessThan(1);
 // Verify active-end paragraph p10 is visible inside viewport after paginated switch
 const p10Visible=await page.evaluate(()=>{
  const rr=document.querySelector('#reader')!.getBoundingClientRect();
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const p10=doc.getElementById('p10');
   if(!p10)continue;
   const fr=f.getBoundingClientRect();
   const r=p10.getBoundingClientRect();
   return fr.left+r.right>rr.left&&fr.left+r.left<rr.right&&fr.top+r.bottom>rr.top&&fr.top+r.top<rr.bottom;
  }
  return false;
 });
 expect(p10Visible).toBe(true);
 expect((await stopFrameProbe(page)).blankFrameCount).toBe(0);

 // 2. Start of last chapter (chapter 3, page 1) MUST NOT report progress=1 or 100%
 const locCh3=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:4,kind:'locate',href:toc[2].href});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locCh3);
 await waitForSettledAnimations(page);
 const ch3Start=await latestLocation(page);
 expect(ch3Start.cfi).toMatch(/^epubcfi\(\/6\/6!/);
 expect(ch3Start.progress).toBeLessThan(1);
 expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);
 expect(await page.locator('#zen-pct').textContent()).not.toBe('100%');

 // 3. Switch to scrolled and scroll all the way to the true final line -> progress === 1 and atBookEnd === true
 const locCh3Scroll=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:5,kind:'configure',theme:{...theme,font_size:20},mode:'scrolled'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locCh3Scroll);
 await waitForSettledAnimations(page);
 expect((await latestLocation(page)).progress).toBeLessThan(1);

 await page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  container.scrollTop=container.scrollHeight;
 });
 await expect.poll(async()=>(await latestLocation(page))?.progress,{timeout:8000}).toBe(1);
 expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(true);
 expect(await page.locator('#zen-pct').textContent()).toBe('100%');

 // 4. Scroll back up away from final line -> progress drops strictly below 1 again.
 // The scroll is retried inside the poll: epub.js throttles `relocated`, and a single jump from
 // the very end can land inside that window without ever reporting the new position. The
 // assertion itself is unchanged — progress must drop below 1 after leaving the final line.
 const scrollBackToTop=async()=>{
  await page.evaluate(()=>{
   const container=document.querySelector<HTMLElement>('.epub-container')!;
   container.scrollTop=0;
   container.dispatchEvent(new Event('scroll'));
  });
 };
 await scrollBackToTop();
 await expect.poll(async()=>{
  if(((await latestLocation(page))?.progress??1)<1)return true;
  await scrollBackToTop();
  return false;
 },{timeout:15000}).toBe(true);
 expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);
});

test('stage04 P0-14/P1-03: delayed image and delayed webfont preserve pre-shift anchor without off-screen jump or blank frames',async({page})=>{
 // Part A: Delayed upstream image in scrolled mode (960px tall image > 820px viewport pushes p10 off-screen unless pre-shift anchor is restored)
 await page.setViewportSize({width:1280,height:820});
 let releaseImg!:()=>void;
 const imgGate=new Promise<void>(r=>{releaseImg=r;});
 await page.route('**/late-tall.png',async route=>{
  await imgGate;
  await route.continue();
 });
 await open(page,'scrolled','/sample-long-late.epub');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
 const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 expect(toc.length).toBe(3);

 const locBeforeCh2=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:toc[1].href});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locBeforeCh2);
 await waitForSettledAnimations(page);

 // Scroll to mid-chapter paragraph p10 and wait for location to settle on p10
 const locBeforeScroll=await eventCount(page,'location');
 await page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const p10=doc.getElementById('p10');
   if(!p10)continue;
   const fr=f.getBoundingClientRect();
   const cr=container.getBoundingClientRect();
   container.scrollTop=Math.max(0,container.scrollTop+(fr.top-cr.top)+p10.getBoundingClientRect().top-2);
   break;
  }
 });
 await expect.poll(()=>eventCount(page,'location'),{timeout:8000}).toBeGreaterThan(locBeforeScroll);
 await waitForSettledAnimations(page);

 const measureP10=async()=>page.evaluate(()=>{
  const rr=document.querySelector('#reader')!.getBoundingClientRect();
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const p10=doc.getElementById('p10');
   if(!p10)continue;
   const fr=f.getBoundingClientRect();
   const r=p10.getBoundingClientRect();
   const relTop=fr.top+r.top-rr.top;
   const relBottom=fr.top+r.bottom-rr.top;
   const relLeft=fr.left+r.left-rr.left;
   const relRight=fr.left+r.right-rr.left;
   const img=doc.getElementById('late-img') as HTMLImageElement|null;
   const docH=Math.max(doc.documentElement?.scrollHeight||0,doc.body?.scrollHeight||0);
   return {
    relTop,
    relBottom,
    visible:relBottom>2&&relTop<rr.height-2&&relRight>2&&relLeft<rr.width-2,
    offsetTop:p10.offsetTop,
    iframeHeight:fr.height,
    docScrollHeight:docH,
    imgComplete:Boolean(img?.complete),
    imgNaturalHeight:img?.naturalHeight||0,
   };
  }
  return null;
 });

 const preImg=await measureP10();
 expect(preImg).not.toBeNull();
 expect(preImg!.visible).toBe(true);
 expect(preImg!.imgNaturalHeight).toBe(0);
 const preImgLoc=await latestLocation(page);
 expect(preImgLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);
 expect(preImgLoc.cfi).toContain('[p10]');

 await startFrameProbe(page);
 await page.evaluate(()=>{
  for(const f of document.querySelectorAll('iframe')){
   const img=f.contentDocument?.getElementById('late-img') as HTMLImageElement|null;
   if(img&&img.dataset.lateSrc){img.src=img.dataset.lateSrc;break;}
  }
 });
 releaseImg();
 await expect.poll(async()=>(await measureP10())?.imgNaturalHeight,{timeout:8000}).toBe(960);
 // Wait two animation frames for stabilization settle
 await page.evaluate(()=>new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))));

 const postImg=await measureP10();
 const imgProbe=await stopFrameProbe(page);
 const postImgLoc=await latestLocation(page);
 expect(postImg).not.toBeNull();
 // Upstream 960px image genuinely shifted p10 inside the iframe document
 expect(postImg!.offsetTop-preImg!.offsetTop).toBeGreaterThan(700);
 // Stabilization kept p10 visible in the viewport near its pre-shift vertical position (NOT pushed off-screen!)
 expect(postImg!.visible).toBe(true);
 expect(Math.abs(postImg!.relTop-preImg!.relTop)).toBeLessThanOrEqual(48);
 // Scrolled iframe expanded vertically to fit the grown document height
 expect(postImg!.iframeHeight).toBeGreaterThanOrEqual(postImg!.docScrollHeight-4);
 expect(postImgLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);
 expect(postImgLoc.progress).toBeLessThan(1);
 const imgCheck=await page.evaluate(([pre])=>(window as any).__glowCheckRestore(pre,'scrolled'),[preImgLoc.cfi]);
 expect(imgCheck.ok).toBe(true);
 expect(imgCheck.sameChapter).toBe(true);
 expect(imgCheck.atBookEnd).toBe(false);
 expect(imgProbe.blankFrameCount).toBe(0);
 expect(imgProbe.removedIframes).toBe(0);
 await page.unroute('**/late-tall.png');

 // Part B: Delayed webfont arriving via theme.font_url after timeout in scrolled mode
 let releaseFont!:()=>void;
 const fontGate=new Promise<void>(r=>{releaseFont=r;});
 await page.route('**/late-font.ttf',async route=>{
  await fontGate;
  await route.continue();
 });
 const origin=new URL(page.url()).origin;
 const locBeforeFontCfg=await eventCount(page,'location');
 // syncIframeFont times out after 2500ms while /late-font.ttf is still pending, then settles with fallback font
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,font:'GlowLateFont',font_url:`${origin}/late-font.ttf`},mode:'scrolled'});
 await expect.poll(()=>eventCount(page,'location'),{timeout:10000}).toBeGreaterThan(locBeforeFontCfg);

 const preFont=await measureP10();
 expect(preFont).not.toBeNull();
 expect(preFont!.visible).toBe(true);
 const preFontLoc=await latestLocation(page);
 expect(preFontLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);

 await startFrameProbe(page);
 releaseFont();
 await expect.poll(()=>page.evaluate(()=>{
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(doc?.body?.textContent?.includes('第二章')&&doc.getElementById('p10')&&doc.fonts){
    return doc.fonts.check('20px "GlowLateFont"');
   }
  }
  return false;
 }),{timeout:8000}).toBe(true);
 await page.evaluate(()=>new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))));

 const postFont=await measureP10();
 const fontProbe=await stopFrameProbe(page);
 const postFontLoc=await latestLocation(page);
 expect(postFont).not.toBeNull();
 // Wide/tall synthetic TTF genuinely shifted p10 downward inside the iframe document
 expect(postFont!.offsetTop-preFont!.offsetTop).toBeGreaterThan(200);
 // Stabilization restored the pre-shift anchor so p10 remains visible near its pre-shift relTop
 expect(postFont!.visible).toBe(true);
 expect(Math.abs(postFont!.relTop-preFont!.relTop)).toBeLessThanOrEqual(48);
 expect(postFont!.iframeHeight).toBeGreaterThanOrEqual(postFont!.docScrollHeight-4);
 expect(postFontLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);
 expect(postFontLoc.progress).toBeLessThan(1);
 const fontCheck=await page.evaluate(([pre])=>(window as any).__glowCheckRestore(pre,'scrolled'),[preFontLoc.cfi]);
 expect(fontCheck.ok).toBe(true);
 expect(fontCheck.sameChapter).toBe(true);
 expect(fontCheck.atBookEnd).toBe(false);
 expect(fontProbe.blankFrameCount).toBe(0);
 expect(fontProbe.removedIframes).toBe(0);
 await page.unroute('**/late-font.ttf');

 // Part C: Delayed upstream image in paginated mode preserves visible anchor across column expansion
 let releasePagImg!:()=>void;
 const pagImgGate=new Promise<void>(r=>{releasePagImg=r;});
 await page.route('**/late-tall.png',async route=>{
  await pagImgGate;
  await route.continue();
 });
 await open(page,'paginated','/sample-long-late.epub');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
 const locPagCh2=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:toc[1].href});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locPagCh2);
 // Advance one page in chapter 2 so p10/mid-chapter is past the upstream image
 const locPagNext=await eventCount(page,'location');
 await command(page,{version:1,session:'test',request_id:3,kind:'next'});
 await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locPagNext);
 await waitForSettledAnimations(page);

 const pagAnchorId=await page.evaluate(()=>{
  const rr=document.querySelector('#reader')!.getBoundingClientRect();
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const fr=f.getBoundingClientRect();
   for(const p of doc.querySelectorAll('p[id^="p"]')){
    if(p.id==='pimg')continue;
    const r=p.getBoundingClientRect();
    if(fr.left+r.right>rr.left+2&&fr.left+r.left<rr.right-2&&fr.top+r.bottom>rr.top+2&&fr.top+r.top<rr.bottom-2){
     return p.id;
    }
   }
  }
  return '';
 });
 expect(pagAnchorId).toMatch(/^p\d+$/);
 const prePagLoc=await latestLocation(page);
 expect(prePagLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);

 await startFrameProbe(page);
 await page.evaluate(()=>{
  for(const f of document.querySelectorAll('iframe')){
   const img=f.contentDocument?.getElementById('late-img') as HTMLImageElement|null;
   if(img&&img.dataset.lateSrc){img.src=img.dataset.lateSrc;break;}
  }
 });
 releasePagImg();
 await expect.poll(async()=>(await measureP10())?.imgNaturalHeight,{timeout:8000}).toBe(960);
 await page.evaluate(()=>new Promise<void>(r=>requestAnimationFrame(()=>requestAnimationFrame(()=>requestAnimationFrame(()=>r())))));
 const pagProbe=await stopFrameProbe(page);
 const pagAnchorStillVisible=await page.evaluate((id)=>{
  const rr=document.querySelector('#reader')!.getBoundingClientRect();
  for(const f of document.querySelectorAll('iframe')){
   const doc=f.contentDocument;
   if(!doc?.body?.textContent?.includes('第二章'))continue;
   const el=doc.getElementById(id);
   if(!el)continue;
   const fr=f.getBoundingClientRect();
   const r=el.getBoundingClientRect();
   return fr.left+r.right>rr.left+2&&fr.left+r.left<rr.right-2&&fr.top+r.bottom>rr.top+2&&fr.top+r.top<rr.bottom-2;
  }
  return false;
 },pagAnchorId);
 const postPagLoc=await latestLocation(page);
 expect(pagAnchorStillVisible).toBe(true);
 expect(postPagLoc.cfi).toMatch(/^epubcfi\(\/6\/4!/);
 expect(postPagLoc.progress).toBeLessThan(1);
 expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);
 expect(pagProbe.blankFrameCount).toBe(0);
 expect(pagProbe.removedIframes).toBe(0);
 await page.unroute('**/late-tall.png');
});

test('stage04 P0-14/P1-03: non-last long-chapter end (章末) stays anchored across mode switches, typography, resize, and reopen',async({page})=>{
 for(const startSize of [{width:1280,height:820},{width:1024,height:720}]){
  await page.setViewportSize(startSize);
  await open(page,'scrolled','/sample-long.epub');
  await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
  const toc=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
  expect(toc.length).toBe(3);

  // Locate to non-last long chapter (chapter 2 -> c1.xhtml, /6/4, paragraphs p0..p21)
  const locCh2=await eventCount(page,'location');
  await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:toc[1].href});
  await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(locCh2);
  await waitForSettledAnimations(page);

 // Scroll to the chapter end (p21, final paragraph of chapter 2) so p21 itself is the top anchor while chapter 3 peeks below
 const scrollP21NearTop=async()=>page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  for(const f of document.querySelectorAll('iframe')){
   const p21=f.contentDocument?.getElementById('p21');
   if(!p21)continue;
   const fr=f.getBoundingClientRect();
   const cr=container.getBoundingClientRect();
   const before=container.scrollTop;
   const target=Math.max(0,container.scrollTop+(fr.top-cr.top)+p21.getBoundingClientRect().top-2);
   container.scrollTop=target;
   return Math.abs(container.scrollTop-before)>1;
  }
  return false;
 });
 // First scroll brings chapter 2 bottom into view so continuous manager appends chapter 3 below
 const locBeforeEnd1=await eventCount(page,'location');
 if(await scrollP21NearTop()){
  await expect.poll(()=>eventCount(page,'location'),{timeout:8000}).toBeGreaterThan(locBeforeEnd1);
 }
 await expect.poll(()=>page.evaluate(()=>Array.from(document.querySelectorAll('iframe')).some(f=>f.contentDocument?.body?.textContent?.includes('第三章')&&f.getBoundingClientRect().height>200)),{timeout:8000}).toBe(true);
 // Second scroll (only if chapter 3 append unlocked further scroll range) positions p21 right near viewport top
 const locBeforeEnd2=await eventCount(page,'location');
 if(await scrollP21NearTop()){
  await expect.poll(()=>eventCount(page,'location'),{timeout:8000}).toBeGreaterThan(locBeforeEnd2);
 }
 await waitForSettledAnimations(page);

  const isParagraphVisible=async(id:string)=>page.evaluate((targetId)=>{
   const rr=document.querySelector('#reader')!.getBoundingClientRect();
   for(const f of document.querySelectorAll('iframe')){
    const doc=f.contentDocument;
    if(!doc?.body?.textContent?.includes('第二章'))continue;
    const el=doc.getElementById(targetId);
    if(!el)continue;
    const fr=f.getBoundingClientRect();
    const r=el.getBoundingClientRect();
    return fr.left+r.right>rr.left+2&&fr.left+r.left<rr.right-2&&fr.top+r.bottom>rr.top+2&&fr.top+r.top<rr.bottom-2;
   }
   return false;
  },id);
  const extractParagraphId=(cfi:string)=>[...cfi.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]).find(id=>/^p\d+$/.test(id))||'';

  // 内嵌字体（Newsreader / 霞鹜文楷）就绪后会再触发一次重排与重新锚定，章末锚点要等它落定
  // 才是 p21；「事件数 +1」只证明有一次 relocation 落地，不证明已经是最后一次。
  await expect.poll(async()=>((await latestLocation(page)).cfi??''),{timeout:8000}).toContain('[p21]');

  const atEnd=await latestLocation(page);
  expect(atEnd.cfi).toMatch(/^epubcfi\(\/6\/4!/);
  expect(atEnd.cfi).toContain('[p21]');
  expect(atEnd.progress).toBeLessThan(1);
  expect(await isParagraphVisible('p21')).toBe(true);
  expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);

  await startFrameProbe(page);
  const activeCh2Uid=await page.evaluate(()=>{
   for(const f of document.querySelectorAll('iframe')){
    if(f.contentDocument?.getElementById('p21'))return f.dataset.probeUid||'';
   }
   return '';
  });
  expect(activeCh2Uid).toBeTruthy();

  // First verify wide<->narrow resize directly at chapter-end p21 keeps p21 visible
  const otherSize=startSize.width===1280?{width:1024,height:720}:{width:1280,height:820};
  await resizeAndWaitForReflow(page,otherSize.width,otherSize.height);
  expect((await latestLocation(page)).cfi).toMatch(/^epubcfi\(\/6\/4!/);
  expect((await latestLocation(page)).progress).toBeLessThan(1);
  expect(await isParagraphVisible('p21')).toBe(true);
  expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);

  await resizeAndWaitForReflow(page,startSize.width,startSize.height);
  expect((await latestLocation(page)).cfi).toMatch(/^epubcfi\(\/6\/4!/);
  expect((await latestLocation(page)).progress).toBeLessThan(1);
  expect(await isParagraphVisible('p21')).toBe(true);
  expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);

  // Bidirectional mode switches + typography at non-last chapter end:
  // Steps 0..1 preserve p21 itself; every step preserves its pre-step anchor, sameChapter=true, atBookEnd=false, progress<1
  const seq=[
   {req:3,mode:'paginated',font_size:24,line_height:2.0,width:760,requireP21:true},
   {req:4,mode:'scrolled',font_size:22,line_height:1.9,width:700,requireP21:true},
   {req:5,mode:'paginated',font_size:20,line_height:1.9,width:720,requireP21:false},
   {req:6,mode:'scrolled',font_size:20,line_height:1.9,width:720,requireP21:false},
  ];
  for(const step of seq){
   const preStepLoc=await latestLocation(page);
   const preStepAnchorId=extractParagraphId(preStepLoc.cfi);
   const n=await eventCount(page,'location');
   await command(page,{version:1,session:'test',request_id:step.req,kind:'configure',theme:{...theme,font_size:step.font_size,line_height:step.line_height,width:step.width},mode:step.mode});
   await expect.poll(()=>eventCount(page,'location')).toBeGreaterThan(n);
   await waitForSettledAnimations(page);
   const cur=await latestLocation(page);
   expect(cur.cfi).toMatch(/^epubcfi\(\/6\/4!/);
   expect(cur.progress).toBeLessThan(1);
   expect(await page.locator('#zen-pct').textContent()).not.toBe('100%');
   if(step.requireP21)expect(await isParagraphVisible('p21')).toBe(true);
   if(preStepAnchorId)expect(await isParagraphVisible(preStepAnchorId)).toBe(true);
   const check=await page.evaluate(([pre,m])=>(window as any).__glowCheckRestore(pre,m),[preStepLoc.cfi,step.mode]);
   expect(check.ok).toBe(true);
   expect(check.sameChapter).toBe(true);
   expect(check.atBookEnd).toBe(false);
  }

  const afterResize=await latestLocation(page);
  const probe=await stopFrameProbe(page);
  expect(probe.blankFrameCount).toBe(0);
  expect(probe.lastUids).toContain(activeCh2Uid);

  // Reopen at saved chapter-end CFI restores chapter 2 end without jumping to chapter 3 or triggering book end
  await page.reload();
  await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='ready'))).toBeTruthy();
  await command(page,{version:1,session:'test',request_id:1,kind:'open',url:'/sample-long.epub',theme,mode:'scrolled',cfi:afterResize.cfi});
  await expect.poll(()=>page.evaluate(()=>(window as any).__events?.some((e:any)=>e.kind==='opened'))).toBeTruthy();
  await expect.poll(()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='location').at(-1)?.progress),{timeout:15000}).toEqual(expect.any(Number));
  await waitForSettledAnimations(page);
  const reopened=await latestLocation(page);
  expect(reopened.cfi).toMatch(/^epubcfi\(\/6\/4!/);
  expect(reopened.progress).toBeLessThan(1);
  expect(await page.evaluate(()=>(window as any).__glowDebug().atBookEnd)).toBe(false);
 }
});

test('stage05 P1-02: footnote card, pill, and visible selection lines stay pairwise disjoint across viewports, positions, reversed multi-line, soft keyboard, dark/light, EN, and 200% zoom',async({page})=>{
 test.setTimeout(90000);
 const rectWithinViewport=(r:{left:number;top:number;right:number;bottom:number;width:number;height:number},vw:number,vh:number)=>{
  expect(r.width).toBeGreaterThan(20);
  expect(r.height).toBeGreaterThan(20);
  expect(r.left).toBeGreaterThanOrEqual(-0.5);
  expect(r.top).toBeGreaterThanOrEqual(-0.5);
  expect(r.right).toBeLessThanOrEqual(vw+0.5);
  expect(r.bottom).toBeLessThanOrEqual(vh+0.5);
 };
 const cases=[
  {tag:'1024x720-night',vw:1024,vh:720,t:{...theme,id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6',locale:'zh-CN',font_size:19},positions:['first','middle','last','multiline-rev'] as const},
  {tag:'900x680-forest',vw:900,vh:680,t:{...theme,id:'forest',paper:'#f8fcff',text:'#1a324c',accent:'#1f66a6',locale:'zh-CN',font_size:19},positions:['first','middle','last','multiline-rev'] as const},
  {tag:'540x720-night',vw:540,vh:720,t:{...theme,id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6',locale:'zh-CN',font_size:19},positions:['first','middle','last','multiline-rev'] as const},
  {tag:'540x420-softkb-night',vw:540,vh:420,t:{...theme,id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6',locale:'zh-CN',font_size:19},positions:['middle','last'] as const},
  {tag:'1024x720-en-light',vw:1024,vh:720,t:{...theme,id:'paper',paper:'#f6f0e4',text:'#2a2118',accent:'#9b5723',locale:'en-US',font_size:19},positions:['first','middle','last'] as const},
  {tag:'1280x820-zoom200-dark',vw:1280,vh:820,t:{...theme,id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6',locale:'zh-CN',font_size:36},positions:['first','middle','last'] as const},
 ];
 for(const c of cases){
  await page.setViewportSize({width:c.vw,height:c.vh});
  await open(page,'scrolled','/book.epub',c.t);
  const frame=page.frames().find(f=>f.parentFrame()!==null)!;
  await frame.evaluate((isEn)=>{
   const body=document.body;
   body.innerHTML='';
   const mk=(id:string,txt:string)=>{const p=document.createElement('p');p.id=id;p.textContent=txt;body.appendChild(p);return p;};
   if(isEn){
    mk('s-first','First line with solitude under a quiet evening lamp.');
    for(let i=1;i<=3;i++)mk(`s-pad-a${i}`,`Filler paragraph ${i} to create realistic vertical reading flow across the viewport.`);
    mk('s-mid','In the middle of the page, serendipity arrives when the mind rests.');
    for(let i=1;i<=12;i++)mk(`s-pad-b${i}`,`Lower filler paragraph ${i} keeping the document tall enough to test scrolling, bottom flipping, and viewport clipping.`);
    mk('s-last','Near the end of the page, stillness and solitude settle softly.');
   }else{
    mk('s-first','首行对照：复行数十步，豁然开朗。');
    for(let i=1;i<=2;i++)mk(`s-pad-a${i}`,`前导段落第${i}节，用来模拟标题下方自然阅读高度，复现原审计中段选句坐标位置。`);
    mk('s-mid','复行数十步，豁然开朗。');
    mk('s-multi-1','跨行第一段：林尽水源，便得一山，山有小口，仿佛若有光，便舍船从口入。');
    mk('s-multi-2','跨行第二段：初极狭，才通人，复行数十步，豁然开朗，土地平旷，屋舍俨然。');
    for(let i=1;i<=12;i++)mk(`s-pad-b${i}`,`中后段正文填充第${i}段：夜雨敲窗，灯下慢读，确保页面具备完整纵向滚动与末行贴底触发翻转条件。`);
    mk('s-last','末行测试：清风徐来，豁然开朗，水波不兴。');
   }
  },c.t.locale==='en-US');

  for(const pos of c.positions){
   await frame.evaluate((which)=>{
    const sel=getSelection()!;
    sel.removeAllRanges();
    if(which==='first'){
     const el=document.getElementById('s-first')!;
     el.scrollIntoView({block:'start'});
     const r=document.createRange();r.selectNodeContents(el);sel.addRange(r);
     el.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
    }else if(which==='middle'){
     const el=document.getElementById('s-mid')!;
     el.scrollIntoView({block:'center'});
     const r=document.createRange();r.selectNodeContents(el);sel.addRange(r);
     el.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
    }else if(which==='last'){
     const el=document.getElementById('s-last')!;
     el.scrollIntoView({block:'end'});
     const r=document.createRange();r.selectNodeContents(el);sel.addRange(r);
     el.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
    }else{
     const p1=document.getElementById('s-multi-1')!;
     const p2=document.getElementById('s-multi-2')!;
     p1.scrollIntoView({block:'center'});
     const t1=p1.firstChild!, t2=p2.firstChild!;
     sel.setBaseAndExtent(t2,(t2.textContent||'').length,t1,0);
     p1.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
    }
   },pos);
   await expect(page.locator('#selection-pill')).toBeVisible();
   await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','false');
   await page.locator('#footnote-btn').click();
   await expect(page.locator('#footnote-card')).toBeVisible();
   const probe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
   expect(probe.selectionLines.length,`[${c.tag}/${pos}] must have visible selection lines`).toBeGreaterThan(0);
   expect(probe.overlapPillVsLines,`[${c.tag}/${pos}] pill must not overlap selection lines`).toBeLessThanOrEqual(0.01);
   expect(probe.overlapCardVsLines,`[${c.tag}/${pos}] footnote card must not overlap selection lines`).toBeLessThanOrEqual(0.01);
   expect(probe.overlapCardVsPill,`[${c.tag}/${pos}] footnote card must not overlap pill`).toBeLessThanOrEqual(0.01);
   rectWithinViewport(probe.pillRect,c.vw,c.vh);
   rectWithinViewport(probe.footnoteRect,c.vw,c.vh);
   if(pos==='multiline-rev'){
    expect(probe.activeSelectionReversed).toBe(true);
    expect(probe.activeLine).toBeTruthy();
   }
   // Esc closes footnote card first while keeping selection and pill usable
   const escBefore=await eventCount(page,'escape');
   await page.keyboard.press('Escape');
   await expect(page.locator('#footnote-card')).toBeHidden();
   await expect(page.locator('#selection-pill')).toBeVisible();
   expect(await eventCount(page,'escape')).toBe(escBefore);
   const selAlive=await frame.evaluate(()=>{const s=getSelection();return Boolean(s&&!s.isCollapsed&&s.toString().trim().length>0);});
   expect(selAlive,`[${c.tag}/${pos}] selection must remain active after closing footnote card`).toBe(true);
   await page.keyboard.press('Escape');
   await expect(page.locator('#selection-pill')).toBeHidden();
  }
 }
});

test('stage05 P2-03: unindexed footnote explanation is discoverable by keyboard/touch/screen-reader with >=4.5:1 contrast, zero auto-send, and <=140ms/<=180ms timing budgets',async({page})=>{
 const contrastOf=async()=>{
  return page.evaluate(()=>{
   const parseRgb=(s:string)=>{const m=s.match(/rgba?\(([^)]+)\)/);if(!m)return [0,0,0,1];const p=m[1].split(/[\s,/]+/).filter(Boolean).map(Number);return [p[0]||0,p[1]||0,p[2]||0,p[3]??1];};
   const blend=(fg:number[],bg:number[],op:number)=>{const a=(fg[3]??1)*op;return [fg[0]*a+bg[0]*(1-a),fg[1]*a+bg[1]*(1-a),fg[2]*a+bg[2]*(1-a)];};
   const lum=(c:number[])=>{const lin=(v:number)=>{const x=v/255;return x<=0.04045?x/12.92:Math.pow((x+0.055)/1.055,2.4);};return 0.2126*lin(c[0])+0.7152*lin(c[1])+0.0722*lin(c[2]);};
   const ratio=(a:number[],b:number[])=>{const la=lum(a),lb=lum(b);return (Math.max(la,lb)+0.05)/(Math.min(la,lb)+0.05);};
   const pillEl=document.querySelector('#selection-pill')!;
   const btnEl=document.querySelector('#footnote-btn')!;
   const bg=parseRgb(getComputedStyle(pillEl).backgroundColor);
   const fg=parseRgb(getComputedStyle(btnEl).color);
   const op=Number(getComputedStyle(btnEl).opacity||'1');
   const btnContrast=Number(ratio(blend(fg,bg,op),bg).toFixed(2));
   let noteContrast:number|null=null;
   let readingContrast:number|null=null;
   const card=document.querySelector('#footnote-card')!;
   if(card.matches(':popover-open')||card.getAttribute('data-popover-open')==='yes'){
    const cardBg=parseRgb(getComputedStyle(card).backgroundColor);
    const noteFg=parseRgb(getComputedStyle(document.querySelector('#fn-note')!).color);
    const readFg=parseRgb(getComputedStyle(document.querySelector('#fn-reading')!).color);
    noteContrast=Number(ratio(blend(noteFg,cardBg,1),cardBg).toFixed(2));
    readingContrast=Number(ratio(blend(readFg,cardBg,1),cardBg).toFixed(2));
   }
   return {op,btnContrast,noteContrast,readingContrast};
  });
 };

 for(const variant of [
  {id:'forest',paper:'#f8fcff',text:'#1a324c',accent:'#1f66a6',locale:'zh-CN',missWord:'今天',hitWord:'豁然开朗'},
  {id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6',locale:'zh-CN',missWord:'今天',hitWord:'豁然开朗'},
  {id:'paper',paper:'#f6f0e4',text:'#2a2118',accent:'#9b5723',locale:'en-US',missWord:'today',hitWord:'solitude'},
 ]){
  await page.setViewportSize({width:1024,height:720});
  await open(page,'scrolled','/book.epub',{...theme,...variant});
  const frame=page.frames().find(f=>f.parentFrame()!==null)!;
  await frame.evaluate(([miss,hit])=>{
   document.body.innerHTML=`<p id="p-miss">${miss}的风很轻。</p><p id="p-hit">复行数十步，${hit}。</p>`;
  },[variant.missWord,variant.hitWord]);

  // 1. Unindexed word ("今天" / "today") + timing budget (<=140ms mouseup -> pill)
  const pillMs=await page.evaluate(async()=>{
   const iframe=document.querySelector('iframe')!;
   const doc=iframe.contentDocument!;
   const p=doc.getElementById('p-miss')!;
   const textNode=p.firstChild!;
   const r=doc.createRange();
   r.setStart(textNode,0);r.setEnd(textNode,Math.min(5,(textNode.textContent||'').length));
   const sel=doc.getSelection()!;sel.removeAllRanges();sel.addRange(r);
   const t0=performance.now();
   p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
   await new Promise<void>((resolve,reject)=>{
    const deadline=performance.now()+1000;
    const tick=()=>{
     const el=document.querySelector('#selection-pill')!;
     if(el.matches(':popover-open')||el.getAttribute('data-popover-open')==='yes'){resolve();return;}
     if(performance.now()>deadline){reject(new Error('pill timeout'));return;}
     requestAnimationFrame(tick);
    };
    tick();
   });
   return performance.now()-t0;
  });
  expect(pillMs,`[${variant.id}] release->pill latency must be <=140ms`).toBeLessThanOrEqual(140);
  // Pill strictly retains 3 groups (4 dots + footnote + echo/excerpt action group, one separator)
  await expect(page.locator('#selection-pill .hl-dot')).toHaveCount(4);
  await expect(page.locator('#selection-pill .pill-sep')).toHaveCount(1);
  await expect(page.locator('#selection-pill .pill-action')).toHaveCount(3);
  await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','true');
  await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-describedby','footnote-miss-desc');
  expect((await page.locator('#footnote-miss-desc').textContent())?.trim().length).toBeGreaterThan(8);

  const beforeOpenContrast=await contrastOf();
  expect(beforeOpenContrast.op).toBe(1);
  expect(beforeOpenContrast.btnContrast,`[${variant.id}] disabled footnote text contrast must be >=4.5`).toBeGreaterThanOrEqual(4.5);

  // Keyboard activation (focus + Enter) reveals in-place miss explanation without emitting IPC
  const fnBefore=await eventCount(page,'footnote');
  const echoBefore=await eventCount(page,'echo');
  await page.locator('#footnote-btn').focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#footnote-card')).toBeVisible();
  await expect(page.locator('#footnote-card')).toHaveAttribute('data-state','miss');
  expect((await page.locator('#live-feedback').textContent())?.trim().length).toBeGreaterThan(8);
  expect(await eventCount(page,'footnote')).toBe(fnBefore);
  expect(await eventCount(page,'echo')).toBe(echoBefore);
  const openContrast=await contrastOf();
  expect(openContrast.noteContrast!).toBeGreaterThanOrEqual(4.5);
  expect(openContrast.readingContrast!).toBeGreaterThanOrEqual(4.5);
  const missProbe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
  expect(missProbe.overlapCardVsLines).toBeLessThanOrEqual(0.01);
  expect(missProbe.overlapCardVsPill).toBeLessThanOrEqual(0.01);

  // Esc closes miss card first and restores focus to #footnote-btn
  await page.keyboard.press('Escape');
  await expect(page.locator('#footnote-card')).toBeHidden();
  await expect(page.locator('#selection-pill')).toBeVisible();
  await expect(page.locator('#footnote-btn')).toBeFocused();

  // Touch/pointer click at real screen coordinates also opens the miss card cleanly
  const btnBox=(await page.locator('#footnote-btn').boundingBox())!;
  expect(btnBox).toBeTruthy();
  await page.mouse.click(btnBox.x+btnBox.width/2,btnBox.y+btnBox.height/2);
  await expect(page.locator('#footnote-card')).toBeVisible();
  await page.locator('#fn-close').click();
  await expect(page.locator('#footnote-card')).toBeHidden();

  // 2. Hit word control ("豁然开朗" / "solitude") + dot click -> highlight timing (<=180ms)
  await frame.evaluate(()=>{
   const p=document.getElementById('p-hit')!;
   const r=document.createRange();r.selectNodeContents(p);
   const sel=getSelection()!;sel.removeAllRanges();sel.addRange(r);
   p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
  });
  await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','false');
  await page.locator('#footnote-btn').click();
  await expect(page.locator('#footnote-card')).toHaveAttribute('data-state','hit');
  await page.keyboard.press('Escape');

  const hlMs=await page.evaluate(async()=>{
   const dot=document.querySelector<HTMLButtonElement>('.hl-dot[data-color="amber"]')!;
   const t0=performance.now();
   dot.click();
   await new Promise<void>((resolve,reject)=>{
    const deadline=performance.now()+1000;
    const tick=()=>{
     if(document.querySelector('[ref="glow-highlight"]')){resolve();return;}
     if(performance.now()>deadline){reject(new Error('highlight timeout'));return;}
     requestAnimationFrame(tick);
    };
    tick();
   });
   return performance.now()-t0;
  });
  expect(hlMs,`[${variant.id}] dot click->highlight latency must be <=180ms`).toBeLessThanOrEqual(180);
 }
});

test('stage05 P1-01 WebView resize: narrow bottom-dock shrink and side-by-side resize preserve iframe DOM, reversed selection, and active-end visibility',async({page})=>{
 await page.setViewportSize({width:900,height:680});
 await open(page,'scrolled','/book.epub',{...theme,id:'night',paper:'#121821',text:'#e8efea',accent:'#7eb6e6'});
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  document.body.innerHTML='';
  for(let i=1;i<=24;i++){
   const p=document.createElement('p');
   p.id=`para-${i}`;
   p.textContent=`第${i}段：微光阅读在窄窗打开回响纸条时必须保留正文与反向长选区活动端。`;
   document.body.appendChild(p);
  }
 });
 await startFrameProbe(page);
 const initialUid=await page.evaluate(()=>document.querySelector('iframe')?.dataset.probeUid||'');
 expect(initialUid).toBeTruthy();

 // Scroll to lower-middle and create a reversed multi-paragraph selection
 await frame.evaluate(()=>{
  const p1=document.getElementById('para-10')!;
  const p2=document.getElementById('para-12')!;
  p2.scrollIntoView({block:'center'});
  const sel=getSelection()!;
  sel.setBaseAndExtent(p2.firstChild!,(p2.firstChild!.textContent||'').length,p1.firstChild!,0);
  p1.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 // Click Echo (enters Tier 2; hides pill but keeps iframe DOM selection)
 await page.locator('#echo').click();
 await expect.poll(()=>eventCount(page,'echo')).toBe(1);

 // Simulate narrow bottom-dock Echo opening: viewport height shrinks 40% (680 -> 408)
 await resizeAndWaitForReflow(page,900,408);
 let probe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
 expect(probe.activeSelectionReversed).toBe(true);
 expect(probe.activeLine).toBeTruthy();
 expect(probe.activeLine.top).toBeGreaterThanOrEqual(0);
 expect(probe.activeLine.bottom).toBeLessThanOrEqual(408);

 // Simulate soft keyboard further shrinking height (540x240)
 await resizeAndWaitForReflow(page,540,240);
 probe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
 expect(probe.activeSelectionReversed).toBe(true);
 expect(probe.activeLine).toBeTruthy();
 expect(probe.activeLine.top).toBeGreaterThanOrEqual(0);
 expect(probe.activeLine.bottom).toBeLessThanOrEqual(240);

 // Simulate widening to 1024 side-by-side (reader stage 672x642) and closing Echo back to 988x642
 await resizeAndWaitForReflow(page,672,642);
 await resizeAndWaitForReflow(page,988,642);
 probe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
 expect(probe.activeSelectionReversed).toBe(true);
 expect(probe.activeLine).toBeTruthy();
 expect(probe.activeLine.bottom).toBeLessThanOrEqual(642);

 const frames=await stopFrameProbe(page);
 expect(frames.removedIframes).toBe(0);
 expect(frames.blankFrameCount).toBe(0);
 expect(frames.lastUids).toContain(initialUid);
});

test('a chapter with a DOCTYPE internal subset renders and resolves its entities',async({page})=>{
 // epub.js issue #1420 / PR #1421: a DOCTYPE whose root name runs straight into the internal
 // subset is well-formed XML that some Chromium XML parsers reject. The fixture keeps the
 // unspaced form and an entity that only resolves when the subset survives parsing.
 await open(page,'scrolled','/doctype-subset.epub');
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await expect(frame.locator('body')).toContainText('雨落在微光的窗上');
 expect(await frame.evaluate(()=>document.getElementsByTagName('parsererror').length)).toBe(0);
 expect(await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries.length)).toBe(2);
});

test('a jump offers a temporary way back to the line the reader left',async({page})=>{
 await open(page);
 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 const before=await latestLocation(page);
 expect(before?.cfi).toBeTruthy();
 await expect(page.locator('#jump-back')).toBeHidden();

 const target=entries.at(-1)!;
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:target.href});
 await expect(page.locator('#jump-back')).toBeVisible();
 await expect(page.locator('#jump-back-go')).toContainText(before!.chapter);
 const after=await latestLocation(page);
 expect(after?.cfi).not.toBe(before!.cfi);

 await page.locator('#jump-back-go').click();
 await expect(page.locator('#jump-back')).toBeHidden();
 await expect.poll(async()=>(await latestLocation(page))?.cfi).toBe(before!.cfi);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);

 // Paging away clears the offer instead of leaving a stale control on the page.
 await command(page,{version:1,session:'test',request_id:3,kind:'locate',href:target.href});
 await expect(page.locator('#jump-back')).toBeVisible();
 await command(page,{version:1,session:'test',request_id:4,kind:'next'});
 await expect(page.locator('#jump-back')).toBeHidden();
});

test('book style indents and justifies every body paragraph (opening one included), keeps headings, centred, quoted and listed paragraphs flush, and hot-switches',async({page})=>{
 const readStyle=async()=>{
  const frame=page.frames().find(f=>f.parentFrame()!==null)!;
  return frame.evaluate(()=>{
   const fontSize=parseFloat(getComputedStyle(document.body).fontSize);
   const read=(id:string)=>{
    const s=getComputedStyle(document.getElementById(id)!);
    return {indent:parseFloat(s.textIndent)||0,align:s.textAlign,justify:s.textJustify,marginBottom:parseFloat(s.marginBottom)||0};
   };
   return {
    fontSize,
    bookStyle:document.documentElement.dataset.bookStyle,
    first:read('p-first'),
    second:read('p-second'),
    inlineCenter:read('p-inline-center'),
    classCenter:read('p-class-center'),
    quote:read('p-quote'),
    li:read('p-li'),
    heading:read('h-title'),
    last:read('p-last'),
   };
  });
 };
 // Default (absent book_style) keeps the modern 0.95em paragraph gap with no first-line indent
 await open(page,'scrolled','/style-sample.epub');
 const modern=await readStyle();
 expect(modern.bookStyle).toBe('no');
 expect(modern.second.indent).toBe(0);
 expect(modern.second.marginBottom).toBeGreaterThan(0);
 expect(modern.second.align).not.toBe('justify');

 // Hot switch on: 2em indent, justified, zero paragraph gap
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,book_style:true},mode:'scrolled'});
 await expect.poll(async()=>(await readStyle()).bookStyle).toBe('yes');
 const book=await readStyle();
 expect(book.second.indent).toBeCloseTo(book.fontSize*2,1);
 expect(book.second.align).toBe('justify');
 expect(book.second.justify).toBe('inter-character');
 expect(book.second.marginBottom).toBe(0);
 expect(book.last.indent).toBeCloseTo(book.fontSize*2,1);
 // One indent convention per section: the opening paragraph is indented like every other one
 // (round-4 visual audit: the first paragraph used to sit flush next to indented siblings).
 expect(book.first.indent).toBeCloseTo(book.fontSize*2,1);
 for(const key of ['inlineCenter','classCenter','quote','li','heading'] as const){
  expect(book[key].indent,`${key} must stay flush`).toBe(0);
 }
 expect(book.inlineCenter.align).toBe('center');
 expect(book.classCenter.align).toBe('center');

 // Hot switch off again restores the modern body style in place
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,book_style:false},mode:'scrolled'});
 await expect.poll(async()=>(await readStyle()).bookStyle).toBe('no');
 const back=await readStyle();
 expect(back.second.indent).toBe(0);
 expect(back.second.marginBottom).toBeGreaterThan(0);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('a locate pulse marks the target line once, fades out, and leaves no DOM or highlight-registry residue',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:false});
 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 const target=entries.at(-1)!;
 const findPulse=async()=>{
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   const probe=await frame.evaluate(()=>{
    const registry=(window as any).CSS?.highlights;
    const highlight=registry?.get?.('glow-locate-pulse');
    const range=highlight?Array.from(highlight as any)[0] as Range|undefined:undefined;
    return {
     registered:Boolean(highlight),
     text:range?range.toString():'',
     attr:document.documentElement.getAttribute('data-glow-pulse'),
     alpha:Number(getComputedStyle(document.documentElement).getPropertyValue('--glow-pulse-alpha')),
     pulseNodes:document.body.querySelectorAll('[data-glow-pulse],.glow-locate-pulse').length,
     bodyChildren:document.body.children.length,
    };
   }).catch(()=>null);
   if(probe?.registered)return probe;
  }
  return null;
 };
 const pulseTimeline=()=>page.evaluate(()=>(window as any).__glowDebug().pulse as {count:number;mode:string;appliedAt:number;appliedAtWall:number;removedAt:number|null;removedAtWall:number|null;reason:string;ticks:number;checks:number});
 // The contract is a lifetime, so it is read from the reader's monotonic clock; the wall-clock
 // stamps stay in the timeline for diagnostics but are not asserted on (a system clock step during
 // the fade must not be able to move the gate).
 const pulseLifetime=(timeline:{appliedAt:number;removedAt:number|null})=>{
  expect(timeline.removedAt).not.toBeNull();
  return (timeline.removedAt as number)-timeline.appliedAt;
 };

 // The highlight registry is per-document, so the residue count has to be read inside the chapter frames.
 const registrySize=async()=>{
  let total=0;
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   total+=await frame.evaluate(()=>Number((window as any).CSS?.highlights?.size??0)).catch(()=>0);
  }
  return total;
 };
 const baselineHighlights=await registrySize();

 // Case-insensitive pulse text that spans whitespace inside the chapter
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:target.href,pulse:'希望像 一粒种子'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const live=(await findPulse())!;
 expect(live.text.replace(/\s+/g,'')).toContain('希望像一粒种子');
 expect(live.attr).toBe('fade');
 expect(live.alpha).toBe(1);
 expect(live.pulseNodes).toBe(0);
 // The pulse counts as applied once, and keeps its own product-side timeline
 const applied=await pulseTimeline();
 expect(applied.mode).toBe('fade');
 expect(applied.count).toBe(1);
 expect(applied.removedAtWall).toBeNull();
 expect(await registrySize()).toBe(baselineHighlights+1);

 // Fully removed again inside the 1.6s budget. The budget is a property of the reader's clock: a
 // probe has to round-trip into the chapter frame, so it only observes "gone" tens of milliseconds
 // after the reader already cleared the pulse. Measuring the budget from the first observation
 // therefore asserts on probe latency instead of on the reader (that is what used to slip to
 // ~1.61s under load), so the lifetime is read from the product timeline.
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:2500,intervals:[40]}).toBe(false);
 const settled=await pulseTimeline();
 expect(settled.count).toBe(1);
 expect(settled.removedAtWall).not.toBeNull();
 // The fade animation is what releases the mark, and that is now deterministic: the frame clock
 // ticks throughout the fade (a wall-clock-only reader records no tick at all) and the wall-clock
 // watchdog looked at least once and deferred every time instead of racing the animation.
 expect(settled.ticks).toBeGreaterThan(0);
 expect(settled.checks).toBeGreaterThan(0);
 expect(settled.reason).toBe('animation-end');
 const visibleFor=pulseLifetime(settled);
 expect(visibleFor,`pulse stayed ${visibleFor}ms (product clock)`).toBeGreaterThanOrEqual(1450);
 expect(visibleFor,`pulse stayed ${visibleFor}ms (product clock)`).toBeLessThanOrEqual(1600);
 expect(await registrySize()).toBe(baselineHighlights);
 for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
  const after=await frame.evaluate(()=>({
   registered:Boolean((window as any).CSS?.highlights?.get?.('glow-locate-pulse')),
   attr:document.documentElement.getAttribute('data-glow-pulse'),
   pulseNodes:document.body.querySelectorAll('[data-glow-pulse],.glow-locate-pulse').length,
  }));
  expect(after.registered).toBe(false);
  expect(after.attr).toBeNull();
  expect(after.pulseNodes).toBe(0);
 }

 // Unknown pulse text degrades to the whole paragraph instead of failing silently
 await command(page,{version:1,session:'test',request_id:3,kind:'locate',href:target.href,pulse:'这段文字并不存在于书中'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const fallback=(await findPulse())!;
 expect(fallback.text).toContain('希望像一粒种子');
 // A second locate replaces the pulse rather than stacking a second mark, and it also honours the
 // same 1.6s contract and leaves the same empty registry behind.
 expect((await pulseTimeline()).count).toBe(2);
 expect(await registrySize()).toBe(baselineHighlights+1);
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:2500,intervals:[40]}).toBe(false);
 const replaced=await pulseTimeline();
 expect(replaced.count).toBe(2);
 expect(replaced.removedAtWall).not.toBeNull();
 expect(replaced.ticks).toBeGreaterThan(0);
 expect(replaced.checks).toBeGreaterThan(0);
 expect(replaced.reason).toBe('animation-end');
 const replacedFor=pulseLifetime(replaced);
 expect(replacedFor,`second pulse stayed ${replacedFor}ms (product clock)`).toBeGreaterThanOrEqual(1450);
 expect(replacedFor,`second pulse stayed ${replacedFor}ms (product clock)`).toBeLessThanOrEqual(1600);
 expect(await registrySize()).toBe(baselineHighlights);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('when the frame clock dies mid-fade the wall-clock watchdog is the only thing that may release the pulse, and it still stays inside 1.6s',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:false});
 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 const target=entries.at(-1)!;
 const findPulse=async()=>{
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   const probe=await frame.evaluate(()=>Boolean((window as any).CSS?.highlights?.get?.('glow-locate-pulse'))).catch(()=>null);
   if(probe)return true;
  }
  return false;
 };
 const timeline=()=>page.evaluate(()=>(window as any).__glowDebug().pulse as {appliedAt:number;removedAt:number|null;removedAtWall:number|null;reason:string;ticks:number;checks:number});

 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:target.href,pulse:'希望像 一粒种子'});
 await expect.poll(findPulse).toBe(true);
 // The pulse is live and its frame callback chain is running; now the frame clock dies (a hidden
 // tab or a suspended renderer does exactly this). The chain can not reschedule itself any more.
 await page.evaluate(()=>{
  (window as any).__glowRafBeforeWatchdog=window.requestAnimationFrame;
  window.requestAnimationFrame=(()=>0) as typeof window.requestAnimationFrame;
 });
 try{
  await expect.poll(findPulse,{timeout:2000,intervals:[40]}).toBe(false);
  const released=await timeline();
  expect(released.reason).toBe('timeout');
  expect(released.checks).toBeGreaterThan(0);
  expect(released.removedAt).not.toBeNull();
  const lifetime=(released.removedAt as number)-released.appliedAt;
  // Frames stopped right after the first tick, so the watchdog needs ~400ms of silence: the pulse
  // must be gone long before 1.6s and never before it was actually shown.
  expect(lifetime,`watchdog released after ${lifetime}ms`).toBeGreaterThanOrEqual(350);
  expect(lifetime,`watchdog released after ${lifetime}ms`).toBeLessThanOrEqual(1600);
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   const after=await frame.evaluate(()=>({
    registered:Boolean((window as any).CSS?.highlights?.get?.('glow-locate-pulse')),
    attr:document.documentElement.getAttribute('data-glow-pulse'),
    registrySize:Number((window as any).CSS?.highlights?.size??0),
   }));
   expect(after.registered).toBe(false);
   expect(after.attr).toBeNull();
   expect(after.registrySize).toBe(0);
  }
 }finally{
  await page.evaluate(()=>{
   const restore=(window as any).__glowRafBeforeWatchdog;
   if(restore)window.requestAnimationFrame=restore;
  });
 }
});

test('a locate pulse under reduced motion stays static and is removed after two seconds',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:true});
 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 const findPulse=async()=>{
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   const probe=await frame.evaluate(()=>{
    const registry=(window as any).CSS?.highlights;
    const highlight=registry?.get?.('glow-locate-pulse');
    return {
     registered:Boolean(highlight),
     attr:document.documentElement.getAttribute('data-glow-pulse'),
     alpha:Number(getComputedStyle(document.documentElement).getPropertyValue('--glow-pulse-alpha')),
     animation:getComputedStyle(document.documentElement).animationName,
    };
   }).catch(()=>null);
   if(probe?.registered)return probe;
  }
  return null;
 };
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:entries.at(-1)!.href,pulse:'希望像一粒种子'});
 // 寿命按页面里「注册 → 移除」的真实时刻算：宿主侧一次 findPulse 要逐个 iframe evaluate，
 // 内嵌字体（Newsreader / 霞鹜文楷）就绪期间单次轮询可以耗时数百毫秒，用宿主时钟会把
 // 注册时刻算晚，2s 的脉冲就会被量成 1.5s。页面内 5ms 轮询不受这个延迟影响。
 await page.evaluate(()=>{
  const w=window as any;
  w.__pulseClock={};
  const timer=setInterval(()=>{
   let any=false;
   for(const f of document.querySelectorAll('iframe')){
    const doc=f.contentDocument as any;
    if(!doc?.defaultView)continue;
    if(doc.defaultView.CSS?.highlights?.get?.('glow-locate-pulse'))any=true;
   }
   const clock=w.__pulseClock;
   if(any&&!clock.registeredAt)clock.registeredAt=Date.now();
   if(!any&&clock.registeredAt&&!clock.removedAt)clock.removedAt=Date.now();
   if(clock.removedAt)clearInterval(timer);
  },5);
 });
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:8000,intervals:[20]}).toBe(true);
 const live=(await findPulse())!;
 expect(live.attr).toBe('static');
 expect(live.alpha).toBe(1);
 expect(live.animation).toBe('none');
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:3000,intervals:[40]}).toBe(false);
 const clock=await page.evaluate(()=>(window as any).__pulseClock);
 expect(clock.registeredAt).toBeGreaterThan(0);
 expect(clock.removedAt).toBeGreaterThan(0);
 const elapsed=clock.removedAt-clock.registeredAt;
 expect(elapsed).toBeGreaterThan(1600);
 expect(elapsed).toBeLessThanOrEqual(2300);
});

test('selection excerpt action returns a formatted quote through the existing copy event',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,book_title:'测试样书'});
 const selectFirstParagraph=async()=>{
  const frame=page.frames().find(f=>f.parentFrame()!==null)!;
  await frame.evaluate(()=>{
   const p=document.querySelector('p')!;
   const range=document.createRange();range.selectNodeContents(p);
   const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
   p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
  });
  await expect(page.locator('#selection-pill')).toBeVisible();
 };
 const latestCopy=()=>page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='copy').at(-1)??null);

 await selectFirstParagraph();
 // Three groups stay intact: ink dots | footnote | echo + excerpt (one separator, no fourth group)
 expect(await page.locator('#selection-pill .pill-sep').count()).toBe(1);
 expect(await page.evaluate(()=>document.querySelector('#excerpt-btn')!.previousElementSibling?.id)).toBe('echo');
 const btn=page.locator('#excerpt-btn');
 await expect(btn).toBeVisible();
 await expect(btn).toHaveAttribute('aria-label','摘录这句为引文');
 const box=(await btn.boundingBox())!;
 expect(box.width).toBeGreaterThanOrEqual(32);
 expect(box.height).toBeGreaterThanOrEqual(32);
 await btn.focus();
 await expect(btn).toBeFocused();
 await page.keyboard.press('Enter');
 const zh=await latestCopy();
 expect(zh?.text).toBe('「今天有些疲惫。让文字陪你坐一会儿。」—— 《测试样书》');
 expect(zh?.cfi).toMatch(/^epubcfi\(/);
 await expect(page.locator('#selection-pill')).toBeHidden();

 // No book title: the source is simply omitted
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme},mode:'scrolled'});
 await selectFirstParagraph();
 await page.locator('#excerpt-btn').click();
 expect((await latestCopy())?.text).toBe('「今天有些疲惫。让文字陪你坐一会儿。」');

 // English locale uses curly quotes and a bare title
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,locale:'en-US',book_title:'Test Book'},mode:'scrolled'});
 await selectFirstParagraph();
 await expect(page.locator('#excerpt-btn')).toHaveAttribute('aria-label','Copy this passage as a quote');
 await page.locator('#excerpt-btn').click();
 expect((await latestCopy())?.text).toBe('“今天有些疲惫。让文字陪你坐一会儿。” — Test Book');
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('focus mode bottom bar estimates the remaining chapter time and hides it outside focus mode',async({page})=>{
 await open(page,'scrolled','/style-sample.epub',{...theme,focus_mode:true,locale:'zh-CN'});
 const readout=page.locator('#zen-remaining');
 await expect(readout).toBeVisible();
 await expect(readout).toHaveText('不到 1 分钟');
 expect(await readout.evaluate(el=>getComputedStyle(el).fontVariantNumeric)).toContain('tabular-nums');
 expect(await readout.evaluate(el=>getComputedStyle(el).pointerEvents)).toBe('none');

 const entries=await page.evaluate(()=>(window as any).__events.find((e:any)=>e.kind==='toc').entries);
 await command(page,{version:1,session:'test',request_id:2,kind:'locate',href:entries.at(-1)!.href});
 await expect(readout).toHaveText('本章约 3 分钟');

 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,focus_mode:false,locale:'zh-CN'},mode:'scrolled'});
 await expect(readout).toBeHidden();
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('the scrollable EPUB region is keyboard focusable, named, and still pages with arrow keys',async({page})=>{
 await open(page,'paginated','/book.epub',{...theme,focus_mode:true,locale:'zh-CN'});
 const container=page.locator('.epub-container');
 await expect(container).toHaveAttribute('tabindex','0');
 await expect(container).toHaveAttribute('role','region');
 await expect(container).toHaveAttribute('aria-label','电子书正文');

 // Focusing the region must not steal the existing keyboard contract: arrows still page.
 const before=(await latestLocation(page))?.cfi;
 await container.focus();
 await expect(container).toBeFocused();
 await page.keyboard.press('ArrowRight');
 await expect.poll(async()=>(await latestLocation(page))?.cfi).not.toBe(before);
 await page.keyboard.press('Control+f');
 await expect.poll(()=>page.evaluate(()=>(window as any).__events.some((e:any)=>e.kind==='zen_action'&&e.action==='search'))).toBe(true);
 await page.keyboard.press('F6');
 await expect.poll(()=>page.evaluate(()=>(document.activeElement as HTMLElement)?.dataset.zenAction)).toBe('toc');

 // Locale switch keeps the accessible name bilingual
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,focus_mode:true,locale:'en-US'},mode:'paginated'});
 await expect(container).toHaveAttribute('aria-label','Book content');
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('a locate pulse marks the occurrence at the locate target, announces once, and clears on page turns',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:true});
 const findPulse=async()=>{
  for(const frame of page.frames().filter(f=>f.parentFrame()!==null)){
   const probe=await frame.evaluate(()=>{
    const registry=(window as any).CSS?.highlights;
    const highlight=registry?.get?.('glow-locate-pulse');
    const range=highlight?Array.from(highlight as any)[0] as Range|undefined:undefined;
    const start=range?.startContainer;
    const el=start?(start.nodeType===1?(start as Element):start.parentElement):null;
    return {
     registered:Boolean(highlight),
     text:range?range.toString():'',
     paragraphId:el?.closest('p')?.id??'',
    };
   }).catch(()=>null);
   if(probe?.registered)return probe;
  }
  return null;
 };
 // The phrase repeats in every paragraph of chapter 1, so a whole-chapter indexOf would always
 // mark the first occurrence instead of the line the locate command jumped to.
 await command(page,{version:1,session:'test',request_id:2,kind:'search',query:'一个人也可以慢慢读书',search_id:7});
 await expect.poll(()=>page.evaluate(()=>((window as any).__events??[]).some((e:any)=>e.kind==='search'&&e.search_id===7))).toBe(true);
 const results=await page.evaluate(()=>((window as any).__events??[]).filter((e:any)=>e.kind==='search'&&e.search_id===7).at(-1).results);
 expect(results.length).toBeGreaterThan(20);
 const target=results[20];
 const targetId=[...target.cfi.matchAll(/\[(p\d+)\]/g)].map(m=>m[1]).at(-1)!;
 expect(targetId).toBeTruthy();
 expect(targetId).not.toBe('p1');

 await command(page,{version:1,session:'test',request_id:3,kind:'locate',cfi:target.cfi,pulse:'一个人也可以慢慢读书'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const live=(await findPulse())!;
 expect(live.text).toBe('一个人也可以慢慢读书');
 expect(live.paragraphId).toBe(targetId);
 await expect(page.locator('#live-feedback')).toHaveText('已定位到这一句');

 // A pulse text that is absent from the target paragraph degrades to that whole paragraph, not
 // to some other occurrence elsewhere in the chapter.
 await command(page,{version:1,session:'test',request_id:4,kind:'locate',cfi:target.cfi,pulse:'今天有些疲惫'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const degraded=(await findPulse())!;
 expect(degraded.paragraphId).toBe(targetId);
 expect(degraded.text).not.toContain('今天有些疲惫');

 // next clears the pulse immediately
 await command(page,{version:1,session:'test',request_id:5,kind:'locate',cfi:target.cfi,pulse:'一个人也可以慢慢读书'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const beforeNext=await findPulse();
 expect(beforeNext?.registered).toBe(true);
 const nextSentAt=Date.now();
 await command(page,{version:1,session:'test',request_id:6,kind:'next'});
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:1000,intervals:[30]}).toBe(false);
 expect(Date.now()-nextSentAt).toBeLessThan(1000);

 // prev clears the pulse immediately
 await command(page,{version:1,session:'test',request_id:7,kind:'locate',cfi:target.cfi,pulse:'一个人也可以慢慢读书'});
 await expect.poll(async()=>Boolean(await findPulse())).toBe(true);
 const prevSentAt=Date.now();
 await command(page,{version:1,session:'test',request_id:8,kind:'prev'});
 await expect.poll(async()=>Boolean(await findPulse()),{timeout:1000,intervals:[30]}).toBe(false);
 expect(Date.now()-prevSentAt).toBeLessThan(1000);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('the ambient light is scroll-driven: no frames at rest, drifts with scroll, static under reduced motion and when hidden',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:false});
 const cdp=await page.context().newCDPSession(page);
 await cdp.send('Performance.enable',{timeDomain:'timeTicks'});
 const metrics=async()=>Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m=>[m.name,m.value]));
 const ambient=()=>page.evaluate(()=>{
  const el=document.querySelector('#ambient-light')!;
  const anims=document.getAnimations().filter(a=>(a.effect as any)?.target===el);
  const cs=getComputedStyle(el);
  return {
   count:anims.length,
   timelines:anims.map(a=>a.timeline?.constructor?.name??''),
   timeDriven:anims.filter(a=>a.timeline===document.timeline).length,
   cssAnimationName:cs.animationName,
   transform:cs.transform,
   background:cs.backgroundImage,
   mode:document.documentElement.dataset.glowMode,
   branch:document.documentElement.dataset.ambient,
  };
 });

 // At rest: exactly one scroll-timeline animation, nothing time-driven, and no style or layout work
 // while the reader is not scrolling (DESIGN §6.3 静止态严格 0 FPS).
 const resting=await ambient();
 expect(resting.branch).toBe('scroll');
 expect(resting.mode).toBe('scrolled');
 expect(resting.count).toBe(1);
 expect(resting.timelines).toEqual(['ScrollTimeline']);
 expect(resting.timeDriven).toBe(0);
 expect(resting.cssAnimationName).toBe('glow-ambient-drift');
 expect(resting.background).toContain('radial-gradient');
 const before=await metrics();
 await page.waitForTimeout(1500);
 const after=await metrics();
 expect(after.RecalcStyleCount-before.RecalcStyleCount).toBeLessThanOrEqual(2);
 expect(after.LayoutCount-before.LayoutCount).toBe(0);
 expect((await ambient()).transform).toBe(resting.transform);

 // Scrolling scrubs the light (it is a scroll timeline, not a timer)
 await page.evaluate(()=>{
  const container=document.querySelector<HTMLElement>('.epub-container')!;
  container.scrollTop=Math.round(container.scrollHeight*0.6);
 });
 await expect.poll(async()=>(await ambient()).transform).not.toBe(resting.transform);

 // Reduced motion keeps it a static gradient with no animation at all
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,reduced_motion:true},mode:'scrolled'});
 await expect.poll(async()=>(await ambient()).count).toBe(0);
 const reduced=await ambient();
 expect(reduced.cssAnimationName).toBe('none');
 expect(reduced.transform).toBe('none');

 // A hidden window has nothing to stop and nothing running: the layer is still scroll-bound only
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,reduced_motion:false},mode:'scrolled'});
 await expect.poll(async()=>(await ambient()).count).toBe(1);
 await page.evaluate(()=>{
  Object.defineProperty(document,'hidden',{configurable:true,get:()=>true});
  document.dispatchEvent(new Event('visibilitychange'));
 });
 const hidden=await ambient();
 expect(hidden.timeDriven).toBe(0);
 expect(hidden.timelines).toEqual(['ScrollTimeline']);
 const hiddenBefore=await metrics();
 await page.waitForTimeout(600);
 const hiddenAfter=await metrics();
 expect(hiddenAfter.RecalcStyleCount-hiddenBefore.RecalcStyleCount).toBeLessThanOrEqual(2);
 expect(hiddenAfter.LayoutCount-hiddenBefore.LayoutCount).toBe(0);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('reading chrome uses the UI font stack, a 32px footnote close button, and page-margin highlight markers',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',reduced_motion:true});
 const fonts=await page.evaluate(()=>{
  const cs=getComputedStyle(document.querySelector('#selection-pill')!);
  return {
   html:getComputedStyle(document.documentElement).fontFamily,
   body:getComputedStyle(document.body).fontFamily,
   pill:cs.fontFamily,
   pillSize:cs.fontSize,
   pillWeight:cs.fontWeight,
   pillLine:cs.lineHeight,
   glowWidth:document.documentElement.style.getPropertyValue('--glow-width'),
  };
 });
 for(const family of [fonts.html,fonts.body,fonts.pill]){
  expect(family).toContain('Microsoft YaHei UI');
  expect(family).toContain('PingFang SC');
  expect(family).toContain('Noto Sans CJK SC');
  expect(family).toContain('system-ui');
  expect(family).not.toContain('Times New Roman');
 }
 expect(fonts.pillSize).toBe('13px');
 expect(fonts.pillWeight).toBe('500');
 expect(fonts.pillLine).toBe('15.6px');
 expect(fonts.glowWidth).toBe('720px');

 // Footnote close button meets the 32x32 desktop hit target
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{document.body.innerHTML='<p id="p-hit">复行数十步，豁然开朗。</p>';});
 await frame.evaluate(()=>{
  const p=document.getElementById('p-hit')!;
  const range=document.createRange();range.selectNodeContents(p);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#footnote-btn')).toHaveAttribute('aria-disabled','false');
 await page.locator('#footnote-btn').click();
 await expect(page.locator('#footnote-card')).toBeVisible();
 const closeBox=(await page.locator('#fn-close').boundingBox())!;
 expect(closeBox.width).toBeGreaterThanOrEqual(32);
 expect(closeBox.height).toBeGreaterThanOrEqual(32);
 await page.locator('#fn-close').click();
 await expect(page.locator('#footnote-card')).toBeHidden();

 // Margin colour marks sit in the page margin, not against the window edge
 await page.locator('.hl-dot[data-color="amber"]').click();
 await expect(page.locator('#margin-markers .margin-mark')).toHaveCount(1);
 // Read through the live DOM: the marker layer is re-rendered while a resize settles.
 const rightGap=()=>page.evaluate(()=>{
  const mark=document.querySelector<HTMLElement>('#margin-markers .margin-mark');
  if(!mark)return -1;
  return Math.round(innerWidth-mark.getBoundingClientRect().right);
 });
 await expect.poll(rightGap).toBe(50);
 await page.setViewportSize({width:420,height:680});
 await expect.poll(rightGap).toBe(2);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('quoted text carries a 12% structural ink line, selection uses ink, and known themes keep their muted tone',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,id:'forest',paper:'#F8FCFF',text:'#1A324C',accent:'#1F66A6',reduced_motion:true});
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 const quote=await frame.evaluate(()=>{
  const el=document.createElement('blockquote');
  el.id='probe-quote';
  el.textContent='引用的一行';
  document.body.appendChild(el);
  const cs=getComputedStyle(el);
  return {
   borderWidth:cs.borderInlineStartWidth,
   borderStyle:cs.borderInlineStartStyle,
   borderColor:cs.borderInlineStartColor,
   paddingStart:cs.paddingInlineStart,
   fontSize:cs.fontSize,
   background:cs.backgroundColor,
   selection:getComputedStyle(document.body,'::selection').backgroundColor,
   accent:getComputedStyle(document.body).getPropertyValue('--glow-accent').trim(),
  };
 });
 expect(quote.borderWidth).toBe('1px');
 expect(quote.borderStyle).toBe('solid');
 // The quote block is indented by two characters (2em), matching the 2em body indent of §2.4.
 expect(parseFloat(quote.paddingStart)).toBeCloseTo(parseFloat(quote.fontSize)*2,1);
 expect(quote.background).toBe('rgba(0, 0, 0, 0)');
 // The quote line is the 12% structural ink line (DESIGN §2.2), with no background added
 expect(quote.borderColor).toMatch(/\/ 0\.12\)$/);
 // Selection is the same 12% ink wash, so the only coloured marks on the page are the four inks
 expect(quote.selection).toBe(quote.borderColor);
 expect(quote.selection).not.toContain(quote.accent);

 // Known theme id keeps the theme's own muted tone
 const mutedFor=()=>page.evaluate(()=>document.documentElement.style.getPropertyValue('--muted-ink').toLowerCase());
 expect(await mutedFor()).toBe('#425f7d');
 await command(page,{version:1,session:'test',request_id:2,kind:'configure',theme:{...theme,id:'night',paper:'#192825',text:'#E8EFEA',accent:'#6BC29E',reduced_motion:true},mode:'scrolled'});
 await expect.poll(mutedFor).toBe('#9fb8af');
 // Custom theme id still derives its own tone above the 5:1 floor
 await command(page,{version:1,session:'test',request_id:3,kind:'configure',theme:{...theme,id:'custom-9f2',paper:'#F8FCFF',text:'#1A324C',accent:'#1F66A6',reduced_motion:true},mode:'scrolled'});
 await expect.poll(mutedFor).not.toBe('#425f7d');
 const derived=await page.evaluate(()=>{
  const hex=(value:string)=>{const clean=value.replace('#','');return [0,2,4].map(i=>parseInt(clean.slice(i,i+2),16));};
  const lum=(c:number[])=>{const lin=(v:number)=>{const s=v/255;return s<=0.04045?s/12.92:Math.pow((s+0.055)/1.055,2.4);};return 0.2126*lin(c[0])+0.7152*lin(c[1])+0.0722*lin(c[2]);};
  const a=hex(document.documentElement.style.getPropertyValue('--muted-ink'));
  const b=hex(document.documentElement.style.getPropertyValue('--paper'));
  return (Math.max(lum(a),lum(b))+0.05)/(Math.min(lum(a),lum(b))+0.05);
 });
 expect(derived).toBeGreaterThanOrEqual(5);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});

test('the micro-ink bar never covers the text line above the selection',async({page})=>{
 await open(page,'scrolled','/book.epub',{...theme,reduced_motion:true});
 const frame=page.frames().find(f=>f.parentFrame()!==null)!;
 await frame.evaluate(()=>{
  const p=document.getElementById('p1')!;
  const text=p.firstChild!;
  const range=document.createRange();
  range.setStart(text,0);
  range.setEnd(text,12);
  const selection=getSelection()!;selection.removeAllRanges();selection.addRange(range);
  p.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}));
 });
 await expect(page.locator('#selection-pill')).toBeVisible();
 const probe=await page.evaluate(()=>(window as any).__glowLayoutProbe());
 expect(probe.lineAbove).not.toBeNull();
 expect(probe.overlapPillVsLines).toBeLessThanOrEqual(0.01);
 expect(probe.overlapPillVsLineAbove).toBeLessThanOrEqual(0.01);
 expect(await page.evaluate(()=>(window as any).__events.filter((e:any)=>e.kind==='error').length)).toBe(0);
});
