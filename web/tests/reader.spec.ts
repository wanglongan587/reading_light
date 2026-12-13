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
 await expect(page.locator('progress#reading-progress')).toHaveCount(1);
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
 await expect(page.locator('#reading-progress')).toHaveAttribute('aria-label','Reading progress');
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
