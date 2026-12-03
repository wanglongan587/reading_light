import ePub, { EpubCFI } from 'epubjs';
import type { BridgeCommand, BridgeCommandEnvelope, BridgeEvent, BridgeEventEnvelope, BridgeHighlight, BridgeTheme, ReaderMode, ZenAction } from './bridge.generated';

/** Host → WebView payload; the discriminated union is generated from the Rust contract. */
type Command = BridgeCommandEnvelope;
type Theme = BridgeTheme;
type Highlight = BridgeHighlight;
type Mode = ReaderMode;

const ZEN_ACTIONS = new Set<ZenAction>(['exit_focus', 'toc', 'typography', 'prev', 'next', 'search']);
function parseZenAction(value?: string): ZenAction | null {
 return value && ZEN_ACTIONS.has(value as ZenAction) ? (value as ZenAction) : null;
}

declare global { interface Window { ipc?:{postMessage:(s:string)=>void}; glowReceive:(cmd:Command)=>void; __events?:unknown[] } }

const HIGHLIGHT_COLORS: Record<string, string> = {
 amber: '#F59E0B',
 sage: '#34D399',
 rose: '#FB7185',
 prism: '#A855F7',
};

const session = new URLSearchParams(location.search).get('session') || 'test';
let book:any, rendition:any, currentCfi='', currentEndCfi='', mode:Mode='scrolled', theme:Theme;
let displayedPage=0, displayedTotal=0;
let counter=0, lastCommand=0, selectedCfi='', selectedText='', disposed=false;
let queue=Promise.resolve(); let relocating=false; let generation=0;
let tocEntries:{label:string;href:string}[]=[], currentHref='', locationsReady=false, searchGeneration=0;
let pendingSearch:{gen:number;id?:number}|null=null;
let bookHighlights:Highlight[]=[]; const appliedHighlights=new Map<string,string>();
let ttsActiveCfi:string|null=null;
let openWatchdog:ReturnType<typeof setTimeout>|undefined;
let readerFailed=false;
let pendingReflow=false;
let pendingModeRemount=false;
let pendingLocationSync=false;
let lastEdge:'top'|'bottom'|'none'='none';
let lastSentEdge:'top'|'bottom'|'none'='none';
let locationSeq=0;

const reader=document.querySelector<HTMLElement>('#reader')!;
const status=document.querySelector<HTMLElement>('#status')!;
const pill=document.querySelector<HTMLElement>('#selection-pill')!;
const hlPalette=document.querySelector<HTMLElement>('.hl-palette');
const echo=document.querySelector<HTMLButtonElement>('#echo')!;
const noteBtn=document.querySelector<HTMLButtonElement>('#note-btn')!;
const footnoteBtn=document.querySelector<HTMLButtonElement>('#footnote-btn')!;
const copyBtn=document.querySelector<HTMLButtonElement>('#copy-btn')!;
const hlDots=Array.from(document.querySelectorAll<HTMLButtonElement>('.hl-dot'));
const zenBar=document.querySelector<HTMLElement>('#zen-bar')!;
const zenBottomBar=document.querySelector<HTMLElement>('#zen-bottom-bar')!;
const zenTitle=document.querySelector<HTMLElement>('#zen-title');
const zenChapter=document.querySelector<HTMLElement>('#zen-chapter');
const zenPct=document.querySelector<HTMLElement>('#zen-pct');
const zenBtns=Array.from(document.querySelectorAll<HTMLButtonElement>('[data-zen-action]'));

function send(event:BridgeEvent){
 const envelope:BridgeEventEnvelope={version:1,session,request_id:++counter,...event};
 if(window.ipc) window.ipc.postMessage(JSON.stringify(envelope));
 else (window.__events??=[]).push(envelope);
}
function hideEcho(){
 pill.hidden=true;
 echo.hidden=true;
 selectedText='';
 selectedCfi='';
}
function isDarkTheme(){
 if(!theme)return false;
 if(theme.id==='night'||theme.id==='prism'||theme.id==='lantern')return true;
 const hex=theme.paper?.replace('#','');
 if(hex&&hex.length===6){
  const r=parseInt(hex.slice(0,2),16),g=parseInt(hex.slice(2,4),16),b=parseInt(hex.slice(4,6),16);
  return (0.299*r+0.587*g+0.114*b)<120;
 }
 return false;
}
function clearOpenWatchdog(){if(openWatchdog!==undefined){clearTimeout(openWatchdog);openWatchdog=undefined;}}
let failureContext='';
const failureLog:string[]=[];
function failure(reason?:unknown){
 failureLog.push(failureContext+'|'+(reason instanceof Error?reason.message:String(reason)));
 readerFailed=true;
 clearOpenWatchdog();
 const detail=reason instanceof Error?reason.message:typeof reason==='string'?reason:'';
 // Diagnostic trail for host-side smoke/CI failure dumps (issue #15): which
 // command failed, on which page, with which underlying reason.
 failureContext=`${failureContext}|${detail}|cfi=${currentCfi}|href=${currentHref}|mode=${mode}|searchGen=${searchGeneration}`;
 if(reason instanceof Error)console.error(`[GLOW_READER] ${reason.message}`);
 status.textContent='这一页暂时没有打开。请返回书架后重试。';
 send({kind:'error',text:status.textContent??''});
}
function recoverNavigation(){
 if(readerFailed){readerFailed=false;status.textContent='';send({kind:'opened'});}
}
function triggerPageTransition(){
 if(theme?.reduced_motion)return;
 reader.classList.add('page-settling');
 requestAnimationFrame(()=>requestAnimationFrame(()=>reader.classList.remove('page-settling')));
}
async function withTimeout<T>(task:Promise<T>,milliseconds:number,label:string):Promise<T>{
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{
  return await Promise.race([task,new Promise<T>((_,reject)=>{
   timer=setTimeout(()=>reject(new Error(`${label}加载超时`)),milliseconds);
  })]);
 }finally{
  if(timer!==undefined)clearTimeout(timer);
 }
}
async function displayChapter(target?:string,displayTimeoutMs=15000){
 const active=rendition;
 const section=book.spine.get(target);
 if(!section)throw new Error('未找到对应章节');
 failureContext+=`|display=${String(target).slice(0,120)}`;
 // Retry transient chapter-load stalls (JSZip/parse promise starving under
 // reflow/locations contention, issue #15). Only timeouts are retried; real
 // load errors (e.g. missing file) fall through immediately so the
 // broken-spine fallback stays fast.
 try{
  await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,'章节内容');
 }catch(error){
  if(!(error instanceof Error&&error.message.includes('加载超时')))throw error;
  failureContext+='|load-retry';
  try{section.unload();}catch{}
  await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,'章节内容');
 }
 failureContext+='|loaded';
 let rejectDisplay:(reason:unknown)=>void=()=>{};
 const displayError=new Promise<never>((_,reject)=>{rejectDisplay=reject;});
 const onError=(reason:unknown)=>rejectDisplay(reason instanceof Error?reason:new Error('章节显示失败'));
 active.on('displayError',onError);
 try{
  await withTimeout(Promise.race([active.display(target),displayError]),displayTimeoutMs,'章节');
  failureContext+='|displayed';
 }finally{
  active.off('displayError',onError);
 }
}
function readNavigation(items:any[]):{label:string;href:string}[]{
 const entries:{label:string;href:string}[]=[];
 const walk=(nodes:any[])=>{
  for(const item of nodes){
   const label=typeof item?.label==='string'?item.label.trim().slice(0,300):'';
   if(label&&typeof item?.href==='string')entries.push({label,href:item.href});
   if(Array.isArray(item?.subitems))walk(item.subitems);
  }
 };
 walk(Array.isArray(items)?items:[]);
 return entries;
}
function chapterForHref(href:string){
 if(!href)return '';
 const clean=href.split('#')[0];
 const entry=tocEntries.find(item=>item.href.split('#')[0]===clean);
 return entry?.label||'';
}
function firstReadableHref(entries:{label:string;href:string}[],book:any){
 const chapter=entries.find(entry=>/^(第[\d一二三四五六七八九十百千零〇两]+[章节回卷篇部]|chapter\s+[\divxlcdm]+|part\s+[\divxlcdm]+|正文|prologue|epilogue)(?:\.?\s*|[:：、]\s*|$)/i.test(entry.label.trim()));
 if(chapter)return chapter.href;
 const content=entries.find(entry=>!/^(封面|版权|书名|扉页|目录|书籍信息|cover|copyright|title\s*page|contents|人物介绍|人物关系|地图)/i.test(entry.label.trim()));
 return content?.href||entries[0]?.href||book.spine?.get(0)?.href;
}
function addHighlight(item:Highlight){
 if(!rendition||!item?.cfi)return;
 const fill=(item.color&&HIGHLIGHT_COLORS[item.color])||theme?.accent||'#F59E0B';
 const dark=isDarkTheme();
 const signature=`${fill}|${dark?'d':'l'}`;
 if(appliedHighlights.get(item.cfi)===signature)return;
 if(appliedHighlights.has(item.cfi)){
  try{rendition.annotations.remove(item.cfi,'highlight');}catch{}
  appliedHighlights.delete(item.cfi);
 }
 try{
  rendition.annotations.highlight(
   item.cfi,
   {id:item.id,color:item.color||''},
   undefined,
   'glow-highlight',
   {fill,'fill-opacity':dark?'0.32':'0.26','mix-blend-mode':dark?'screen':'multiply'}
  );
  appliedHighlights.set(item.cfi,signature);
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
}
function removeHighlight(cfi:string){
 if(!cfi)return;
 try{rendition?.annotations.remove(cfi,'highlight');}catch{}
 appliedHighlights.delete(cfi);
}
function applyHighlights(items:Highlight[]){
 for(const item of items)addHighlight(item);
}
function progressFor(cfi:string){
 if(!locationsReady||!book?.locations)return undefined;
 try{
  const value=book.locations.percentageFromCfi(cfi);
  return Number.isFinite(value)?Math.max(0,Math.min(1,value)):undefined;
 }catch{return undefined;}
}
function updateProgressBar(progress?:number){
 if(progress===undefined)return;
 const pct=`${Math.round(progress*100)}%`;
 document.documentElement.style.setProperty('--progress',`${(progress*100).toFixed(2)}%`);
 if(zenPct)zenPct.textContent=pct;
}
function sendLocation(){
 if(!currentCfi)return;
 locationSeq++;
 const progress=progressFor(currentCfi);
 const chapter=chapterForHref(currentHref);
 updateProgressBar(progress);
 if(zenChapter)zenChapter.textContent=chapter;
 send({kind:'location',cfi:currentCfi,chapter,...(progress===undefined?{}:{progress})});
}
function styles(){
 const value:Record<string,Record<string,string>>={
 'html':{'background':`${theme.paper} !important`,'scrollbar-color':`${theme.accent}99 ${theme.paper}`,'scrollbar-width':'thin'},
 'body':{'color':`${theme.text} !important`,'background':`${theme.paper} !important`,'font-family':`${theme.font} !important`,'font-size':`${theme.font_size}px !important`,'line-height':`${theme.line_height}px !important`,'padding':'28px 36px !important','max-width':`${theme.width}px`,'margin':'0 auto !important','overflow-wrap':'anywhere'},
 'body *':{'color':`${theme.text} !important`,'background-color':'transparent !important','font-family':'inherit !important'},
 'p':{'line-height':`${theme.line_height} !important`,'margin-bottom':'0.95em !important'},
 'h1':{'font-size':'1.35em !important','font-weight':'500','margin':'1.6em 0 !important'},
 'h2':{'font-size':'1.2em !important'},
 'img':{'max-width':'100% !important','height':'auto !important'},
 'a':{'color':`${theme.accent} !important`},
 'code, pre, kbd, samp':{'font-family':'Consolas, "Courier New", monospace !important'},
 '::-webkit-scrollbar':{'width':'10px','height':'10px','background':`${theme.paper} !important`},
 '::-webkit-scrollbar-thumb':{'background':`${theme.accent}80 !important`,'border-radius':'999px','border':`2px solid ${theme.paper}`},
 '::selection':{'background':`${theme.accent}40`}
 };
 value['body']['line-height']=`${theme.line_height} !important`;
 if(theme.reduced_motion)value['*']={'animation':'none !important','transition':'none !important'};
 return value;
}
function styleText(){
 return Object.entries(styles()).map(([selector,declarations])=>`${selector}{${Object.entries(declarations).map(([name,value])=>`${name}:${value}`).join(';')}}`).join('\n');
}
let glowRaf=0, pendingX=0, pendingY=0;
function resetZenEdge(){
 lastEdge='none';
 document.documentElement.dataset.zenTop='no';
 document.documentElement.dataset.zenBottom='no';
}
function reportEdge(y:number){
 let edge:'top'|'bottom'|'none'=lastEdge;
 if(y<=44)edge='top';
 else if(y>=innerHeight-44)edge='bottom';
 else if(y>84&&y<innerHeight-84)edge='none';
 if(edge!==lastEdge){
  lastEdge=edge;
  document.documentElement.dataset.zenTop=edge==='top'?'yes':'no';
  document.documentElement.dataset.zenBottom=edge==='bottom'?'yes':'no';
 }
 if(edge!==lastSentEdge){
  lastSentEdge=edge;
  send({kind:'edge',text:edge});
 }
}
function updateCursorGlow(x:number,y:number){
 reportEdge(y);
 if(theme?.reduced_motion||theme?.id!=='prism')return;
 pendingX=x;pendingY=y;
 if(glowRaf)return;
 glowRaf=requestAnimationFrame(()=>{
  glowRaf=0;
  document.documentElement.style.setProperty('--mx',`${pendingX}px`);
  document.documentElement.style.setProperty('--my',`${pendingY}px`);
  document.documentElement.style.setProperty('--glow-op','1');
 });
}
function spawnRipple(x:number,y:number){
 if(theme?.reduced_motion||theme?.id!=='prism')return;
 const el=document.createElement('span');
 el.className='prism-ripple';
 el.style.left=`${x}px`;el.style.top=`${y}px`;
 document.body.append(el);
 setTimeout(()=>el.remove(),540);
}
document.addEventListener('mousemove',e=>updateCursorGlow(e.clientX,e.clientY),{passive:true});
document.addEventListener('mouseleave',()=>{
 document.documentElement.style.setProperty('--glow-op','0');
 resetZenEdge();
});
function isEnglish(){
 return (theme?.locale||'').toLowerCase().startsWith('en');
}
function applyLocale(){
 const en=isEnglish();
 document.documentElement.lang=en?'en-US':'zh-CN';
 reader.setAttribute('aria-label',en?'Book content':'电子书正文');
 zenBar.setAttribute('aria-label',en?'Focus mode toolbar':'专注模式工具栏');
 zenBottomBar.setAttribute('aria-label',en?'Focus navigation bar':'专注翻页栏');
 pill.setAttribute('aria-label',en?'Selection toolbar':'选文微光工具条');
 hlPalette?.setAttribute('aria-label',en?'Highlight colors':'选择荧光笔颜色');
 const dotLabels:Record<string,[string,string]>={
  amber:['琥珀暖黄划线','Amber highlight'],
  sage:['苔藓微绿划线','Sage highlight'],
  rose:['樱雾淡粉划线','Rose highlight'],
  prism:['棱镜暮紫划线','Prism highlight'],
 };
 for(const dot of hlDots){
  const pair=dotLabels[dot.dataset.color||''];
  if(pair){
   const label=en?pair[1]:pair[0];
   dot.title=label;
   dot.setAttribute('aria-label',label);
  }
 }
 const setLabel=(btn:HTMLButtonElement,zh:string,enText:string,zhAria:string,enAria:string)=>{
  const span=btn.querySelector('span');
  if(span)span.textContent=en?enText:zh;
  btn.setAttribute('aria-label',en?enAria:zhAria);
 };
 setLabel(noteBtn,'批注','Note','添加随手批注','Add note');
 setLabel(footnoteBtn,'注脚','Footnote','查看纸边注脚','View footnote');
 setLabel(echo,'回响','Echo','为选中的文字寻找回响','Find echo for selection');
 setLabel(copyBtn,'复制','Copy','复制摘录','Copy excerpt');
 const zenLabels:Record<ZenAction,[string,string]>={
  toc:['目录','TOC'],
  search:['搜索','Search'],
  typography:['排版','Type'],
  exit_focus:['退出专注','Exit Zen'],
  prev:['上一页','Prev'],
  next:['下一页','Next'],
 };
 for(const btn of zenBtns){
  const key=parseZenAction(btn.dataset.zenAction);
  if(key){
   const pair=zenLabels[key];
   btn.textContent=en?pair[1]:pair[0];
  }
 }
}
async function applyTheme(){
 if(!theme)return;
 applyLocale();
 document.documentElement.dataset.theme=theme.id||'forest';
 document.documentElement.dataset.reducedMotion=theme.reduced_motion?'yes':'no';
 document.documentElement.dataset.warmFilter=theme.warm_filter?'yes':'no';
 const focus=Boolean(theme.focus_mode);
 document.documentElement.dataset.focus=focus?'yes':'no';
 zenBar.hidden=!focus;
 zenBar.inert=!focus;
 zenBottomBar.hidden=!focus;
 zenBottomBar.inert=!focus;
 if(!focus){
  resetZenEdge();
  lastSentEdge='none';
  if(document.activeElement instanceof HTMLElement&&(zenBar.contains(document.activeElement)||zenBottomBar.contains(document.activeElement))){
   document.activeElement.blur();
  }
 }
 if(zenTitle&&theme.book_title)zenTitle.textContent=theme.book_title;
 document.documentElement.style.setProperty('--paper',theme.paper);
 document.documentElement.style.setProperty('--ink',theme.text);
 document.documentElement.style.setProperty('--accent',theme.accent);
 if(theme.reduced_motion||theme.id!=='prism')document.documentElement.style.setProperty('--glow-op','0');
 if(rendition&&!isReaderHidden()&&!pendingReflow&&!pendingModeRemount){
   for(const content of rendition.getContents()) await prepareContent(content);
   applyHighlights(bookHighlights);
 }
}
async function prepareContent(content:any){
 const doc:Document=content.document;
 // This frame contains sanitized book markup, never application scripts.
 content.addStylesheetCss(styleText(),'glow-theme');
 if(theme?.font_url){
  let style=doc.querySelector<HTMLStyleElement>('#glow-font');
  if(!style){style=doc.createElement('style');style.id='glow-font';doc.head.append(style);}
  const rule=`@font-face{font-family:"${theme.font}";src:url("${theme.font_url}")}`;
  if(style.textContent!==rule)style.textContent=rule;
  if(doc.fonts){
   try{await withTimeout(doc.fonts.load(`${theme.font_size}px "${theme.font}"`),2500,'字体');}catch{}
  }
 }else{
  doc.querySelector('#glow-font')?.remove();
 }
 if(doc.fonts){
  try{await withTimeout(doc.fonts.ready,2500,'字体');}catch{}
 }
 if(doc.documentElement.dataset.glowBound)return;
 doc.documentElement.dataset.glowBound='yes';
 doc.addEventListener('keydown',onKey);
 doc.addEventListener('click',(event)=>{
  const a=(event.target as Element)?.closest('a');
  if(a){const href=a.getAttribute('href')||'';if(/^[a-z]+:|^\/\//i.test(href)){event.preventDefault();event.stopImmediatePropagation();}}
 },true);
 doc.addEventListener('mousemove',(event)=>{
  const frame=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
  if(frame)updateCursorGlow(frame.left+event.clientX,frame.top+event.clientY);
 },{passive:true});
 doc.addEventListener('mousedown',(event)=>{
  hideEcho();
  const frame=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
  if(frame&&event.button===0)spawnRipple(frame.left+event.clientX,frame.top+event.clientY);
 });
 doc.addEventListener('scroll',hideEcho,{passive:true});
 doc.addEventListener('mouseup',()=>setTimeout(()=>{
  const selection=doc.getSelection();if(!selection?.rangeCount||selection.isCollapsed){hideEcho();return;}
  const range=selection.getRangeAt(0);const text=selection.toString().trim();
  if(!text||text.length>4000){hideEcho();return;}
  const bounds=range.getBoundingClientRect();const frame=(content.window.frameElement as HTMLElement).getBoundingClientRect();
  selectedText=text;selectedCfi=content.cfiFromRange(range);
  pill.hidden=false;
  echo.hidden=false;
  const pillW=pill.offsetWidth||310;
  const pillH=pill.offsetHeight||40;
  const centerX=frame.left+bounds.left+bounds.width/2-pillW/2;
  const belowY=frame.top+bounds.bottom+10;
  const aboveY=frame.top+bounds.top-pillH-10;
  const top=belowY+pillH>innerHeight-10&&aboveY>10?aboveY:belowY;
  pill.style.left=`${Math.max(10,Math.min(innerWidth-pillW-10,centerX))}px`;
  pill.style.top=`${Math.max(10,Math.min(innerHeight-pillH-10,top))}px`;
  send({kind:'selection',text:selectedText,cfi:selectedCfi});
 },20));
}
function onKey(e:KeyboardEvent){
 if(e.key==='Escape'){hideEcho();send({kind:'escape'});return;}
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'){e.preventDefault();hideEcho();send({kind:'palette'});return;}
 if(theme?.focus_mode&&(e.key==='F6'||(e.altKey&&e.key.toLowerCase()==='z'))){
  e.preventDefault();
  zenBar.querySelector<HTMLButtonElement>('.zen-btn')?.focus();
  return;
 }
 if((e.ctrlKey||e.metaKey)&&e.key==='Enter'&&selectedText){e.preventDefault();requestEcho();return;}
 if(mode==='paginated'&&['ArrowLeft','ArrowRight','PageUp','PageDown'].includes(e.key)){
  e.preventDefault();
  cancelPendingSearch();
  queue=queue.then(async()=>{
   triggerPageTransition();
   await (e.key==='ArrowLeft'||e.key==='PageUp'?rendition.prev():rendition.next());
   await captureLocation();
  }).catch(failure);
 }
}
function clearIframeSelections(){
 if(!rendition)return;
 for(const content of rendition.getContents()){
  try{content.document?.getSelection()?.removeAllRanges();}catch{}
 }
}
function requestEcho(){if(selectedText&&selectedCfi){send({kind:'echo',text:selectedText,cfi:selectedCfi});hideEcho();}}
function requestFootnote(){if(selectedText){send({kind:'footnote',text:selectedText,cfi:selectedCfi});clearIframeSelections();hideEcho();}}
function requestHighlight(color:string|null,openNote:boolean){
 if(!selectedText||!selectedCfi)return;
 const existingIdx=bookHighlights.findIndex(h=>h.cfi===selectedCfi);
 const resolvedColor=color||(existingIdx>=0&&bookHighlights[existingIdx].color)||'amber';
 const item:Highlight={id:`local-${Date.now()}`,cfi:selectedCfi,text:selectedText,color:resolvedColor};
 if(existingIdx>=0)bookHighlights[existingIdx]={...bookHighlights[existingIdx],color:resolvedColor};
 else bookHighlights.push(item);
 addHighlight(item);
 send({kind:'highlight',text:selectedText,cfi:selectedCfi,color:resolvedColor,open_note:openNote});
 clearIframeSelections();
 hideEcho();
}
function requestCopy(){
 if(!selectedText)return;
 const text=selectedText;
 const cfi=selectedCfi;
 if(!window.ipc){
  try{void navigator.clipboard?.writeText(text).catch(()=>{});}catch{}
 }
 send({kind:'copy',text,cfi});
 clearIframeSelections();
 hideEcho();
}

pill.addEventListener('mousedown',e=>e.preventDefault());
echo.addEventListener('click',requestEcho);
footnoteBtn.addEventListener('click',requestFootnote);
noteBtn.addEventListener('click',()=>requestHighlight(null,true));
copyBtn.addEventListener('click',requestCopy);
for(const dot of hlDots){
 dot.addEventListener('click',()=>requestHighlight(dot.dataset.color||'amber',false));
}
for(const btn of zenBtns){
 btn.addEventListener('click',()=>{
  if(!theme?.focus_mode)return;
  const action=parseZenAction(btn.dataset.zenAction);
  if(action)send({kind:'zen_action',action});
 });
}
document.addEventListener('keydown',onKey);

function recordLocationMeta(location:any){
 if(!location?.start?.cfi)return false;
 currentCfi=location.start.cfi;
 currentEndCfi=location.end?.cfi||currentCfi;
 currentHref=location.start.href||currentHref;
 displayedPage=Number(location.start?.displayed?.page||0);
 displayedTotal=Number(location.start?.displayed?.total||0);
 return true;
}
function mountRendition(){
 if(!book)return;
 appliedHighlights.clear();
 clearTimeout(resizeTimer);
 lastObservedW=reader.clientWidth;
 lastObservedH=reader.clientHeight;
 rendition=book.renderTo(reader,{width:'100%',height:'100%',flow:mode==='paginated'?'paginated':'scrolled-doc',manager:mode==='paginated'?'default':'continuous',spread:'none',allowScriptedContent:false});
 rendition.hooks.content.register(prepareContent);
 rendition.on('relocated',(location:any)=>{if(relocating||pendingReflow||pendingModeRemount||isReaderHidden())return;if(recordLocationMeta(location))sendLocation();});
 applyHighlights(bookHighlights);
}
async function open(cmd:Extract<Command,{kind:'open'}>){
 readerFailed=false;pendingReflow=false;pendingModeRemount=false;pendingLocationSync=false;
 const own=++generation;clearOpenWatchdog();
 openWatchdog=setTimeout(()=>failure(new Error('打开书籍超时')),75000);
 status.textContent='正在铺开这一页…';hideEcho();
 document.documentElement.style.setProperty('--progress','0%');
 rendition?.destroy();book?.destroy();reader.replaceChildren();currentCfi='';currentEndCfi='';currentHref='';displayedPage=0;displayedTotal=0;selectedText='';selectedCfi='';locationsReady=false;appliedHighlights.clear();
 theme=cmd.theme!;mode=cmd.mode||'scrolled';
 const response=await withTimeout(fetch(cmd.url!),15000,'书籍文件');if(!response.ok)throw new Error('book load');
 const data=await withTimeout(response.arrayBuffer(),30000,'书籍内容');if(disposed||own!==generation)return;
 book=ePub(data as any,{replacements:'blobUrl'});
 await withTimeout(Promise.resolve(book.ready),20000,'书籍结构');if(disposed||own!==generation)return;
 let entries:{label:string;href:string}[]=[];
 try{
  const navigation=await withTimeout(Promise.resolve(book.loaded.navigation),8000,'目录');
  entries=readNavigation(navigation.toc).slice(0,2000);
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
 if(disposed||own!==generation)return;
 tocEntries=entries;bookHighlights=cmd.highlights??[];
 send({kind:'toc',entries});
 mountRendition();await applyTheme();
 status.textContent=entries.length?'目录已整理，正在找到你上次停留的页面…':'正在找到可阅读的正文…';
 const firstHref=firstReadableHref(entries,book);
 const requested=cmd.cfi||firstHref;
 let displayed=false;
 if(requested){
  try{await displayChapter(requested);displayed=true;}catch(error){
   if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
  }
 }
 if(!displayed){
  rendition?.destroy();rendition=undefined;
  if(disposed||own!==generation)return;
  mountRendition();await applyTheme();
  status.textContent='正在换一条路线进入正文…';
  const fallback=entries.find(entry=>entry.href!==requested)?.href||firstHref;
  if(!fallback)throw new Error('没有可显示的章节');
  await displayChapter(fallback);
 }
 await applyTheme();
 try{await withTimeout(captureLocation(),5000,'阅读位置');}catch{}
 if(disposed||own!==generation)return;
 status.textContent='';clearOpenWatchdog();send({kind:'opened'});
 void generateLocations(own);
}
async function captureLocation(){
 if(!rendition||relocating||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
 if(!rendition||relocating||pendingReflow||pendingModeRemount||isReaderHidden()||!rendition.manager)return;
 const raw=await rendition.manager.currentLocation();
 const location=rendition.located(raw);
 if(recordLocationMeta(location)){
  pendingLocationSync=false;
  sendLocation();
 }
}
async function generateLocations(own:number){
 try{
  await withTimeout(Promise.resolve(book.locations.generate(1600)),60000,'阅读进度');
  if(disposed||own!==generation)return;
  locationsReady=true;
  if(relocating||pendingReflow||pendingModeRemount||isReaderHidden()){
   pendingLocationSync=true;
   return;
  }
  await captureLocation();
 }catch(error){
  if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
 }
}
function textNodes(doc:Document){
 const nodes:{node:Text;start:number;end:number}[]=[];
 const walker=doc.createTreeWalker(doc.body,NodeFilter.SHOW_TEXT);
 let text='';
 while(walker.nextNode()){
  const node=walker.currentNode as Text;
  const value=node.nodeValue||'';
  if(!value)continue;
  nodes.push({node,start:text.length,end:text.length+value.length});
  text+=value;
 }
 return {nodes,text};
}
function rangeAtOffsets(doc:Document,nodes:{node:Text;start:number;end:number}[],start:number,end:number){
 const startNode=nodes.find(item=>start>=item.start&&start<=item.end)||nodes.at(-1);
 const endNode=nodes.find(item=>end>=item.start&&end<=item.end)||nodes.at(-1);
 if(!startNode||!endNode)return;
 const range=doc.createRange();
 range.setStart(startNode.node,Math.max(0,Math.min(start-startNode.start,startNode.end-startNode.start)));
 range.setEnd(endNode.node,Math.max(0,Math.min(end-endNode.start,endNode.end-endNode.start)));
 return range;
}
function cancelPendingSearch(){
 searchGeneration++;
 const prev=pendingSearch;
 pendingSearch=null;
 if(prev){
  send({kind:'search',results:[],cancelled:true,...(prev.id===undefined?{}:{search_id:prev.id})});
 }
}
async function searchBook(query:string,own:number,searchId?:number){
 const value=query.trim().slice(0,100);
 if(!book||!value||disposed||own!==searchGeneration){
  if(pendingSearch?.gen===own){
   pendingSearch=null;
   if(!disposed&&value&&!book){
    send({kind:'search',results:[],cancelled:true,...(searchId===undefined?{}:{search_id:searchId})});
   }
  }
  return;
 }
 const needle=value.toLocaleLowerCase();
 const results:{cfi:string;excerpt:string;chapter:string}[]=[];
 const currentIndex=currentCfi?book.spine.get(currentCfi)?.index:-1;
 for(const section of book.spine.spineItems||[]){
  if(disposed||own!==searchGeneration)return;
  try{await withTimeout(Promise.resolve(section.load(book.load.bind(book))),10000,'章节内容');}catch{continue;}
  if(disposed||own!==searchGeneration)return;
  try{
   const {nodes,text}=textNodes(section.document);
   if(!nodes.length||!text)continue;
   const haystack=text.toLocaleLowerCase();
   let from=0,position=0;
   while((position=haystack.indexOf(needle,from))!==-1){
    const end=position+needle.length;
    const range=rangeAtOffsets(section.document,nodes,position,end);
    if(range){
     const cfi=section.cfiFromRange(range);
     if(cfi&&!results.some(item=>item.cfi===cfi)){
      const excerpt=text.slice(Math.max(0,position-55),Math.min(text.length,end+75)).replace(/\s+/g,' ').trim();
      results.push({cfi,excerpt,chapter:chapterForHref(section.href)});
     }
    }
    if(results.length>=80)break;
    from=Math.max(end,position+1);
   }
  }catch(error){
   if(error instanceof Error)console.error(`[GLOW_READER] ${error.message}`);
  }
  if(disposed||own!==searchGeneration)return;
  if(section.index!==currentIndex){
   try{section.unload();}catch{}
  }
  if(results.length>=80)break;
 }
 if(disposed||own!==searchGeneration)return;
 if(pendingSearch?.gen===own)pendingSearch=null;
 send({kind:'search',text:value,results,cancelled:false,...(searchId===undefined?{}:{search_id:searchId})});
}
function isReaderHidden(){
 return document.hidden||reader.clientWidth<=0||reader.clientHeight<=0;
}
async function reanchorScrolled(saved:string){
 if(!saved||!rendition||mode!=='scrolled')return;
 // ContinuousViewManager fills adjacent chapters asynchronously after
 // display(); wait one frame, apply theme styles to neighbor iframes, then
 // re-pin the saved passage directly on .epub-container.scrollTop so
 // prepended neighbor height changes never drift the reading position.
 await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
 await applyTheme();
 try{
  const targetIdx=book.spine.get(saved)?.index;
  const anchorId=[...saved.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]).find(id=>/^p\d+$/.test(id))||'';
  const container=rendition.manager?.container as HTMLElement|undefined;
  if(!container)return;
  const containerRect=container.getBoundingClientRect();
  for(const content of rendition.getContents()){
   if(typeof targetIdx==='number'&&content.sectionIndex!==targetIdx)continue;
   const frameRect=(content.window?.frameElement as HTMLElement|null)?.getBoundingClientRect();
   if(!frameRect)continue;
   const el=(anchorId&&content.document.getElementById(anchorId))||content.document.body?.firstElementChild||content.document.body;
   if(!el)continue;
   const elRect=el.getBoundingClientRect();
   const targetTop=container.scrollTop+(frameRect.top-containerRect.top)+elRect.top;
   container.scrollTop=Math.max(0,targetTop);
   break;
  }
 }catch{}
}
async function reflow(cmd:Extract<Command,{kind:'configure'|'restore'}>){
 if(!rendition||!book)return;
 const prevTheme=theme;
 const prevMode=mode;
 const nextTheme=('theme' in cmd&&cmd.theme)||theme;
 const nextMode=('mode' in cmd&&cmd.mode)||mode;
 const modeChanged=nextMode!==prevMode;
 const layoutChanged=!!prevTheme&&!!nextTheme&&(
  nextTheme.font!==prevTheme.font
  ||nextTheme.font_size!==prevTheme.font_size
  ||nextTheme.line_height!==prevTheme.line_height
  ||nextTheme.width!==prevTheme.width
  ||nextTheme.font_url!==prevTheme.font_url
 );
 // While the reader WebView is hidden (SW_HIDE -> document.hidden, or 0x0)
 // Chromium pauses rAF/iframe paint so epub.js display chains cannot settle;
 // defer layout until ResizeObserver or visibilitychange fires on show (#15).
 const hidden=isReaderHidden();
 const needsRemount=modeChanged||pendingModeRemount;
 const needsLayout=!hidden&&(cmd.kind==='restore'||needsRemount||layoutChanged);
 if('theme' in cmd&&cmd.theme)theme=cmd.theme;
 if(hidden){
  if(modeChanged){mode=nextMode;pendingModeRemount=true;}
  pendingReflow=true;
  await applyTheme();
  return;
 }
 if(!needsLayout){
  await applyTheme();
  return;
 }
 pendingReflow=false;
 const saved=currentCfi;
 relocating=true;
 hideEcho();
 try{
  if(needsRemount){
   // Remount with matching manager ('default' for paginated, 'continuous' for scrolled)
   // instead of calling rendition.flow(), which fires an unawaited internal display()
   // on ContinuousViewManager and races with resize/display (issue #15).
   mode=nextMode;
   pendingModeRemount=false;
   failureContext+=`|remount=${mode}`;
   rendition.destroy();
   rendition=undefined;
   reader.replaceChildren();
   // Yield one animation frame so WebView2 tears down the old iframe renderer
   // before attaching a fresh srcdoc iframe; retry once cleanly if a transient
   // srcdoc onload stall still occurs.
   await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
   if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
   mountRendition();
   await applyTheme();
   if(saved){
    try{
     await displayChapter(saved,5000);
    }catch(error){
     if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
     if(!(error instanceof Error&&error.message.includes('加载超时')))throw error;
     failureContext+='|remount-retry';
     rendition?.destroy();
     rendition=undefined;
     reader.replaceChildren();
     await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
     if(isReaderHidden()){pendingReflow=true;pendingModeRemount=true;return;}
     mountRendition();
     await applyTheme();
     await displayChapter(saved,10000);
    }
    await reanchorScrolled(saved);
   }
   applyHighlights(bookHighlights);
  }else{
   await applyTheme();
   // Suppress epub.js's unawaited internal `this.display()` inside `onResized`
   // when we are about to run our own awaited `displayChapter(saved)`, so two
   // `display()` chains never collide on the cleared stage.
   const prevLoc=rendition.location;
   if(saved)rendition.location=undefined;
   try{
    rendition.resize(reader.clientWidth,reader.clientHeight);
   }finally{
    if(saved&&!rendition.location)rendition.location=prevLoc;
   }
   if(saved){
    try{
     await displayChapter(saved,5000);
     await reanchorScrolled(saved);
    }catch(error){
     if(isReaderHidden()){pendingReflow=true;return;}
     if(!(error instanceof Error&&error.message.includes('加载超时')))throw error;
     failureContext+='|remount-retry';
     rendition.destroy();
     rendition=undefined;
     reader.replaceChildren();
     await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
     if(isReaderHidden()){pendingReflow=true;return;}
     mountRendition();
     await applyTheme();
     await displayChapter(saved,10000);
     await reanchorScrolled(saved);
     applyHighlights(bookHighlights);
    }
   }
  }
 }catch(error){
  if(isReaderHidden()){pendingReflow=true;return;}
  throw error;
 }finally{relocating=false;}
 await captureLocation();
 recoverNavigation();
}
function clearTtsHighlight(){
 if(ttsActiveCfi&&rendition){
  try{rendition.annotations.remove(ttsActiveCfi,'highlight');}catch{}
 }
 ttsActiveCfi=null;
}
function findSentenceInDocument(doc:Document, needleRaw:string){
 const clean=needleRaw.replace(/\s+/g,' ').trim();
 if(!clean)return null;
 const {nodes,text}=textNodes(doc);
 if(!nodes.length||!text)return null;
 const hay=text.toLocaleLowerCase();
 // Try exact sentence, then progressively shorter leading anchors to stay resilient against line wraps
 const candidates=[clean, clean.slice(0,28), clean.slice(0,14)].filter(s=>s.length>=4);
 for(const probe of candidates){
  const idx=hay.indexOf(probe.toLocaleLowerCase());
  if(idx!==-1){
   const end=Math.min(text.length, idx+clean.length);
   return rangeAtOffsets(doc,nodes,idx,end);
  }
 }
 return null;
}
function applyTtsAnnotation(cfi:string, scrollRange?:Range){
 clearTtsHighlight();
 if(!rendition||!cfi)return;
 const dark=isDarkTheme();
 const fill=theme?.accent||'#F59E0B';
 try{
  rendition.annotations.highlight(
   cfi,
   {tts:true},
   undefined,
   'glow-tts-active',
   {fill,'fill-opacity':dark?'0.38':'0.26','mix-blend-mode':dark?'screen':'multiply'}
  );
  ttsActiveCfi=cfi;
 }catch{}
 if(scrollRange){
  const el=scrollRange.startContainer.nodeType===Node.ELEMENT_NODE
   ?(scrollRange.startContainer as Element)
   :scrollRange.startContainer.parentElement;
  try{
   el?.scrollIntoView({behavior:theme?.reduced_motion?'auto':'smooth',block:'center'});
  }catch{}
 }
}
async function highlightTtsSentence(sentence:string){
 if(!rendition||!book||!sentence.trim()){clearTtsHighlight();return;}
 // 1. Search currently mounted iframe content first
 for(const content of rendition.getContents()){
  try{
   const range=findSentenceInDocument(content.document,sentence);
   if(range){
    const cfi=content.cfiFromRange(range);
    if(cfi){
     if(mode==='paginated'){
      await displayChapter(cfi);
      await captureLocation();
     }
     applyTtsAnnotation(cfi,range);
     return;
    }
   }
  }catch{}
 }
 // 2. Auto page-turn / chapter advance: scan current and next 2 spine items
 const currentIndex=currentCfi?book.spine.get(currentCfi)?.index??0:0;
 const items=book.spine?.spineItems||[];
 for(let i=Math.max(0,currentIndex);i<Math.min(items.length,currentIndex+3);i++){
  const section=items[i];
  if(!section)continue;
  try{
   await withTimeout(Promise.resolve(section.load(book.load.bind(book))),8000,'朗读同步');
   const range=findSentenceInDocument(section.document,sentence);
   if(range){
    const cfi=section.cfiFromRange(range);
    if(cfi){
     triggerPageTransition();
     await displayChapter(cfi);
     await captureLocation();
     applyTtsAnnotation(cfi);
     return;
    }
   }
  }catch{}
 }
}
window.glowReceive=(cmd)=>{
 if(cmd.version!==1||cmd.session!==session||!Number.isSafeInteger(cmd.request_id)||cmd.request_id<=lastCommand)return;
 lastCommand=cmd.request_id;
 // Cancel any in-flight whole-book search synchronously at the current chapter
 // boundary and notify the host with its search_id before chaining commands.
 let searchGenForCmd=0;
 let searchIdForCmd:number|undefined;
 if(cmd.kind==='search'||cmd.kind==='open'||cmd.kind==='locate'||cmd.kind==='next'||cmd.kind==='prev'||cmd.kind==='configure'||cmd.kind==='restore'){
  cancelPendingSearch();
  searchGenForCmd=searchGeneration;
  if(cmd.kind==='search'&&(cmd.query||'').trim().length>0){
   searchIdForCmd=cmd.search_id;
   pendingSearch={gen:searchGenForCmd,id:searchIdForCmd};
  }
 }
 queue=queue.then(async()=>{
  if(disposed)return;
  failureContext=`cmd=${cmd.kind}#`+cmd.request_id;
  switch(cmd.kind){
   case 'open':clearTtsHighlight();await open(cmd);break;
   case 'configure':await reflow(cmd);break;
   case 'locate':
    if(rendition){triggerPageTransition();await displayChapter(cmd.cfi||cmd.href);await captureLocation();recoverNavigation();}
    break;
   case 'next':
    hideEcho();
    if(rendition){triggerPageTransition();await rendition.next();await captureLocation();recoverNavigation();}
    break;
   case 'prev':
    hideEcho();
    if(rendition){triggerPageTransition();await rendition.prev();await captureLocation();recoverNavigation();}
    break;
   case 'restore':await reflow(cmd);break;
   case 'search':await searchBook(cmd.query||'',searchGenForCmd,searchIdForCmd);break;
   case 'highlight':
    if(cmd.highlight){
     const idx=bookHighlights.findIndex(item=>item.cfi===cmd.highlight!.cfi);
     if(idx>=0)bookHighlights[idx]=cmd.highlight;
     else bookHighlights.push(cmd.highlight);
     addHighlight(cmd.highlight);
    }
    break;
   case 'unhighlight':
    bookHighlights=bookHighlights.filter(item=>item.cfi!==cmd.cfi);
    removeHighlight(cmd.cfi||'');
    break;
   case 'tts_highlight':
    await highlightTtsSentence(cmd.text||'');
    break;
   case 'tts_clear':
    clearTtsHighlight();
    break;
  }
 }).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
};
function collectVisibleAnchors(filterSectionIdx?:number){
 const ids:string[]=[];
 if(!rendition)return ids;
 const containerRect=reader.getBoundingClientRect();
 for(const content of rendition.getContents()){
  if(typeof filterSectionIdx==='number'&&content.sectionIndex!==filterSectionIdx)continue;
  try{
   const frameRect=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
   if(!frameRect)continue;
   for(const el of content.document.querySelectorAll('[id]')){
    const id=el.id;
    if(!id)continue;
    const r=el.getBoundingClientRect();
    const top=frameRect.top+r.top, bottom=frameRect.top+r.bottom;
    const left=frameRect.left+r.left, right=frameRect.left+r.right;
    if(bottom>containerRect.top&&top<containerRect.bottom&&right>containerRect.left&&left<containerRect.right){
     ids.push(id);
    }
   }
  }catch{}
 }
 return ids;
}
function checkRestoreState(preCfi:string,expectedMode:string){
 const manager=String(rendition?.settings?.manager||'');
 const expectedManager=expectedMode==='paginated'?'default':'continuous';
 const targetIdx=preCfi?book?.spine?.get(preCfi)?.index:undefined;
 const visibleAnchors=collectVisibleAnchors(typeof targetIdx==='number'?targetIdx:undefined);
 const anchorMatches=[...preCfi.matchAll(/\[([^\]]+)\]/g)].map(m=>m[1]);
 const preAnchorId=anchorMatches.find(id=>/^p\d+$/.test(id))||anchorMatches.at(-1)||'';
 const anchorVisible=!!preAnchorId&&visibleAnchors.includes(preAnchorId);
 let inCfiRange=false;
 if(preCfi&&currentCfi&&currentEndCfi){
  try{
   const cmp=new EpubCFI();
   inCfiRange=cmp.compare(preCfi,currentCfi)>=0&&cmp.compare(preCfi,currentEndCfi)<=0;
  }catch{}
 }
 let adjacentPage=false;
 if(preAnchorId&&rendition){
  const containerRect=reader.getBoundingClientRect();
  const viewW=Math.max(containerRect.width,reader.clientWidth,1);
  const viewH=Math.max(containerRect.height,reader.clientHeight,1);
  for(const content of rendition.getContents()){
   if(typeof targetIdx==='number'&&content.sectionIndex!==targetIdx)continue;
   try{
    const el=content.document.getElementById(preAnchorId);
    if(!el)continue;
    const frameRect=(content.window.frameElement as HTMLElement|null)?.getBoundingClientRect();
    if(!frameRect)continue;
    const r=el.getBoundingClientRect();
    const relLeft=frameRect.left+r.left-containerRect.left;
    const relTop=frameRect.top+r.top-containerRect.top;
    if(mode==='paginated'){
     if(relLeft>=-viewW*1.15&&relLeft<=viewW*1.15)adjacentPage=true;
    }else{
     if(relTop>=-viewH*1.15&&relTop<=viewH*1.15)adjacentPage=true;
    }
   }catch{}
  }
 }
 const preChapter=preCfi.split('!')[0]||'';
 const sameChapter=!!preChapter&&currentCfi.startsWith(preChapter);
 const modeOk=mode===expectedMode&&manager===expectedManager;
 const rangeOk=Boolean(currentCfi&&currentEndCfi);
 const positionOk=!preCfi
  ||inCfiRange
  ||anchorVisible
  ||adjacentPage
  ||(!preAnchorId&&sameChapter&&displayedPage<=2);
 const settling=relocating||pendingReflow||pendingModeRemount;
 const ok=!settling&&modeOk&&rangeOk&&positionOk&&!readerFailed;
 return {
  ok,
  settling,
  mode,
  expectedMode,
  manager,
  expectedManager,
  cfi:currentCfi,
  endCfi:currentEndCfi,
  displayedPage,
  displayedTotal,
  visibleAnchors,
  preAnchorId,
  inCfiRange,
  anchorVisible,
  adjacentPage,
  sameChapter,
  hidden:document.hidden,
  readerWidth:reader.clientWidth,
  readerHeight:reader.clientHeight,
  locationSeq,
 };
}
// Read-only probes for native smoke & failure diagnostics; never part of the bridge.
(window as any).__glowDebug=()=>({cfi:currentCfi,endCfi:currentEndCfi,href:currentHref,mode,manager:String(rendition?.settings?.manager||''),displayedPage,displayedTotal,visibleAnchors:collectVisibleAnchors(),failed:readerFailed,searchGen:searchGeneration,locationSeq,hidden:document.hidden,readerWidth:reader.clientWidth,readerHeight:reader.clientHeight,pendingReflow,pendingModeRemount,lastFailure:failureContext,failures:failureLog.slice(-8),status:status.textContent});
(window as any).__glowCheckRestore=checkRestoreState;
let resizeTimer:ReturnType<typeof setTimeout>;
let lastObservedW=0, lastObservedH=0;
new ResizeObserver(()=>{clearTimeout(resizeTimer);resizeTimer=setTimeout(()=>{
 const w=reader.clientWidth, h=reader.clientHeight;
 if(!rendition||document.hidden||w<=0||h<=0)return;
 const widthChanged=w!==lastObservedW;
 const heightChanged=h!==lastObservedH;
 lastObservedW=w; lastObservedH=h;
 if(!pendingReflow&&!widthChanged&&(mode==='scrolled'||!heightChanged)){
  if(pendingLocationSync){
   pendingLocationSync=false;
   queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] resize-location-sync');failure(reason);});
  }
  return;
 }
 queue=queue.then(()=>{failureContext='cmd=resize-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
},150);}).observe(reader);
document.addEventListener('visibilitychange',()=>{
 if(document.hidden||!rendition)return;
 if(pendingReflow){
  queue=queue.then(()=>{failureContext='cmd=visibility-restore';return reflow({version:1,session,request_id:0,kind:'restore'});}).catch(reason=>{console.error('[GLOW_FAILURE] '+failureContext);failure(reason);});
 }else if(pendingLocationSync){
  pendingLocationSync=false;
  queue=queue.then(()=>captureLocation()).catch(reason=>{console.error('[GLOW_FAILURE] visibility-location-sync');failure(reason);});
 }
});
window.addEventListener('beforeunload',()=>{disposed=true;clearTimeout(resizeTimer);rendition?.destroy();book?.destroy();});
send({kind:'ready'});
