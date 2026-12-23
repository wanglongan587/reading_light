"use strict";(()=>{var kt=Object.defineProperty;var _t=(d,e,t)=>e in d?kt(d,e,{enumerable:!0,configurable:!0,writable:!0,value:t}):d[e]=t;var s=(d,e,t)=>_t(d,typeof e!="symbol"?e+"":e,t);var B={rms:0,bass:1,mid:2,treble:3,onset:4,voice:5,piano_pulse:6,crackle_pulse:7,bands_start:8,bands_count:24,breath_factor:32,dim_factor:33,playing_bit:34};var Se=["dust_particles","cover_mosaic","star_river","eclipse_halo","neon_drizzle","prism_flock","abyssal_bloom","sonic_topography","vinyl_orbit","tunnel_drum","planet"],Mt=["aurora_veil","firefly_glade","mist_shafts","snowfall_hush","ink_wash_hills","tide_lull","jellyfish_drift","sakura_drift","leaf_shadows","tea_steam","candle_screen"],Be={amber:{primary:"#d9944e",primaryRgb:[217,148,78],coreRgb:[255,241,208],bgTop:"#16110e",bgBottom:"#1f1610",fluidA:"#102542",fluidB:"#bc7c44"},ember:{primary:"#e06d53",primaryRgb:[224,109,83],coreRgb:[255,210,157],bgTop:"#150f0d",bgBottom:"#211310",fluidA:"#1d1430",fluidB:"#c25a42"},starry:{primary:"#5a96bd",primaryRgb:[90,150,189],coreRgb:[216,243,255],bgTop:"#0f151e",bgBottom:"#161f2b",fluidA:"#0c1a34",fluidB:"#4a84ae"},rose:{primary:"#c97b84",primaryRgb:[201,123,132],coreRgb:[255,229,236],bgTop:"#161114",bgBottom:"#21171c",fluidA:"#201530",fluidB:"#be7682"}},Ie=["rain_glass","dust_particles","star_river","eclipse_halo","vinyl_orbit","tunnel_drum","planet","hearth_ember","moonlit_caustics"],Te=.45,Re=50;function me(d){let e=t=>{let i=Math.min(1,Math.max(0,t/255));return i<=.04045?i/12.92:Math.pow((i+.055)/1.055,2.4)};return .2126*e(d[0])+.7152*e(d[1])+.0722*e(d[2])}function He(d,e){let t=Math.max(d,e),i=Math.min(d,e);return(t+.05)/(i+.05)}function Ee(d){try{let e=document.createElement("canvas");e.width=32,e.height=18;let t=e.getContext("2d",{willReadFrequently:!0});if(!t)return null;t.drawImage(d,0,0,e.width,e.height);let i=t.getImageData(0,0,e.width,e.height).data,a=[];for(let o=0;o<i.length;o+=4)a.push(me([i[o],i[o+1],i[o+2]]));return a.length===0?null:(a.sort((o,r)=>o-r),a[Math.min(a.length-1,Math.floor(a.length*.95))])}catch{return null}}function we(d,e){if(e===null||!Number.isFinite(e)){delete d.dataset.backdropLuma;return}d.dataset.backdropLuma=e.toFixed(3)}function At(d){let e=2166136261;for(let t=0;t<d.length;t++)e^=d.charCodeAt(t),e=Math.imul(e,16777619);return e>>>0}function le(d,e){return d==="rain_glass"||d==="dust_particles"||d==="cover_mosaic"||d==="star_river"||d==="eclipse_halo"||d==="neon_drizzle"||d==="prism_flock"||d==="abyssal_bloom"||d==="sonic_topography"||d==="vinyl_orbit"||d==="tunnel_drum"||d==="planet"||d==="pure_glass"||d==="hearth_ember"||d==="moonlit_caustics"||d==="aurora_veil"||d==="firefly_glade"||d==="mist_shafts"||d==="snowfall_hush"||d==="ink_wash_hills"||d==="tide_lull"||d==="jellyfish_drift"||d==="sakura_drift"||d==="leaf_shadows"||d==="tea_steam"||d==="candle_screen"?d:e==="lofi-rain"||e==="offline-piano-rain"||e==="glow-night-talk"?"rain_glass":e==="deep-space-sleep"?"planet":e==="local-tape-fm"?"vinyl_orbit":e==="midnight-jazz"?"hearth_ember":e==="classical-nocturne"||e==="book-echo-fm"?"moonlit_caustics":Ie[At(e)%Ie.length]}var ae=class{constructor(e,t={},i=0){s(this,"kind","canvas2d");s(this,"canvas");s(this,"ctx");s(this,"options");s(this,"osReducedMotionQuery");s(this,"onReducedMotionChange");s(this,"width",1280);s(this,"height",720);s(this,"dpr",1);s(this,"active",!1);s(this,"frozen",!1);s(this,"stateRev",0);s(this,"state",null);s(this,"textRect",{x:0,y:0,w:0,h:0});s(this,"pointer",{px:.5,py:.5,down:!1,speed:0});s(this,"animTime",0);s(this,"lastStepTimeDelta",0);s(this,"lastRafAt",0);s(this,"lastAmbientFrameAt",0);s(this,"rafId",null);s(this,"rafCount",0);s(this,"destroyed",!1);s(this,"onVisibilityChange");s(this,"lastTelemetryAt",0);s(this,"targetRms",0);s(this,"displayRms",0);s(this,"bass",0);s(this,"onset",0);s(this,"pianoPulse",0);s(this,"cracklePulse",0);s(this,"prevPiano",0);s(this,"prevOnset",0);s(this,"lastRippleTime",-1);s(this,"breathFactor",.35);s(this,"dimFactor",1);s(this,"bands",new Float32Array(24));s(this,"backdropToken",0);s(this,"backdropKind","none");s(this,"bitmap",null);s(this,"fetchAbort",null);s(this,"videoEl",null);s(this,"videoAbort",null);s(this,"videoReady",!1);s(this,"videoProbeTimer",null);s(this,"videoToken",0);s(this,"videoState","idle");s(this,"videoCommittedReadyState",0);s(this,"videoFramesPresented",0);s(this,"videoErrorCode",0);s(this,"videoLoadStartedAt",0);s(this,"videoLoadMs",0);s(this,"videoEvents",[]);s(this,"contextLostCount",0);s(this,"backdropLuma",null);s(this,"densityScale",1);s(this,"particles",[]);s(this,"rainDrops",[]);s(this,"mosaicCache",null);s(this,"ripples",Array.from({length:8},()=>({cx:.5,cy:.5,birthTime:0,strength:0})));s(this,"rippleCursor",0);s(this,"onRaf",e=>{if(this.rafId=null,this.destroyed||!this.active||this.isPageHidden()||this.frozen||this.isReducedMotion()||this.state===null){this.lastStepTimeDelta=0;return}if(this.isAmbientIdle()&&e-this.lastAmbientFrameAt<Re){this.rafId=requestAnimationFrame(this.onRaf);return}this.lastAmbientFrameAt=e,this.rafCount+=1;let t=Math.min(.05,Math.max(.001,(e-this.lastRafAt)/1e3));this.lastRafAt=e,this.applyTelemetryWatchdog(e);let i=t*this.getTimeScale();this.animTime+=i,this.lastStepTimeDelta=i,this.drawFrame(t),this.rafId=requestAnimationFrame(this.onRaf)});this.canvas=e,this.options=t,this.contextLostCount=i,this.ctx=e.getContext("2d",{alpha:!1}),this.osReducedMotionQuery=typeof window<"u"&&typeof window.matchMedia=="function"?window.matchMedia("(prefers-reduced-motion: reduce)"):null,this.onReducedMotionChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},this.osReducedMotionQuery?.addEventListener("change",this.onReducedMotionChange),this.onVisibilityChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},typeof document<"u"&&document.addEventListener("visibilitychange",this.onVisibilityChange),this.initParticles(),this.initRainDrops(),this.ripples[0]={cx:.42,cy:.55,birthTime:0,strength:.45},this.resize(e.clientWidth||1280,e.clientHeight||720,window.devicePixelRatio||1),this.drawFrame(0)}initParticles(){let e=Math.max(24,Math.round(96*this.densityScale));this.particles=[];for(let t=0;t<e;t++){let i=t*2654435761>>>0,a=(i&65535)/65536,o=(i>>>16&65535)/65536,r=((t+7)*1597334677>>>16)/65536;this.particles.push({x:a,y:o,vx:(r-.5)*.02,vy:.015+a*.04,size:1.5+r*4.5,alpha:.08+o*.22,phase:a*Math.PI*2})}}initRainDrops(){let i=[],a=49734321,o=()=>{a=a+1831565813>>>0;let r=a;return r=Math.imul(r^r>>>15,r|1),r^=r+Math.imul(r^r>>>7,r|61),((r^r>>>14)>>>0)/4294967296};for(let r=0;r<17;r++)for(let n=0;n<30;n++)i.push({x:(n+.15+o()*.7)/30,y:(r+.15+o()*.7)/17,r:2.6+Math.pow(o(),1.6)*6,phase:o(),rank:o(),slide:o()>.93?.6+o()*.8:0});this.rainDrops=i}pushRipple(e,t,i){this.ripples[this.rippleCursor]={cx:Math.max(.05,Math.min(.95,e)),cy:Math.max(.05,Math.min(.95,t)),birthTime:this.animTime,strength:Math.max(.15,Math.min(1,i))},this.rippleCursor=(this.rippleCursor+1)%8,this.lastRippleTime=this.animTime}publishLuma(e){let t=e?Ee(e):null;this.backdropLuma=t,we(this.canvas,t)}isReducedMotion(){return!!(this.state?.reduced_motion||this.osReducedMotionQuery?.matches)}isAmbientIdle(){return this.state?!!!(this.state.playing&&!this.state.paused)&&this.state.lamp_mode!=="breathe_478":!0}isPageHidden(){return typeof document<"u"&&!!document.hidden}getResolvedScene(){return le(this.state?.visual.scene??"auto",this.state?.station_id??"lofi-rain")}getTimeScale(){if(this.isReducedMotion()||this.frozen||!this.active||this.isPageHidden())return 0;let e=this.state?.visual.mood_preset??"balanced",t=e==="calm"?.55:e==="expressive"?1.35:1;return this.isAmbientIdle()?t*Te:t}setState(e,t){this.state=e,this.stateRev=t,this.dimFactor=Math.max(.08,Math.min(1,e.dim_factor??1)),e.visual.backdrop_mode==="fluid"?this.backdropKind="fluid":this.videoEl&&this.videoReady?this.backdropKind="custom_video":this.bitmap||(this.backdropKind="none"),this.syncLoopState(),this.syncVideoPlayback(),(this.isReducedMotion()||this.frozen||!this.active)&&(this.lastStepTimeDelta=0,this.isPageHidden()||this.drawFrame(0))}setTelemetry(e){if(e.length<35)return;this.lastTelemetryAt=performance.now(),this.targetRms=Math.max(0,Math.min(1,Number(e[B.rms])||0)),this.bass=Math.max(0,Math.min(1,Number(e[B.bass])||0)),this.onset=Math.max(0,Math.min(1,Number(e[B.onset])||0)),this.pianoPulse=Math.max(0,Math.min(1,Number(e[B.piano_pulse])||0)),this.cracklePulse=Math.max(0,Math.min(1,Number(e[B.crackle_pulse])||0)),this.breathFactor=Math.max(0,Math.min(1,Number(e[B.breath_factor])||0));let t=Number(e[B.dim_factor]);Number.isFinite(t)&&t>0&&(this.dimFactor=Math.max(.08,Math.min(1,t)));for(let o=0;o<24;o++)this.bands[o]=Math.max(0,Math.min(1,Number(e[B.bands_start+o])||0));let i=this.pianoPulse>.24&&this.prevPiano<=.24,a=this.onset>.36&&this.prevOnset<=.36;if((i||a)&&this.animTime-this.lastRippleTime>.18){let o=this.rippleCursor*1664525+Math.floor(this.animTime*100)>>>0,r=.2+(o&255)/255*.6,n=.22+(o>>>8&255)/255*.56;this.pushRipple(r,n,Math.max(this.pianoPulse,this.onset*.85))}this.prevPiano=this.pianoPulse,this.prevOnset=this.onset,!this.isReducedMotion()&&!this.frozen&&(this.displayRms=this.targetRms)}setActive(e){this.active=e,this.syncLoopState(),this.syncVideoPlayback()}setFrozen(e){this.frozen=e,e&&(this.lastStepTimeDelta=0),this.syncLoopState(),this.syncVideoPlayback()}getRenderScale(){return 1}setParticleDensity(e){this.densityScale=Math.max(.05,Math.min(1.5,e)),this.initParticles(),this.initRainDrops()}setTextRect(e){this.textRect={...e},(this.isReducedMotion()||this.frozen)&&this.drawFrame(0)}setPointer(e,t,i,a){let o=i&&!this.pointer.down;this.pointer={px:e,py:t,down:i,speed:a},(o||i&&a>.7&&this.animTime-this.lastRippleTime>.14)&&this.pushRipple(e,t,o?.85:.55)}triggerScatter(){for(let e of this.particles)e.x=(e.x+Math.cos(e.phase)*.12+1)%1,e.y=(e.y+Math.sin(e.phase)*.12+1)%1}async setBackdropImage(e,t){let i=++this.backdropToken;if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,!e){this.bitmap?.close(),this.bitmap=null,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none",this.publishLuma(null),this.drawFrame(0);return}let a=new AbortController;this.fetchAbort=a;try{let o=await fetch(e,{mode:"cors",signal:a.signal});if(i!==this.backdropToken||a.signal.aborted||this.destroyed)return;if(!o.ok)throw new Error(`HTTP ${o.status}`);let r=await o.blob();if(i!==this.backdropToken||a.signal.aborted||this.destroyed)return;let n=await createImageBitmap(r);if(i!==this.backdropToken||a.signal.aborted||this.destroyed){n.close();return}this.bitmap?.close(),this.bitmap=n,this.backdropKind=t?"custom_image":"station_image",this.publishLuma(n),this.drawFrame(0)}catch(o){if(i!==this.backdropToken||a.signal.aborted||this.destroyed||o?.name==="AbortError")return;this.bitmap?.close(),this.bitmap=null,this.backdropKind="none",this.publishLuma(null),this.options.onBackdropError?.(o instanceof Error?o.message:String(o))}}async setBackdropVideo(e){let t=++this.backdropToken;if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.bitmap?.close(),this.bitmap=null,!e){this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none",this.publishLuma(null),this.drawFrame(0);return}let i=++this.videoToken,a=()=>i===this.videoToken&&t===this.backdropToken&&!this.destroyed,o=new AbortController;this.videoAbort=o;let r=document.createElement("video");r.crossOrigin="anonymous",r.muted=!0,r.loop=!0,r.playsInline=!0,r.preload="auto",this.videoEl=r,this.videoReady=!1,this.videoState="loading",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.videoLoadStartedAt=performance.now(),this.videoLoadMs=0;let n=(f,m=0)=>{a()&&(this.releaseVideoElement(),this.backdropKind="none",this.videoState="error",this.videoErrorCode=m,this.publishLuma(null),this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.options.onBackdropError?.(f),this.drawFrame(0))};this.videoProbeTimer=window.setTimeout(()=>{!this.videoReady&&a()&&n("Video backdrop readiness probe timed out after 10s",r.error?.code??0)},1e4);let l=()=>{if(!(!a()||this.videoReady)&&!(r.readyState<2)){if(r.videoWidth<=0||r.videoHeight<=0||Math.max(r.videoWidth,r.videoHeight)>1920||Math.min(r.videoWidth,r.videoHeight)>1080){n(`Video backdrop exceeds 1080p (${r.videoWidth}x${r.videoHeight})`);return}this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoReady=!0,this.videoState="ready",this.videoCommittedReadyState=r.readyState,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.videoFramesPresented+=1,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"custom_video",this.publishLuma(r),this.syncVideoPlayback(),this.drawFrame(0)}};r.addEventListener("error",()=>{n("Video backdrop failed to load or decode",r.error?.code??0)},{signal:o.signal}),r.addEventListener("loadeddata",l,{signal:o.signal}),r.addEventListener("canplay",l,{signal:o.signal}),r.src=e,r.load(),r.readyState>=2&&l()}syncVideoPlayback(){let e=this.videoEl;!e||!this.videoReady||(this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isAmbientIdle()?e.play().catch(()=>{}):e.pause())}releaseVideoElement(){this.videoToken+=1,this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoAbort?.abort(),this.videoAbort=null;let e=this.videoEl;this.videoEl=null,this.videoReady=!1,e&&(e.pause(),e.removeAttribute("src"),e.load())}releaseMedia(){this.backdropToken+=1,this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.bitmap?.close(),this.bitmap=null,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none",this.publishLuma(null)}resize(e,t,i){this.width=Math.max(1,Math.round(e)),this.height=Math.max(1,Math.round(t)),this.dpr=Math.max(1,Math.min(2,i||1)),this.canvas.width=Math.max(1,Math.round(this.width*this.dpr)),this.canvas.height=Math.max(1,Math.round(this.height*this.dpr)),this.drawFrame(0)}warmUp(){}getDebugSnapshot(){this.applyTelemetryWatchdog(performance.now());let e=this.isReducedMotion()||this.frozen||!this.active||this.isPageHidden();return{renderer:"canvas2d",scene:this.getResolvedScene(),compileOk:!0,linkOk:!0,glError:0,timeDelta:e?0:this.lastStepTimeDelta,displayRms:this.displayRms,renderScale:1,contextLostCount:this.contextLostCount,active:this.active,reducedMotion:this.isReducedMotion(),frozen:this.frozen,backdropKind:this.backdropKind,stateRev:this.stateRev,softwareGl:!0,rendererString:"canvas2d",gpuFrameMs:0,gpuTimerQuery:!1,gpuQueryMs:null,lastDowngradeAt:0,backdropLuma:this.backdropLuma,rafCount:this.rafCount,videoState:this.videoState,videoReadyState:this.videoEl?.readyState??0,videoCommittedReadyState:this.videoCommittedReadyState,videoWidth:this.videoEl?.videoWidth??0,videoHeight:this.videoEl?.videoHeight??0,videoFramesPresented:this.videoFramesPresented,videoErrorCode:this.videoErrorCode,videoLoadMs:this.videoLoadMs,videoEvents:this.videoEvents.slice()}}destroy(){this.destroyed=!0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.osReducedMotionQuery?.removeEventListener("change",this.onReducedMotionChange),typeof document<"u"&&document.removeEventListener("visibilitychange",this.onVisibilityChange),this.releaseMedia()}syncLoopState(){if(this.destroyed)return;if(!(this.state!==null&&this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion())){this.lastStepTimeDelta=0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.isPageHidden()||this.drawFrame(0);return}this.rafId===null&&(this.lastRafAt=performance.now(),this.rafId=requestAnimationFrame(this.onRaf))}applyTelemetryWatchdog(e){if(this.lastTelemetryAt===0){this.displayRms=0;return}let t=e-this.lastTelemetryAt;if(t>145)this.targetRms=0,this.displayRms=0,this.bass=0,this.onset=0,this.pianoPulse=0,this.cracklePulse=0,this.bands.fill(0);else if(t>120){let i=Math.max(0,1-(t-120)/25);this.displayRms=this.targetRms*i}else!this.isReducedMotion()&&!this.frozen&&(this.displayRms+=(this.targetRms-this.displayRms)*.25)}drawCoverMedia(e,t,i,a,o,r,n=1,l=0){let f=i/Math.max(1,a),m=o/Math.max(1,r),u=o,v=r,c=0,p=0;m>f?(v=o/f,p=(r-v)*.5):(u=r*f,c=(o-u)*.5),e.save(),e.globalAlpha=n,l>.5&&"filter"in e&&(e.filter=`blur(${l.toFixed(1)}px)`),e.drawImage(t,c,p,u,v),e.restore()}drawFluid(e,t,i,a){let o=this.animTime*.05,r=Math.max(t,i);e.fillStyle="#050609",e.fillRect(0,0,t,i);let n=(c,p,y,g,b)=>{let S=e.createRadialGradient(c,p,0,c,p,y);S.addColorStop(0,`rgba(${g}, ${b})`),S.addColorStop(.55,`rgba(${g}, ${(b*.42).toFixed(3)})`),S.addColorStop(1,`rgba(${g}, 0)`),e.fillStyle=S,e.fillRect(0,0,t,i)},l=a.fluidA.replace("#",""),f=a.fluidB.replace("#",""),m=c=>`${parseInt(c.slice(0,2),16)}, ${parseInt(c.slice(2,4),16)}, ${parseInt(c.slice(4,6),16)}`,u=m(l),v=m(f);n(t*(.24+.07*Math.sin(o)),i*(.3+.06*Math.cos(o*.8)),r*.7,v,.26),n(t*(.82+.06*Math.cos(o*.7)),i*(.76+.07*Math.sin(o*.9)),r*.62,v,.2),n(t*(.78+.06*Math.sin(o*.6)),i*(.22+.05*Math.cos(o)),r*.66,u,.4),n(t*(.18+.06*Math.cos(o*.5)),i*(.82+.05*Math.sin(o*.7)),r*.58,u,.34)}drawPureStage(e,t,i,a){e.fillStyle="#050609",e.fillRect(0,0,t,i);let o=Math.max(t,i),r=this.animTime*.045,n=t*.24,l=i*.3,f=e.createRadialGradient(n,l,0,n,l,o*.62);f.addColorStop(0,`rgba(${a.primaryRgb[0]}, ${a.primaryRgb[1]}, ${a.primaryRgb[2]}, 0.10)`),f.addColorStop(1,"rgba(0, 0, 0, 0)"),e.fillStyle=f,e.fillRect(0,0,t,i);let m=e.createLinearGradient(0,i,t*.9,0),u=.5+Math.sin(r)*.12;m.addColorStop(Math.max(0,u-.28),"rgba(220, 235, 255, 0)"),m.addColorStop(u,"rgba(220, 235, 255, 0.022)"),m.addColorStop(Math.min(1,u+.28),"rgba(220, 235, 255, 0)"),e.fillStyle=m,e.fillRect(0,0,t,i)}drawPointCloud(e,t,i,a,o,r){let n=this.animTime,l=t/Math.max(1,i),f=Math.max(240,Math.round(1500*this.densityScale)),[m,u,v]=o.coreRgb,[c,p,y]=o.primaryRgb,g=R=>{let w=Math.sin(R*12.9898)*43758.5453;return w-Math.floor(w)},b=(R,w)=>Math.pow(.5+.5*Math.sin(n*w+R*6.2831),6),S=Math.max(1.5,2*this.dpr),P=this.textRect.w>.002&&this.textRect.h>.002,M=P?(this.textRect.x-.5)*l:0,x=P?1-(this.textRect.y+this.textRect.h*.5):.52;if(e.save(),e.globalCompositeOperation="lighter",a==="cover_mosaic"){let h=`${this.bitmap?"b"+this.bitmap.width:this.videoEl?"v":"n"}`;if(!this.mosaicCache||this.mosaicCache.key!==h){let A=document.createElement("canvas");A.width=96,A.height=54;let D=A.getContext("2d");if(D){D.fillStyle="#050609",D.fillRect(0,0,96,54);try{this.videoEl&&this.videoReady?D.drawImage(this.videoEl,0,0,96,54):this.bitmap&&D.drawImage(this.bitmap,0,0,96,54)}catch{}this.mosaicCache={key:h,data:D?D.getImageData(0,0,96,54).data:null}}}let T=this.mosaicCache?.data,_=t/96,C=i/54;for(let A=0;A<5184;A++){let D=A%96,V=Math.floor(A/96),H=T?T[A*4]:8,E=T?T[A*4+1]:9,k=T?T[A*4+2]:12,L=(.2126*H+.7152*E+.0722*k)/255,F=.42+.5*L,I=Math.max(1.5,Math.min(_,C)*(.22+.16*L));e.fillStyle=`rgba(${H}, ${E}, ${k}, ${F.toFixed(3)})`,e.fillRect((D+.5)*_-I/2,(V+.5)*C-I/2,I,I)}e.restore();return}for(let R=0;R<f;R++){let w=g(R*1.13+.1),h=g(R*2.71+1.7),T=g(R*3.97+4.1),_=g(R*5.31+9.2),C=w,A=h,D=0,V=S,H=`${m}, ${u}, ${v}`;if(a==="dust_particles"){let E=(w+n*.011*(.55+.45*(1-T))+.5)%1-.5,k=h-.5,L=-.1+Math.sin(E*2.6+n*.07)*.085+Math.sin(E*5.3-n*.05)*.03,F=Math.exp(-Math.pow((k-L)/(.085+.05*T),2));if(_>.15+r*.22+F*.46)continue;C=.5+E*1.1+Math.sin(n*.05+_*20)*.01,A=.5-k*1.1+Math.cos(n*.04+_*17)*.01,D=.3+.7*b(_,.5+T*1.4),V=S*(.8+Math.pow(T,2.8)*.75)}else if(a==="star_river"){let E=Math.floor(h*6);if(E<5){let k=(g(R*7.7+3.3)+n*(.026+T*.05+E*.005))%1;C=.5+(k-.5)*1.08;let L=E*1.31+T*.42,F=Math.sin(k*6.2831*(.9+E*.07)+L+n*.22),I=Math.sin(k*12.566+L*1.7-n*.13)*.22;A=.63+(E-2)*.099+(F+I)*(.039+E*.0055)+(h*6-E-.5)*.027+(_-.5)*.009,D=Math.min(1,k/.18)*Math.min(1,(1-k)/.18)*(.34+.66*b(_,.9+T*.7))}else C=w,A=.08+h*.42,D=T<.3+.4*r?.22+.62*b(_,.4+T):0}else if(a==="eclipse_halo"){let E=Math.floor(h*8),k=(E+.5)/8,L=h*8-E,F=w*6.2831+E*.47+n*(.035+k*.026),I=(.92+k*3.18+(L-.5)*.24+this.bass*.2)*.112,N=Math.cos(F)*I*(1.18+k*.1),W=Math.sin(F)*I*(.49+k*.2);C=.5+N/l,A=.52-W,D=.22+Math.exp(-Math.pow((L-.5)/.2,2))*.78,H=k>.5?"238, 184, 97":"122, 209, 255"}else if(a==="neon_drizzle"){let E=Math.floor(w*52),k=h*29-Math.floor(h*29),L=g(Math.floor(h*29)*13.7+E*3.3),F=(L+n*(.2+g(E*7.31)*.38)*.42)%1;C=(E+.5)/52+Math.sin(F*9+E*1.7)*.004,A=.6-F*1.2+k*(.045+T*.075),D=(1-k)*(.26+.58*(1-k)+.2*b(_,1.2+L)),H=L>.84?"255, 184, 77":L>.4?"255, 66, 161":"51, 224, 255"}else if(a==="prism_flock"){let E=Math.floor(h*12),k=g(E*23.73+4),L=E%4-1.5,F=Math.floor(E/4)-1,I=n*(.018+k*.018),N=(L*2.42+Math.sin(I+k*8)*.48)*.2,W=(F*2.1+Math.cos(I*.83+k*9)*.36)*.2,$=w<.5?-1:1,K=Math.abs(w*2%1-.5)*2,q=h*12-E,O=Math.sin(n*(.72+k*.35)+E*1.7)*.34,j=$*K*(.9+.1*q),Z=K*(.28+O*.55)*(1-q*.85)-q*.1,ee=-.2+(k-.5)*.7,pe=j*Math.cos(ee)-Z*Math.sin(ee),wt=j*Math.sin(ee)+Z*Math.cos(ee);C=.5+(N+pe*.165)/l,A=.5-(W+wt*.165),D=.3+.6*Math.min(1,K*3)*(1-q),H=$<0?"107, 240, 209":"245, 158, 235"}else if(a==="abyssal_bloom"){let E=Math.pow(h,.72),k=w*6.2831+E*.72+n*.018,L=.5+.5*Math.cos(k*9-E*3.8),F=E*(3.3+this.bass*.3)*(.78+L*.34)*.118;C=.5+Math.cos(k)*F/l,A=.52-Math.sin(k)*F*.82,D=(.3+L*.4)*Math.min(1,E/.1),H=E>.64?"219, 247, 242":E>.3?"107, 92, 235":"13, 51, 87"}else if(a==="sonic_topography"){let E=h,k=Math.min(23,Math.floor(w*24)),L=(this.bands[k]??0)*.6,F=1-E*.46;C=.5+(w-.5)*1.7*F/l,A=.86-E*.44-L*.34*(1-E*.55),D=.38+L*.62,H=L>.35?"255, 77, 36":"13, 122, 255"}else if(a==="vinyl_orbit"){let k=.7407407407407407,L=Math.max(M-.3*.8,-.5*l+.3+.02),F=x+.035;if(h<.045)C=.5+(L+.335+(.3*.86-.335)*w)/l,A=F-(.205+(.3*.13-.205)*w),D=.3+.34*Math.max(0,(w-.9)*10),V=S*(.9+.7*Math.max(0,(w-.9)*10));else{let I=w*6.2831+n*.26,N;if(h<.27){N=Math.sqrt(4e-4+.0152*((h-.045)/.225))*k;let O=.5+.5*Math.sin(N*520+Math.sin(I*3)*1.6);H=`${Math.round(c+(m-c)*(.25+.55*O))}, ${Math.round(p+(u-p)*(.25+.55*O))}, ${Math.round(y+(v-y)*(.25+.55*O))}`,D=.34+.44*O}else{N=(.142+(.405-.142)*(Math.floor((h-.27)/.705*46)+.5)/46)*k;let O=N/k;if(O>.214&&O<.226||O>.306&&O<.318)continue;let j=Math.pow(Math.abs(Math.cos(I-.95)),4),Z=Math.exp(-Math.pow((O-n*.42%1*.46)/.016,2))*this.bass;D=.22+.7*j+Z*.5,H=j>.5?"236, 228, 214":"153, 168, 199"}let W=Math.cos(I)*N,$=Math.sin(I)*N*.42,K=Math.cos(-.24),q=Math.sin(-.24);C=.5+(L+W*K-$*q)/l,A=F-(W*q+$*K)}}else if(a==="tunnel_drum"){let E=Math.floor(h*20),k=((E+.5)/20+n*.05)%1,L=.055+(1.28-.055)*k,F=w*6.2831+E*.24+n*.05;C=.5+Math.cos(F)*L/l,A=.5-Math.sin(F)*L*.94;let I=Math.pow(.5+.5*Math.cos(F-E*.9-n*.42),2);D=Math.min(1,k/.14)*Math.min(1,(1-k)/.16)*(.34+.66*I),V=S*(.9+.8*k),H=k>.55?`${m}, ${u}, ${v}`:"150, 168, 205"}else if(a==="planet"){let k=Math.max(M-.168-.03,-.5*l+.168+.07),L=x-.05,F=Math.cos(.36),I=Math.sin(.36);if(h<.6){let N=Math.asin(Math.max(-.999,Math.min(.999,h/.6*2-1))),W=w*6.2831+n*.14,$=Math.cos(N)*Math.cos(W),K=Math.sin(N),q=Math.cos(N)*Math.sin(W),O=$*F-K*I,j=$*I+K*F,Z=O*-.74+j*.44+q*.5,ee=Math.max(0,Math.min(1,(Z+.1)/.72)),pe=.5+.5*Math.sin(N*13+Math.sin(W*2+n*.17)*.45);if(q<-.25)continue;C=.5+(k+O*.168)/l,A=L-j*.168,D=(.05+.8*ee)*(.55+.45*pe),H=pe>.5?"237, 204, 153":"102, 133, 184"}else{let N=(h-.6)/.4,W=w*6.2831+n*(.09-.035*N),$=(1.34+(2.22-1.34)*Math.pow(N,.85))*.168;if($>1.9*.168&&$<1.965*.168)continue;let K=Math.cos(W)*$,q=Math.sin(W)*$,O=-q*Math.sin(.4),j=q*Math.cos(.4),Z=K*F-O*I,ee=K*I+O*F;if(j<0&&Math.hypot(Z,ee)<.168)continue;C=.5+(k+Z)/l,A=L-ee,D=.2+.62*Math.pow(Math.abs(Math.cos(W-.55)),2),H="204, 230, 255"}}D<=.01||(e.fillStyle=`rgba(${H}, ${Math.min(1,D*(.55+.45*r)).toFixed(3)})`,e.fillRect(C*t-V/2,A*i-V/2,V,V))}e.restore()}drawBead(e,t,i,a,o){e.beginPath(),e.arc(t,i,a,0,Math.PI*2),e.fillStyle=`rgba(255, 255, 255, ${(.09*o).toFixed(3)})`,e.fill(),e.lineWidth=Math.max(.6,a*.13),e.strokeStyle=`rgba(6, 8, 12, ${(.3*o).toFixed(3)})`,e.stroke(),e.beginPath(),e.arc(t-a*.34,i-a*.34,Math.max(.5,a*.2),0,Math.PI*2),e.fillStyle=`rgba(255, 255, 255, ${(.45*o).toFixed(3)})`,e.fill()}drawRain(e,t,i,a,o){let r=this.animTime*.2,n=Math.min(t,i),l=.22+a*.78,[f,m,u]=o.coreRgb;for(let v of this.rainDrops){if(v.rank>l)continue;let c=(r+v.phase)%1,p=Math.min(1,c/.03)*Math.min(1,(1-c)/.03);if(p<=.02)continue;let y=v.r*this.dpr*(.65+.35*a),g=v.x*t,b=v.y*i;if(v.slide>0){let S=c<.85?c/.85:1-(c-.85)/.15,P=S*S*(3-2*S);b=(v.y+P*.14*v.slide)%1*i,g+=Math.sin(b/n*20+v.phase*6.2832)*3.5*this.dpr;let M=n*.05*v.slide,x=e.createLinearGradient(g,b-y,g,b-y-M);x.addColorStop(0,`rgba(${f}, ${m}, ${u}, ${(.09*p).toFixed(3)})`),x.addColorStop(1,`rgba(${f}, ${m}, ${u}, 0)`),e.strokeStyle=x,e.lineWidth=Math.max(1,y*.42),e.beginPath(),e.moveTo(g,b-y),e.lineTo(g,b-y-M),e.stroke()}this.drawBead(e,g,b,y,p)}}drawHealingScene(e,t,i,a,o,r){let n=this.animTime,[l,f,m]=o.coreRgb,u=c=>{let p=Math.sin(c*12.9898)*43758.5453;return p-Math.floor(p)},v=Math.min(t,i);if(e.save(),e.globalCompositeOperation="lighter",a==="aurora_veil")for(let c=0;c<4;c++){let p=t*(.2+.2*c+.05*Math.sin(n*.05+c)),y=i*(.08+.05*Math.sin(n*.05+c*2)),g=t*.36,b=(.1+.08*r)*(1-.2*c),S=e.createLinearGradient(0,y,0,y+i*.55);S.addColorStop(0,`rgba(60, 190, 160, ${b.toFixed(3)})`),S.addColorStop(.55,`rgba(112, 96, 190, ${(b*.6).toFixed(3)})`),S.addColorStop(1,"rgba(60, 190, 160, 0)"),e.fillStyle=S,e.fillRect(p-g/2,y,g,i*.55);for(let P=0;P<18;P++){let M=p-g/2+P/18*g;e.fillStyle=`rgba(150, 230, 210, ${Math.max(.01,.03+.04*Math.sin(n*.12+P+c)).toFixed(3)})`,e.fillRect(M,y,Math.max(1.5,t*.003),i*.34)}}else if(a==="firefly_glade")for(let c=0;c<48;c++){let p=u(c*1.13+.1),y=u(c*2.71+1.7),g=u(c*3.97+4.1),b=(p+.05*Math.sin(n*.11+c))*t,S=i*(.35+.6*y),P=Math.max(.05,Math.pow(.5+.5*Math.sin(n*(.35+.25*g)+c),2)),M=(3+6*g)*this.dpr,x=e.createRadialGradient(b,S,0,b,S,M);x.addColorStop(0,`rgba(190, 225, 120, ${(.55*P).toFixed(3)})`),x.addColorStop(1,"rgba(190, 225, 120, 0)"),e.fillStyle=x,e.beginPath(),e.arc(b,S,M,0,Math.PI*2),e.fill()}else if(a==="mist_shafts"){for(let c=0;c<6;c++){let p=.15+c*.11+.03*Math.sin(n*.02+c),y=(.07+.05*r)*(.6+.4*Math.sin(n*.05+c*1.7)),g=e.createLinearGradient(0,0,t*.9,i*.9);g.addColorStop(0,`rgba(${l}, ${f}, ${m}, ${y.toFixed(3)})`),g.addColorStop(1,`rgba(${l}, ${f}, ${m}, 0)`),e.fillStyle=g,e.beginPath(),e.moveTo(0,0),e.lineTo(Math.cos(p)*t*1.4,Math.sin(p)*t*1.4),e.lineTo(Math.cos(p+.07)*t*1.4,Math.sin(p+.07)*t*1.4),e.closePath(),e.fill()}for(let c=0;c<2;c++){let p=t*(.35+.3*c+.05*Math.sin(n*.012+c)),y=i*(.42+.18*c),g=e.createRadialGradient(p,y,0,p,y,v*.55);g.addColorStop(0,"rgba(205, 220, 235, 0.06)"),g.addColorStop(1,"rgba(205, 220, 235, 0)"),e.fillStyle=g,e.fillRect(0,0,t,i)}}else if(a==="snowfall_hush"){for(let c=0;c<90;c++){let p=u(c*1.13+.1),y=u(c*2.71+1.7),g=u(c*3.97+4.1),b=.035+.05*g,S=(y+n*b)%1*i,P=(p+.02*Math.sin(n*.5+c))*t,M=(1.5+3.5*(1-g))*this.dpr;e.fillStyle=`rgba(225, 235, 255, ${(.2+.45*(1-g)).toFixed(3)})`,e.beginPath(),e.arc(P,S,M,0,Math.PI*2),e.fill()}for(let[c,p]of[[0,0],[t,0],[0,i],[t,i]]){let y=e.createRadialGradient(c,p,0,c,p,v*.6);y.addColorStop(0,"rgba(200, 220, 255, 0.09)"),y.addColorStop(1,"rgba(200, 220, 255, 0)"),e.fillStyle=y,e.fillRect(0,0,t,i)}}else if(a==="ink_wash_hills")for(let c=0;c<4;c++){let p=c/3,y=i*(.34+.5*p),g=i*(.04+.09*p),b=.006-.003*p,S=e.createLinearGradient(0,y-g,0,y+i*.22),P=.16+.36*p;S.addColorStop(0,`rgba(${l}, ${f}, ${m}, ${P.toFixed(3)})`),S.addColorStop(1,`rgba(${l}, ${f}, ${m}, 0)`),e.fillStyle=S,e.beginPath(),e.moveTo(0,i);for(let M=0;M<=t;M+=Math.max(4,t/120)){let x=c*2.3,R=y+g*(Math.sin(M*b+x)+.5*Math.sin(M*b*2.3+2*x)+.25*Math.sin(M*b*4.7+3*x));e.lineTo(M,R)}e.lineTo(t,i),e.closePath(),e.fill()}else if(a==="tide_lull"){let c=e.createLinearGradient(0,i*.52,0,i);c.addColorStop(0,"rgba(8, 12, 20, 0.32)"),c.addColorStop(1,"rgba(8, 12, 20, 0.16)"),e.globalCompositeOperation="source-over",e.fillStyle=c,e.fillRect(0,i*.52,t,i*.48),e.globalCompositeOperation="lighter";for(let p=0;p<3;p++){let y=(n*.07+p*.37)%1,g=y*y*(3-2*y),b=i*(.92-.3*g),S=.35+.65*Math.sin(y*Math.PI);e.strokeStyle=`rgba(215, 230, 245, ${(.08+.14*S).toFixed(3)})`,e.lineWidth=2*this.dpr,e.beginPath(),e.moveTo(0,b),e.quadraticCurveTo(t*.5,b+6*this.dpr*Math.sin(n*.3+p),t,b),e.stroke()}}else if(a==="jellyfish_drift")for(let c=0;c<3;c++){let p=u(c*7.13+.5),y=u(c*3.31+1.9),g=.5+.5*Math.sin(n*(1.05+.15*p)+c*1.9),b=v*(.06+.09*y),S=t*(.2+.6*p)+.03*t*Math.sin(n*.07+c),P=(y+n*(.012+.008*p))%1*i;e.save(),e.translate(S,P),e.scale(1+.18*g,1);let M=e.createRadialGradient(0,0,b*.2,0,0,b);M.addColorStop(0,"rgba(150, 220, 235, 0.08)"),M.addColorStop(1,"rgba(150, 220, 235, 0.34)"),e.fillStyle=M,e.beginPath(),e.arc(0,0,b,Math.PI,0),e.quadraticCurveTo(0,b*.35,-b,0),e.fill(),e.strokeStyle="rgba(150, 220, 235, 0.22)",e.lineWidth=1.2*this.dpr;for(let x=0;x<4;x++){let R=(x-1.5)*b*.32;e.beginPath(),e.moveTo(R,b*.1),e.quadraticCurveTo(R+b*.2*Math.sin(n*.8+x+c),b*.9,R+b*.1,b*1.6),e.stroke()}e.restore()}else if(a==="sakura_drift")for(let c=0;c<60;c++){let p=u(c*1.13+.1),y=u(c*2.71+1.7),g=u(c*3.97+4.1),b=.03+.04*g,S=((p-n*.008+.03*Math.sin(n*.2+c))%1+1)%1*t,P=(y+n*b)%1*i,M=n*(.25+.35*g)+g*6.2831,x=.35+.65*Math.abs(Math.sin(n*(.3+.25*g)+p*20)),R=(3+5*(1-g))*this.dpr;e.save(),e.translate(S,P),e.rotate(M),e.scale(1,x),e.fillStyle=`rgba(250, 214, 222, ${(.22+.3*(1-g)).toFixed(3)})`,e.beginPath(),e.ellipse(0,0,R,R*.62,0,0,Math.PI*2),e.fill(),e.restore()}else if(a==="leaf_shadows"){let c=e.createLinearGradient(t*.1,i*.06,t*.8,i*.9),p=.07+.08*r;c.addColorStop(0,`rgba(${l}, ${f}, ${m}, ${p.toFixed(3)})`),c.addColorStop(.6,`rgba(${l}, ${f}, ${m}, ${(p*.5).toFixed(3)})`),c.addColorStop(1,`rgba(${l}, ${f}, ${m}, 0)`),e.fillStyle=c,e.fillRect(0,0,t,i),e.globalCompositeOperation="source-over";for(let y=0;y<22;y++){let g=u(y*1.13+.1),b=u(y*2.71+1.7),S=u(y*3.97+4.1),P=t*(.14+.62*g)+Math.sin(n*.05+y)*t*.006,M=i*(.1+.7*b)+Math.cos(n*.045+y*1.3)*i*.006,x=v*(.035+.05*S);e.fillStyle=`rgba(8, 7, 6, ${(.16+.16*S).toFixed(3)})`,e.beginPath(),e.ellipse(P,M,x,x*.55,.4+S*1.6,0,Math.PI*2),e.fill()}e.globalCompositeOperation="lighter"}else if(a==="tea_steam"){let c=t*.5-.34*i,p=i*.76;for(let g=0;g<3;g++){let b=[.1,-.06,.02][g],S=[1.3,4.7,8.9][g],P=[1,.8,.6][g];for(let M=0;M<20;M++){let x=M/19,R=Math.sin(x*5.2-n*.11+S)*(.03+.26*x),w=c+(b*x+R*.35)*i+(g-1)*i*.035,h=p-x*i*.86,T=(.018+.115*x)*i,_=P*Math.exp(-x*1.7)*(.12+.14*r),C=e.createRadialGradient(w,h,0,w,h,T);C.addColorStop(0,`rgba(220, 230, 238, ${_.toFixed(3)})`),C.addColorStop(1,"rgba(220, 230, 238, 0)"),e.fillStyle=C,e.fillRect(w-T,h-T,T*2,T*2)}}let y=e.createRadialGradient(c,p,0,c,p,v*.07);y.addColorStop(0,`rgba(${l}, ${f}, ${m}, 0.16)`),y.addColorStop(1,`rgba(${l}, ${f}, ${m}, 0)`),e.fillStyle=y,e.fillRect(c-v*.07,p-v*.025,v*.14,v*.05)}else if(a==="candle_screen"){let c=t*.5-.2*i,p=i*.7,y=1+.07*Math.sin(n*4.4)+.04*Math.sin(n*1.9+1.3),g=Math.max(t,i)*.62,b=e.createRadialGradient(c,p,0,c,p,g),S=(.12+.12*r)*y;b.addColorStop(0,`rgba(255, 190, 110, ${S.toFixed(3)})`),b.addColorStop(.5,`rgba(230, 140, 70, ${(S*.35).toFixed(3)})`),b.addColorStop(1,"rgba(230, 140, 70, 0)"),e.fillStyle=b,e.fillRect(0,0,t,i),e.globalCompositeOperation="source-over";let P=i/11;e.fillStyle="rgba(8, 6, 5, 0.55)";for(let M=-6;M<=6;M++)e.fillRect(t*.5+M*P-P*.11,0,P*.22,i);e.fillRect(0,i*.44-i*.006,t,i*.012),e.globalCompositeOperation="lighter"}e.restore()}drawFrame(e){let t=this.ctx;if(!t)return;let i=this.canvas.width,a=this.canvas.height,o=Be[this.state?.lamp_color??"amber"]??Be.amber,r=this.getResolvedScene(),n=r==="rain_glass",l=Math.max(0,Math.min(1,this.state?.visual.intensity??.68)),f=Math.max(0,Math.min(1,this.state?.visual.mist??.42)),m=!!(this.videoEl&&this.videoReady||this.bitmap),u=this.state?.visual.backdrop_mode??"pure",v=Se.includes(r),c=r==="cover_mosaic",p=Mt.includes(r);if(u==="pure"||!m&&u!=="fluid")this.drawPureStage(t,i,a,o);else if(u==="fluid"||!m)this.drawFluid(t,i,a,o);else{let x=n?f*9*this.dpr:0,R=Math.max(.08,Math.min(1,this.dimFactor)),w=c?.07*this.dimFactor:p?R*.62:R;if(this.videoEl&&this.videoReady&&this.videoEl.readyState>=2)try{this.drawCoverMedia(t,this.videoEl,this.videoEl.videoWidth||i,this.videoEl.videoHeight||a,i,a,w,x)}catch(h){this.releaseVideoElement(),this.backdropKind="none",this.options.onBackdropError?.(h instanceof Error?h.message:String(h))}else this.bitmap&&this.drawCoverMedia(t,this.bitmap,this.bitmap.width,this.bitmap.height,i,a,w,x)}let[y,g,b]=o.primaryRgb,[S,P,M]=o.coreRgb;if(!n&&!v&&r!=="pure_glass"){let x=i*.28,R=a*.32,w=Math.max(i,a)*(.48+.05*this.breathFactor),h=t.createRadialGradient(x,R,0,x,R,w),T=(.2+this.displayRms*.08)*this.dimFactor;h.addColorStop(0,`rgba(${S}, ${P}, ${M}, ${(T*.65).toFixed(3)})`),h.addColorStop(.45,`rgba(${y}, ${g}, ${b}, ${T.toFixed(3)})`),h.addColorStop(1,`rgba(${y}, ${g}, ${b}, 0)`),t.fillStyle=h,t.fillRect(0,0,i,a)}if(t.save(),r==="hearth_ember"){let x=Math.max(i,a)*.44,R=t.createRadialGradient(i*.5,a*.98,0,i*.5,a*.98,x),h=(.24+Math.min(.2,this.cracklePulse*.14+this.onset*.08))*this.dimFactor;R.addColorStop(0,`rgba(${S}, ${P}, ${M}, ${(h*.7).toFixed(3)})`),R.addColorStop(.45,`rgba(224, 109, 83, ${h.toFixed(3)})`),R.addColorStop(1,"rgba(224, 109, 83, 0)"),t.fillStyle=R,t.fillRect(0,0,i,a);let T=1+this.cracklePulse*.8+this.onset*.4;for(let _ of this.particles){e>0&&(_.x=(_.x+Math.sin(this.animTime*1.1+_.phase+_.y*5)*.025*e+1)%1,_.y=(_.y-_.vy*1.15*T*e+1)%1);let C=Math.sin(_.y*Math.PI),A=Math.max(.03,_.alpha*1.3*C);t.fillStyle=_.phase>3.1?`rgba(${S}, ${P}, ${M}, ${A.toFixed(3)})`:`rgba(224, 118, 72, ${A.toFixed(3)})`,t.beginPath(),t.arc(_.x*i,_.y*a,Math.max(1.2,_.size*.72)*this.dpr,0,Math.PI*2),t.fill()}}else if(r==="moonlit_caustics"){let x=this.state?.visual.mist??.42,R=Math.round(24+x*18),w=i/R;for(let T=0;T<R;T++)t.fillStyle=T%2===0?"rgba(130, 168, 206, 0.045)":"rgba(22, 17, 14, 0.05)",t.fillRect(T*w,0,w*.55,a);if(this.state?.lamp_mode==="breathe_478"){let T=Math.min(i,a)*(.16+.16*this.breathFactor);t.strokeStyle=`rgba(148, 184, 218, ${(.22+.12*this.breathFactor).toFixed(3)})`,t.lineWidth=2*this.dpr,t.beginPath(),t.arc(i*.5,a*.5,T,0,Math.PI*2),t.stroke()}else for(let T of this.ripples){if(T.strength<=.001)continue;let _=this.animTime-T.birthTime;if(_<0||_>5.5)continue;let C=(.03+_*.24)*Math.min(i,a),A=Math.max(0,Math.exp(-_*.6)*.24*T.strength);A>.005&&(t.strokeStyle=`rgba(148, 184, 218, ${A.toFixed(3)})`,t.lineWidth=1.4*this.dpr,t.beginPath(),t.arc(T.cx*i,(1-T.cy)*a,C,0,Math.PI*2),t.stroke())}}else if(n)this.drawRain(t,i,a,l,o);else if(p)this.drawHealingScene(t,i,a,r,o,l);else if(v)this.drawPointCloud(t,i,a,r,o,l);else for(let x of this.particles){e>0&&(x.x=(x.x+(x.vx+Math.sin(this.animTime*.5+x.phase)*.01)*e+1)%1,x.y=(x.y-x.vy*.35*e+1)%1);let R=x.x*i,w=x.y*a;t.fillStyle=`rgba(${y}, ${g}, ${b}, ${x.alpha.toFixed(3)})`,t.beginPath(),t.arc(R,w,x.size*this.dpr,0,Math.PI*2),t.fill()}if(!n&&!v&&r!=="pure_glass"&&this.displayRms>.005){t.strokeStyle=`rgba(${y}, ${g}, ${b}, ${(.12+this.displayRms*.14).toFixed(3)})`,t.lineWidth=1.2*this.dpr;for(let x=0;x<3;x++){let R=Math.min(i,a)*(.16+x*.08+this.displayRms*.04);t.beginPath(),t.arc(i*.5,a*.5,R,-.35*Math.PI,.35*Math.PI),t.stroke()}}if(t.restore(),this.textRect.w>.002&&this.textRect.h>.002){let x=this.textRect.x*i,R=(1-this.textRect.y-this.textRect.h)*a,w=this.textRect.w*i,h=this.textRect.h*a,T=Math.min(18*this.dpr,w*.1,h*.1);t.save(),t.beginPath(),t.roundRect(x,R,w,h,T),t.fillStyle=`rgba(22, 17, 14, ${(.56+(this.state?.visual.glass_opacity??.52)*.24).toFixed(2)})`,t.fill(),t.strokeStyle=`rgba(${y}, ${g}, ${b}, 0.28)`,t.lineWidth=Math.max(1,this.dpr),t.stroke(),t.restore()}}};var G=`#version 300 es
precision highp float;
precision highp int;
`,X=`
layout(std140) uniform RadioUniforms {
  vec4 uViewport;     // width, height, aspect, renderScale
  vec4 uTiming;       // uTime, uTimeScale, uDt, uReducedMotion
  vec4 uParamsA;      // uIntensity, uMist, uRefraction, uReactivity
  vec4 uParamsB;      // uCameraMotion, uGlassOpacity, uScatter, uPlayingBit
  vec4 uAudioA;       // uRms, uBass, uMid, uTreble
  vec4 uAudioB;       // uOnset, uVoice, uPianoPulse, uCracklePulse
  vec4 uBreathDim;    // uBreathFactor, uDimFactor, uHasBackdrop, uBackdropAspect
  vec4 uLampPrimary;  // r, g, b, uFogHealSec
  vec4 uLampCore;     // r, g, b, uWcagLumaMod
  vec4 uStageBg;      // r, g, b, uBackdropMode (0=station, 1=fluid, 2=custom)
  vec4 uTextRect;     // x, y, w, h (bottom-left UV [0..1], vec4(0) in pure glow)
  vec4 uPointer;      // px, py, pDown, pSpeed (bottom-left UV [0..1])
  vec4 uFluidA;       // r, g, b, uSoftGl (1.0 on a software rasteriser: scenes take their cheap path)
  vec4 uFluidB;       // r, g, b, unused (glow tone of the dual-colour gradient fluid)
  vec4 uBands[6];     // b0..b23 packed into 6 vec4s
};

float getBand(int idx) {
  int vIdx = idx >> 2;
  int cIdx = idx & 3;
  vec4 v = uBands[clamp(vIdx, 0, 5)];
  if (cIdx == 0) return v.x;
  if (cIdx == 1) return v.y;
  if (cIdx == 2) return v.z;
  return v.w;
}

// 1.0 when a real picture / video is the backdrop (station artwork or a custom upload).
// On those stages the artwork is the hero: every scene thins out into a light veil instead
// of painting a second picture (or a haze) on top of it.
float mediaStage() {
  bool hasTex = uBreathDim.z > 0.5;
  bool mediaMode = uStageBg.w < 0.5 || abs(uStageBg.w - 2.0) < 0.5;
  return (hasTex && mediaMode) ? 1.0 : 0.0;
}

// 1.0 on a software rasteriser (SwiftShader / llvmpipe) or once the governor stepped the
// backing resolution down: scenes take their cheap path.
float lowSpecStage() {
  return max(step(uViewport.w, 0.74), step(0.5, uFluidA.w));
}
`,te=`${G}
out vec2 vUv;

void main() {
  // Fullscreen triangle covering [-1, 1] with zero vertex buffer needed
  float x = float((gl_VertexID & 1) << 2) - 1.0;
  float y = float((gl_VertexID & 2) << 1) - 1.0;
  vUv = vec2(x * 0.5 + 0.5, y * 0.5 + 0.5);
  gl_Position = vec4(x, y, 0.0, 1.0);
}
`,Q=`
float hash12(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * 0.1031);
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}

vec2 hash22(vec2 p) {
  vec3 p3 = fract(vec3(p.xyx) * vec3(0.1031, 0.1030, 0.0973));
  p3 += dot(p3, p3.yzx + 33.33);
  return fract((p3.xx + p3.yz) * p3.zy);
}

float valueNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = hash12(i);
  float b = hash12(i + vec2(1.0, 0.0));
  float c = hash12(i + vec2(0.0, 1.0));
  float d = hash12(i + vec2(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm3(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);
  for (int i = 0; i < 3; i++) {
    v += a * valueNoise(p);
    p = rot * p * 2.02 + vec2(17.1, 31.7);
    a *= 0.5;
  }
  return v;
}

// HSL saturation limiter (< 0.78) + soft-knee tone mapping c / (1.0 + 0.65 * c)
// Never produces pure #000000 black; anchors to warm walnut night floor.
vec3 limitSaturation(vec3 col, float maxSat) {
  vec3 clamped = clamp(col, 0.0, 1.0);
  float maxC = max(clamped.r, max(clamped.g, clamped.b));
  float minC = min(clamped.r, min(clamped.g, clamped.b));
  float diff = maxC - minC;
  float denom = max(1.0 - abs(maxC + minC - 1.0), 1e-4);
  float hslSat = (diff > 1e-4) ? (diff / denom) : 0.0;
  if (hslSat > maxSat) {
    float luma = dot(clamped, vec3(0.2126, 0.7152, 0.0722));
    col = mix(vec3(luma), clamped, maxSat / hslSat);
  }
  return max(col, vec3(0.0));
}

vec3 softKneeToneMap(vec3 col) {
  vec3 mapped = col / (1.0 + 0.65 * max(col, vec3(0.0)));
  mapped = limitSaturation(mapped, 0.76);
  // Warm walnut sanctuary floor (never #000000)
  vec3 minFloor = max(uStageBg.rgb * 0.45, vec3(0.028, 0.022, 0.020));
  return max(mapped, minFloor);
}

// Clean tone map for the pure stages: identity below the knee so blacks stay black and
// gradients keep their contrast, soft shoulder above, no saturation crush.
vec3 cleanToneMap(vec3 col) {
  vec3 x = max(col, vec3(0.0));
  vec3 over = max(x - 0.82, vec3(0.0));
  vec3 mapped = min(x, vec3(0.82)) + over / (1.0 + over * 2.4);
  vec3 minFloor = max(uStageBg.rgb * 0.40, vec3(0.020, 0.017, 0.016));
  return max(mapped, minFloor);
}

// WCAG 2.3.1 luminance modulation limiter:
// - global modulation clamped to +/- 12%
// - local (< 25% viewport) onset transient boost clamped to +20%
float wcagGlobalMod(float rawMod) {
  return 1.0 + clamp(rawMod, -0.12, 0.12);
}

float wcagLocalOnsetBoost(float onset, float localMask) {
  return 1.0 + clamp(onset, 0.0, 1.0) * clamp(localMask, 0.0, 1.0) * 0.20;
}

// Dual-tone light field: the same two tones as before, but as low, wide washes of light
// moving behind smoked glass instead of two opaque fills. The floor is the pure stage's
// near-black, the seam is a thin specular line, and nothing is grainy.
vec3 dualToneFluid(vec2 uv, float t) {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5);

  float ft = t * 0.030;
  vec2 warp = vec2(
    fbm3(p * 0.80 + vec2(ft, ft * 0.55) + vec2(1.7, 9.2)),
    fbm3(p * 0.80 + vec2(-ft * 0.6, ft * 0.8) + vec2(8.3, 2.8))
  ) - 0.4375;
  vec2 q = p + warp * 1.25;

  // Slow ribbons: a warped sine keeps the two tones in balance
  float n = fbm3(q * 0.95 + vec2(ft * 0.5, -ft * 0.4) + 4.1);
  float ribbons = sin(q.x * 1.45 + q.y * 0.95 + (n - 0.4375) * 9.0 + ft * 0.6);
  float m = smoothstep(-0.90, 0.90, ribbons);
  float seam = exp(-pow(ribbons / 0.085, 2.0));

  vec3 base = mix(vec3(0.010, 0.012, 0.018), uStageBg.rgb * 0.55, 0.45);
  vec3 deep = base + uFluidA.rgb * 0.40;
  vec3 glow = base + uFluidB.rgb * 0.27;
  vec3 col = mix(deep, glow, m);

  // Each tone breathes a little so the field reads as liquid light, not as two flat fills
  float inner = fbm3(q * 2.1 + vec2(-ft * 0.9, ft * 0.6) + 11.3) - 0.4375;
  col *= 1.0 + inner * 0.34;
  col += mix(uFluidB.rgb, vec3(1.0), 0.55) * seam * 0.030;

  float vig = smoothstep(1.50, 0.30, length(p));
  col *= mix(0.82, 1.0, vig);
  return col;
}

// Pure glass stage: a near-black pane with one soft lamp glow behind it, a slow diagonal
// specular sweep (the glass reflection) and sub-pixel grain. Nothing else competes.
vec3 pureGlassStage(vec2 uv, float t) {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((uv.x - 0.5) * aspect, uv.y - 0.5);

  vec3 base = mix(vec3(0.010, 0.012, 0.018), uStageBg.rgb * 0.55, 0.45);

  // Lamp glow behind the pane: wide and low-contrast
  vec2 glowPos = vec2(-0.26 * aspect, 0.20);
  float glow = exp(-dot(p - glowPos, p - glowPos) * 1.35);
  vec3 col = base + uLampPrimary.rgb * glow * 0.085 + uLampCore.rgb * glow * glow * 0.022;

  // Glass reflection: a broad diagonal sheen that drifts very slowly, plus a thin second line
  float diag = p.x * 0.62 + p.y * 0.78;
  float sweep = exp(-pow((diag - sin(t * 0.045) * 0.30) / 0.46, 2.0));
  float line = exp(-pow((diag - 0.34 - sin(t * 0.045) * 0.30) / 0.035, 2.0));
  col += vec3(0.88, 0.94, 1.0) * (sweep * 0.014 + line * 0.010);

  // Pane edge light: a faint rim where the glass meets the frame
  float edge = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
  col += vec3(0.80, 0.88, 1.0) * smoothstep(0.045, 0.0, edge) * 0.016;

  float vig = smoothstep(1.50, 0.30, length(p));
  col *= mix(0.86, 1.0, vig);
  return col;
}

// Aspect-cover UV mapping for backdrop image texture
vec2 coverUv(vec2 uv, float texAspect, float viewAspect) {
  float ta = max(texAspect, 0.1);
  float va = max(viewAspect, 0.1);
  vec2 scale = vec2(1.0);
  if (va > ta) {
    scale.y = ta / va;
  } else {
    scale.x = va / ta;
  }
  return (uv - 0.5) * scale + 0.5;
}

// Signed distance to rounded rectangle centered at c with half-size hs and corner radius r
float sdRoundBox(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

// In-shader optical frosted glass card behind central lyric/poetry stage (uTextRect)
vec3 applyOpticalGlassCard(vec3 sceneCol, sampler2D backdropTex, vec2 uv) {
  if (uTextRect.z <= 0.002 || uTextRect.w <= 0.002) {
    return sceneCol;
  }
  float aspect = max(uViewport.z, 0.5);
  vec2 rectCenter = uTextRect.xy + uTextRect.zw * 0.5;
  vec2 halfSize = uTextRect.zw * 0.5;

  // Compute SDF in aspect-corrected space for uniform corner radius & 1px rim
  vec2 p = (uv - rectCenter) * vec2(aspect, 1.0);
  vec2 b = halfSize * vec2(aspect, 1.0);
  float radius = min(min(b.x, b.y) * 0.25, 0.024);
  float d = sdRoundBox(p, b, radius);

  float pxSize = 1.0 / max(uViewport.y, 360.0);
  float inside = 1.0 - smoothstep(-pxSize * 1.5, pxSize * 1.5, d);
  if (inside <= 0.001) {
    // Subtle outer ambient drop shadow around card for depth separation
    float shadow = exp(-max(d, 0.0) * 32.0) * 0.22 * uParamsB.y;
    return sceneCol * (1.0 - shadow);
  }

  // Micro-refraction near rounded card bevel, with a touch of chromatic dispersion
  vec2 gradDir = normalize(p / max(b, vec2(1e-4)) + vec2(1e-5));
  float bevel = smoothstep(-0.022, 0.0, d);
  float refrAmt = bevel * 0.012 * uParamsA.z;
  vec2 refrUv = clamp(uv - gradDir * refrAmt, vec2(0.002), vec2(0.998));
  vec2 dispUv = clamp(uv - gradDir * refrAmt * 1.9, vec2(0.002), vec2(0.998));

  // High-LOD optical backdrop sample (lod = 4.2) + scene blend
  vec3 blurredBackdrop = textureLod(backdropTex, refrUv, 4.2).rgb;
  blurredBackdrop.r = mix(blurredBackdrop.r, textureLod(backdropTex, dispUv, 4.2).r, 0.55);
  blurredBackdrop.b = mix(blurredBackdrop.b, textureLod(backdropTex, dispUv, 4.2).b, 0.35);
  // Over a real picture the pane keeps a hint of the artwork but desaturated, so the card
  // reads as smoked glass instead of a colour smear behind the text.
  float media = mediaStage();
  float bdLuma = dot(blurredBackdrop, vec3(0.2126, 0.7152, 0.0722));
  blurredBackdrop = mix(blurredBackdrop, vec3(bdLuma) * vec3(1.02, 0.98, 0.94), 0.62 * media);
  vec3 frosted = mix(sceneCol, blurredBackdrop, mix(0.58, 0.40, media));

  // Warm-tinted glass substrate: light enough to stay glassy, dark enough for crisp type
  float glassAlpha = clamp(0.14 + uParamsB.y * 0.34, 0.12, 0.60);
  glassAlpha = mix(glassAlpha, clamp(0.44 + uParamsB.y * 0.26, 0.44, 0.72), media);
  vec3 walnutTint = mix(vec3(0.086, 0.067, 0.055), uStageBg.rgb, 0.35);
  vec3 cardFill = mix(frosted * 0.80, walnutTint, glassAlpha);
  cardFill *= mix(1.0, 0.90, media);

  // Interior lamp specular sheen near the top-left rim of the glass bevel
  float rimBand = 1.0 - smoothstep(0.0, pxSize * 2.2, abs(d));
  float topWarm = smoothstep(-0.5, 0.7, (uv.y - rectCenter.y) / max(halfSize.y, 0.05) - (uv.x - rectCenter.x) / max(halfSize.x, 0.05) * 0.35);
  vec3 rimColor = mix(uLampPrimary.rgb, uLampCore.rgb, 0.45);
  cardFill += rimColor * rimBand * (0.16 + 0.30 * topWarm);

  // Soft inner highlight along the top edge, like a lit glass slab
  float topEdge = smoothstep(-0.030, 0.0, d) * smoothstep(0.35, 1.0, (uv.y - rectCenter.y) / max(halfSize.y, 0.05));
  cardFill += vec3(0.92, 0.96, 1.0) * topEdge * 0.035;

  return mix(sceneCol, cardFill, inside);
}
`,ze=`${G}
${X}
${Q}

uniform sampler2D uImageTex;
in vec2 vUv;
out vec4 fragColor;

void main() {
  float t = uTiming.x;
  float hasTex = uBreathDim.z;
  float texAspect = uBreathDim.w;
  float mode = uStageBg.w; // 0=station, 1=fluid, 2=custom, 3=pure glass
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);
  float wcagMod = wcagGlobalMod(uLampCore.w);

  vec3 col;
  float satLimit = 0.76;

  if (hasTex > 0.5 && mode != 1.0 && mode != 3.0) {
    // Subtle breathing camera drift scaled by uCameraMotion & (1 - uReducedMotion)
    float motion = uParamsB.x * (1.0 - uTiming.w);
    vec2 drift = vec2(sin(t * 0.13), cos(t * 0.11)) * 0.012 * motion;
    float zoom = 1.0 - 0.015 * motion * (0.5 + 0.5 * sin(t * 0.09));
    vec2 cuv = coverUv((vUv - 0.5) * zoom + 0.5 + drift, texAspect, uViewport.z);
    cuv = clamp(cuv, vec2(0.002), vec2(0.998));

    // Uploaded / station media is shown as authored: no colour cast, no dimming veil
    col = texture(uImageTex, cuv).rgb * 0.96;
    satLimit = 0.88;
  } else if (mode == 3.0) {
    col = pureGlassStage(vUv, t);
  } else {
    col = dualToneFluid(vUv, t);
  }

  // Sleep-timer dim & WCAG-safe gentle luminance modulation
  col *= dimFactor * wcagMod;
  col = limitSaturation(col, satLimit);
  fragColor = vec4(max(col, vec3(0.025, 0.020, 0.018)), 1.0);
}
`;var oe=256,de=144,fe=oe*de,Pt=["star_dust","cover_mosaic","star_river","eclipse_halo","neon_drizzle","prism_flock","abyssal_bloom","sonic_topography","vinyl_orbit","tunnel_drum","planet"];function ke(d){let e=Pt.indexOf(d);return e<0?0:e}function Ge(d=oe,e=de){let t=d*e,i=new Float32Array(t*4),a=49734321,o=()=>{a=a+1831565813|0;let l=Math.imul(a^a>>>15,1|a);return l=l+Math.imul(l^l>>>7,61|l)^l,((l^l>>>14)>>>0)/4294967296},r=.7548776662466927,n=.5698402909980532;for(let l=0;l<t;l++){let f=l*4,m=(.5+l*r+(o()-.5)*.02)%1,u=(.5+l*n+(o()-.5)*.02)%1;i[f]=m<0?m+1:m,i[f+1]=u<0?u+1:u,i[f+2]=o(),i[f+3]=o()}return i}var _e=`${G}
${X}

uniform sampler2D uParticleSeedTex;
uniform sampler2D uBackdropTex;
uniform int uSeedTexWidth;
uniform int uStride; // draw every n-th seed (low-spec path keeps the cloud evenly spread)
uniform int uPreset;
uniform int uPrevPreset;
uniform float uMorph; // 0 = settled on uPreset, >0 = morphing from uPrevPreset

out vec2 vQuadUv;
out vec4 vColor;

const float PI = 3.14159265359;

float hash11(float n) {
  return fract(sin(n) * 43758.5453123);
}

float twinkle(float t, float seed, float rate) {
  return pow(0.5 + 0.5 * sin(t * rate + seed * 6.2831853), 6.0);
}

struct Stage {
  float aspect;
  float t;
  float intensity;
  float mist;
  float refraction;
  float reactivity;
  float bass;
  float mid;
  float treble;
  float beat;
  float breath;
  vec2 pointer; // stage space, origin at centre
  vec3 lampPrimary;
  vec3 lampCore;
};

Stage gStage;

vec2 rot2(vec2 p, float a) {
  float c = cos(a);
  float s = sin(a);
  return vec2(p.x * c - p.y * s, p.x * s + p.y * c);
}

// ---------------------------------------------------------------------------
// Preset shapes. Output: pos (x in [-aspect/2, aspect/2], y in [-0.5, 0.5], z >= 0 depth)
//
// Side-placed shapes (vinyl, planet) park themselves left of the lyric card so the focal
// part is never hidden behind it, and clamp to the frame so nothing is cut off.
// ---------------------------------------------------------------------------

float cardLeftEdge() {
  return uTextRect.z > 0.002 ? (uTextRect.x - 0.5) * gStage.aspect : 0.0;
}

float cardCenterY() {
  return uTextRect.z > 0.002 ? (uTextRect.y + uTextRect.w * 0.5 - 0.5) : -0.02;
}

void shapeStarDust(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float depth = seed.z;
  float rnd = seed.w;
  float rnd2 = hash11(rnd * 91.7 + 3.1);

  // One slow dust current: a drifting band where the field is denser (the rest stays sparse)
  float drift = gStage.t * 0.011;
  float cx = fract(seed.x + drift * (0.55 + 0.45 * (1.0 - depth))) - 0.5;
  float cy = seed.y - 0.5;
  float bandY = -0.10 + sin(cx * 2.6 + gStage.t * 0.07) * 0.085 + sin(cx * 5.3 - gStage.t * 0.05) * 0.03;
  float current = exp(-pow((cy - bandY) / (0.085 + 0.05 * depth), 2.0));
  float lit = step(rnd2, 0.12 + gStage.intensity * 0.18 + current * 0.55);

  pos = vec3(
    cx * gStage.aspect * 1.12 + sin(gStage.t * 0.05 + rnd * 20.0) * 0.018 * (1.0 - depth),
    cy * 1.12 + cos(gStage.t * 0.04 + rnd * 17.0) * 0.018 * (1.0 - depth),
    depth * 0.9
  );
  float tw = twinkle(gStage.t, rnd, 0.5 + rnd2 * 1.4 + gStage.treble * 1.2 * gStage.reactivity);
  alpha = lit * (0.30 + 0.70 * tw) * (0.75 + 0.25 * (1.0 - depth)) * (0.80 + 0.20 * current);
  sizePx = mix(1.6, 3.0, pow(rnd2, 2.8)) * (1.0 + gStage.bass * 0.30 * gStage.reactivity);
  col = mix(gStage.lampCore, vec3(1.0), 0.55 + 0.35 * rnd);
  col = mix(col, gStage.lampPrimary, 0.18 * rnd2 + 0.12 * current);
}

void shapeCoverMosaic(vec4 seed, vec2 gridUv, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  vec3 src = textureLod(uBackdropTex, clamp(gridUv, 0.004, 0.996), 1.5).rgb;
  float luma = dot(src, vec3(0.2126, 0.7152, 0.0722));
  float rnd = seed.w;
  float wave = 0.0035 * (1.0 + gStage.bass * 2.2 * gStage.reactivity);
  pos = vec3(
    (gridUv.x - 0.5) * gStage.aspect + sin(gStage.t * 0.30 + gridUv.y * 6.0) * wave,
    (gridUv.y - 0.5) + cos(gStage.t * 0.25 + gridUv.x * 6.0) * wave,
    (1.0 - luma) * 0.22
  );
  col = src * 1.18 + gStage.lampPrimary * 0.035;
  alpha = (0.62 + 0.38 * luma) * (0.75 + 0.25 * gStage.intensity);
  sizePx = 2.1 + luma * 1.2 + gStage.mist * 0.6;
  col *= 0.92 + 0.08 * sin(gStage.t * 0.8 + rnd * 40.0);
}

void shapeStarRiver(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float lane = floor(seed.y * 6.0);
  float laneLocal = fract(seed.y * 6.0);
  float rnd = seed.w;
  float h1 = hash11(rnd * 1.71 + 0.3);
  float h2 = hash11(rnd * 2.13 + 1.7);
  float h3 = hash11(rnd * 5.10 + 4.2);
  float h4 = hash11(rnd * 9.00 + 7.9);
  float W = gStage.aspect * 1.02;
  float H = 0.46;

  if (lane < 5.0) {
    float speed = 0.026 + h1 * 0.050 + lane * 0.005;
    float flow = fract(h2 + gStage.t * speed);
    // One shared curve per lane keeps the five currents readable as ribbons, not haze
    float lanePhase = lane * 1.31 + h3 * 0.42;
    float curve = sin(flow * 6.2831853 * (0.90 + lane * 0.07) + lanePhase + gStage.t * 0.22);
    float sway = sin(flow * 6.2831853 * 2.0 + lanePhase * 1.7 - gStage.t * 0.13) * 0.22;
    float x = (flow - 0.5) * W * (1.08 + h1 * 0.18);
    float y = (lane - 2.0) * H * 0.215
            + (curve + sway) * H * (0.085 + lane * 0.012)
            + (laneLocal - 0.5) * H * 0.058
            + (h4 - 0.5) * H * 0.020
            - 0.13;
    float edge = smoothstep(0.0, 0.18, flow) * (1.0 - smoothstep(0.82, 1.0, flow));
    float tw = twinkle(gStage.t, rnd, 0.9 + h4 * 0.7);
    pos = vec3(x, y, 0.10 + h3 * 0.5);
    alpha = edge * (0.34 + 0.66 * tw + gStage.treble * 0.10 * gStage.reactivity) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.6 + h4 * 1.3 + tw * 0.7 + gStage.bass * 0.5 * gStage.reactivity;
    vec3 colA = mix(gStage.lampPrimary, vec3(0.62, 0.86, 1.0), 0.35);
    vec3 colB = mix(gStage.lampCore, vec3(1.0), 0.5);
    col = mix(colA, colB, clamp(lane * 0.11 + tw * 0.42 + 0.12, 0.0, 1.0));
  } else {
    // Sparse upper field
    float tw = twinkle(gStage.t, rnd, 0.4 + h1 * 0.9);
    float dust = step(h2, 0.30 + 0.40 * gStage.intensity);
    pos = vec3(
      (seed.x - 0.5) * gStage.aspect * 1.15 + sin(gStage.t * 0.03 + rnd * 9.0) * 0.02,
      0.08 + seed.y * 0.46 + cos(gStage.t * 0.025 + rnd * 7.0) * 0.012,
      0.35 + h3 * 0.55
    );
    alpha = dust * (0.22 + 0.62 * tw);
    sizePx = 1.6 + h4 * 1.4;
    col = mix(gStage.lampCore, vec3(0.90, 0.96, 1.0), 0.6);
  }
}

void shapeEclipseHalo(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float ringIndex = floor(seed.y * 8.0);
  float ringLocal = fract(seed.y * 8.0);
  float ringN = (ringIndex + 0.5) / 8.0;
  float ringSeed = hash11(ringIndex * 19.73 + 2.1);
  float rnd = seed.w;
  float theta = seed.x * 2.0 * PI + ringIndex * 0.47 + gStage.t * (0.035 + ringN * 0.026);
  float drive = smoothstep(0.06, 0.76, gStage.bass) * 0.17 + gStage.beat * 0.08;
  float ridge = exp(-pow((ringLocal - 0.5) / (0.17 + ringSeed * 0.045), 2.0));
  float radius = (0.92 + ringN * 3.18 + (ringLocal - 0.5) * 0.24 + drive * (0.18 + ringN * 0.34)) * 0.112;
  float eccentric = 0.49 + ringN * 0.20;
  float xh = cos(theta) * radius * (1.18 + ringN * 0.10);
  float yh = sin(theta) * radius * eccentric;
  float zh = (ringN - 0.5) * 1.34 + sin(theta * 2.0 + ringSeed * 6.0) * (0.10 + ringN * 0.09);
  float tilt = -0.34 + ringN * 0.72;
  float ct = cos(tilt);
  float st = sin(tilt);
  vec3 p3 = vec3(xh, yh * ct - zh * st, yh * st + zh * ct);
  pos = vec3(p3.x, p3.y + 0.02, 0.28 + p3.z * 0.16);

  vec3 coldRim = vec3(0.48, 0.82, 1.0);
  vec3 antiqueGold = vec3(0.93, 0.72, 0.38);
  vec3 halo = mix(coldRim, antiqueGold, smoothstep(0.18, 0.84, ringN + sin(theta) * 0.08));
  halo = mix(halo, vec3(0.98, 0.96, 0.88), ridge * (0.28 + gStage.treble * 0.18));
  col = halo;
  float corona = pow(0.5 + 0.5 * sin(theta * (13.0 + ringIndex) - gStage.t * 0.52 + ringSeed * 9.0), 8.0);
  alpha = (0.22 + ridge * 0.78 + corona * (0.10 + gStage.treble * 0.18))
        * smoothstep(0.02, 0.14, seed.y) * (1.0 - smoothstep(0.93, 1.0, seed.y))
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.7 + ridge * 0.9 + corona * 0.5 + gStage.bass * 0.4 * gStage.reactivity;
  col *= 0.9 + 0.1 * sin(gStage.t * 1.3 + rnd * 30.0);
}

void shapeNeonDrizzle(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float column = floor(seed.x * 52.0);
  float columnN = (column + 0.5) / 52.0;
  float rnd = seed.w;
  float columnSeed = hash11(column * 7.31 + 0.9);
  float streakId = floor(seed.y * 29.0);
  float streakLocal = fract(seed.y * 29.0);
  float streakSeed = hash11(streakId * 13.7 + column * 3.3);
  float speed = 0.20 + columnSeed * 0.38 + streakSeed * 0.12;
  float fall = fract(streakSeed + gStage.t * speed * 0.42);
  float streakLen = 0.045 + columnSeed * 0.075;
  float sway = sin(fall * 9.0 + column * 1.7) * 0.006;

  pos = vec3(
    (columnN - 0.5) * gStage.aspect * 1.04 + sway,
    0.60 - fall * 1.20 + streakLocal * streakLen,
    0.12 + columnSeed * 0.6
  );

  vec3 neonA = vec3(0.20, 0.88, 1.0);
  vec3 neonB = vec3(1.0, 0.26, 0.63);
  vec3 neonC = vec3(1.0, 0.72, 0.30);
  vec3 rainColor = mix(neonA, neonB, smoothstep(0.18, 0.78, streakSeed));
  rainColor = mix(rainColor, neonC, smoothstep(0.84, 0.99, streakSeed));
  col = rainColor;
  float head = 1.0 - streakLocal; // head is the leading (lowest) end
  float tailFade = smoothstep(1.0, 0.0, streakLocal);
  float tw = twinkle(gStage.t, rnd, 1.2 + streakSeed * 1.6);
  alpha = tailFade * (0.26 + 0.58 * head * head + 0.20 * tw + gStage.beat * 0.25 * gStage.reactivity)
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + head * 1.4 + gStage.treble * 0.5 * gStage.reactivity;
}

void shapePrismFlock(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float flockIndex = floor(seed.y * 12.0);
  float flockSeed = hash11(flockIndex * 23.73 + 4.0);
  float rnd = seed.w;
  float gx = mod(flockIndex, 4.0) - 1.5;
  float gy = floor(flockIndex / 4.0) - 1.0;
  float migrate = gStage.t * (0.018 + flockSeed * 0.018);
  vec2 flockCenter = vec2(
    gx * 2.42 + sin(migrate + flockSeed * 8.0) * 0.48,
    gy * 2.10 + cos(migrate * 0.83 + flockSeed * 9.0) * 0.36
  ) * 0.20;

  float wingSide = seed.x < 0.5 ? -1.0 : 1.0;
  float wingX = abs(fract(seed.x * 2.0) - 0.5) * 2.0; // 0 body -> 1 tip
  float wingRow = fract(seed.y * 12.0);
  float flap = sin(gStage.t * (0.72 + flockSeed * 0.35) + flockIndex * 1.7)
             * (0.34 + gStage.mid * 0.42 * gStage.reactivity + gStage.beat * 0.16);
  // Folded wing: a swept triangle whose dihedral angle follows the flap
  vec2 wing = vec2(
    wingSide * wingX * (0.90 + 0.10 * wingRow),
    wingX * (0.28 + flap * 0.55) * (1.0 - wingRow * 0.85) - wingRow * 0.10
  );
  float heading = -0.20 + (flockSeed - 0.5) * 0.70;
  vec2 folded = rot2(wing, heading) * 0.165;
  pos = vec3(flockCenter + folded, 0.20 + flockSeed * 0.35 + (rnd - 0.5) * 0.05);

  vec3 prismLeft = vec3(0.42, 0.94, 0.82);
  vec3 prismRight = vec3(0.96, 0.62, 0.92);
  vec3 prism = mix(prismLeft, prismRight, smoothstep(-0.8, 0.8, wing.x / 0.115));
  prism = mix(prism, vec3(1.0, 0.91, 0.64), smoothstep(0.72, 1.0, wingX));
  col = prism;
  float wingMask = smoothstep(0.05, 0.35, wingX) * (1.0 - smoothstep(0.75, 1.0, wingRow));
  float tw = twinkle(gStage.t, rnd, 0.8 + flockSeed);
  alpha = (0.30 + 0.62 * wingMask + 0.18 * tw) * (0.60 + 0.40 * gStage.intensity);
  sizePx = 1.6 + wingMask * 0.9 + gStage.treble * 0.5 * gStage.reactivity;
}

void shapeAbyssalBloom(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float r = pow(seed.y, 0.72);
  float rnd = seed.w;
  float theta = seed.x * 2.0 * PI + r * 0.72 + gStage.t * 0.018;
  float petalWave = 0.5 + 0.5 * cos(theta * 9.0 - r * 3.8);
  float drive = smoothstep(0.06, 0.74, gStage.bass) * 0.26 + gStage.beat * 0.10;
  float radius = r * (3.30 + drive) * (0.78 + petalWave * 0.34) * 0.118;
  float petalFold = sin(theta * 9.0 - r * 5.4 + gStage.t * 0.13);
  float bowl = (1.0 - r) * 1.12 - r * r * 0.52;
  float z = bowl + petalFold * (0.13 + r * 0.47) + sin(theta * 3.0 + gStage.t * 0.07) * 0.08;
  float tilt = -0.30;
  float cb = cos(tilt);
  float sb = sin(tilt);
  float px = cos(theta) * radius;
  float py = sin(theta) * radius * 0.82;
  pos = vec3(px, py * cb - z * sb * 0.085 - 0.02, 0.25 + (py * sb + z * cb) * 0.14);

  vec3 abyss = vec3(0.05, 0.20, 0.34);
  vec3 violet = vec3(0.42, 0.36, 0.92);
  vec3 pearl = vec3(0.86, 0.97, 0.95);
  vec3 bloomColor = mix(abyss, violet, smoothstep(0.18, 0.88, r + petalWave * 0.10));
  float luminousEdge = smoothstep(0.64, 0.98, r) * (0.55 + petalWave * 0.45);
  bloomColor = mix(bloomColor, pearl, luminousEdge * (0.55 + gStage.treble * 0.25));
  col = bloomColor;
  float filament = pow(0.5 + 0.5 * sin(theta * 18.0 + r * 19.0 - gStage.t * 0.26), 7.0);
  alpha = (0.30 + petalWave * 0.40 + filament * 0.34 + luminousEdge * 0.42)
        * smoothstep(0.01, 0.10, r)
        * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + luminousEdge * 0.9 + filament * 0.5 + gStage.bass * 0.4 * gStage.reactivity;
  col *= 0.9 + 0.1 * sin(gStage.t * 1.1 + rnd * 30.0);
}

void shapeSonicTopography(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float row = seed.y;           // 0 near -> 1 far
  float rnd = seed.w;
  int bandIdx = clamp(int(seed.x * 23.99), 0, 23);
  float energy = getBand(bandIdx) * gStage.reactivity;
  float ripple = sin(seed.x * 46.0 + gStage.t * 1.4 + row * 7.0) * 0.004;
  float height = (energy * 0.34 + ripple) * (1.0 - row * 0.55);
  float persp = 1.0 - row * 0.46;
  pos = vec3(
    (seed.x - 0.5) * gStage.aspect * 1.70 * persp,
    -0.36 + row * 0.44 + height,
    row * 0.85
  );
  vec3 base = vec3(0.05, 0.08, 0.14);
  vec3 cool = vec3(0.05, 0.48, 1.0);
  vec3 warm = vec3(1.0, 0.30, 0.14);
  col = mix(base, cool, smoothstep(0.0, 0.35, energy));
  col = mix(col, warm, smoothstep(0.35, 0.95, energy));
  float tw = twinkle(gStage.t, rnd, 0.7 + rnd);
  alpha = (0.38 + energy * 0.62 + tw * 0.10) * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + energy * 1.8 + gStage.beat * 0.4;
}

// Turntable: fine concentric grooves with the classic bow-tie sheen, a warm label and a
// tonearm line. The bass sends one thin ring outward through the grooves.
void shapeVinylOrbit(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float rnd = seed.w;
  float h1 = hash11(rnd * 3.31 + 0.7);
  float h2 = hash11(rnd * 7.77 + 2.9);
  float spin = gStage.t * (0.26 + 0.12 * gStage.bass * gStage.reactivity);
  float tilt = -0.22;
  float squash = 0.44;
  float R = 0.30;
  float k = R / 0.405;
  vec2 center = vec2(
    max(cardLeftEdge() - R * 0.80, -0.5 * gStage.aspect + R + 0.02),
    cardCenterY() - 0.035
  );

  if (seed.y < 0.045) {
    // Tonearm: pivot (upper right of the platter) -> head resting on the outer groove
    float s = seed.x;
    vec2 pivot = center + vec2(0.335, 0.205);
    vec2 head = center + vec2(R * 0.86, R * 0.13);
    vec2 arm = mix(pivot, head, s) + (vec2(h1, h2) - 0.5) * 0.0028;
    float headGlow = smoothstep(0.90, 1.0, s);
    pos = vec3(arm.x, arm.y, 0.05);
    col = mix(vec3(0.94, 0.96, 1.0), gStage.lampCore.rgb, 0.40);
    alpha = (0.34 + 0.34 * headGlow + gStage.treble * 0.22 * gStage.reactivity * headGlow) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.7 + headGlow * 1.4;
    return;
  }

  float theta = seed.x * 2.0 * PI + spin;
  float radius;
  float sheen = pow(abs(cos(theta - 0.95)), 4.0);
  float pulseR = fract(gStage.t * 0.42) * 0.46;
  if (seed.y < 0.27) {
    // Label: area-uniform disc around the spindle, printed rings make the spin readable
    float u = (seed.y - 0.045) / 0.225;
    radius = sqrt(mix(0.0004, 0.0156, u)) * k;
    float print = 0.5 + 0.5 * sin(radius * 620.0 + sin(theta * 3.0) * 1.6);
    col = mix(gStage.lampPrimary, gStage.lampCore, 0.25 + 0.55 * print);
    alpha = (0.38 + 0.46 * print) * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.7 + print * 0.6;
  } else if (seed.y < 0.975) {
    // Grooves: 46 rings split into three tracks by two silent bands
    float g = floor((seed.y - 0.27) / 0.705 * 46.0);
    radius = (mix(0.142, 0.405, (g + 0.5) / 46.0) + (h1 - 0.5) * 0.0016) * k;
    float gr = radius / k;
    float gap = step(0.214, gr) * step(gr, 0.226) + step(0.306, gr) * step(gr, 0.318);
    float pulse = exp(-pow((gr - pulseR) / 0.016, 2.0)) * gStage.bass * gStage.reactivity;
    float dust = 0.80 + 0.20 * sin(theta * 7.0 + g * 1.7 + rnd * 0.6);
    col = mix(vec3(0.60, 0.66, 0.78), gStage.lampCore.rgb, 0.30 + 0.50 * sheen);
    col = mix(col, vec3(1.0), pulse * 0.55);
    alpha = (0.22 + 0.70 * sheen + pulse * 0.50) * dust * (1.0 - gap)
          * (0.55 + 0.45 * gStage.intensity);
    sizePx = 1.6 + sheen * 0.9 + pulse * 0.7;
  } else {
    // Outer rim
    radius = (0.409 + h2 * 0.004) * k;
    col = mix(vec3(0.74, 0.80, 0.90), vec3(1.0), 0.35 * sheen);
    alpha = (0.34 + 0.50 * sheen) * (0.55 + 0.45 * gStage.intensity);
    sizePx = 1.8 + sheen * 0.6;
  }

  vec2 disc = vec2(cos(theta), sin(theta)) * radius;
  vec2 squashed = vec2(disc.x, disc.y * squash);
  vec2 placed = rot2(squashed, tilt) + center;
  pos = vec3(placed.x, placed.y, 0.10 + (squashed.y + 0.2) * 0.30);
}

// Drum / tunnel: discrete rings fly past the listener; each ring carries one bright arc
// that turns with the drum, so the depth reads as rotation rather than as haze.
void shapeTunnelDrum(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float ringIdx = floor(seed.y * 20.0);
  float ringN = (ringIdx + 0.5) / 20.0;
  float rnd = seed.w;
  float h1 = hash11(rnd * 4.13 + 0.9);
  float speed = 0.050 + 0.030 * gStage.bass * gStage.reactivity;
  float travel = fract(ringN + gStage.t * speed); // 0 far -> 1 passing the frame
  float s = mix(0.055, 1.28, travel);            // on-screen scale of the ring
  float z = (1.0 / s - 1.0) / 0.55;              // depth that projects to that scale
  float theta = seed.x * 2.0 * PI + ringIdx * 0.24 + z * 0.16 + gStage.t * 0.05;
  float radius = 1.0 + (h1 - 0.5) * 0.05;
  pos = vec3(cos(theta) * radius, sin(theta) * radius * 0.94, z);

  float arc = pow(0.5 + 0.5 * cos(theta - ringIdx * 0.9 - gStage.t * 0.42), 2.0);
  float fade = smoothstep(0.0, 0.14, travel) * (1.0 - smoothstep(0.84, 1.0, travel));
  float flash = gStage.beat * exp(-pow((travel - fract(gStage.t * 0.75)) / 0.09, 2.0)) * gStage.reactivity;
  float tw = twinkle(gStage.t, rnd, 0.6 + h1);
  vec3 cool = vec3(0.46, 0.70, 1.0);
  col = mix(mix(cool, gStage.lampPrimary, 0.55), mix(gStage.lampCore, vec3(1.0), 0.6), travel);
  col = mix(col, vec3(1.0), flash * 0.5);
  alpha = fade * (0.34 + 0.66 * arc + 0.10 * tw + flash * 0.5) * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.8 + 1.6 * travel + flash * 0.8;
}

// Planet: a lamp-lit gas giant with latitude bands and a gapped ring; the far side and the
// planet's own shadow on the ring stay dark, so the form reads as a sculpture.
void shapePlanet(vec4 seed, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  float rnd = seed.w;
  float h1 = hash11(rnd * 6.17 + 1.3);
  float R = 0.168 * (1.0 + gStage.bass * 0.05 * gStage.reactivity);
  vec3 center = vec3(
    max(cardLeftEdge() - R - 0.03, -0.5 * gStage.aspect + R + 0.07),
    cardCenterY() + 0.05,
    0.10
  );
  vec3 lightDir = normalize(vec3(-0.74, 0.44, 0.50));
  float tilt = 0.36;
  float inc = 0.40;
  float ci = cos(inc);
  float si = sin(inc);

  if (seed.y < 0.60) {
    float v = (seed.y / 0.60) * 2.0 - 1.0;
    float lat = asin(clamp(v, -0.999, 0.999));
    float lon = seed.x * 2.0 * PI + gStage.t * 0.14;
    vec3 n = vec3(cos(lat) * cos(lon), sin(lat), cos(lat) * sin(lon));
    n.xy = rot2(n.xy, tilt);
    vec3 p = n * R;
    float lambert = dot(n, lightDir);
    float lit = smoothstep(-0.10, 0.62, lambert);
    float facing = smoothstep(-0.30, 0.12, n.z);
    float band = 0.5 + 0.5 * sin(lat * 13.0 + sin(lon * 2.0 + gStage.t * 0.17) * 0.45);
    vec3 slate = vec3(0.40, 0.52, 0.72);
    vec3 sand = vec3(0.93, 0.80, 0.60);
    col = mix(slate, sand, band);
    col = mix(col, gStage.lampPrimary, 0.22);
    col = mix(col, vec3(1.0), 0.30 * pow(lit, 3.0));
    float tw = twinkle(gStage.t, rnd, 0.5 + h1);
    alpha = (0.05 + 0.80 * lit) * facing * (0.55 + 0.45 * band) * (0.90 + 0.10 * tw)
          * (0.60 + 0.40 * gStage.intensity);
    sizePx = 1.6 + lit * 0.9 + band * 0.3;
    pos = center + vec3(p.xy, p.z * 0.35);
    return;
  }

  // Ring plane (y = 0), inclined toward the viewer, then tilted with the planet's axis
  // Five ringlets with dark gaps (a Cassini-style division) so the ring reads as structure
  float u = (seed.y - 0.60) / 0.40;
  float ringlet = floor(u * 5.0);
  float ringletLocal = fract(u * 5.0);
  float ringletSeed = hash11(ringlet * 17.3 + 1.1);
  float theta = seed.x * 2.0 * PI + gStage.t * (0.09 - 0.035 * u);
  float rho = mix(1.32, 2.10, (ringlet + 0.10 + 0.74 * ringletLocal) / 5.0) * R + (h1 - 0.5) * 0.0012;
  vec3 q = vec3(cos(theta) * rho, 0.0, sin(theta) * rho);
  vec3 p = vec3(q.x, -q.z * si, q.z * ci);
  p.xy = rot2(p.xy, tilt);

  float division = step(0.76, ringletLocal);
  float inner = (0.55 + 0.45 * ringletSeed) * (1.0 - 0.45 * (1.0 - smoothstep(1.32 * R, 1.50 * R, rho)));
  float along = dot(p, lightDir);
  float shadow = along < 0.0 ? smoothstep(R * 0.82, R * 1.04, length(p - lightDir * along)) : 1.0;
  // Ring points behind the globe are hidden by it
  float behind = p.z < 0.0 ? smoothstep(R * 0.92, R * 1.04, length(p.xy)) : 1.0;
  float scatter = 0.30 + 0.70 * pow(abs(cos(theta - 0.55)), 2.0);
  float tw = twinkle(gStage.t, rnd, 0.7 + h1);
  vec3 ice = vec3(0.80, 0.90, 1.0);
  col = mix(ice, gStage.lampCore.rgb, 0.35);
  alpha = (0.20 + 0.62 * scatter + 0.10 * tw) * inner * (1.0 - division)
        * mix(0.22, 1.0, shadow) * behind * (0.55 + 0.45 * gStage.intensity);
  sizePx = 1.6 + scatter * 0.7 + gStage.treble * 0.5 * gStage.reactivity;
  pos = center + vec3(p.xy, p.z * 0.35);
}

void evaluate(int preset, vec4 seed, vec2 gridUv, out vec3 pos, out vec3 col, out float alpha, out float sizePx) {
  pos = vec3(0.0);
  col = vec3(1.0);
  alpha = 0.0;
  sizePx = 1.0;
#ifdef DUST_ONLY
  shapeStarDust(seed, pos, col, alpha, sizePx);
#else
  if (preset == 1) {
    shapeCoverMosaic(seed, gridUv, pos, col, alpha, sizePx);
  } else if (preset == 2) {
    shapeStarRiver(seed, pos, col, alpha, sizePx);
  } else if (preset == 3) {
    shapeEclipseHalo(seed, pos, col, alpha, sizePx);
  } else if (preset == 4) {
    shapeNeonDrizzle(seed, pos, col, alpha, sizePx);
  } else if (preset == 5) {
    shapePrismFlock(seed, pos, col, alpha, sizePx);
  } else if (preset == 6) {
    shapeAbyssalBloom(seed, pos, col, alpha, sizePx);
  } else if (preset == 7) {
    shapeSonicTopography(seed, pos, col, alpha, sizePx);
  } else if (preset == 8) {
    shapeVinylOrbit(seed, pos, col, alpha, sizePx);
  } else if (preset == 9) {
    shapeTunnelDrum(seed, pos, col, alpha, sizePx);
  } else if (preset == 10) {
    shapePlanet(seed, pos, col, alpha, sizePx);
  } else {
    shapeStarDust(seed, pos, col, alpha, sizePx);
  }
#endif
}

void main() {
  int inst = gl_InstanceID * max(uStride, 1);
  int texW = max(uSeedTexWidth, 1);
  ivec2 texCoord = ivec2(inst % texW, inst / texW);
  vec4 seed = texelFetch(uParticleSeedTex, texCoord, 0);
  vec2 gridUv = (vec2(texCoord) + 0.5) / vec2(float(texW), float(textureSize(uParticleSeedTex, 0).y));

  vec2 corner;
  int vid = gl_VertexID % 6;
  if (vid == 0) corner = vec2(-1.0, -1.0);
  else if (vid == 1) corner = vec2(1.0, -1.0);
  else if (vid == 2) corner = vec2(1.0, 1.0);
  else if (vid == 3) corner = vec2(-1.0, -1.0);
  else if (vid == 4) corner = vec2(1.0, 1.0);
  else corner = vec2(-1.0, 1.0);
  vQuadUv = corner;

  // Effect-forward doctrine: when a real picture / video is the backdrop, the stage dims (see
  // the composite) so the cloud reads as the hero. Only the mosaic preset rebuilds the
  // artwork from points, and it is exempt from the thinning below.
  float media = mediaStage();
  bool mosaicMorph = (uPreset == 1) || (uMorph > 0.001 && uPrevPreset == 1);
  if (media > 0.5 && !mosaicMorph) {
    float keep = fract(seed.w * 57.31 + seed.x * 19.73);
    if (keep > 0.72) {
      gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
      vColor = vec4(0.0);
      return;
    }
  }

  float aspect = max(uViewport.z, 0.5);
  gStage.aspect = aspect;
  gStage.t = uTiming.x;
  gStage.intensity = clamp(uParamsA.x, 0.0, 1.0);
  gStage.mist = clamp(uParamsA.y, 0.0, 1.0);
  gStage.refraction = clamp(uParamsA.z, 0.0, 1.0);
  gStage.reactivity = clamp(uParamsA.w, 0.0, 1.0);
  gStage.bass = uAudioA.y;
  gStage.mid = uAudioA.z;
  gStage.treble = uAudioA.w;
  gStage.beat = uAudioB.x;
  gStage.breath = clamp(uBreathDim.x, 0.0, 1.0);
  gStage.pointer = (uPointer.xy - 0.5) * vec2(aspect, 1.0);
  gStage.lampPrimary = uLampPrimary.rgb;
  gStage.lampCore = uLampCore.rgb;

  vec3 pos;
  vec3 col;
  float alpha;
  float sizePx;
  evaluate(uPreset, seed, gridUv, pos, col, alpha, sizePx);

  if (uMorph > 0.001) {
    vec3 posB;
    vec3 colB;
    float alphaB;
    float sizeB;
    evaluate(uPrevPreset, seed, gridUv, posB, colB, alphaB, sizeB);
    float m = smoothstep(0.0, 1.0, uMorph);
    // Burst through a loose radial cloud on the way, like a particle swarm re-forming
    vec2 burstDir = normalize(pos.xy + vec2(1e-4));
    float burst = sin(m * PI);
    pos = mix(posB, pos, m) + vec3(burstDir * burst * 0.045 * (0.4 + seed.w), 0.0);
    col = mix(colB, col, m);
    alpha = mix(alphaB, alpha, m) * (1.0 + 0.25 * burst);
    sizePx = mix(sizeB, sizePx, m) * (1.0 + 0.35 * burst);
  }

  // Station-change scatter / gather
  float scatter = clamp(uParamsB.z, 0.0, 1.0);
  if (scatter > 0.001) {
    vec2 dir = normalize(pos.xy + vec2(1e-4));
    pos.xy += dir * scatter * 0.10 * (0.3 + seed.w);
    alpha *= 1.0 - scatter * 0.35;
  }

  // Pointer: depth parallax + soft repulsion ripple
  float depthK = 1.0 - clamp(pos.z, 0.0, 1.0);
  pos.xy += (gStage.pointer) * -0.020 * depthK * (1.0 - uTiming.w);
  vec2 toPoint = pos.xy - gStage.pointer;
  float pd = length(toPoint);
  float push = exp(-pd * pd * 42.0) * (0.35 + 0.65 * gStage.intensity);
  pos.xy += normalize(toPoint + vec2(1e-5)) * push * 0.022;
  alpha *= 1.0 + push * 0.55;

  // Perspective: farther points shrink toward the centre
  float persp = 1.0 / (1.0 + max(pos.z, 0.0) * 0.55);
  vec2 screen = pos.xy * persp;
  sizePx *= mix(0.72, 1.0, persp) * (uViewport.y / 900.0);
  // Mist widens and softens the points (kept tight on a real picture: wide soft points read
  // as dirt on the artwork)
  float mistK = gStage.mist * mix(0.9, 0.60, media);
  sizePx *= 1.0 + mistK;
  alpha /= (1.0 + mistK) * (1.0 + mistK) * 0.65 + 0.35;
  alpha *= mix(1.0, 0.92, media);

  vec2 center = vec2(screen.x / aspect, screen.y) * 2.0;
  // Never smaller than a 1.6px quad: the core must land on at least one full pixel
  vec2 halfPx = vec2(max(sizePx, 1.6)) * 0.5;
  vec2 halfClip = halfPx * 2.0 / uViewport.xy;
  gl_Position = vec4(center + corner * halfClip, 0.0, 1.0);

  vColor = vec4(col, clamp(alpha, 0.0, 1.0));
}
`,Ue=_e.replace(G,`${G}
#define DUST_ONLY
`),Ne=`${G}
precision highp float;

in vec2 vQuadUv;
in vec4 vColor;
out vec4 fragColor;

void main() {
  float d = length(vQuadUv);
  if (d > 1.0) discard;
  // Crisp core + faint halo: reads as a star point, never as a bokeh disc
  float core = smoothstep(0.55, 0.0, d);
  float halo = smoothstep(1.0, 0.0, d);
  float a = core * core * 0.92 + halo * halo * 0.20;
  fragColor = vec4(vColor.rgb * a * vColor.a, 0.0);
}
`,Oe=`${G}
${X}
${Q}

uniform sampler2D uBackdropTex;
uniform sampler2D uPointTex;
uniform vec4 uPointParams; // x = stage dim, y = point gain, z = dispersion px, w = unused

in vec2 vUv;
out vec4 fragColor;

void main() {
  vec3 stage = textureLod(uBackdropTex, vUv, 0.0).rgb * uPointParams.x;
  // Effect-forward: a real picture yields to the cloud (the mosaic keeps its own dim).
  stage *= mix(1.0, 0.62, mediaStage() * step(0.5, uPointParams.x));

  // Chromatic split of the point layer (glass refraction slider)
  vec2 offs = vec2(uPointParams.z, 0.0) / max(uViewport.xy, vec2(1.0));
  vec3 pts;
  if (uPointParams.z < 0.01) {
    pts = texture(uPointTex, vUv).rgb;
  } else {
    pts.r = texture(uPointTex, vUv + offs).r;
    pts.g = texture(uPointTex, vUv).g;
    pts.b = texture(uPointTex, vUv - offs).b;
  }

  vec3 col = stage + pts * uPointParams.y;

  // Sub-pixel grain keeps the dark stage free of banding
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  col = applyOpticalGlassCard(col, uBackdropTex, vUv);
  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;var se=64,ce=50,ge=se*ce;function Ve(d=se,e=ce){let t=d*e,i=new Float32Array(t*4),a=2654435769,o=()=>{a=a+1831565813|0;let l=Math.imul(a^a>>>15,1|a);return l=l+Math.imul(l^l>>>7,61|l)^l,((l^l>>>14)>>>0)/4294967296},r=.7548776662466927,n=.5698402909980532;for(let l=0;l<t;l++){let f=l*4,m=(.5+l*r+(o()-.5)*.06)%1,v=.5+((m<0?m+1:m)-.5)*(.68+.32*o()),c=(.5+l*n+(o()-.5)*.05)%1;i[f]=Math.max(.02,Math.min(.98,v)),i[f+1]=c<0?c+1:c,i[f+2]=Math.pow(o(),.72),i[f+3]=o()}return i}var We=`${G}
${X}

uniform sampler2D uParticleSeedTex;
uniform int uSeedTexWidth;

out vec2 vQuadUv;
out vec4 vColor;
out float vSoftness;

void main() {
  int inst = gl_InstanceID;
  int texW = max(uSeedTexWidth, 1);
  ivec2 texCoord = ivec2(inst % texW, inst / texW);
  vec4 seedData = texelFetch(uParticleSeedTex, texCoord, 0);

  float homeX = seedData.x;
  float phaseY = seedData.y;
  float depth = seedData.z; // 0 = near bokeh ember, 1 = far spark
  float rnd = seedData.w;

  vec2 corner;
  int vid = gl_VertexID % 6;
  if (vid == 0) corner = vec2(-1.0, -1.0);
  else if (vid == 1) corner = vec2(1.0, -1.0);
  else if (vid == 2) corner = vec2(1.0, 1.0);
  else if (vid == 3) corner = vec2(-1.0, -1.0);
  else if (vid == 4) corner = vec2(1.0, 1.0);
  else corner = vec2(-1.0, 1.0);
  vQuadUv = corner;

  // Effect-forward: the ember plume is the hero. Over a real picture the stage dims (see the
  // composite) instead of the plume thinning into a few sparks.
  float media = mediaStage();
  if (media > 0.5 && fract(rnd * 71.3 + homeX * 13.7) > 0.78) {
    gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
    vColor = vec4(0.0);
    vSoftness = 0.20;
    return;
  }

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float camMotion = clamp(uParamsB.x, 0.0, 1.0) * (1.0 - uTiming.w);
  float scatter = clamp(uParamsB.z, 0.0, 1.0);

  float bass = uAudioA.y;
  float onset = uAudioB.x;
  float crackle = uAudioB.w;
  float thermalDrive = clamp(crackle * 1.2 + onset * 0.65 + bass * 0.25, 0.0, 1.5) * reactivity;

  // Upward convective rise: faster near center plume & during crackle bursts
  float centerWeight = exp(-pow((homeX - 0.5) * 2.1, 2.0));
  float riseSpeed = (0.042 + 0.055 * intensity + 0.035 * (1.0 - depth)) * (0.75 + 0.5 * centerWeight);
  float y = fract(phaseY + t * riseSpeed + thermalDrive * 0.035 * (0.4 + rnd));

  // Convective thermal curl swirl widening gently as embers rise
  float swirlFreq = 1.6 + rnd * 1.9;
  float swirlPhase = t * (0.55 + 0.35 * intensity) + rnd * 6.28318 + phaseY * 4.3;
  float swirlAmp = (0.018 + 0.045 * y) * (0.65 + 0.55 * intensity + 0.30 * thermalDrive);
  float swayX = sin(y * (3.6 + swirlFreq) + swirlPhase) * swirlAmp
              + cos(y * (7.2 + swirlFreq * 1.4) - swirlPhase * 0.7) * swirlAmp * 0.38;

  // Subtle camera parallax & station-change scatter
  vec2 parallax = vec2(sin(t * 0.17), cos(t * 0.13)) * camMotion * 0.028 * (1.1 - depth * 0.75);
  float x = homeX + swayX + parallax.x + (rnd - 0.5) * scatter * 0.35;
  x = fract(x + 1.0);
  float yPos = fract(y + parallax.y * 0.4 + 1.0);
  vec2 uv = vec2(x, yPos);

  // uTextRect + 24px feather depth retreat
  float textRetreat = 0.0;
  if (uTextRect.z > 0.002 && uTextRect.w > 0.002) {
    vec2 feather = vec2(24.0) / max(uViewport.xy, vec2(320.0));
    vec2 rMin = uTextRect.xy - feather;
    vec2 rMax = uTextRect.xy + uTextRect.zw + feather;
    vec2 dMin = smoothstep(rMin - feather, rMin + feather * 0.5, uv);
    vec2 dMax = 1.0 - smoothstep(rMax - feather * 0.5, rMax + feather, uv);
    textRetreat = clamp(dMin.x * dMin.y * dMax.x * dMax.y, 0.0, 1.0);
  }

  // Fine sparks only: no translucent bokeh discs (they read as dirt on a pure stage)
  float baseRadius = mix(0.0016, 0.0050, pow(1.0 - depth, 1.6)) * (0.85 + 0.35 * intensity);
  baseRadius *= (1.0 + thermalDrive * 0.25 * step(0.45, rnd));
  baseRadius *= mix(1.0, 0.56, textRetreat);

  vSoftness = 0.20;

  // Life envelope: embers ignite gently near the hearth bottom and cool/fade toward top
  float topFade = mix(0.58, 0.48, media);
  float topEnd = mix(0.98, 0.88, media);
  float lifeFade = smoothstep(0.0, 0.12, yPos) * (1.0 - smoothstep(topFade, topEnd, yPos));
  float shimmer = 0.72 + 0.28 * sin(t * 2.1 + rnd * 43.0);
  float crackleSpark = clamp(crackle * 1.2 + onset * 0.5, 0.0, 1.0) * reactivity * step(0.58, rnd);

  // Calibrated low-saturation warm hearth colors (anchor to uLampPrimary / uLampCore, sat < 0.78)
  vec3 hotCore = mix(uLampCore.rgb, vec3(0.95, 0.68, 0.38), 0.45);
  vec3 warmEmber = mix(uLampPrimary.rgb, vec3(0.84, 0.42, 0.24), 0.54);
  vec3 coolAsh = mix(uLampPrimary.rgb * 0.65, vec3(0.55, 0.26, 0.18), 0.5);
  vec3 col = mix(hotCore, warmEmber, smoothstep(0.08, 0.52, yPos + depth * 0.2));
  col = mix(col, coolAsh, smoothstep(0.55, 0.92, yPos));
  col = mix(col, hotCore, crackleSpark * 0.45);

  float alpha = mix(0.34, 0.86, 1.0 - depth) * shimmer;
  alpha *= lifeFade;
  alpha *= mix(0.50, 1.05, intensity);
  alpha *= mix(1.0, 0.22, textRetreat);
  alpha *= (1.0 - scatter * 0.45);
  alpha *= mix(1.0, 0.92, media);
  alpha *= clamp(uBreathDim.y, 0.08, 1.0);
  alpha = clamp(alpha + crackleSpark * 0.20 * lifeFade, 0.0, 1.0);

  vColor = vec4(col * alpha, 0.0);

  float aspect = max(uViewport.z, 0.5);
  vec2 ndcCenter = uv * 2.0 - 1.0;
  // Slightly elongate rising sparks vertically for a motion-blur ember feel
  float stretchY = 1.0 + 0.35 * (1.0 - depth);
  vec2 quadScale = vec2(baseRadius / aspect, baseRadius * stretchY);
  gl_Position = vec4(ndcCenter + corner * quadScale, 0.0, 1.0);
}
`,$e=`${G}
in vec2 vQuadUv;
in vec4 vColor;
in float vSoftness;
out vec4 fragColor;

void main() {
  float r2 = dot(vQuadUv, vQuadUv);
  if (r2 > 1.0) discard;

  float r = sqrt(r2);
  float bokehDisc = (1.0 - smoothstep(vSoftness, 1.0, r))
                  * (1.0 + 0.22 * smoothstep(0.45, 0.85, r) * (1.0 - smoothstep(0.85, 1.0, r)));
  float emberCore = exp(-r2 * 3.4) * (1.0 - smoothstep(0.72, 1.0, r));

  fragColor = vec4(vColor.rgb * emberCore, 0.0);
}
`,Xe=`${G}
${X}
${Q}

uniform sampler2D uBackdropTex;
uniform sampler2D uParticleTex;

in vec2 vUv;
out vec4 fragColor;

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2((vUv.x - 0.5) * aspect, vUv.y - 0.5);

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);

  float onset = uAudioB.x;
  float crackle = uAudioB.w;
  float pulse = clamp(crackle * 1.15 + onset * 0.65, 0.0, 1.2) * reactivity;
  float media = mediaStage();

  // Convective rising-air UV heat distortion (stronger above the lower hearth plume)
  float heatZone = smoothstep(0.95, 0.08, vUv.y) * (0.45 + 0.55 * exp(-pow((vUv.x - 0.5) * 1.5, 2.0)));
  vec2 heatCoord = vec2(vUv.x * aspect * 3.4, vUv.y * 4.2 - t * 0.55);
  float h1 = fbm3(heatCoord);
  float h2 = fbm3(heatCoord * 1.7 + vec2(3.1, -t * 0.42));
  vec2 heatGrad = vec2(h1 - 0.5, (h2 - 0.5) * 0.7);
  // Effect-forward: the shimmer belongs to the hearth, so it stays readable over a picture too.
  float shimmerAmp = (0.004 + 0.016 * refraction) * heatZone * (0.75 + 0.45 * pulse) * mix(1.0, 0.75, media);
  vec2 heatUv = clamp(vUv + heatGrad * shimmerAmp, vec2(0.002), vec2(0.998));

  // Refracted exterior backdrop via WebGL2 native mipmaps (shown as authored, no tint veil)
  float bgLod = mix(0.0, 2.2, mist);
  vec3 bg = textureLod(uBackdropTex, heatUv, bgLod).rgb;
  // The artwork yields to the hearth: a calmer, darker exterior lets the embers read.
  bg *= mix(1.0, 0.66, media);
  vec3 hearthWash = mix(uLampPrimary.rgb, vec3(0.84, 0.46, 0.25), 0.42);

  // "Same Window, Same Lamp" \u2014 lower hearth ember glow + interior desk lamp rim
  vec2 hearthPos = vec2(0.0, -0.56);
  float hearthDist2 = dot((p - hearthPos) * vec2(0.75, 1.15), (p - hearthPos) * vec2(0.75, 1.15));
  // Confined to the lower quarter so the pane above stays pure
  float hearthGlow = exp(-hearthDist2 * (5.2 - 0.9 * intensity));

  // Localized (<25% viewport) crackle/onset hearth flicker strictly clamped by WCAG 2.3.1 (<= +20%)
  float localHearthSpot = exp(-dot(p - vec2(0.0, -0.40), p - vec2(0.0, -0.40)) * 10.5);
  float localBoost = wcagLocalOnsetBoost(pulse, localHearthSpot);

  float breathHearth = 0.88 + 0.12 * breath;
  vec3 hearthCore = mix(uLampCore.rgb, vec3(0.96, 0.68, 0.38), 0.42);
  // The hearth wash stays lighter on a real picture (a full brown haze would look dirty),
  // but it is no longer switched off: the hearth must still read as a hearth.
  float wash = 1.0 - 0.35 * media;
  bg += hearthWash * hearthGlow * (0.22 + 0.14 * intensity) * breathHearth * localBoost * wash;
  bg += hearthCore * hearthGlow * hearthGlow * 0.12 * localBoost * wash;

  // Interactive pointer warm thermal stir (local, small)
  if (uPointer.z > 0.5 || uPointer.w > 0.02) {
    vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
    float ptrGlow = exp(-dot(p - ptrP, p - ptrP) * 26.0);
    bg += hearthCore * ptrGlow * 0.10 * clamp(uPointer.z + uPointer.w, 0.0, 1.0);
  }

  // Additive fine embers over the clean stage
  vec4 embers = texture(uParticleTex, vUv);
  vec3 col = (bg + embers.rgb * 1.5) * dimFactor;
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  // Central optical frosted glass lyric card (uTextRect)
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;var qe=`${G}
${X}
${Q}

uniform sampler2D uBackdropTex;
uniform vec4 uRipples[8]; // (cx, cy, birthTime, strength)
uniform float uBreathe478; // 1.0 when lamp_mode === 'breathe_478', else 0.0

in vec2 vUv;
out vec4 fragColor;

float causticNetwork(vec2 p, float t) {
  vec2 uv = p;
  float total = 0.0;
  mat2 rot = mat2(0.80, -0.60, 0.60, 0.80);

  for (int i = 0; i < 2; i++) {
    float fi = float(i + 1);
    vec2 q = uv * (2.5 * fi) + vec2(t * 0.11 * fi, -t * 0.08 * fi);
    vec2 w1 = vec2(sin(q.y * 1.65 + t * 0.34), cos(q.x * 1.55 - t * 0.28));
    vec2 w2 = vec2(cos((q.x + q.y) * 1.32 - t * 0.23), sin((q.x - q.y) * 1.42 + t * 0.31));
    float ridge = abs(sin(q.x + w1.x * 1.12) + cos(q.y + w2.y * 1.12));
    float filament = pow(clamp(1.0 - ridge * 0.56, 0.0, 1.0), 3.3);
    total += filament * (i == 0 ? 0.66 : 0.40);
    uv = rot * uv + vec2(3.7, 1.9);
  }
  return clamp(total, 0.0, 1.3);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = vec2(vUv.x * aspect, vUv.y);

  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);

  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float onset = uAudioB.x;
  float piano = uAudioB.z;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float dimFactor = clamp(uBreathDim.y, 0.08, 1.0);

  // 1. Evaluate 8-slot ring-buffer concentric water interference ripples
  vec2 rippleNormal = vec2(0.0);
  float rippleCrest = 0.0;
  float rippleSuppression = mix(1.0, 0.35, clamp(uBreathe478, 0.0, 1.0));

  for (int i = 0; i < 8; i++) {
    vec4 rp = uRipples[i];
    if (rp.w > 0.001) {
      float age = t - rp.z;
      if (age >= 0.0 && age < 6.5) {
        vec2 origin = vec2(rp.x * aspect, rp.y);
        vec2 dVec = p - origin;
        float dist = length(dVec);
        vec2 dir = (dist > 1e-4) ? (dVec / dist) : vec2(0.0);

        float ringRadius = 0.02 + age * (0.24 + 0.08 * intensity);
        float bandEnv = exp(-abs(dist - ringRadius) * 11.0);
        float decayEnv = exp(-age * 0.55) * exp(-dist * 1.05);
        float env = bandEnv * decayEnv * rp.w * rippleSuppression;

        float wavePhase = (dist - ringRadius) * 36.0;
        rippleNormal += dir * cos(wavePhase) * env;
        rippleCrest += (0.5 + 0.5 * sin(wavePhase)) * env;
      }
    }
  }

  // Calm tidal ring in 4-7-8 breathing mode
  float tidalGlow = 0.0;
  if (uBreathe478 > 0.5) {
    vec2 tidalCenter = vec2(0.5 * aspect, 0.5);
    vec2 tdVec = p - tidalCenter;
    float tDist = length(tdVec);
    vec2 tDir = (tDist > 1e-4) ? (tdVec / tDist) : vec2(0.0);
    float tidalR = mix(0.15, 0.34, breath);
    float tidalRing = exp(-pow((tDist - tidalR) * 11.5, 2.0));
    float innerWash = exp(-pow((tDist - tidalR * 0.72) * 7.5, 2.0)) * 0.35;
    rippleNormal += tDir * sin((tDist - tidalR) * 18.0) * tidalRing * 0.45;
    tidalGlow = (tidalRing + innerWash) * (0.65 + 0.35 * breath);
  }

  // 2. Adjustable vertical fluted / reeded glass (\u957F\u8679\u73BB\u7483) refraction via uMist & uRefraction.
  // Only when a real image / video sits behind the pane: on the pure glass stage there is
  // nothing to refract, and fluting the lamp glow alone reads as dirty vertical bands.
  // On a real picture the flutes stay whisper-thin: a full-strength flute displaces the
  // artwork by tens of pixels through a low mip, which turns into blocky vertical bands.
  float media = mediaStage();
  float hasMedia = step(0.5, uBreathDim.z);
  float fluteCount = mix(24.0, 44.0, mist);
  float flutePhase = fract(vUv.x * fluteCount) - 0.5;
  // Effect-forward: the fluted glass is the hero, so a real picture yields (dims) instead of
  // the flutes thinning to a whisper.
  float fluteWeight = smoothstep(0.03, 0.95, mist) * (0.40 + 0.60 * refraction) * hasMedia * mix(1.0, 0.55, media);
  float fluteNormalX = -sin(flutePhase * 3.14159265) * fluteWeight;
  float fluteEdge = pow(clamp(abs(flutePhase) * 2.0, 0.0, 1.0), 2.8) * fluteWeight;

  // Combine vertical fluted glass refraction + concentric water ripple refraction
  vec2 totalRefr = vec2(fluteNormalX * (0.014 + 0.022 * refraction), 0.0)
                 + rippleNormal * (0.018 + 0.036 * refraction);
  vec2 sampleUv = clamp(vUv + totalRefr, vec2(0.002), vec2(0.998));

  // Exterior moonlit backdrop sampled via native WebGL2 Mipmap LOD (softened vertically by flutes)
  float bgLod = mix(1.4, 3.2, mist * 0.85);
  bgLod = mix(bgLod, mix(0.4, 1.5, mist * 0.6), media);
  vec3 exterior = textureLod(uBackdropTex, sampleUv, bgLod).rgb;
  exterior *= mix(1.0, 0.70, media);

  // Backdrop shown as authored; only a whisper of cool tint from the moonlit lamp
  vec3 moonTint = mix(vec3(0.42, 0.58, 0.76), uLampCore.rgb, 0.26);
  vec3 bg = exterior * mix(vec3(1.0), 0.90 + 0.14 * moonTint, 0.35);

  // 3. Dual-octave flowing water caustics light network warped by ripples
  vec2 causticPos = p + rippleNormal * 0.14 + vec2(fluteNormalX * 0.06, 0.0);
  float caustics = causticNetwork(causticPos, t * (0.75 + 0.45 * intensity));
  float audioCaustic = 1.0 + (bass * 0.18 + mid * 0.14) * reactivity;
  vec3 causticCol = mix(vec3(0.46, 0.65, 0.84), uLampCore.rgb, 0.28);
  bg += causticCol * pow(caustics, 2.4) * (0.10 + 0.12 * intensity) * audioCaustic * mix(1.0, 0.85, media);

  // Thin highlight along ripple crests & a whisper on the fluted glass ridges
  bg += mix(causticCol, uLampCore.rgb, 0.35) * pow(rippleCrest, 1.5) * (0.14 + 0.12 * reactivity) * mix(1.0, 0.85, media);
  bg += mix(moonTint, uLampPrimary.rgb, 0.38) * fluteEdge * 0.016;

  // Calm 4-7-8 tidal ring illumination
  if (tidalGlow > 0.001) {
    vec3 tidalColor = mix(causticCol, uLampCore.rgb, 0.42);
    bg += tidalColor * tidalGlow * 0.24;
  }

  // 4. "Same Window, Same Lamp" \u2014 interior warm desk lamp rim balance & WCAG local pulse
  vec2 lampSpot = vec2(0.22 * aspect, 0.68);
  float localLampMask = exp(-dot(p - lampSpot, p - lampSpot) * 9.5);
  float pianoOrOnset = max(piano, onset * 0.85) * reactivity;
  float localBoost = wcagLocalOnsetBoost(pianoOrOnset, localLampMask);

  // A single soft lamp glint (no diagonal haze band, no frame bars)
  vec2 lampPos = vec2(0.22 * aspect, 0.68);
  float lampGlint = exp(-dot(p - lampPos, p - lampPos) * 7.0);
  bg += (uLampPrimary.rgb * 0.10 + uLampCore.rgb * 0.05) * lampGlint * (0.88 + 0.12 * breath) * localBoost * mix(1.0, 0.80, media);
  bg *= dimFactor;
  bg += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  // Central optical frosted glass lyric card (uTextRect)
  vec3 col = applyOpticalGlassCard(bg, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;var Me=`${G}
${X}
${Q}

uniform sampler2D uPrevMaskTex;
uniform vec4 uPrevPointer; // prevPx, prevPy, hasPrev, seedOffset
in vec2 vUv;
out vec4 fragColor;

// Distance from point p to segment [a, b] in aspect-corrected space
float sdSegment(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a;
  vec2 ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 prev = texture(uPrevMaskTex, vUv).rg;

  float dt = (uTiming.w > 0.5) ? 0.0 : clamp(uTiming.z, 0.0, 0.1);
  float healSec = clamp(uLampPrimary.w, 6.0, 14.0);
  vec2 decayed = prev * vec2(exp(-dt / healSec), exp(-dt / (healSec * 0.6)));

  float curWipe = 0.0;
  float curWet = 0.0;

  // Pointer wipe stroke (aspect-corrected capsule brush)
  if (uPointer.z > 0.5) {
    vec2 p = vec2(vUv.x * aspect, vUv.y);
    vec2 cur = vec2(uPointer.x * aspect, uPointer.y);
    vec2 prv = (uPrevPointer.z > 0.5)
      ? vec2(uPrevPointer.x * aspect, uPrevPointer.y)
      : cur;

    float d = sdSegment(p, prv, cur);
    float speedBoost = clamp(uPointer.w * 0.012, 0.0, 0.022);
    float brushR = 0.060 + speedBoost;
    curWipe = smoothstep(brushR, brushR * 0.30, d);
    // Wet rim pushed aside by the finger
    float rim = smoothstep(brushR * 1.30, brushR * 0.92, d) * (1.0 - smoothstep(brushR * 0.80, brushR * 0.40, d));
    curWet = rim * 0.85;
  }

  fragColor = vec4(clamp(max(decayed, vec2(curWipe, curWet)), 0.0, 1.0), 0.0, 1.0);
}
`,Ke=`${G}
${X}
${Q}

uniform sampler2D uBackdropTex;
uniform sampler2D uMaskTex;

in vec2 vUv;
out vec4 fragColor;

#define HFS(a, b, t) smoothstep(a, b, t)

// --- Glow rain: integer hash + bead / rivulet fields ------------------------

uint glowMix(uint x) {
  x ^= x >> 16;
  x *= 0x7feb352dU;
  x ^= x >> 15;
  x *= 0x846ca68bU;
  x ^= x >> 16;
  return x;
}

uint glowCell(vec2 cell, float seed) {
  ivec2 c = ivec2(floor(cell));
  uint h = glowMix(uint(c.x) * 0x9E3779B1U + glowMix(uint(c.y) * 0x85EBCA77U + uint(seed) * 0xC2B2AE3DU));
  return h;
}

float glowRand(uint h) {
  return float(h) * (1.0 / 4294967296.0);
}

vec3 glowRand3(vec2 cell, float seed) {
  uint h = glowCell(cell, seed);
  return vec3(glowRand(h), glowRand(glowMix(h + 0x68E31DA4U)), glowRand(glowMix(h + 0xB5297A4DU)));
}

// Condensation beads: swell in, hold, evaporate. One bead per jittered cell.
float glowBeads(vec2 p, float t, float seed) {
  vec2 q = p * 38.0;
  vec2 id = floor(q);
  vec2 f = fract(q) - 0.5;
  vec3 n = glowRand3(id, seed);

  vec2 c = (n.xy - 0.5) * 0.62;
  float r = mix(0.20, 0.40, n.z);
  float d = length(f - c) / r;
  float life = fract(t * (0.55 + 0.90 * n.z) + n.x);
  float fade = sin(life * 3.14159265);
  // Most beads stay faint; a few gather enough water to read as a lens.
  return HFS(1.0, 0.0, d) * fade * (0.18 + 0.82 * pow(n.y, 1.4));
}

// One layer of sliding drops. Returns vec2(dropHeight, wipedTrail).
// Cells are twice as tall as they are wide, so a drop travels a long way before it hands over.
vec2 glowRivulets(vec2 p, float t, float cols, float seed) {
  vec2 q = p * vec2(cols, cols * 0.5);
  float cx = floor(q.x);
  float fx = fract(q.x) - 0.5;

  float col = glowRand(glowCell(vec2(cx, 0.0), seed + 7.0));
  // The stream scrolls down the pane; every column runs at its own pace.
  float v = q.y + t * (0.50 + 0.75 * col) + col * 23.0;
  float cy = floor(v);
  float fy = fract(v);
  vec3 n = glowRand3(vec2(cx, cy), seed);
  // Roughly half of the cells stay dry, so the pane never looks like a grid.
  float occupied = step(0.45, glowRand(glowMix(glowCell(vec2(cx, cy), seed) + 0x51ED270BU)));

  // Stick, then slip: the bead gathers for most of its cycle and lets go at the end.
  float ph = fract(t * (0.60 + 0.65 * n.z) + n.x);
  float slip = HFS(0.50, 0.94, ph);
  slip *= slip;
  float dropV = mix(0.88, 0.10, slip);

  // Meander: the path depends on the stream coordinate, so the trail follows the drop.
  float wob = 0.085 * sin(v * 5.3 + n.y * 6.2831) + 0.040 * sin(v * 11.7 + n.x * 6.2831);
  float xoff = (n.x - 0.5) * 0.40 + wob * (0.35 + 0.65 * slip);

  float grow = HFS(0.0, 0.45, ph);
  float rx = mix(0.120, 0.200, n.y) * (0.60 + 0.40 * grow);
  float stretch = mix(1.0, 1.35, slip);
  // Cell height is 2 cell-widths on screen, so a round drop needs the vertical radius halved.
  vec2 dd = vec2((fx - xoff) / rx, (fy - dropV) * 2.0 / (rx * stretch));
  float body = HFS(1.0, 0.30, length(dd));

  // Film left behind: tapers upward, thins with age, never crosses the cell top.
  float above = fy - dropV;
  float trailLen = min(0.05 + slip * 0.80, 1.0 - dropV);
  float fadeUp = 1.0 - HFS(0.0, trailLen, above);
  float tw = rx * 0.38 * (0.35 + 0.65 * fadeUp);
  float inTrail = step(0.0, above) * fadeUp * (1.0 - HFS(0.86, 1.0, fy));
  float trail = HFS(tw, tw * 0.30, abs(fx - xoff)) * inTrail;

  // Beads stranded inside the film.
  float by = fract(v * 4.0 + n.y * 3.0) - 0.5;
  float beadR = max(tw * 0.75, 0.008);
  float beads = HFS(1.0, 0.0, length(vec2(fx - xoff, by * 0.5)) / beadR) * inTrail;

  float life = HFS(0.0, 0.08, ph) * (1.0 - HFS(0.90, 1.0, ph)) * occupied;
  float h = max(body, beads * 0.40) * life;
  return vec2(h, max(trail * 0.85, beads * 0.70) * life);
}

// Returns vec2(dropHeight, wipedTrail)
vec2 glowDrops(vec2 p, float t, float l0, float l1, float l2) {
  float s = glowBeads(p, t, 1.0) * l0;
  vec2 m1 = glowRivulets(p, t, 13.0, 3.0) * l1;
  vec2 m2 = glowRivulets(p * 1.85 + vec2(0.37, 0.11), t, 13.0, 5.0) * l2;

  float c = HFS(0.3, 1.0, s + m1.x + m2.x);
  float trail = max(m1.y * l1, m2.y * l2);
  return vec2(c, trail);
}

// Mip blur of the exterior. A 4-tap rotated grid hides the boxy look of a single trilinear
// tap; near-sharp glass (lod < 0.35) only needs one tap.
vec3 fogSample(vec2 uv, float lod) {
  if (lod < 0.35) {
    return textureLod(uBackdropTex, uv, lod).rgb;
  }
  vec2 texel = exp2(lod) / vec2(textureSize(uBackdropTex, 0));
  vec3 c = textureLod(uBackdropTex, uv + texel * vec2(0.62, 0.22), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(-0.22, 0.62), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(-0.62, -0.22), lod).rgb;
  c += textureLod(uBackdropTex, uv + texel * vec2(0.22, -0.62), lod).rgb;
  return c * 0.25;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  float minDim = min(aspect, 1.0);
  // Aspect-corrected coordinates in screen-height units (drops keep their size on any pane)
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0) / minDim;

  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float refraction = clamp(uParamsA.z, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float onset = uAudioB.x;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);

  // Persistent RG8 wipe mask (R = clarity, G = wet rim)
  vec2 mask = texture(uMaskTex, vUv).rg;
  float wipe = clamp(mask.r, 0.0, 1.0);
  float wet = clamp(mask.g, 0.0, 1.0);

  // The pane's own clock runs at 0.2x so drops linger, gather, then slide
  float t = uTiming.x * 0.2;

  // Rain amount: slider first, audio only nudges it (WCAG 2.3.1: no flashing)
  float media = mediaStage();
  float rainAmount = clamp(intensity + (bass * 0.05 + onset * 0.04) * reactivity, 0.0, 1.0);
  // Effect-forward: the pane is the hero. A real picture yields (dims + fogs) instead of the
  // rain thinning out, which is what made the stage read as a flat photo with a few specks.
  rainAmount *= mix(1.0, 0.92, media);
  float l0 = HFS(-0.5, 1.0, rainAmount) * 2.0;
  float l1 = HFS(0.25, 0.75, rainAmount);
  float l2 = HFS(0.0, 0.5, rainAmount);

  vec2 c = glowDrops(p, t, l0, l1, l2);
  // The gradient only exists on water: bare glass skips the two extra field evaluations
  vec2 g = vec2(0.0);
  if (c.x > 0.0005) {
    // 2px step keeps the normal smooth at the drop rim (normalised to the classic 0.001 units)
    const float e = 0.002;
    float cx = glowDrops(p + vec2(e, 0.0), t, l0, l1, l2).x;
    float cy = glowDrops(p + vec2(0.0, e), t, l0, l1, l2).x;
    g = vec2(cx - c.x, cy - c.x) * (0.001 / e);
  }

  // Wiping the pane flattens the water film
  float dropFade = 1.0 - wipe * 0.92;
  float h = c.x * dropFade;
  float trail = c.y * (1.0 - wipe * 0.55);
  g *= dropFade;

  // --- Refraction: cheap finite-difference normal of the height field ---
  float distortion = mix(0.06, 0.62, refraction);
  vec2 offs = g * distortion * minDim / vec2(aspect, 1.0);
  vec2 uvR = clamp(vUv + offs, vec2(0.002), vec2(0.998));

  // --- Fog: mip-LOD blur of the exterior, cut clean by drops, trails and wipes ---
  float fogBase = clamp(mist * (1.0 - 0.16 * breath), 0.0, 1.0) * mix(1.0, 0.80, media);
  float trailClear = trail * trail * 0.72;
  float clear = clamp(max(max(h, trailClear), wipe), 0.0, 1.0);
  float fog = fogBase * (1.0 - clear);

  // A drop minifies the scene ~10-100x at its rim: sample it through the mip chain so the
  // refracted image stays smooth instead of aliasing into a sawtooth outline
  float band = 4.0 * h * (1.0 - h);
  float inDrop = HFS(0.0, 0.06, h);
  float lod = mix(fog * 5.6, 0.7 + 2.3 * band, inDrop);
  vec3 col = fogSample(uvR, lod);
  // The artwork yields to the pane: the water relief needs a calmer, darker exterior to read.
  col *= mix(1.0, 0.74, media);

  // Condensation scatters a little of the exterior light; wiping the pane removes it.
  // Quadratic in the fog amount so the default pane stays clean and heavy steam reads clearly.
  col = mix(col, col * 1.10 + 0.022, fog * fog * mix(1.0, 0.80, media));

  // --- Water-drop relief: thin dark meniscus, caustic crescent, pinpoint lamp glint ---
  // Low-amplitude film (faint trail beads) gets almost no relief, so the pane stays clean
  float strength = HFS(0.0, 0.55, h);
  float rim = HFS(0.0, 0.32, h) * HFS(0.78, 0.32, h) * strength;
  vec2 gdir = g / max(length(g), 1e-5);
  float towardLight = -dot(gdir, vec2(-0.55, 0.835));
  col *= 1.0 - rim * (0.22 + 0.16 * max(towardLight, 0.0)) * mix(1.0, 0.85, media);
  col *= 1.0 + 0.06 * h;
  vec3 glint = mix(uLampCore.rgb, vec3(1.0), 0.30);
  col += glint * rim * pow(max(-towardLight, 0.0), 2.0) * 0.15;
  col += glint * pow(max(towardLight, 0.0), 10.0) * HFS(0.45, 0.80, h) * strength * 0.30;
  col += glint * wet * 0.045;

  // Soft optical vignette (no frame bars, no flat veil)
  col *= mix(0.84, 1.0, smoothstep(1.35, 0.40, length(p)));

  // Central optical frosted glass lyric card (uTextRect)
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;var Lt=`
uniform sampler2D uBackdropTex;
in vec2 vUv;
out vec4 fragColor;

// 1.0 outside the lyric card, 0.0 under it (24 px feather): scene light never fights the text.
float hzCard(vec2 uv) {
  if (uTextRect.z <= 0.002 || uTextRect.w <= 0.002) return 1.0;
  vec2 feather = vec2(24.0) / max(uViewport.xy, vec2(320.0));
  vec2 rMin = uTextRect.xy - feather;
  vec2 rMax = uTextRect.xy + uTextRect.zw + feather;
  vec2 dMin = smoothstep(rMin - feather, rMin + feather * 0.5, uv);
  vec2 dMax = 1.0 - smoothstep(rMax - feather * 0.5, rMax + feather, uv);
  // dMin * dMax is 1 inside the card; the scene wants the outside.
  return 1.0 - clamp(dMin.x * dMin.y * dMax.x * dMax.y, 0.0, 1.0);
}

// Effect-forward stage: a real picture is softened, slightly desaturated and dimmed so the
// scene reads as the hero instead of the effect thinning into a veil.
vec3 hzBackdrop(vec2 uv, float lod) {
  float media = mediaStage();
  vec3 bg = textureLod(uBackdropTex, clamp(uv, vec2(0.002), vec2(0.998)), lod).rgb;
  float luma = dot(bg, vec3(0.2126, 0.7152, 0.0722));
  bg = mix(bg, vec3(luma), 0.22 * media);
  return bg * mix(1.0, 0.58, media);
}

vec3 hzFinish(vec3 col) {
  col += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;
  col = applyOpticalGlassCard(col, uBackdropTex, vUv);
  return cleanToneMap(limitSaturation(col, 0.76));
}
`;function Y(d){return`${G}
${X}
${Q}
${Lt}
${d}
`}var Qe=Y(`
// One curtain: a wavy hem, a long upward tail and fine vertical ray striations.
vec2 hzAuroraBand(vec2 p, float t, float seed, float tailK) {
  float warp = fbm3(vec2(p.x * 0.9 + seed * 7.0, t * 0.045)) - 0.4375;
  float y0 = warp * 0.20;
  float rays = valueNoise(vec2(p.x * 18.0 + warp * 3.0, t * 0.10 + seed));
  rays = mix(0.35, 1.0, rays);
  float dy = p.y - y0;
  float tail = smoothstep(-0.03, 0.08, dy) * exp(-max(dy, 0.0) * tailK);
  float hem = exp(-abs(dy) * 14.0) * 0.30;
  return vec2((tail + hem) * rays, dy);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  float a = 0.0;
  float tint = 0.0;
  for (int i = 0; i < 4; i++) {
    if (lowSpec > 0.5 && i >= 2) break;
    float fi = float(i);
    float seed = 0.17 + fi * 0.61;
    float tailK = 1.7 - 0.5 * bass * reactivity - 0.15 * fi;
    // Curtains step down the pane: the nearest one hangs lowest.
    vec2 q = vec2(p.x * (1.0 - 0.10 * fi) + fi * 0.37, p.y - (0.26 - 0.06 * fi));
    vec2 band = hzAuroraBand(q, t, seed, tailK);
    float w = 1.0 - 0.18 * fi;
    a += band.x * w;
    tint += band.x * w * smoothstep(0.0, 0.30, band.y);
  }
  a *= mix(1.0, 0.90, media) * card;

  vec3 auroraCol = mix(vec3(0.14, 0.62, 0.50), vec3(0.44, 0.36, 0.74), clamp(tint / max(a, 1e-3), 0.0, 1.0));
  auroraCol = mix(auroraCol, uLampPrimary.rgb, 0.16 + 0.10 * mid * reactivity);

  vec3 light = auroraCol * a * (0.22 + 0.17 * intensity);
  light += auroraCol * exp(-pow((p.y + 0.38) / 0.18, 2.0)) * 0.040 * intensity * card;
  light *= clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`),Ye=Y(`
float hzFireflyLayer(vec2 p, float t, float scale, float seed, float gate) {
  vec2 g = p * scale;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  if (h.x > gate) return 0.0;
  vec2 c = (h - 0.5) * 0.55;
  c += 0.16 * vec2(sin(t * (0.11 + 0.07 * h.y) + h.x * 6.2831),
                   cos(t * (0.09 + 0.06 * h.x) + h.y * 6.2831));
  float d = length(f - c);
  // A slow breath, never a blink; a third of the flies never go fully dark.
  float breathe = 0.5 + 0.5 * sin(t * (0.35 + 0.25 * h.y) + h.x * 40.0);
  breathe = max(smoothstep(0.05, 0.75, breathe), 0.35 * step(h.y, 0.45));
  float core = exp(-d * d * 420.0);
  float halo = exp(-d * d * 30.0) * 0.30;
  return (core + halo) * breathe;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 2.0, mist));

  float gate = 0.42 + 0.30 * voice * reactivity + 0.10 * intensity;
  float flies = hzFireflyLayer(p, t, 11.0, 3.7, gate);
  if (lowSpec < 0.5) flies += 0.6 * hzFireflyLayer(p, t, 18.0, 11.3, gate * 0.8);

  float meadow = smoothstep(0.02, -0.10, p.y + 0.34 + (fbm3(vec2(p.x * 3.0, 1.7)) - 0.4375) * 0.18);
  vec3 flyCol = mix(vec3(0.72, 0.86, 0.44), uLampCore.rgb, 0.35);

  vec3 light = flyCol * flies * (0.34 + 0.26 * intensity) * (1.0 + 0.45 * bass * reactivity);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 col = bg * (1.0 - meadow * 0.45 * (1.0 - media)) + light;
  fragColor = vec4(hzFinish(col), 1.0);
}
`),je=Y(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  float lod = mix(1.2, 4.0, mist);
  if (media > 0.5) lod = min(lod, 2.2);
  vec3 bg = hzBackdrop(vUv, lod);

  // The sun sits off the top-left corner, so every visible ray angle stays inside (-PI/2, 0):
  // the atan seam never shows.
  vec2 sun = vec2(-0.62 * aspect, 0.58);
  vec2 d = p - sun;
  float ang = atan(d.y, d.x);
  float dist = length(d);
  float a1 = valueNoise(vec2(ang * 5.0 + t * 0.02, 1.7));
  float a2 = 0.5;
  if (lowSpec < 0.5) a2 = valueNoise(vec2(ang * 13.0 - t * 0.03, 7.3));
  float shafts = smoothstep(0.30, 0.70, a1 * 0.65 + a2 * 0.35);
  float ray = shafts * exp(-dist * 0.55) * smoothstep(0.0, 0.25, dist);

  float fog = 0.0;
  for (int i = 0; i < 3; i++) {
    if (lowSpec > 0.5 && i >= 1) break;
    float fi = float(i);
    fog += fbm3(p * vec2(0.9 + 0.5 * fi, 2.2) + vec2(t * (0.012 + 0.008 * fi), fi * 4.0)) * (0.5 - 0.12 * fi);
  }

  vec3 shaftCol = mix(uLampCore.rgb, vec3(1.0, 0.86, 0.66), 0.5);
  shaftCol = mix(shaftCol, uLampPrimary.rgb, 0.20 * voice * reactivity);

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float hand = exp(-dot(p - ptrP, p - ptrP) * 18.0) * step(0.5, uPointer.z);

  vec3 light = shaftCol * ray * (0.22 + 0.18 * intensity) * (1.0 + 0.25 * bass * reactivity);
  light += vec3(0.80, 0.86, 0.92) * fog * (0.045 + 0.055 * mist) * (1.0 + 0.30 * mid * reactivity);
  light *= 1.0 - 0.5 * hand;
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`),Ct=.6,Ae=[{cells:12,fall:.085,radius:[.05,.16],weight:.64,seed:1.3},{cells:22,fall:.052,radius:[.07,.14],weight:.4,seed:5.1},{cells:40,fall:.03,radius:[.08,.16],weight:.2,seed:9.7}];function Pe(d){return`${d.weight.toFixed(2)} * hzSnowLayer(p, t, ${d.cells.toFixed(1)}, ${d.fall.toFixed(3)}, ${d.seed.toFixed(1)}, vec2(${d.radius[0].toFixed(3)}, ${d.radius[1].toFixed(3)}))`}var Je=Y(`
uniform sampler2D uMaskTex; // R = wiped clarity, G = wet rim (shared with the rain pane)

const float HZ_SNOW_DENSITY_CAP = ${Ct.toFixed(2)};

float hzSnowLayer(vec2 p, float t, float cells, float fall, float seed, vec2 radius) {
  vec2 g = p * cells;
  g.y += t * fall * cells;
  g.x += sin(g.y * 0.6 + seed) * 0.35;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  // Only HZ_SNOW_DENSITY_CAP of the cells carry a flake (the default density ceiling).
  float keep = step(hash12(id + seed * 3.7), HZ_SNOW_DENSITY_CAP);
  vec2 c = (h - 0.5) * 0.4;
  float d = length(f - c);
  float size = mix(radius.x, radius.y, h.x);
  float flake = smoothstep(size, size * 0.2, d);
  // The halo stays inside the cell so a flake is never cut off at a cell edge.
  float halo = smoothstep(size * 1.6, size * 0.4, d) * 0.16;
  return (flake + halo) * keep * (0.75 + 0.25 * sin(t * 0.4 + h.y * 30.0));
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float rms = uAudioA.x;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec2 mask = texture(uMaskTex, vUv).rg;
  float frostBase = smoothstep(0.55, 1.15, length(p) * 1.25 + (fbm3(p * 3.0) - 0.4375) * 0.35 + 0.05 * rms * reactivity);
  float frost = frostBase * (1.0 - clamp(mask.r, 0.0, 1.0)) * mix(1.0, 0.55, media);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 2.2, mist) + frost * 3.4);
  bg = mix(bg, bg * 1.10 + 0.030, frost * frost);

  float flakes = ${Pe(Ae[0])} + ${Pe(Ae[1])};
  // The finest tier is the first thing a low-spec stage drops.
  if (lowSpec < 0.5) flakes += ${Pe(Ae[2])};
  flakes *= 1.0 + 0.15 * bass * reactivity;

  vec3 light = mix(vec3(0.82, 0.90, 1.0), uLampCore.rgb, 0.30) * flakes * (0.22 + 0.18 * intensity);
  light += vec3(0.78, 0.88, 1.0) * (frost * 0.070 + mask.g * 0.040);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`),Ze=Y(`
float hzInkLayer(vec2 p, float base, float amp, float freq, float soft, float seed, float t) {
  float h = base + amp * (fbm3(vec2(p.x * freq + seed, seed * 3.1 + t * 0.006)) - 0.4375) * 2.0;
  float d = h - p.y;
  float body = smoothstep(-0.004, soft, d);
  float rim = exp(-max(d, 0.0) * 90.0);
  float fade = exp(-max(d, 0.0) * 1.6);
  return body * (0.55 * fade + 0.45 * rim);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, media > 0.5 ? mix(0.0, 1.6, mist) : 5.0);

  float dark = 0.0;
  for (int i = 0; i < 5; i++) {
    if (lowSpec > 0.5 && i >= 3) break;
    float fi = float(i);
    float near = fi / 4.0;
    // The ridges live in the band under the lyric card: the upper pane stays empty (\u7559\u767D).
    float base = mix(-0.10, -0.40, near);
    float amp = mix(0.03, 0.08, near) * (1.0 + 0.06 * mid * reactivity);
    float freq = mix(3.2, 1.4, near);
    float soft = mix(0.090, 0.012, near);
    float a = hzInkLayer(p, base, amp, freq, soft, 1.7 + fi * 2.3, t) * mix(0.45, 0.95, near);
    // Darkest wash wins (far ridges are painted first, near ridges cover them).
    dark = max(dark, a);
  }

  float mistBand = exp(-pow((p.y - (-0.26 + 0.03 * sin(t * 0.05) + 0.03 * bass * reactivity)) / 0.10, 2.0))
                 * (0.55 + 0.45 * fbm3(p * vec2(1.5, 4.0) + vec2(t * 0.01, 0.0)));

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float bleed = exp(-dot(p - ptrP, p - ptrP) * 30.0) * 0.10 * step(0.5, uPointer.z);
  dark = clamp(dark + bleed, 0.0, 1.0);

  vec3 washTone = mix(vec3(0.55, 0.60, 0.66), uLampCore.rgb, 0.25);
  washTone = mix(washTone, uLampPrimary.rgb, 0.20 * voice * reactivity);

  // Pale washes on every stage; over a real picture the ridge also deepens the artwork so it
  // reads as ink on the picture instead of a second painting.
  // Ink on paper: the sky lifts a little, the ridges sink, and a pale wash sits on the ridge.
  float sky = 1.0 - dark;
  vec3 col = bg * (1.0 + 0.22 * sky * card) * (1.0 - 0.50 * dark * card);
  col += washTone * (dark * (1.10 + 0.60 * intensity) + mistBand * 0.060 * (1.0 - media)) * card;
  col *= clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col), 1.0);
}
`),et=Y(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.6, mist));

  float horizon = 0.02;
  float depth = 1.0 / max(horizon - p.y, 0.02);
  vec2 sea = vec2((p.x - 0.5) * depth * 0.35, depth * 1.2 - t * 0.02);
  float swell = lowSpec > 0.5 ? valueNoise(sea * vec2(0.6, 1.4) + vec2(0.0, t * 0.03))
                              : fbm3(sea * vec2(0.6, 1.4) + vec2(0.0, t * 0.03));

  float swash = 0.0;
  for (int i = 0; i < 3; i++) {
    if (lowSpec > 0.5 && i >= 2) break;
    float ph = fract(t * 0.07 + float(i) * 0.37);
    float front = mix(-0.44, -0.12, smoothstep(0.0, 1.0, ph))
                + 0.012 * sin(p.x * 9.0 + t * 0.30 + float(i) * 2.1);
    float amp = 0.35 + 0.65 * sin(ph * 3.14159);
    float line = exp(-pow((p.y - front) * 70.0, 2.0)) * amp;
    float foam = smoothstep(0.014, 0.0, abs(p.y - front)) * amp;
    swash += line * 0.7 + foam * 0.30;
  }

  float plane = smoothstep(horizon + 0.01, horizon - 0.03, p.y);
  vec3 col = bg * mix(vec3(1.0), vec3(0.50, 0.62, 0.78) * (0.60 + 0.40 * swell), plane);
  if (media < 0.5) {
    vec3 refl = textureLod(uBackdropTex, vec2(vUv.x, clamp(0.5 + (0.5 - vUv.y) * 0.8, 0.002, 0.998)), 2.0).rgb;
    col += refl * 0.22 * plane;
  }

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float ringT = fract(t * 0.25);
  float ring = exp(-pow((length(p - ptrP) - ringT * 0.35) * 30.0, 2.0)) * (1.0 - ringT) * step(0.5, uPointer.z);

  vec3 light = mix(uLampCore.rgb, vec3(0.85, 0.92, 1.0), 0.5) * (swash * (0.16 + 0.14 * intensity) + ring * 0.10);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`),tt=Y(`
float hzJelly(vec2 p, vec2 c, float r, float ph, float seed, float widen) {
  vec2 q = (p - c) / r;
  float pulse = 0.5 + 0.5 * sin(ph);
  q.x *= 1.0 + 0.18 * pulse * widen;
  float dome = length(q - vec2(0.0, 0.15)) - 0.75;
  float below = smoothstep(-0.25, 0.05, q.y);
  float bell = smoothstep(0.06, -0.02, dome) * below;
  float rim = exp(-abs(dome) * 22.0) * below;
  float ty = clamp(-q.y - 0.15, 0.0, 2.2);
  float sway = sin(ty * 3.0 - ph + seed) * 0.10 * ty;
  float strand = 0.0;
  for (int k = 0; k < 5; k++) {
    float kx = (float(k) - 2.0) * 0.16;
    float dx = abs(q.x - kx - sway);
    strand += exp(-dx * dx * 900.0 / (1.0 + ty * 3.0)) * exp(-ty * 1.2);
  }
  return bell * 0.30 + rim * 0.55 + strand * 0.35;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float treble = uAudioA.w;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, media > 0.5 ? 0.0 : 2.5);

  vec2 ptrP = vec2((uPointer.x - 0.5) * aspect, uPointer.y - 0.5);
  float j = 0.0;
  for (int i = 0; i < 5; i++) {
    if (lowSpec > 0.5 && i >= 3) break;
    float fi = float(i);
    vec2 h = hash22(vec2(fi * 7.13, 2.9));
    vec2 c = vec2((h.x - 0.5) * aspect * 0.90 + 0.03 * sin(t * 0.07 + fi),
                  fract(h.y + t * mix(0.012, 0.020, h.x)) * 1.2 - 0.60);
    vec2 toPtr = c - ptrP;
    c += normalize(toPtr + vec2(1e-4)) * 0.05 * exp(-dot(toPtr, toPtr) * 16.0);
    float r = mix(0.09, 0.22, h.y);
    // Cheap reject: a jelly only touches a small part of the pane.
    vec2 dc = p - c;
    if (dot(dc, dc) > r * r * 16.0) continue;
    j += hzJelly(p, c, r, t * (1.05 + 0.15 * h.x) + fi * 1.9, fi * 3.7, 1.0 + 0.10 * bass * reactivity);
  }

  vec3 water = mix(uFluidA.rgb * 0.6 + uStageBg.rgb * 0.4, bg, 0.5);
  vec3 col = bg + (water - bg) * 0.35 * (1.0 - media);

  // marine snow
  vec2 sg = p * 26.0 + vec2(0.0, t * 0.03);
  vec2 sid = floor(sg);
  vec2 sh = hash22(sid);
  float snow = smoothstep(0.10, 0.0, length(fract(sg) - 0.5 - (sh - 0.5) * 0.6)) * step(0.72, sh.x);

  vec3 light = mix(vec3(0.45, 0.78, 0.86), uLampCore.rgb, 0.30) * j * (0.18 + 0.16 * intensity);
  light += vec3(0.70, 0.84, 0.92) * snow * (0.050 + 0.040 * treble * reactivity) * (1.0 - media);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`),it=Y(`
float hzPetalLayer(vec2 p, float t, float scale, float fall, float seed) {
  vec2 g = p * scale;
  g.y += t * fall;
  g.x += t * fall * 0.35 + sin(g.y * 0.7 + seed) * 0.25;
  vec2 id = floor(g);
  vec2 f = fract(g) - 0.5;
  vec2 h = hash22(id + seed);
  if (h.y > 0.55) return 0.0;
  vec2 c = (h - 0.5) * 0.5;
  float ang = t * (0.25 + 0.35 * h.x) + h.x * 6.2831;
  float flip = 0.35 + 0.65 * abs(sin(t * (0.30 + 0.25 * h.y) + h.x * 20.0));
  vec2 q = f - c;
  float ca = cos(ang);
  float sa = sin(ang);
  q = vec2(ca * q.x + sa * q.y, -sa * q.x + ca * q.y);
  q.x /= max(flip, 0.25);
  q.y -= 0.06;
  float body = smoothstep(0.18, 0.13, length(q * vec2(1.0, 0.72)));
  float notch = smoothstep(0.07, 0.02, length(q - vec2(0.0, -0.16)));
  return body * (1.0 - 0.85 * notch);
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float mid = uAudioA.z;
  float voice = uAudioB.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  float sway = 1.0 + 0.30 * mid * reactivity;
  float petals = 0.60 * hzPetalLayer(p, t, 14.0, 0.050 * sway, 1.9);
  petals += 0.50 * hzPetalLayer(p, t, 24.0, 0.036 * sway, 6.1);
  if (lowSpec < 0.5) petals += 0.35 * hzPetalLayer(p, t, 38.0, 0.026 * sway, 11.7);
  petals *= 0.60 + 0.40 * clamp(0.30 + 0.55 * voice * reactivity + 0.30 * intensity, 0.0, 1.0);

  vec3 petalCol = mix(vec3(1.0, 0.80, 0.84), uLampCore.rgb, 0.28);
  vec3 light = petalCol * petals * (0.20 + 0.16 * intensity) * mix(1.0, 0.85, media);
  light *= card * clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);var at=Y(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float mid = uAudioA.z;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.6, mist));

  // Window light: a slanted patch of sun with two mullion bars, thrown from the upper left.
  vec2 w = vec2(p.x * 0.94 - p.y * 0.34, p.x * 0.34 + p.y * 0.94) - vec2(0.08, 0.02);
  float sunPatch = smoothstep(0.60, 0.42, abs(w.x)) * smoothstep(0.48, 0.32, abs(w.y));
  float bar = smoothstep(0.024, 0.009, abs(w.x + 0.03)) + smoothstep(0.021, 0.008, abs(w.y - 0.04));
  sunPatch *= 1.0 - 0.55 * clamp(bar, 0.0, 1.0);

  // Foliage: two thresholded noise layers (leaf-sized) under a slow canopy mask, so the leaves
  // cluster into branches with gaps of sun between them. The domain drifts very slowly.
  // A thresholded value noise spans about two cells, so 30 cells per pane height is what makes
  // the first layer read as leaves instead of clouds.
  float sway = t * 0.04;
  vec2 q1 = p * vec2(30.0, 24.0) + vec2(sway, sway * 0.35);
  vec2 q2 = p * vec2(16.0, 12.0) + vec2(-sway * 0.8, sway * 0.5) + 3.7;
  float n1 = lowSpec > 0.5 ? valueNoise(q1) : fbm3(q1 * 0.5);
  float n2 = valueNoise(q2 + vec2(0.0, sway * 1.4));
  float drift = 0.02 * sin(t * 0.05);
  float leaf1 = smoothstep(0.46 + drift, 0.60 + drift, n1);
  float leaf2 = smoothstep(0.50 - drift, 0.64 - drift, n2);
  float canopy = smoothstep(0.34, 0.66, valueNoise(p * vec2(2.6, 2.0) + vec2(sway * 0.5, 1.3)));
  float shade = clamp(leaf1 * 0.70 + leaf2 * 0.50, 0.0, 1.0) * mix(0.40, 1.0, canopy);
  // Leaves live on the sunlit patch and a little beyond it; the far pane stays quiet.
  shade *= mix(0.35, 1.0, sunPatch);

  vec3 sunCol = mix(vec3(1.0, 0.86, 0.62), uLampCore.rgb, 0.35);
  sunCol = mix(sunCol, uLampPrimary.rgb, 0.18 * mid * reactivity);

  // The paper darkens where the leaves block the sun; the sunlit patch is the scene's own light.
  vec3 col = bg * (1.0 - 0.32 * shade * card * own * mix(1.0, 0.55, media));
  vec3 light = sunCol * sunPatch * (1.0 - 0.82 * shade) * (0.15 + 0.19 * intensity)
             * (1.0 + 0.10 * bass * reactivity) * mix(1.0, 0.55, media);
  light *= card * own;

  fragColor = vec4(hzFinish(col + light), 1.0);
}
`),ot=Y(`
float hzSteamStrand(vec2 p, vec2 src, float t, float seed, float lean, float lowSpec) {
  float dy = p.y - src.y;
  if (dy < -0.03 || dy > 1.10) return 0.0;
  float rise = max(dy, 0.0);
  float wob = valueNoise(vec2(rise * 4.4 - t * 0.11 + seed, seed * 1.7)) - 0.5;
  float wob2 = lowSpec > 0.5 ? 0.0 : (valueNoise(vec2(rise * 8.0 - t * 0.17 + seed * 2.3, 4.1)) - 0.5) * 0.5;
  float cx = src.x + lean * rise + (wob + wob2) * (0.04 + 0.34 * rise);
  float width = 0.018 + 0.115 * rise;
  float dx = (p.x - cx) / width;
  float body = exp(-dx * dx);
  float fade = smoothstep(-0.03, 0.05, dy) * exp(-rise * 1.7);
  return body * fade;
}

void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float voice = uAudioB.y;
  float breath = clamp(uBreathDim.x, 0.0, 1.0);
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.8, mist));

  // The cup sits low and to the left of the lyric card; three strands rise, spread and thin out.
  vec2 src = vec2(-0.34 * aspect, -0.26);
  float steam = hzSteamStrand(p, src, t, 1.3, 0.10, lowSpec);
  steam += 0.80 * hzSteamStrand(p, src + vec2(0.035, 0.0), t, 4.7, -0.06, lowSpec);
  if (lowSpec < 0.5) steam += 0.60 * hzSteamStrand(p, src + vec2(-0.03, 0.01), t, 8.9, 0.02, lowSpec);
  steam = clamp(steam, 0.0, 1.2) * (0.78 + 0.32 * breath);

  // Cup mouth: a small warm rim of light where the tea still gives off heat.
  vec2 d = p - src;
  d.y *= 3.4;
  float cup = exp(-dot(d, d) * 60.0);

  vec3 steamCol = mix(vec3(0.86, 0.90, 0.94), uLampCore.rgb, 0.30);
  steamCol = mix(steamCol, uLampPrimary.rgb, 0.16 * voice * reactivity);

  vec3 light = steamCol * steam * (0.24 + 0.22 * intensity) * mix(1.0, 0.70, media);
  light += uLampCore.rgb * cup * (0.08 + 0.06 * intensity);
  light *= card * own;

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`),st=Y(`
void main() {
  float aspect = max(uViewport.z, 0.5);
  vec2 p = (vUv - 0.5) * vec2(aspect, 1.0);
  float t = uTiming.x;
  float intensity = clamp(uParamsA.x, 0.0, 1.0);
  float mist = clamp(uParamsA.y, 0.0, 1.0);
  float reactivity = clamp(uParamsA.w, 0.0, 1.0);
  float bass = uAudioA.y;
  float media = mediaStage();
  float card = hzCard(vUv);
  float lowSpec = lowSpecStage();
  float own = clamp(uBreathDim.y, 0.08, 1.0) * wcagGlobalMod(uLampCore.w);

  vec3 bg = hzBackdrop(vUv, mix(0.0, 1.5, mist));

  // The candle sits behind the screen, low and a little left of the lyric card.
  vec2 src = vec2(-0.20 * aspect, -0.20);
  vec2 d = p - src;
  // Low-frequency flicker: 0.7 Hz and slower, never more than 12 % in total.
  float flicker = 1.0 + 0.07 * sin(t * 4.4) + 0.04 * sin(t * 1.9 + 1.3);
  float halo = exp(-dot(d, d) * 2.6) * flicker;
  vec2 dc = d * vec2(1.0, 0.55);
  float core = exp(-dot(dc, dc) * 26.0) * flicker;

  // Vertical slats of the screen: light leaks through the gaps, the bars stay dark.
  float s = fract(p.x * 11.0 + 0.5);
  float gap = smoothstep(0.06, 0.22, s) * (1.0 - smoothstep(0.78, 0.94, s));
  if (lowSpec < 0.5) {
    float s2 = fract(p.x * 24.0 + 0.25);
    gap *= mix(1.0, 0.72 + 0.28 * smoothstep(0.10, 0.40, s2) * (1.0 - smoothstep(0.60, 0.90, s2)), 0.55);
  }
  // One horizontal rail across the screen.
  gap *= 1.0 - 0.80 * smoothstep(0.016, 0.006, abs(p.y - 0.06));

  vec3 candleCol = mix(vec3(1.0, 0.72, 0.40), uLampPrimary.rgb, 0.35);

  // Slatted light through the gaps, plus a little unslatted scatter around the screen edges.
  vec3 light = candleCol * halo * (0.10 + 0.14 * intensity) * mix(0.16, 1.0, gap);
  light += candleCol * core * (0.10 + 0.08 * intensity);
  light += candleCol * halo * 0.035;
  light *= (1.0 + 0.10 * bass * reactivity) * mix(1.0, 0.70, media);
  light *= card * own;

  fragColor = vec4(hzFinish(bg + light), 1.0);
}
`);var rt={aurora_veil:{frag:Qe,uniforms:["uBackdropTex"]},firefly_glade:{frag:Ye,uniforms:["uBackdropTex"]},mist_shafts:{frag:je,uniforms:["uBackdropTex"]},snowfall_hush:{frag:Je,uniforms:["uBackdropTex","uMaskTex"],usesMask:!0},ink_wash_hills:{frag:Ze,uniforms:["uBackdropTex"]},tide_lull:{frag:et,uniforms:["uBackdropTex"]},jellyfish_drift:{frag:tt,uniforms:["uBackdropTex"]},sakura_drift:{frag:it,uniforms:["uBackdropTex"]},leaf_shadows:{frag:at,uniforms:["uBackdropTex"]},tea_steam:{frag:ot,uniforms:["uBackdropTex"]},candle_screen:{frag:st,uniforms:["uBackdropTex"]}},Di=Object.keys(rt);function Le(d){return rt[d]??null}var Bt=/swiftshader|llvmpipe|softpipe|lavapipe|software|basic render|\bwarp\b|microsoft basic/i;function It(d){return Bt.test(d)}var lt={amber:{primary:[217/255,148/255,78/255],core:[255/255,241/255,208/255],stageBg:[22/255,17/255,14/255],fluidA:[16/255,37/255,66/255],fluidB:[188/255,124/255,68/255]},ember:{primary:[224/255,109/255,83/255],core:[255/255,210/255,157/255],stageBg:[21/255,15/255,13/255],fluidA:[29/255,20/255,48/255],fluidB:[194/255,90/255,66/255]},starry:{primary:[90/255,150/255,189/255],core:[216/255,243/255,255/255],stageBg:[15/255,21/255,30/255],fluidA:[12/255,26/255,52/255],fluidB:[74/255,132/255,174/255]},rose:{primary:[229/255,152/255,155/255],core:[255/255,229/255,236/255],stageBg:[22/255,17/255,20/255],fluidA:[32/255,21/255,48/255],fluidB:[190/255,118/255,130/255]}},ve=[1,.85,.72,.58,.5],re=2/21,Ht=240,zt=1e4;function Gt(d){let e=1;for(let t of ve)t>d+.01&&(e=t);return e}function Ut(d,e,t){return t>=Ht&&d-e>zt}async function Nt(d){try{return await createImageBitmap(d,{imageOrientation:"flipY"})}catch{let e=await createImageBitmap(d);try{let t=document.createElement("canvas");t.width=e.width,t.height=e.height;let i=t.getContext("2d");return i?(i.translate(0,t.height),i.scale(1,-1),i.drawImage(e,0,0),e.close(),await createImageBitmap(t)):e}catch{return e}}}var Ce=class{constructor(e,t,i={}){s(this,"canvas");s(this,"gl");s(this,"options");s(this,"osReducedMotionQuery");s(this,"onReducedMotionChange");s(this,"fallback",null);s(this,"destroyed",!1);s(this,"logicalWidth",1280);s(this,"logicalHeight",720);s(this,"dpr",1);s(this,"renderScale",1);s(this,"backingWidth",1280);s(this,"backingHeight",720);s(this,"resizeDebounceId",null);s(this,"fbosInitialized",!1);s(this,"hasExplicitResize",!1);s(this,"governorSamples",0);s(this,"fastStreak",0);s(this,"lastDowngradeAt",0);s(this,"active",!1);s(this,"frozen",!1);s(this,"stateRev",0);s(this,"state",null);s(this,"textRect",{x:0,y:0,w:0,h:0});s(this,"pointer",{px:.5,py:.5,down:!1,speed:0});s(this,"prevPointer",{px:.5,py:.5,hasPrev:!1});s(this,"animTime",0);s(this,"lastStepTimeDelta",0);s(this,"lastRafAt",0);s(this,"rafId",null);s(this,"rafCount",0);s(this,"scatterAmount",0);s(this,"onVisibilityChange");s(this,"lastTelemetryAt",0);s(this,"targetAudio",{rms:0,bass:0,mid:0,treble:0,onset:0,voice:0,piano:0,crackle:0,breath:.35,dim:1,playingBit:0});s(this,"smoothAudio",{rms:0,bass:0,mid:0,treble:0,onset:0,voice:0,piano:0,crackle:0,breath:.35,dim:1});s(this,"targetBands",new Float32Array(24));s(this,"smoothBands",new Float32Array(24));s(this,"wcagLumaMod",0);s(this,"ripples",new Float32Array(32));s(this,"rippleCursor",0);s(this,"prevPiano",0);s(this,"prevOnset",0);s(this,"lastRippleTime",-1);s(this,"backdropToken",0);s(this,"backdropUrl",null);s(this,"backdropIsCustom",!1);s(this,"backdropIsVideo",!1);s(this,"backdropKind","none");s(this,"hasBackdropTex",!1);s(this,"backdropAspect",16/9);s(this,"currentBitmap",null);s(this,"fetchAbort",null);s(this,"videoEl",null);s(this,"videoAbort",null);s(this,"videoRvfcId",null);s(this,"videoProbeTimer",null);s(this,"videoReady",!1);s(this,"videoLoading",!1);s(this,"videoHasRvfc",!1);s(this,"videoHasNewFrame",!1);s(this,"videoLastTime",-1);s(this,"videoToken",0);s(this,"videoState","idle");s(this,"videoCommittedReadyState",0);s(this,"videoFramesPresented",0);s(this,"videoErrorCode",0);s(this,"videoLoadStartedAt",0);s(this,"videoLoadMs",0);s(this,"videoEvents",[]);s(this,"contextLost",!1);s(this,"contextLostCount",0);s(this,"lossTimestamps",[]);s(this,"compileOk",!0);s(this,"linkOk",!0);s(this,"lastGlError",0);s(this,"softwareGl",!1);s(this,"rendererString","unavailable");s(this,"backdropLuma",null);s(this,"lastVideoLumaAt",0);s(this,"uboData",new Float32Array(80));s(this,"ubo",null);s(this,"emptyVao",null);s(this,"progBackdrop",null);s(this,"progRainMask",null);s(this,"progRainGlass",null);s(this,"progPointCloud",null);s(this,"progPointCloudVariants",{dust:null,full:null});s(this,"progPointComposite",null);s(this,"progHearthEmber",null);s(this,"progHearthComposite",null);s(this,"progMoonlitCaustics",null);s(this,"progScene",new Map);s(this,"imageTex",null);s(this,"backdropFbo",null);s(this,"backdropTex",null);s(this,"rainMaskFbos",[null,null]);s(this,"rainMaskTexs",[null,null]);s(this,"rainMaskPing",0);s(this,"maskWidth",0);s(this,"maskHeight",0);s(this,"pointSeedTex",null);s(this,"pointCount",fe);s(this,"hearthSeedTex",null);s(this,"hearthEmberCount",ge);s(this,"particleFbo",null);s(this,"particleTex",null);s(this,"particleWidth",0);s(this,"particleHeight",0);s(this,"pointFbo",null);s(this,"pointTex",null);s(this,"dustOnly",!1);s(this,"firstPaintPending",!0);s(this,"parked",!1);s(this,"pointPreset",0);s(this,"pointPrevPreset",0);s(this,"pointMorph",0);s(this,"pointMorphStartAt",0);s(this,"warmed",!1);s(this,"handleContextLost",e=>{e.preventDefault(),this.contextLost=!0,this.contextLostCount+=1,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.resetGpuHandles();let t=Date.now();this.lossTimestamps.push(t),this.lossTimestamps=this.lossTimestamps.filter(i=>t-i<=6e4),this.lossTimestamps.length>=3&&this.switchToPermanentFallback2d()});s(this,"handleContextRestored",()=>{this.destroyed||this.fallback||(this.contextLost=!1,this.fbosInitialized=!1,this.acquireTimerExt(),this.initGpuResources(),this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.videoEl&&this.videoReady?this.uploadVideoToTexture(this.videoEl):this.currentBitmap&&this.uploadBitmapToTexture(this.currentBitmap),this.sampleGlError(),this.syncLoopState())});s(this,"gpuFence",null);s(this,"fenceIssuedAt",0);s(this,"gpuFrameMsEwma",16);s(this,"timerExt",null);s(this,"gpuQuery",null);s(this,"gpuQueryIssuedAt",0);s(this,"gpuQueryMsEwma",null);s(this,"rafIntervalMs",16.7);s(this,"lastPollAt",0);s(this,"lastAmbientFrameAt",0);s(this,"onRaf",e=>{if(this.rafId=null,this.destroyed||this.contextLost||this.fallback)return;let t=this.softwareGl&&this.videoLoading;if(this.parked||this.isPageHidden()||t)return;if(this.lastPollAt>0){let r=e-this.lastPollAt;r>0&&r<250&&(this.rafIntervalMs=this.rafIntervalMs*(1-re)+r*re)}if(this.lastPollAt=e,this.firstPaintPending){this.firstPaintPending=!1,this.rafId=requestAnimationFrame(this.onRaf);return}if(this.gpuBusy()){this.rafId=requestAnimationFrame(this.onRaf);return}if(this.isAmbientIdle()&&e-this.lastAmbientFrameAt<Re){this.rafId=requestAnimationFrame(this.onRaf);return}if(this.lastAmbientFrameAt=e,!this.active||this.frozen||this.isReducedMotion()){this.lastStepTimeDelta=0,this.timedFrame(0),this.markGpuFrame(),this.pollGpuTimer();return}this.rafCount+=1;let i=Math.min(.05,Math.max(.001,(e-this.lastRafAt)/1e3));this.lastRafAt=e;let a=this.getTimeScale(),o=i*a;this.animTime+=o,this.lastStepTimeDelta=o,this.scatterAmount>.001&&(this.scatterAmount*=Math.exp(-i*3.8),this.scatterAmount<.002&&(this.scatterAmount=0)),this.applyTelemetryWatchdog(e,i),this.timedFrame(i),this.markGpuFrame(),this.pollGpuTimer(),this.stepPerformanceGovernor(),!this.destroyed&&this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!(this.softwareGl&&this.videoLoading)&&(this.rafId=requestAnimationFrame(this.onRaf))});this.canvas=e,this.gl=t,this.options=i;let a=Math.max(.05,Math.min(1.5,i.particleDensityScale??1));this.pointCount=Math.max(1,Math.round(fe*a)),this.hearthEmberCount=Math.max(1,Math.round(ge*a)),i.renderScaleLock!==void 0&&(this.renderScale=Math.max(.25,Math.min(1,i.renderScaleLock))),this.ripples[0]=.42,this.ripples[1]=.56,this.ripples[2]=0,this.ripples[3]=.45,this.rippleCursor=1,this.osReducedMotionQuery=typeof window<"u"&&typeof window.matchMedia=="function"?window.matchMedia("(prefers-reduced-motion: reduce)"):null,this.onReducedMotionChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},this.osReducedMotionQuery?.addEventListener("change",this.onReducedMotionChange),this.onVisibilityChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},typeof document<"u"&&document.addEventListener("visibilitychange",this.onVisibilityChange),this.canvas.addEventListener("webglcontextlost",this.handleContextLost,!1),this.canvas.addEventListener("webglcontextrestored",this.handleContextRestored,!1),this.detectSoftwareGl(),this.acquireTimerExt(),this.initGpuResources();let o=Math.round(e.clientWidth||0),r=Math.round(e.clientHeight||0);o>0&&r>0&&this.applyImmediateResize(o,r,Math.max(1,Math.min(2,window.devicePixelRatio||1))),this.warmUp(!0)}detectSoftwareGl(){try{let e=this.gl.getExtension("WEBGL_debug_renderer_info"),t=String(e?this.gl.getParameter(e.UNMASKED_RENDERER_WEBGL):this.gl.getParameter(this.gl.RENDERER));this.rendererString=t,this.softwareGl=It(t)}catch{this.rendererString="unavailable",this.softwareGl=!1}}acquireTimerExt(){this.timerExt=this.gl.getExtension("EXT_disjoint_timer_query_webgl2")??null,this.gpuQuery=null,this.gpuQueryMsEwma=null}get kind(){return this.fallback?"canvas2d":"webgl2"}publishLuma(e){let t=e?Ee(e):null;this.backdropLuma=t,we(this.canvas,t)}proceduralBackdrop(){let e=this.state?.visual.backdrop_mode;return e==="fluid"||e==="pure"?e:null}isReducedMotion(){return!!(this.state?.reduced_motion||this.osReducedMotionQuery?.matches)}isAmbientIdle(){return this.state?!!!(this.state.playing&&!this.state.paused)&&this.state.lamp_mode!=="breathe_478":!0}isPageHidden(){return typeof document<"u"&&!!document.hidden}recordVideoEvent(e){this.videoEvents.push(e),this.videoEvents.length>24&&this.videoEvents.splice(0,this.videoEvents.length-24)}getResolvedScene(){return le(this.state?.visual.scene??"auto",this.state?.station_id??"lofi-rain")}warmUp(e=!1){if(!(this.warmed||this.destroyed||this.contextLost||this.fallback)&&!(!e&&!this.isPageHidden())){this.warmed=!0;try{this.ensurePrograms(this.getResolvedScene()),this.sampleGlError()}catch{this.warmed=!1}}}sampleGlError(){if(this.contextLost||this.fallback)return;let e=this.gl.getError();this.lastGlError=e===this.gl.NO_ERROR?0:e}getTimeScale(){if(this.isReducedMotion()||this.frozen||!this.active||this.isPageHidden()||!this.state)return 0;let e=this.state.visual.mood_preset??"balanced",t=e==="calm"?.55:e==="expressive"?1.35:1;return this.isAmbientIdle()?t*Te:t}pushRipple(e,t,i){let a=this.rippleCursor*4;this.ripples[a]=Math.max(.04,Math.min(.96,e)),this.ripples[a+1]=Math.max(.04,Math.min(.96,t)),this.ripples[a+2]=this.animTime,this.ripples[a+3]=Math.max(.15,Math.min(1,i)),this.rippleCursor=(this.rippleCursor+1)%8,this.lastRippleTime=this.animTime}setState(e,t){if(this.fallback){this.fallback.setState(e,t);return}let i=this.state?.station_id;this.state=e,this.stateRev=t,i&&i!==e.station_id&&!this.isReducedMotion()&&this.triggerScatter();let a=Number(e.dim_factor);Number.isFinite(a)&&a>0&&(this.targetAudio.dim=Math.max(.08,Math.min(1,a)),this.smoothAudio.dim=this.targetAudio.dim),e.visual.backdrop_mode==="fluid"||e.visual.backdrop_mode==="pure"?this.backdropKind=e.visual.backdrop_mode:this.hasBackdropTex?this.backdropKind=this.backdropIsVideo?"custom_video":this.backdropIsCustom?"custom_image":"station_image":this.videoLoading||(this.backdropKind="none"),this.syncLoopState(),this.syncVideoPlayback()}setTelemetry(e){if(this.fallback){this.fallback.setTelemetry(e);return}if(e.length<35)return;this.lastTelemetryAt=performance.now();let t=l=>Number.isFinite(l)?Math.max(0,Math.min(1,l)):0;this.targetAudio.rms=t(Number(e[B.rms])),this.targetAudio.bass=t(Number(e[B.bass])),this.targetAudio.mid=t(Number(e[B.mid])),this.targetAudio.treble=t(Number(e[B.treble])),this.targetAudio.onset=t(Number(e[B.onset])),this.targetAudio.voice=t(Number(e[B.voice])),this.targetAudio.piano=t(Number(e[B.piano_pulse])),this.targetAudio.crackle=t(Number(e[B.crackle_pulse])),this.targetAudio.breath=t(Number(e[B.breath_factor]));let i=Number(e[B.dim_factor]);Number.isFinite(i)&&i>0&&(this.targetAudio.dim=Math.max(.08,Math.min(1,i))),this.targetAudio.playingBit=Number(e[B.playing_bit])>.5?1:0;for(let l=0;l<24;l++)this.targetBands[l]=t(Number(e[B.bands_start+l]));let a=this.targetAudio.piano,o=this.targetAudio.onset,r=a>.24&&this.prevPiano<=.24||a-this.prevPiano>.16,n=o>.36&&this.prevOnset<=.36||o-this.prevOnset>.22;if((r||n)&&this.animTime-this.lastRippleTime>.18){let l=this.rippleCursor*1664525+Math.floor(this.animTime*120)>>>0,f=.18+(l&255)/255*.64,m=.2+(l>>>8&255)/255*.6;this.pushRipple(f,m,Math.max(a,o*.85))}this.prevPiano=a,this.prevOnset=o}setActive(e){if(this.fallback){this.fallback.setActive(e);return}this.active=e,this.parked=!e,e?this.syncLoopState():(this.warmUp(),this.lastStepTimeDelta=0,this.rafId!==null&&cancelAnimationFrame(this.rafId),this.rafId=null),this.syncVideoPlayback()}setFrozen(e){if(this.fallback){this.fallback.setFrozen(e);return}this.frozen=e,e&&(this.lastStepTimeDelta=0),this.syncLoopState(),this.syncVideoPlayback()}getRenderScale(){return this.renderScale}setParticleDensity(e){let t=Math.max(.05,Math.min(1.5,e));this.pointCount=Math.max(1,Math.round(fe*t)),this.hearthEmberCount=Math.max(1,Math.round(ge*t)),(this.isReducedMotion()||this.frozen)&&this.syncLoopState()}setTextRect(e){if(this.fallback){this.fallback.setTextRect(e);return}this.textRect={x:Number.isFinite(e.x)?e.x:0,y:Number.isFinite(e.y)?e.y:0,w:Number.isFinite(e.w)?e.w:0,h:Number.isFinite(e.h)?e.h:0},(this.isReducedMotion()||this.frozen)&&this.syncLoopState()}setPointer(e,t,i,a){if(this.fallback){this.fallback.setPointer(e,t,i,a);return}let o=Math.max(0,Math.min(1,e)),r=Math.max(0,Math.min(1,t)),n=i&&!this.pointer.down;i?this.pointer.down?this.prevPointer={px:this.pointer.px,py:this.pointer.py,hasPrev:!0}:this.prevPointer={px:o,py:r,hasPrev:!0}:this.prevPointer.hasPrev=!1,this.pointer={px:o,py:r,down:i,speed:Math.max(0,a)},(n||i&&a>.7&&this.animTime-this.lastRippleTime>.14)&&this.pushRipple(o,r,n?.9:.58)}triggerScatter(){if(this.fallback){this.fallback.triggerScatter();return}this.isReducedMotion()||(this.scatterAmount=1)}async setBackdropImage(e,t){let i=++this.backdropToken;if(this.backdropUrl=e,this.backdropIsCustom=t,this.backdropIsVideo=!1,this.fallback){await this.fallback.setBackdropImage(e,t);return}if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,!e){this.currentBitmap?.close(),this.currentBitmap=null,this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.uploadFallbackImagePixel(),this.publishLuma(null),this.syncLoopState();return}let a=new AbortController;this.fetchAbort=a;try{let o=await fetch(e,{mode:"cors",signal:a.signal});if(i!==this.backdropToken||a.signal.aborted||this.destroyed)return;if(!o.ok)throw new Error(`HTTP ${o.status}`);let r=await o.blob();if(i!==this.backdropToken||a.signal.aborted||this.destroyed)return;let n=await Nt(r);if(i!==this.backdropToken||a.signal.aborted||this.destroyed){n.close();return}this.currentBitmap?.close(),this.currentBitmap=n,this.backdropAspect=n.width/Math.max(1,n.height),this.hasBackdropTex=!0,this.backdropKind=this.proceduralBackdrop()??(t?"custom_image":"station_image"),!this.contextLost&&!this.fallback&&this.uploadBitmapToTexture(n),this.publishLuma(n),this.syncLoopState()}catch(o){if(i!==this.backdropToken||a.signal.aborted||this.destroyed||o?.name==="AbortError")return;this.currentBitmap?.close(),this.currentBitmap=null,this.hasBackdropTex=!1,this.backdropKind="none",this.uploadFallbackImagePixel(),this.publishLuma(null),this.options.onBackdropError?.(o instanceof Error?o.message:String(o)),this.syncLoopState()}}async setBackdropVideo(e){let t=++this.backdropToken;if(this.backdropUrl=e,this.backdropIsCustom=!!e,this.backdropIsVideo=!!e,this.fallback){await this.fallback.setBackdropVideo(e);return}if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,!e){this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.videoState="idle",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.uploadFallbackImagePixel(),this.publishLuma(null),this.syncLoopState();return}let i=++this.videoToken,a=()=>i===this.videoToken&&t===this.backdropToken&&!this.destroyed,o=new AbortController;this.videoAbort=o;let r=document.createElement("video");r.crossOrigin="anonymous",r.muted=!0,r.loop=!0,r.playsInline=!0,r.preload="auto",this.videoEl=r,this.videoReady=!1,this.videoLoading=!0,this.videoState="loading",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.videoLoadStartedAt=performance.now(),this.videoLoadMs=0,this.videoHasNewFrame=!1,this.videoLastTime=-1,this.videoHasRvfc=typeof r.requestVideoFrameCallback=="function",this.recordVideoEvent(`start:${i}`),this.softwareGl&&this.syncLoopState();let n=(f,m=0)=>{a()&&(this.recordVideoEvent(`error:${m}:${f.slice(0,48)}`),this.releaseVideoElement(),this.backdropIsVideo=!1,this.backdropIsCustom=!1,this.hasBackdropTex=!1,this.backdropKind="none",this.videoState="error",this.videoErrorCode=m,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.uploadFallbackImagePixel(),this.publishLuma(null),this.options.onBackdropError?.(f),this.syncLoopState())};this.videoProbeTimer=window.setTimeout(()=>{!this.videoReady&&a()&&n("Video backdrop readiness probe timed out after 10s",r.error?.code??0)},1e4);let l=f=>{if(!a()||this.videoReady)return;if(r.readyState<2){this.recordVideoEvent(`${f}:rs${r.readyState}`);return}let m=r.videoWidth||0,u=r.videoHeight||0;if(m<=0||u<=0||Math.max(m,u)>1920||Math.min(m,u)>1080){n(`Video backdrop resolution exceeds 1080p guard (${m}x${u})`,0);return}this.uploadVideoToTexture(r)&&(this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoReady=!0,this.videoLoading=!1,this.videoState="ready",this.videoCommittedReadyState=r.readyState,this.videoErrorCode=0,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.videoFramesPresented+=1,this.backdropAspect=m/Math.max(1,u),this.hasBackdropTex=!0,this.backdropKind=this.proceduralBackdrop()??"custom_video",this.videoLastTime=r.currentTime,this.videoHasNewFrame=!1,this.publishLuma(r),this.lastVideoLumaAt=performance.now(),this.recordVideoEvent(`ready:${f}:${m}x${u}:${this.videoLoadMs}ms`),this.syncLoopState(),this.syncVideoPlayback())};r.addEventListener("error",()=>{let f=r.error?.code??0;n(`Video backdrop failed to load or decode (code=${f})`,f)},{signal:o.signal}),r.addEventListener("loadedmetadata",()=>{a()&&(this.recordVideoEvent(`meta:${r.videoWidth}x${r.videoHeight}`),r.readyState>=2&&l("loadedmetadata"))},{signal:o.signal}),r.addEventListener("loadeddata",()=>l("loadeddata"),{signal:o.signal}),r.addEventListener("canplay",()=>l("canplay"),{signal:o.signal}),r.addEventListener("canplaythrough",()=>l("canplaythrough"),{signal:o.signal}),r.addEventListener("playing",()=>l("playing"),{signal:o.signal}),r.src=e,r.load(),r.play().catch(()=>{}),r.readyState>=2&&l("sync")}startVideoRvfc(){let e=this.videoEl;if(!e||!this.videoReady||!this.videoHasRvfc||this.videoRvfcId!==null||typeof e.requestVideoFrameCallback!="function")return;let t=this.videoToken,i=()=>{this.videoRvfcId=null,!(t!==this.videoToken||this.destroyed||!this.videoEl)&&(this.videoHasNewFrame=!0,this.videoFramesPresented+=1,!this.contextLost&&!this.fallback&&this.rafId===null&&this.videoReady&&this.uploadVideoToTexture(this.videoEl)&&this.timedFrame(0),this.shouldPlayVideo()&&(this.videoRvfcId=this.videoEl.requestVideoFrameCallback(i)))};this.videoRvfcId=e.requestVideoFrameCallback(i)}stopVideoRvfc(){let e=this.videoEl;e&&this.videoRvfcId!==null&&typeof e.cancelVideoFrameCallback=="function"&&e.cancelVideoFrameCallback(this.videoRvfcId),this.videoRvfcId=null}shouldPlayVideo(){return this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isAmbientIdle()}syncVideoPlayback(){let e=this.videoEl;!e||!this.videoReady||(this.shouldPlayVideo()?(e.play().catch(()=>{}),this.startVideoRvfc()):(e.pause(),this.stopVideoRvfc()))}releaseVideoElement(){this.videoToken+=1,this.videoLoading=!1,this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.stopVideoRvfc(),this.videoAbort?.abort(),this.videoAbort=null;let e=this.videoEl;this.videoEl=null,this.videoReady=!1,this.videoHasNewFrame=!1,this.videoLastTime=-1,e&&(e.pause(),e.removeAttribute("src"),e.load())}releaseMedia(){this.backdropToken+=1,this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,this.backdropIsVideo=!1,this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.fallback?this.fallback.releaseMedia():this.contextLost||(this.uploadFallbackImagePixel(),this.publishLuma(null))}resize(e,t,i){if(this.fallback){this.fallback.resize(e,t,i);return}if(e<=0||t<=0)return;let a=Math.max(1,Math.round(e)),o=Math.max(1,Math.round(t)),r=Math.max(1,Math.min(2,i||1));if(!this.fbosInitialized||!this.hasExplicitResize){this.hasExplicitResize=!0,this.applyImmediateResize(a,o,r),this.syncLoopState();return}a===this.logicalWidth&&o===this.logicalHeight&&r===this.dpr||(this.logicalWidth=a,this.logicalHeight=o,this.dpr=r,this.resizeDebounceId!==null&&window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=window.setTimeout(()=>{this.resizeDebounceId=null,!this.destroyed&&!this.contextLost&&!this.fallback&&(this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.syncLoopState())},100))}getDebugSnapshot(){if(this.fallback)return this.fallback.getDebugSnapshot();this.applyTelemetryWatchdog(performance.now(),0),this.sampleGlError();let e=this.isReducedMotion()||this.frozen||!this.active||this.isPageHidden();return{renderer:"webgl2",scene:this.getResolvedScene(),compileOk:this.compileOk,linkOk:this.linkOk,glError:this.lastGlError,timeDelta:e?0:this.lastStepTimeDelta,displayRms:this.smoothAudio.rms,renderScale:this.renderScale,contextLostCount:this.contextLostCount,active:this.active,reducedMotion:this.isReducedMotion(),frozen:this.frozen,backdropKind:this.backdropKind,stateRev:this.stateRev,softwareGl:this.softwareGl,rendererString:this.rendererString,gpuFrameMs:this.gpuFrameMsEwma,gpuTimerQuery:this.timerExt!==null,gpuQueryMs:this.gpuQueryMsEwma,lastDowngradeAt:this.lastDowngradeAt,backdropLuma:this.backdropLuma,rafCount:this.rafCount,videoState:this.videoState,videoReadyState:this.videoEl?.readyState??0,videoCommittedReadyState:this.videoCommittedReadyState,videoWidth:this.videoEl?.videoWidth??0,videoHeight:this.videoEl?.videoHeight??0,videoFramesPresented:this.videoFramesPresented,videoErrorCode:this.videoErrorCode,videoLoadMs:this.videoLoadMs,videoEvents:this.videoEvents.slice()}}destroy(){this.destroyed=!0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.resizeDebounceId!==null&&(window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=null),this.osReducedMotionQuery?.removeEventListener("change",this.onReducedMotionChange),typeof document<"u"&&document.removeEventListener("visibilitychange",this.onVisibilityChange),this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.releaseMedia(),this.fallback?(this.fallback.destroy(),this.fallback=null):this.disposeGpuResources()}resetGpuHandles(){this.fbosInitialized=!1,this.progScene.clear(),this.gpuFence=null,this.gpuQuery=null,this.gpuQueryMsEwma=null,this.timerExt=null,this.maskWidth=0,this.maskHeight=0,this.particleWidth=0,this.particleHeight=0,this.ubo=null,this.emptyVao=null,this.progBackdrop=null,this.progRainMask=null,this.progRainGlass=null,this.progPointCloud=null,this.progPointCloudVariants={dust:null,full:null},this.progPointComposite=null,this.progHearthEmber=null,this.progHearthComposite=null,this.progMoonlitCaustics=null,this.imageTex=null,this.backdropTex=null,this.backdropFbo=null,this.rainMaskTexs=[null,null],this.rainMaskFbos=[null,null],this.pointSeedTex=null,this.hearthSeedTex=null,this.particleTex=null,this.particleFbo=null,this.pointTex=null,this.pointFbo=null}switchToPermanentFallback2d(){if(this.fallback)return;this.resizeDebounceId!==null&&(window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=null),this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,this.resetGpuHandles();let e=this.canvas.cloneNode(!1);this.canvas.replaceWith(e),this.canvas=e,this.publishLuma(null);let t=new ae(e,this.options,this.contextLostCount);this.fallback=t,this.state&&t.setState(this.state,this.stateRev),t.setTextRect(this.textRect),t.setActive(this.active),t.setFrozen(this.frozen),t.resize(this.logicalWidth,this.logicalHeight,this.dpr),this.backdropUrl&&(this.backdropIsVideo?t.setBackdropVideo(this.backdropUrl):t.setBackdropImage(this.backdropUrl,this.backdropIsCustom)),this.options.onRendererKindChange?.("canvas2d")}compileShader(e,t,i){let a=this.gl,o=a.createShader(e);if(!o)return this.compileOk=!1,null;if(a.shaderSource(o,t),a.compileShader(o),!a.getShaderParameter(o,a.COMPILE_STATUS)){let r=a.getShaderInfoLog(o)||"unknown shader error";return console.error(`[RadioWebGL2] Shader compile failed (${i}): ${r}`),this.compileOk=!1,a.deleteShader(o),null}return o}buildProgram(e,t,i,a){let o=this.gl,r=this.compileShader(o.VERTEX_SHADER,e,`${a}.vert`),n=this.compileShader(o.FRAGMENT_SHADER,t,`${a}.frag`);if(!r||!n)return r&&o.deleteShader(r),n&&o.deleteShader(n),this.linkOk=!1,null;let l=o.createProgram();if(!l)return o.deleteShader(r),o.deleteShader(n),this.linkOk=!1,null;if(o.attachShader(l,r),o.attachShader(l,n),o.linkProgram(l),o.deleteShader(r),o.deleteShader(n),!o.getProgramParameter(l,o.LINK_STATUS)){let u=o.getProgramInfoLog(l)||"unknown link error";return console.error(`[RadioWebGL2] Program link failed (${a}): ${u}`),this.linkOk=!1,o.deleteProgram(l),null}this.sampleGlError();let f=o.getUniformBlockIndex(l,"RadioUniforms");f!==o.INVALID_INDEX&&o.uniformBlockBinding(l,f,0);let m={};for(let u of i)m[u]=o.getUniformLocation(l,u);return{program:l,uniforms:m}}ensurePrograms(e){this.progBackdrop??(this.progBackdrop=this.buildProgram(te,ze,["uImageTex"],"backdrop"));let t=Le(e);if(t){if(!this.progScene.has(e)){let i=this.buildProgram(te,t.frag,[...t.uniforms],`scene:${e}`);i&&this.progScene.set(e,i)}t.usesMask&&(this.progRainMask??(this.progRainMask=this.buildProgram(te,Me,["uPrevMaskTex","uPrevPointer"],"rainMask")));return}if(e==="rain_glass")this.progRainMask??(this.progRainMask=this.buildProgram(te,Me,["uPrevMaskTex","uPrevPointer"],"rainMask")),this.progRainGlass??(this.progRainGlass=this.buildProgram(te,Ke,["uBackdropTex","uMaskTex"],"rainGlass"));else if(e==="hearth_ember")this.progHearthEmber??(this.progHearthEmber=this.buildProgram(We,$e,["uParticleSeedTex","uSeedTexWidth"],"hearthEmber")),this.progHearthComposite??(this.progHearthComposite=this.buildProgram(te,Xe,["uBackdropTex","uParticleTex"],"hearthComposite"));else if(e==="moonlit_caustics")this.progMoonlitCaustics??(this.progMoonlitCaustics=this.buildProgram(te,qe,["uBackdropTex","uRipples[0]","uRipples","uBreathe478"],"moonlitCaustics"));else{if(e!=="pure_glass"){let i=e==="dust_particles"&&this.pointPreset===0&&this.pointMorph===0,a=i?"dust":"full";this.progPointCloudVariants[a]||(this.progPointCloudVariants[a]=this.buildProgram(i?Ue:_e,Ne,["uParticleSeedTex","uBackdropTex","uSeedTexWidth","uStride","uPreset","uPrevPreset","uMorph"],i?"pointCloudDust":"pointCloudFull")),this.dustOnly=i,this.progPointCloud=this.progPointCloudVariants[a]}this.progPointComposite??(this.progPointComposite=this.buildProgram(te,Oe,["uBackdropTex","uPointTex","uPointParams"],"pointComposite"))}}renderWipeMaskPass(){let e=this.gl,t=this.rainMaskPing,i=1-t,a=this.rainMaskTexs[t],o=this.rainMaskFbos[i];!this.progRainMask||!a||!o||(e.bindFramebuffer(e.FRAMEBUFFER,o),e.viewport(0,0,this.maskWidth,this.maskHeight),e.useProgram(this.progRainMask.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,a),e.uniform1i(this.progRainMask.uniforms.uPrevMaskTex,0),e.uniform4f(this.progRainMask.uniforms.uPrevPointer,this.prevPointer.px,this.prevPointer.py,this.prevPointer.hasPrev?1:0,0),e.drawArrays(e.TRIANGLES,0,3),this.rainMaskPing=i,e.bindFramebuffer(e.FRAMEBUFFER,null),e.bindTexture(e.TEXTURE_2D,null))}initGpuResources(){let e=this.gl;for(this.compileOk=!0,this.linkOk=!0;e.getError()!==e.NO_ERROR;);this.emptyVao=e.createVertexArray(),e.bindVertexArray(this.emptyVao),this.ubo=e.createBuffer(),e.bindBuffer(e.UNIFORM_BUFFER,this.ubo),e.bufferData(e.UNIFORM_BUFFER,320,e.DYNAMIC_DRAW),e.bindBufferBase(e.UNIFORM_BUFFER,0,this.ubo),e.bindBuffer(e.UNIFORM_BUFFER,null),this.imageTex=e.createTexture(),this.uploadFallbackImagePixel(),this.pointSeedTex=e.createTexture(),e.bindTexture(e.TEXTURE_2D,this.pointSeedTex),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.NEAREST),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MAG_FILTER,e.NEAREST),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_S,e.CLAMP_TO_EDGE),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_T,e.CLAMP_TO_EDGE),e.texImage2D(e.TEXTURE_2D,0,e.RGBA32F,oe,de,0,e.RGBA,e.FLOAT,Ge(oe,de)),this.hearthSeedTex=e.createTexture(),e.bindTexture(e.TEXTURE_2D,this.hearthSeedTex),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.NEAREST),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MAG_FILTER,e.NEAREST),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_S,e.CLAMP_TO_EDGE),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_T,e.CLAMP_TO_EDGE),e.texImage2D(e.TEXTURE_2D,0,e.RGBA32F,se,ce,0,e.RGBA,e.FLOAT,Ve(se,ce)),e.bindTexture(e.TEXTURE_2D,null)}uploadFallbackImagePixel(){if(!this.imageTex||this.contextLost)return;let e=this.gl;e.bindTexture(e.TEXTURE_2D,this.imageTex),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MAG_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_S,e.CLAMP_TO_EDGE),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_T,e.CLAMP_TO_EDGE),e.texImage2D(e.TEXTURE_2D,0,e.RGBA8,1,1,0,e.RGBA,e.UNSIGNED_BYTE,new Uint8Array([22,17,14,255])),e.bindTexture(e.TEXTURE_2D,null)}uploadBitmapToTexture(e){if(!this.imageTex||this.contextLost)return;let t=this.gl;t.bindTexture(t.TEXTURE_2D,this.imageTex),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MAG_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE),t.texImage2D(t.TEXTURE_2D,0,t.RGBA8,t.RGBA,t.UNSIGNED_BYTE,e),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.bindTexture(t.TEXTURE_2D,null)}uploadVideoToTexture(e){if(!this.imageTex||this.contextLost||e.readyState<2||e.videoWidth<=0||e.videoHeight<=0)return!1;let t=this.gl;try{return t.bindTexture(t.TEXTURE_2D,this.imageTex),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!0),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MAG_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE),t.texImage2D(t.TEXTURE_2D,0,t.RGBA8,t.RGBA,t.UNSIGNED_BYTE,e),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.bindTexture(t.TEXTURE_2D,null),!0}catch(i){return t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.bindTexture(t.TEXTURE_2D,null),this.releaseVideoElement(),this.backdropIsVideo=!1,this.backdropIsCustom=!1,this.hasBackdropTex=!1,this.backdropKind="none",this.uploadFallbackImagePixel(),this.options.onBackdropError?.(i instanceof Error?i.message:String(i)),!1}}createColorFbo(e,t,i,a,o){let r=this.gl,n=r.createTexture();r.bindTexture(r.TEXTURE_2D,n),r.texParameteri(r.TEXTURE_2D,r.TEXTURE_MIN_FILTER,o),r.texParameteri(r.TEXTURE_2D,r.TEXTURE_MAG_FILTER,r.LINEAR),r.texParameteri(r.TEXTURE_2D,r.TEXTURE_WRAP_S,r.CLAMP_TO_EDGE),r.texParameteri(r.TEXTURE_2D,r.TEXTURE_WRAP_T,r.CLAMP_TO_EDGE),r.texImage2D(r.TEXTURE_2D,0,i,e,t,0,a,r.UNSIGNED_BYTE,null),o===r.LINEAR_MIPMAP_LINEAR&&r.generateMipmap(r.TEXTURE_2D);let l=r.createFramebuffer();return r.bindFramebuffer(r.FRAMEBUFFER,l),r.framebufferTexture2D(r.FRAMEBUFFER,r.COLOR_ATTACHMENT0,r.TEXTURE_2D,n,0),r.clearColor(0,0,0,0),r.clear(r.COLOR_BUFFER_BIT),r.bindFramebuffer(r.FRAMEBUFFER,null),r.bindTexture(r.TEXTURE_2D,null),{fbo:l,tex:n}}applyImmediateResize(e,t,i){this.logicalWidth=Math.max(1,e),this.logicalHeight=Math.max(1,t),this.dpr=Math.max(1,Math.min(2,i));let a=Math.max(1,Math.round(this.logicalWidth*this.dpr*this.renderScale)),o=Math.max(1,Math.round(this.logicalHeight*this.dpr*this.renderScale));this.backingWidth=a,this.backingHeight=o,this.canvas.width=a,this.canvas.height=o,this.rebuildFramebuffers(a,o),this.fbosInitialized=!0}rebuildFramebuffers(e,t){if(this.contextLost)return;let i=this.gl;this.backdropFbo&&i.deleteFramebuffer(this.backdropFbo),this.backdropTex&&i.deleteTexture(this.backdropTex);let a=this.createColorFbo(e,t,i.RGBA8,i.RGBA,i.LINEAR_MIPMAP_LINEAR);this.backdropFbo=a.fbo,this.backdropTex=a.tex;let o=Math.max(1,Math.floor(e*.5)),r=Math.max(1,Math.floor(t*.5));this.particleFbo&&i.deleteFramebuffer(this.particleFbo),this.particleTex&&i.deleteTexture(this.particleTex);let n=this.createColorFbo(o,r,i.RGBA8,i.RGBA,i.LINEAR);this.particleFbo=n.fbo,this.particleTex=n.tex,this.particleWidth=o,this.particleHeight=r,this.pointFbo&&i.deleteFramebuffer(this.pointFbo),this.pointTex&&i.deleteTexture(this.pointTex);let l=this.createColorFbo(e,t,i.RGBA8,i.RGBA,i.LINEAR);this.pointFbo=l.fbo,this.pointTex=l.tex;let f=this.rainMaskFbos[this.rainMaskPing],m=this.maskWidth,u=this.maskHeight,v=1-this.rainMaskPing;this.rainMaskFbos[v]&&i.deleteFramebuffer(this.rainMaskFbos[v]),this.rainMaskTexs[v]&&i.deleteTexture(this.rainMaskTexs[v]);let c=this.createColorFbo(o,r,i.RG8,i.RG,i.LINEAR),p=this.createColorFbo(o,r,i.RG8,i.RG,i.LINEAR);f&&m>0&&u>0&&c.fbo&&(i.bindFramebuffer(i.READ_FRAMEBUFFER,f),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,c.fbo),i.blitFramebuffer(0,0,m,u,0,0,o,r,i.COLOR_BUFFER_BIT,i.LINEAR),i.bindFramebuffer(i.READ_FRAMEBUFFER,null),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,null)),this.rainMaskFbos[this.rainMaskPing]&&i.deleteFramebuffer(this.rainMaskFbos[this.rainMaskPing]),this.rainMaskTexs[this.rainMaskPing]&&i.deleteTexture(this.rainMaskTexs[this.rainMaskPing]),this.rainMaskFbos=[c.fbo,p.fbo],this.rainMaskTexs=[c.tex,p.tex],this.rainMaskPing=0,this.maskWidth=o,this.maskHeight=r}disposeGpuResources(){let e=this.gl;this.gpuFence&&(e.deleteSync(this.gpuFence),this.gpuFence=null),this.ubo&&e.deleteBuffer(this.ubo),this.emptyVao&&e.deleteVertexArray(this.emptyVao);for(let t of[this.progBackdrop,this.progRainMask,this.progRainGlass,this.progPointCloud,this.progPointCloudVariants.dust,this.progPointCloudVariants.full,this.progPointComposite,this.progHearthEmber,this.progHearthComposite,this.progMoonlitCaustics,...this.progScene.values()])t?.program&&e.deleteProgram(t.program);for(let t of[this.imageTex,this.backdropTex,this.rainMaskTexs[0],this.rainMaskTexs[1],this.pointSeedTex,this.hearthSeedTex,this.particleTex,this.pointTex])t&&e.deleteTexture(t);for(let t of[this.backdropFbo,this.rainMaskFbos[0],this.rainMaskFbos[1],this.particleFbo,this.pointFbo])t&&e.deleteFramebuffer(t);this.ubo=null,this.progScene.clear(),this.emptyVao=null,this.gpuQuery=null,this.gpuQueryMsEwma=null,this.timerExt=null,this.progBackdrop=null,this.progRainMask=null,this.progRainGlass=null,this.progPointCloud=null,this.progPointCloudVariants={dust:null,full:null},this.progPointComposite=null,this.progHearthEmber=null,this.progHearthComposite=null,this.progMoonlitCaustics=null,this.imageTex=null,this.backdropTex=null,this.backdropFbo=null,this.rainMaskTexs=[null,null],this.rainMaskFbos=[null,null],this.pointSeedTex=null,this.hearthSeedTex=null,this.particleTex=null,this.particleFbo=null,this.pointTex=null,this.pointFbo=null}gpuBusy(){if(!this.gpuFence)return!1;let e=this.gl;if(e.clientWaitSync(this.gpuFence,0,0)===e.TIMEOUT_EXPIRED)return!0;e.deleteSync(this.gpuFence),this.gpuFence=null;let i=performance.now()-this.fenceIssuedAt;return i>0&&i<500&&this.active&&!this.frozen&&!this.isReducedMotion()&&!this.isPageHidden()&&(this.gpuFrameMsEwma=this.gpuFrameMsEwma*(1-re)+i*re),!1}markGpuFrame(){if(this.contextLost||this.fallback)return;let e=this.gl;this.gpuFence&&e.deleteSync(this.gpuFence),this.gpuFence=e.fenceSync(e.SYNC_GPU_COMMANDS_COMPLETE,0),this.fenceIssuedAt=performance.now(),e.flush()}beginGpuTimer(){if(!this.timerExt||this.gpuQuery||this.contextLost||this.fallback)return!1;let e=this.gl,t=e.createQuery();return t?(e.beginQuery(this.timerExt.TIME_ELAPSED_EXT,t),this.gpuQuery=t,this.gpuQueryIssuedAt=performance.now(),!0):!1}endGpuTimer(){!this.gpuQuery||!this.timerExt||this.gl.endQuery(this.timerExt.TIME_ELAPSED_EXT)}pollGpuTimer(){let e=this.gpuQuery;if(!e||!this.timerExt)return;let t=this.gl;if(!t.getQueryParameter(e,t.QUERY_RESULT_AVAILABLE)){performance.now()-this.gpuQueryIssuedAt>2e3&&(t.deleteQuery(e),this.gpuQuery=null);return}if(!!!t.getParameter(this.timerExt.GPU_DISJOINT_EXT)){let o=Number(t.getQueryParameter(e,t.QUERY_RESULT))/1e6;Number.isFinite(o)&&o>=0&&o<500&&(this.gpuQueryMsEwma=this.gpuQueryMsEwma===null?o:this.gpuQueryMsEwma*(1-re)+o*re)}t.deleteQuery(e),this.gpuQuery=null}timedFrame(e){let t=this.beginGpuTimer();try{this.renderFrame(e)}finally{t&&this.endGpuTimer()}}syncLoopState(){if(!(this.destroyed||this.contextLost||this.fallback)){if(!this.state||!this.fbosInitialized||this.parked||this.isPageHidden()||this.softwareGl&&this.videoLoading){this.lastStepTimeDelta=0,this.rafId!==null&&cancelAnimationFrame(this.rafId),this.rafId=null;return}this.rafId===null&&(this.lastRafAt=performance.now(),this.rafId=requestAnimationFrame(this.onRaf))}}stepPerformanceGovernor(){if(this.options.renderScaleLock!==void 0)return;this.governorSamples+=1;let e=this.gpuQueryMsEwma??this.gpuFrameMsEwma,t=performance.now();if(e>Math.max(24,this.rafIntervalMs*1.5)){let i=e>80||this.softwareGl,a=i?3:e>40?8:20;if(this.governorSamples<a)return;let o=i?2:1,r=ve.findIndex(n=>n<this.renderScale-.01);r!==-1&&(r=Math.min(ve.length-1,r+o-1),this.renderScale=ve[r],this.gpuFrameMsEwma=this.rafIntervalMs,this.gpuQueryMsEwma=null,this.governorSamples=0,this.fastStreak=0,this.lastDowngradeAt=t,this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.timedFrame(0));return}e<this.rafIntervalMs*1.25?(this.fastStreak+=1,this.renderScale<1&&Ut(t,this.lastDowngradeAt,this.fastStreak)&&(this.renderScale=Gt(this.renderScale),this.fastStreak=0,this.gpuFrameMsEwma=this.rafIntervalMs,this.gpuQueryMsEwma=null,this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.timedFrame(0))):this.fastStreak=0}applyTelemetryWatchdog(e,t){if(this.lastTelemetryAt===0){this.zeroAllAudio();return}let i=e-this.lastTelemetryAt;if(i>145)this.zeroAllAudio();else if(i>120){let r=Math.max(0,1-(i-120)/25);this.smoothAudio.rms=this.targetAudio.rms*r,this.smoothAudio.bass=this.targetAudio.bass*r,this.smoothAudio.mid=this.targetAudio.mid*r,this.smoothAudio.treble=this.targetAudio.treble*r,this.smoothAudio.onset=this.targetAudio.onset*r,this.smoothAudio.voice=this.targetAudio.voice*r,this.smoothAudio.piano=this.targetAudio.piano*r,this.smoothAudio.crackle=this.targetAudio.crackle*r;for(let n=0;n<24;n++)this.smoothBands[n]=this.targetBands[n]*r}else{let r=t>0?1-Math.exp(-t*18):1,n=(l,f)=>l+(f-l)*r;this.smoothAudio.rms=n(this.smoothAudio.rms,this.targetAudio.rms),this.smoothAudio.bass=n(this.smoothAudio.bass,this.targetAudio.bass),this.smoothAudio.mid=n(this.smoothAudio.mid,this.targetAudio.mid),this.smoothAudio.treble=n(this.smoothAudio.treble,this.targetAudio.treble),this.smoothAudio.onset=n(this.smoothAudio.onset,this.targetAudio.onset),this.smoothAudio.voice=n(this.smoothAudio.voice,this.targetAudio.voice),this.smoothAudio.piano=n(this.smoothAudio.piano,this.targetAudio.piano),this.smoothAudio.crackle=n(this.smoothAudio.crackle,this.targetAudio.crackle),this.smoothAudio.breath=n(this.smoothAudio.breath,this.targetAudio.breath),this.smoothAudio.dim=n(this.smoothAudio.dim,this.targetAudio.dim);for(let l=0;l<24;l++)this.smoothBands[l]=n(this.smoothBands[l],this.targetBands[l])}let a=(this.smoothAudio.rms*.08+(this.smoothAudio.breath-.5)*.08)*(this.state?.visual.reactivity??.55),o=t>0?1-Math.exp(-2*Math.PI*.7*t):0;this.wcagLumaMod+=(a-this.wcagLumaMod)*o,this.wcagLumaMod=Math.max(-.12,Math.min(.12,this.wcagLumaMod))}zeroAllAudio(){this.targetAudio.rms=0,this.targetAudio.bass=0,this.targetAudio.mid=0,this.targetAudio.treble=0,this.targetAudio.onset=0,this.targetAudio.voice=0,this.targetAudio.piano=0,this.targetAudio.crackle=0,this.targetAudio.playingBit=0,this.targetBands.fill(0),this.smoothAudio.rms=0,this.smoothAudio.bass=0,this.smoothAudio.mid=0,this.smoothAudio.treble=0,this.smoothAudio.onset=0,this.smoothAudio.voice=0,this.smoothAudio.piano=0,this.smoothAudio.crackle=0,this.smoothBands.fill(0),this.wcagLumaMod=0}updateUbo(e){let t=this.gl,i=this.uboData,a=this.state?.visual,o=lt[this.state?.lamp_color??"amber"]??lt.amber,r=this.isReducedMotion()?1:0,n=this.getTimeScale(),l=a?.intensity??.68,f=a?.mist??.42,m=a?.refraction??.58,u=a?.reactivity??.55,v=a?.camera_motion??.45,c=a?.glass_opacity??.52,p=a?.backdrop_mode??"pure",y=p==="fluid"?1:p==="custom"?2:p==="pure"?3:0,g=Math.max(6,Math.min(14,14-f*8));i[0]=this.backingWidth,i[1]=this.backingHeight,i[2]=this.backingWidth/Math.max(1,this.backingHeight),i[3]=this.renderScale,i[4]=this.animTime,i[5]=n,i[6]=e,i[7]=r,i[8]=l,i[9]=f,i[10]=m,i[11]=u,i[12]=v,i[13]=c,i[14]=this.scatterAmount,i[15]=this.targetAudio.playingBit,i[16]=this.smoothAudio.rms,i[17]=this.smoothAudio.bass,i[18]=this.smoothAudio.mid,i[19]=this.smoothAudio.treble,i[20]=this.smoothAudio.onset,i[21]=this.smoothAudio.voice,i[22]=this.smoothAudio.piano,i[23]=this.smoothAudio.crackle,i[24]=this.smoothAudio.breath,i[25]=this.smoothAudio.dim,i[26]=this.hasBackdropTex?1:0,i[27]=this.backdropAspect,i[28]=o.primary[0],i[29]=o.primary[1],i[30]=o.primary[2],i[31]=g,i[32]=o.core[0],i[33]=o.core[1],i[34]=o.core[2],i[35]=this.wcagLumaMod,i[36]=o.stageBg[0],i[37]=o.stageBg[1],i[38]=o.stageBg[2],i[39]=y,i[40]=this.textRect.x,i[41]=this.textRect.y,i[42]=this.textRect.w,i[43]=this.textRect.h,i[44]=this.pointer.px,i[45]=this.pointer.py,i[46]=this.pointer.down?1:0,i[47]=this.pointer.speed,i[48]=o.fluidA[0],i[49]=o.fluidA[1],i[50]=o.fluidA[2],i[51]=this.softwareGl?1:0,i[52]=o.fluidB[0],i[53]=o.fluidB[1],i[54]=o.fluidB[2],i[55]=0;for(let b=0;b<24;b++)i[56+b]=this.smoothBands[b];t.bindBuffer(t.UNIFORM_BUFFER,this.ubo),t.bufferSubData(t.UNIFORM_BUFFER,0,i),t.bindBuffer(t.UNIFORM_BUFFER,null)}renderFrame(e){if(this.contextLost||this.fallback||!this.fbosInitialized||!this.compileOk||!this.linkOk)return;let t=this.gl;if(this.videoEl&&this.videoReady&&!this.proceduralBackdrop()&&(this.videoHasRvfc?this.videoHasNewFrame:this.videoEl.readyState>=2&&this.videoEl.currentTime!==this.videoLastTime)){this.videoHasNewFrame=!1,this.videoLastTime=this.videoEl.currentTime,this.uploadVideoToTexture(this.videoEl);let r=performance.now();r-this.lastVideoLumaAt>2e3&&(this.lastVideoLumaAt=r,this.publishLuma(this.videoEl))}this.updateUbo(e);let i=this.getResolvedScene(),a=Le(i);if(this.ensurePrograms(i),!(!this.compileOk||!this.linkOk)){if(!a&&i!=="rain_glass"&&i!=="hearth_ember"&&i!=="moonlit_caustics"){let o=i==="pure_glass"?this.pointPreset:ke(i);o!==this.pointPreset&&(this.pointPrevPreset=this.pointPreset,this.pointPreset=o,this.pointMorph=this.isReducedMotion()?0:1,this.pointMorphStartAt=performance.now())}if(this.pointMorph>0&&(this.pointMorph=Math.max(0,1-(performance.now()-this.pointMorphStartAt)/900)),t.bindVertexArray(this.emptyVao),t.disable(t.DEPTH_TEST),t.disable(t.CULL_FACE),t.disable(t.BLEND),this.progBackdrop&&this.backdropFbo&&this.backdropTex&&this.imageTex&&(t.bindFramebuffer(t.FRAMEBUFFER,this.backdropFbo),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(this.progBackdrop.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.imageTex),t.uniform1i(this.progBackdrop.uniforms.uImageTex,0),t.drawArrays(t.TRIANGLES,0,3),t.bindFramebuffer(t.FRAMEBUFFER,null),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.generateMipmap(t.TEXTURE_2D),t.bindTexture(t.TEXTURE_2D,null)),a){a.usesMask&&this.renderWipeMaskPass();let o=this.progScene.get(i);if(o&&this.backdropTex){if(t.bindFramebuffer(t.FRAMEBUFFER,null),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(o.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(o.uniforms.uBackdropTex,0),a.usesMask){let r=this.rainMaskTexs[this.rainMaskPing];r&&(t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,r),t.uniform1i(o.uniforms.uMaskTex,1))}t.drawArrays(t.TRIANGLES,0,3),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,null),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null)}}else if(i==="rain_glass"){this.renderWipeMaskPass();let o=this.rainMaskTexs[this.rainMaskPing];this.progRainGlass&&this.backdropTex&&o&&(t.bindFramebuffer(t.FRAMEBUFFER,null),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(this.progRainGlass.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(this.progRainGlass.uniforms.uBackdropTex,0),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,o),t.uniform1i(this.progRainGlass.uniforms.uMaskTex,1),t.drawArrays(t.TRIANGLES,0,3),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,null),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null))}else if(i==="hearth_ember")this.progHearthEmber&&this.particleFbo&&this.hearthSeedTex&&(t.bindFramebuffer(t.FRAMEBUFFER,this.particleFbo),t.viewport(0,0,this.particleWidth,this.particleHeight),t.clearColor(0,0,0,0),t.clear(t.COLOR_BUFFER_BIT),t.enable(t.BLEND),t.blendFunc(t.ONE,t.ONE_MINUS_SRC_ALPHA),t.useProgram(this.progHearthEmber.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.hearthSeedTex),t.uniform1i(this.progHearthEmber.uniforms.uParticleSeedTex,0),t.uniform1i(this.progHearthEmber.uniforms.uSeedTexWidth,se),t.drawArraysInstanced(t.TRIANGLES,0,6,this.hearthEmberCount),t.disable(t.BLEND),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null),t.bindFramebuffer(t.FRAMEBUFFER,null)),this.progHearthComposite&&this.backdropTex&&this.particleTex&&(t.bindFramebuffer(t.FRAMEBUFFER,null),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(this.progHearthComposite.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(this.progHearthComposite.uniforms.uBackdropTex,0),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,this.particleTex),t.uniform1i(this.progHearthComposite.uniforms.uParticleTex,1),t.drawArrays(t.TRIANGLES,0,3),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,null),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null));else if(i==="moonlit_caustics"){if(this.progMoonlitCaustics&&this.backdropTex){t.bindFramebuffer(t.FRAMEBUFFER,null),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(this.progMoonlitCaustics.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(this.progMoonlitCaustics.uniforms.uBackdropTex,0);let o=this.progMoonlitCaustics.uniforms["uRipples[0]"]??this.progMoonlitCaustics.uniforms.uRipples;o&&t.uniform4fv(o,this.ripples);let r=this.progMoonlitCaustics.uniforms.uBreathe478;r&&t.uniform1f(r,this.state?.lamp_mode==="breathe_478"?1:0),t.drawArrays(t.TRIANGLES,0,3),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null)}}else{let o=i==="pure_glass"?-1:ke(i),r=o===1,n=this.softwareGl&&!this.options.fullDensity,l=n?6:this.renderScale<.75?2:1;if(this.progPointCloud&&this.pointFbo&&this.pointSeedTex&&this.backdropTex&&o>=0&&(t.bindFramebuffer(t.FRAMEBUFFER,this.pointFbo),t.viewport(0,0,this.backingWidth,this.backingHeight),t.clearColor(0,0,0,0),t.clear(t.COLOR_BUFFER_BIT),t.enable(t.BLEND),t.blendFunc(t.ONE,t.ONE),t.useProgram(this.progPointCloud.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.pointSeedTex),t.uniform1i(this.progPointCloud.uniforms.uParticleSeedTex,0),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(this.progPointCloud.uniforms.uBackdropTex,1),t.uniform1i(this.progPointCloud.uniforms.uSeedTexWidth,oe),t.uniform1i(this.progPointCloud.uniforms.uStride,l),t.uniform1i(this.progPointCloud.uniforms.uPreset,this.pointPreset),t.uniform1i(this.progPointCloud.uniforms.uPrevPreset,this.pointPrevPreset),t.uniform1f(this.progPointCloud.uniforms.uMorph,this.pointMorph),t.drawArraysInstanced(t.TRIANGLES,0,6,Math.max(1,Math.floor(this.pointCount/l))),t.disable(t.BLEND),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,null),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null),t.bindFramebuffer(t.FRAMEBUFFER,null)),this.progPointComposite&&this.backdropTex&&this.pointTex){t.bindFramebuffer(t.FRAMEBUFFER,null),t.viewport(0,0,this.backingWidth,this.backingHeight),t.useProgram(this.progPointComposite.program),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,this.backdropTex),t.uniform1i(this.progPointComposite.uniforms.uBackdropTex,0),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,this.pointTex),t.uniform1i(this.progPointComposite.uniforms.uPointTex,1);let f=this.state?.visual.refraction??.58,m=c=>c===1?.07:1,u=this.pointMorph,v=o<0?1:u>0?m(this.pointPrevPreset)*u+m(this.pointPreset)*(1-u):m(this.pointPreset);t.uniform4f(this.progPointComposite.uniforms.uPointParams,v,o<0?0:1.5,n?0:f*.9,0),t.drawArrays(t.TRIANGLES,0,3),t.activeTexture(t.TEXTURE1),t.bindTexture(t.TEXTURE_2D,null),t.activeTexture(t.TEXTURE0),t.bindTexture(t.TEXTURE_2D,null)}}}}};function dt(d,e={}){let t=null;try{t=d.getContext("webgl2",{alpha:!0,antialias:!1,depth:!1,stencil:!1,preserveDrawingBuffer:!0,powerPreference:"default"})}catch{t=null}if(!t)return e.onRendererKindChange?.("canvas2d"),new ae(d,e,0);try{let i=new Ce(d,t,e);return e.onRendererKindChange?.("webgl2"),i}catch(i){console.error("[RadioWebGL2] WebGL2 stage init failed, falling back to Canvas2D",i);let a=d.cloneNode(!1);return d.replaceWith(a),e.onRendererKindChange?.("canvas2d"),new ae(a,e,0)}}function De(d){return d&&d.toLowerCase().startsWith("en")?"en-US":"zh-CN"}var Ot={pageTitle:"\u5FAE\u5149\u6DF1\u591C\u7535\u53F0",backToShelf:"\u56DE\u5230\u4E66\u623F",backToReader:"\u8FD4\u56DE\u9605\u8BFB",toggleSidebar:"\u5207\u6362\u4FA7\u8FB9\u680F",showSidebar:"\u5C55\u5F00\u4FA7\u8FB9\u680F",hideSidebar:"\u6536\u8D77\u4FA7\u8FB9\u680F",sleepTimer:"\u7761\u7720\u5B9A\u65F6",sleepRemaining:d=>`${d} \u5206\u949F\u540E\u9759\u9ED8`,sleepOff:"\u5B9A\u65F6\u5173\u95ED",sleepEndingHint:"\u8FD8\u6709\u4E00\u5206\u949F\u5C31\u8981\u5B89\u9759\u4E86 \xB7 \u5B9A\u65F6\u5173\u95ED\u540E\u4E0D\u4F1A\u81EA\u52A8\u7EED\u64AD",sleepExtend:"\u518D\u542C 15 \u5206\u949F",dialHint:"\u2190/\u2192 \u8C03\u9891 \xB10.1 MHz \xB7 PageUp/PageDown \u8DF3\u53F0 \xB7 Home/End \u5230\u9891\u6BB5\u4E24\u7AEF",freezeFrame:"\u5B9A\u683C\u753B\u9762",unfreezeFrame:"\u6062\u590D\u52A8\u6001",pureGlowEnter:"\u7EAF\u4EAB\u5FAE\u5149",pureGlowExit:"\u9000\u51FA\u7EAF\u4EAB",play:"\u64AD\u653E\u7535\u53F0",pause:"\u6682\u505C\u7535\u53F0",prevStation:"\u4E0A\u4E00\u7535\u53F0",nextStation:"\u4E0B\u4E00\u7535\u53F0",nextSegment:"\u5207\u6362\u591C\u8BDD\u6BB5\u843D",saveToJournal:"\u6458\u5F55\u5230\u624B\u8D26",favoriteAdd:"\u6536\u85CF\u7535\u53F0",favoriteRemove:"\u53D6\u6D88\u6536\u85CF",fxConsole:"\u5149\u5F71\u63A7\u5236\u53F0",stationSwitcher:"\u7535\u53F0\u9891\u6BB5\u76EE\u5F55",exploreDrawer:"\u53D1\u73B0\u66F4\u591A\u7535\u53F0",commandPalette:"\u5FEB\u6377\u547D\u4EE4",closePanel:"\u5173\u95ED\u9762\u677F",topBarLabel:"\u7535\u53F0\u9876\u90E8\u63A7\u5236\u680F",toolbarLabel:"\u7535\u53F0\u821E\u53F0\u5DE5\u5177\u680F",toolbarGroupPlayback:"\u64AD\u653E\u63A7\u5236",toolbarGroupAtmosphere:"\u5149\u5F71\u4E0E\u9891\u9053",stageLabel:"\u6DF1\u591C\u7535\u53F0\u591C\u8BDD\u821E\u53F0",fmRibbonLabel:"\u8C03\u9891\u6807\u5C3A\u4E0E\u97F3\u91CF",fmSliderLabel:"\u8C03\u9891\u9891\u7387",volumeLabel:"\u7535\u53F0\u97F3\u91CF",statusTuning:"\u6B63\u5728\u8C03\u9891\u5BFB\u53F0",statusConnecting:"\u6B63\u5728\u63A5\u5165\u7535\u53F0\u4FE1\u53F7",statusOffline:"\u79BB\u7EBF\u6E29\u67D4\u7EED\u64AD\u4E2D",statusHostSpeaking:"\u591C\u8BDD\u64AD\u8BB2\u4E2D",statusPaused:"\u5DF2\u6682\u505C",statusFrozen:"\u753B\u9762\u5DF2\u5B9A\u683C",noStationSelected:"\u6DF1\u591C\u5FAE\u5149\u9891\u9053",dialValueWithStation:(d,e)=>`${d} MHz\uFF0C${e}`,announcedStationLocked:(d,e)=>`\u5DF2\u9501\u5B9A ${d} MHz\uFF0C${e}`,defaultLyricLine:"\u7A97\u5916\u591C\u8272\u6B63\u6D53\uFF0C\u684C\u706F\u7559\u4E00\u76CF\u7ED9\u4F60\u3002",fxTitle:"\u7A97\u666F\u5149\u5F71\u8C03\u8282",sceneLabel:"\u610F\u5883\u7A97\u666F",sceneGroupHealing:"\u6CBB\u6108\u7A97\u666F",sceneGroupLight:"\u7C92\u5B50\u4E0E\u5149",sceneAuto:"\u968F\u53F0\u81EA\u52A8",sceneAutoDesc:"\u8DDF\u968F\u7535\u53F0\u5207\u6362\u610F\u5883",sceneRainGlass:"\u96E8\u591C\u73BB\u7483\u7A97",sceneRainGlassDesc:"\u96E8\u6EF4\u505C\u7559 \xB7 \u6C47\u805A \xB7 \u6ED1\u843D",sceneDustParticles:"\u661F\u5C18",sceneDustParticlesDesc:"\u6781\u7EC6\u661F\u70B9 \xB7 \u547C\u5438\u95EA\u70C1",sceneCoverMosaic:"\u5C01\u9762\u7C92\u5B50",sceneCoverMosaicDesc:"\u5E95\u666F\u5316\u4E3A\u70B9\u9635",sceneStarRiver:"\u661F\u6CB3",sceneStarRiverDesc:"\u4E94\u9053\u661F\u6D41 \xB7 \u968F\u58F0\u5FAE\u4EAE",sceneEclipseHalo:"\u6708\u8680\u5723\u73AF",sceneEclipseHaloDesc:"\u9ED1\u66DC\u8F68\u9053 \xB7 \u51B7\u91D1\u65E5\u5195",sceneNeonDrizzle:"\u96E8\u5E55\u9713\u8679",sceneNeonDrizzleDesc:"\u57CE\u5E02\u96E8\u4E1D \xB7 \u8272\u8C31\u6B8B\u5149",scenePrismFlock:"\u6298\u5149\u8776\u7FA4",scenePrismFlockDesc:"\u6298\u7EB8\u7FFC\u9635 \xB7 \u5149\u8C31\u8FC1\u5F99",sceneAbyssalBloom:"\u6DF1\u6D77\u7EFD\u653E",sceneAbyssalBloomDesc:"\u751F\u7269\u8367\u5149 \xB7 \u6F6E\u6C50\u82B1\u51A0",sceneSonicTopography:"\u97F3\u57DF\u56DE\u54CD",sceneSonicTopographyDesc:"\u4E8C\u5341\u56DB\u9891\u6BB5\u5730\u5F62",sceneVinylOrbit:"\u5531\u7247",sceneVinylOrbitDesc:"\u540C\u5FC3\u7EB9\u8DEF \xB7 \u8776\u5F62\u53CD\u5149",sceneTunnelDrum:"\u6EDA\u7B52",sceneTunnelDrumDesc:"\u73AF\u5F62\u96A7\u9053 \xB7 \u8FCE\u9762\u800C\u6765",scenePlanet:"\u661F\u7403",scenePlanetDesc:"\u706F\u7167\u6C14\u6001\u661F \xB7 \u65AD\u7EED\u661F\u73AF",scenePureGlass:"\u865A\u7A7A",scenePureGlassDesc:"\u65E0\u7C92\u5B50 \xB7 \u7EAF\u51C0\u73BB\u7483",sceneHearthEmber:"\u58C1\u7089\u4F59\u70EC",sceneHearthEmberDesc:"\u6696\u7089\u706B\u661F \xB7 \u70ED\u6D6A\u5FAE\u6F3E",sceneMoonlitCaustics:"\u6708\u5149\u7126\u6563",sceneMoonlitCausticsDesc:"\u957F\u8679\u73BB\u7483 \xB7 \u6D9F\u6F2A\u5E72\u6D89",sceneAuroraVeil:"\u6781\u5149\u5E37\u5E55",sceneAuroraVeilDesc:"\u6781\u5149\u5782\u5E55 \xB7 \u7F13\u6162\u6D41\u8F6C",sceneFireflyGlade:"\u8424\u706B\u6797\u95F4",sceneFireflyGladeDesc:"\u8424\u706B\u660E\u706D \xB7 \u6797\u95F4\u6162\u884C",sceneMistShafts:"\u6668\u96FE\u5149\u675F",sceneMistShaftsDesc:"\u6668\u96FE\u6F2B\u7A97 \xB7 \u5149\u675F\u659C\u843D",sceneSnowfallHush:"\u843D\u96EA\u65E0\u58F0",sceneSnowfallHushDesc:"\u96EA\u843D\u65E0\u58F0 \xB7 \u7A97\u89D2\u7ED3\u971C",sceneInkWashHills:"\u6C34\u58A8\u8FDC\u5C71",sceneInkWashHillsDesc:"\u8FDC\u5C71\u6DE1\u58A8 \xB7 \u7559\u767D\u547C\u5438",sceneTideLull:"\u6F6E\u6C50",sceneTideLullDesc:"\u6F6E\u6765\u6F6E\u5F80 \xB7 \u6D6A\u7EBF\u8F7B\u547C\u5438",sceneJellyfishDrift:"\u6DF1\u6D77\u6C34\u6BCD",sceneJellyfishDriftDesc:"\u6C34\u6BCD\u7F13\u6E38 \xB7 \u5FAE\u5149\u547C\u5438",sceneSakuraDrift:"\u6A31\u843D",sceneSakuraDriftDesc:"\u82B1\u74E3\u7F13\u843D \xB7 \u968F\u98CE\u8F7B\u65CB",sceneLeafShadows:"\u53F6\u5F71\u7A97\u5149",sceneLeafShadowsDesc:"\u5348\u540E\u6811\u5F71 \xB7 \u7EB8\u9762\u6447\u5149",sceneTeaSteam:"\u8336\u70DF",sceneTeaSteamDesc:"\u676F\u53E3\u4E09\u7F15 \xB7 \u7F13\u6162\u6563\u5F00",sceneCandleScreen:"\u70DB\u5F71\u5C4F\u98CE",sceneCandleScreenDesc:"\u5C4F\u540E\u70DB\u706B \xB7 \u7AD6\u683C\u6F0F\u5149",moodLabel:"\u65F6\u95F4\u5F20\u529B",moodCalm:"\u5FAE\u6F9C",moodBalanced:"\u5300\u606F",moodExpressive:"\u6F6E\u6C50",moodCustom:"\u81EA\u5B9A\u4E49",paramIntensity:"\u5149\u5F71\u6D53\u5EA6",paramMist:"\u7A97\u96FE\u5F25\u6563",paramRefraction:"\u73BB\u7483\u6298\u5C04",paramIntensityRain:"\u96E8\u52BF",paramMistRain:"\u96FE\u6C14",paramRefractionRain:"\u6298\u5C04\u7387",paramIntensityCloud:"\u661F\u70B9\u4EAE\u5EA6",paramMistCloud:"\u5149\u6655",paramRefractionCloud:"\u8272\u6563",paramReactivity:"\u58F0\u5149\u5F8B\u52A8",paramCameraMotion:"\u955C\u5934\u547C\u5438",paramGlassOpacity:"\u8BCD\u5361\u900F\u5149",lampColorLabel:"\u706F\u8272\u6C14\u6C1B",lampAmber:"\u6696\u7425\u73C0",lampEmber:"\u58C1\u7089\u70AD",lampStarry:"\u661F\u7802\u84DD",lampRose:"\u66AE\u73AB\u7470",lampModeLabel:"\u706F\u5149\u5F8B\u52A8",lampModeAudio:"\u968F\u58F0\u5FAE\u6F3E",lampModeBreathe:"\u56DB\u4E03\u516B\u547C\u5438",lampModeSteady:"\u6052\u6E29\u957F\u4EAE",backdropLabel:"\u7A97\u5916\u5E95\u666F",backdropPure:"\u7EAF\u51C0\u73BB\u7483",backdropStation:"\u7535\u53F0\u539F\u753B",backdropFluid:"\u6E10\u53D8\u6D41\u4F53",backdropCustom:"\u81EA\u9009\u5E95\u666F",textureLabel:"\u73BB\u7483\u4E0E\u7C92\u5B50",glassDispersion:"\u8272\u6563\u73BB\u7483",glassSoft:"\u8F7B\u91CF\u6BDB\u73BB\u7483",densityFine:"\u7EC6\u817B",densityBalanced:"\u5747\u8861",densityEco:"\u8282\u80FD",hotkeyHint:"[ ] \u5207\u6362\u610F\u5883 \xB7 G \u5207\u6362\u73BB\u7483\u8272\u6563",pickCustomBackdrop:"\u4E0A\u4F20\u56FE\u7247\u6216\u89C6\u9891",clearCustomBackdrop:"\u6E05\u9664\u81EA\u9009\u5E95\u666F",visualSlotsLabel:"\u89C6\u89C9\u914D\u65B9\u69FD\u4F4D",visualSlotNameLabel:"\u914D\u65B9\u540D\u79F0",visualSlotNamePlaceholder:"\u7559\u7A7A\u81EA\u52A8\u547D\u540D\uFF08\u6700\u591A 40 \u5B57\uFF09",visualSlotEmpty:"\u7A7A\u914D\u65B9\u4F4D",visualSlotSave:d=>`\u4FDD\u5B58\u81F3\u69FD\u4F4D ${d+1}`,visualSlotApply:d=>`\u5E94\u7528\u914D\u65B9\uFF1A${d}`,visualSlotDefaultName:(d,e)=>`${e} ${d+1}`,visualSlotSavedNotice:d=>`\u5DF2\u4FDD\u5B58\u914D\u65B9\u300C${d}\u300D`,firstEntryHint:"\u62D6\u52A8\u4E0B\u65B9\u6807\u5C3A\u8C03\u9891\uFF0C\u70B9\u51FB\u53F3\u4FA7\u8C03\u97F3\u53F0\u8C03\u8282\u7A97\u666F\u4E0E\u706F\u8272",dismissHint:"\u5173\u95ED\u63D0\u793A",stationsTitle:"\u5DF2\u8C03\u8C10\u9891\u9053",stationsEmpty:"\u6682\u65E0\u53EF\u7528\u7535\u53F0\u9891\u9053",openExplore:"\u6D4F\u89C8\u5168\u90E8\u7535\u53F0\u4E0E\u81EA\u5B9A\u4E49",dismissToast:"\u5173\u95ED\u63D0\u793A",pureGlowHint:"\u6309 P \u6216\u53CC\u51FB\u753B\u9762\u9000\u51FA\u7EAF\u4EAB",announcedFrozen:"\u5DF2\u5B9A\u683C\u5F53\u524D\u753B\u9762",announcedUnfrozen:"\u5DF2\u6062\u590D\u610F\u5883\u753B\u9762",announcedPureGlowOn:"\u5DF2\u8FDB\u5165\u7EAF\u4EAB\u5FAE\u5149\u6A21\u5F0F",announcedPureGlowOff:"\u5DF2\u9000\u51FA\u7EAF\u4EAB\u5FAE\u5149\u6A21\u5F0F",announcedPanelOpened:d=>`\u5DF2\u6253\u5F00${d}`,announcedPanelClosed:d=>`\u5DF2\u5173\u95ED${d}`},Vt={pageTitle:"Glow Late-Night Radio",backToShelf:"Back to Study",backToReader:"Back to Reader",toggleSidebar:"Toggle sidebar",showSidebar:"Show sidebar",hideSidebar:"Hide sidebar",sleepTimer:"Sleep timer",sleepRemaining:d=>`${d} min left`,sleepOff:"Timer off",sleepEndingHint:"One minute until the radio goes quiet \xB7 it will not resume on its own",sleepExtend:"15 more minutes",dialHint:"\u2190/\u2192 tune \xB10.1 MHz \xB7 PageUp/PageDown jump stations \xB7 Home/End band ends",freezeFrame:"Freeze frame",unfreezeFrame:"Resume motion",pureGlowEnter:"Pure glow",pureGlowExit:"Exit pure glow",play:"Play radio",pause:"Pause radio",prevStation:"Previous station",nextStation:"Next station",nextSegment:"Next voice segment",saveToJournal:"Save line to journal",favoriteAdd:"Favorite station",favoriteRemove:"Remove favorite",fxConsole:"Atmosphere console",stationSwitcher:"Station dial directory",exploreDrawer:"Explore stations",commandPalette:"Command palette",closePanel:"Close panel",topBarLabel:"Radio top controls",toolbarLabel:"Radio stage toolbar",toolbarGroupPlayback:"Playback controls",toolbarGroupAtmosphere:"Atmosphere and stations",stageLabel:"Late-night radio lyric stage",fmRibbonLabel:"FM tuning scale and volume",fmSliderLabel:"FM frequency",volumeLabel:"Radio volume",statusTuning:"Tuning frequency",statusConnecting:"Connecting stream",statusOffline:"Offline ambient fallback",statusHostSpeaking:"Host speaking",statusPaused:"Paused",statusFrozen:"Frame frozen",noStationSelected:"Midnight Sanctuary",dialValueWithStation:(d,e)=>`${d} MHz, ${e}`,announcedStationLocked:(d,e)=>`Locked onto ${d} MHz, ${e}`,defaultLyricLine:"Night settles outside the pane while one warm lamp stays lit.",fxTitle:"Window Atmosphere",sceneLabel:"Scene",sceneGroupHealing:"Healing windows",sceneGroupLight:"Particles and light",sceneAuto:"Auto by station",sceneAutoDesc:"Follows the tuned station",sceneRainGlass:"Rain Glass",sceneRainGlassDesc:"Drops linger, gather, slide",sceneDustParticles:"Star Dust",sceneDustParticlesDesc:"Fine points, slow twinkle",sceneCoverMosaic:"Cover Mosaic",sceneCoverMosaicDesc:"Backdrop rebuilt from points",sceneStarRiver:"Star River",sceneStarRiverDesc:"Five streams, audio glow",sceneEclipseHalo:"Eclipse Halo",sceneEclipseHaloDesc:"Obsidian orbits, cold gold corona",sceneNeonDrizzle:"Neon Drizzle",sceneNeonDrizzleDesc:"City rain, spectral afterglow",scenePrismFlock:"Prism Flock",scenePrismFlockDesc:"Folded wings, spectral migration",sceneAbyssalBloom:"Abyssal Bloom",sceneAbyssalBloomDesc:"Bioluminescent petal crown",sceneSonicTopography:"Sonic Topography",sceneSonicTopographyDesc:"24-band audio terrain",sceneVinylOrbit:"Vinyl",sceneVinylOrbitDesc:"Fine grooves, bow-tie sheen",sceneTunnelDrum:"Drum Tunnel",sceneTunnelDrumDesc:"Rings flying past you",scenePlanet:"Planet",scenePlanetDesc:"Lamp-lit giant, gapped ring",scenePureGlass:"Void",scenePureGlassDesc:"No particles, pure glass",sceneHearthEmber:"Hearth Ember",sceneHearthEmberDesc:"Warm sparks, gentle heat",sceneMoonlitCaustics:"Moonlit Caustics",sceneMoonlitCausticsDesc:"Fluted glass, ripple interference",sceneAuroraVeil:"Aurora Veil",sceneAuroraVeilDesc:"Slow curtains of polar light",sceneFireflyGlade:"Firefly Glade",sceneFireflyGladeDesc:"Fireflies breathing in dark grass",sceneMistShafts:"Morning Mist Shafts",sceneMistShaftsDesc:"Morning mist, slanting light",sceneSnowfallHush:"Snowfall Hush",sceneSnowfallHushDesc:"Slow snow, frost at the corners",sceneInkWashHills:"Ink Wash Hills",sceneInkWashHillsDesc:"Ink-wash ridges on quiet paper",sceneTideLull:"Tide Lull",sceneTideLullDesc:"Slow tide breathing in and out",sceneJellyfishDrift:"Jellyfish Drift",sceneJellyfishDriftDesc:"Jellyfish pulsing in deep water",sceneSakuraDrift:"Sakura Drift",sceneSakuraDriftDesc:"Petals falling, slowly turning",sceneLeafShadows:"Leaf Shadows",sceneLeafShadowsDesc:"Afternoon foliage on sunlit paper",sceneTeaSteam:"Tea Steam",sceneTeaSteamDesc:"Three wisps rising from the cup",sceneCandleScreen:"Candle Screen",sceneCandleScreenDesc:"A candle behind a slatted screen",moodLabel:"Motion cadence",moodCalm:"Calm",moodBalanced:"Balanced",moodExpressive:"Expressive",moodCustom:"Custom",paramIntensity:"Light intensity",paramMist:"Window mist",paramRefraction:"Glass refraction",paramIntensityRain:"Rain amount",paramMistRain:"Mist",paramRefractionRain:"Refraction",paramIntensityCloud:"Point brightness",paramMistCloud:"Halo",paramRefractionCloud:"Dispersion",paramReactivity:"Audio response",paramCameraMotion:"Camera drift",paramGlassOpacity:"Card translucency",lampColorLabel:"Lamp hue",lampAmber:"Warm Amber",lampEmber:"Hearth Ember",lampStarry:"Starry Slate",lampRose:"Dusk Rose",lampModeLabel:"Lamp rhythm",lampModeAudio:"Audio sync",lampModeBreathe:"4-7-8 breath",lampModeSteady:"Steady glow",backdropLabel:"Backdrop source",backdropPure:"Pure glass",backdropStation:"Station art",backdropFluid:"Gradient fluid",backdropCustom:"Custom media",textureLabel:"Glass and particles",glassDispersion:"Dispersion glass",glassSoft:"Light frosted",densityFine:"Fine",densityBalanced:"Balanced",densityEco:"Eco",hotkeyHint:"[ ] cycle scenes \xB7 G toggle glass dispersion",pickCustomBackdrop:"Upload image or video",clearCustomBackdrop:"Clear custom media",visualSlotsLabel:"Visual preset slots",visualSlotNameLabel:"Preset name",visualSlotNamePlaceholder:"Optional name (max 40 chars)",visualSlotEmpty:"Empty slot",visualSlotSave:d=>`Save to slot ${d+1}`,visualSlotApply:d=>`Apply preset: ${d}`,visualSlotDefaultName:(d,e)=>`${e} ${d+1}`,visualSlotSavedNotice:d=>`Saved preset "${d}"`,firstEntryHint:"Drag the FM dial to tune, or open the console on the right to shape light and window mood",dismissHint:"Dismiss hint",stationsTitle:"Tuned Channels",stationsEmpty:"No radio stations available",openExplore:"Browse all stations and custom",dismissToast:"Dismiss notice",pureGlowHint:"Press P or double-click canvas to exit",announcedFrozen:"Frame frozen",announcedUnfrozen:"Frame resumed",announcedPureGlowOn:"Pure glow mode enabled",announcedPureGlowOff:"Pure glow mode exited",announcedPanelOpened:d=>`Opened ${d}`,announcedPanelClosed:d=>`Closed ${d}`};function z(d){return d==="en-US"?Vt:Ot}function ct(d,e){let t=De(e);d.lang=t;let i=z(t);return document.title=i.pageTitle,t}var ht="http://www.w3.org/2000/svg",Fe="--glass-filter",Wt=[{key:"card",selector:"#lyric-card"},{key:"dock",selector:"#right-toolbar",bevel:10},{key:"ribbon",selector:"#fm-ribbon",bevel:12},{key:"pill",selector:".top-btn",bevel:8},{key:"popover",selector:".glass-popover",bevel:14},{key:"hint",selector:"#entry-ritual-hint",bevel:8},{key:"glowpill",selector:"#pure-glow-pill",bevel:8}];function $t(){try{return typeof CSS<"u"&&(CSS.supports("backdrop-filter","url(#glow-glass-probe)")||CSS.supports("-webkit-backdrop-filter","url(#glow-glass-probe)"))}catch{return!1}}function Xt(d,e,t,i){let a=Math.max(16,Math.round(d)),o=Math.max(16,Math.round(e)),r=Math.min(a,o),n=Math.max(4,Math.min(Math.round(t),Math.round(r/2))),l=Math.max(3,Math.min(Math.round(i),Math.round(r*.4))),f=(l/a).toFixed(4),m=(l/o).toFixed(4),u=`<svg xmlns="${ht}" width="${a}" height="${o}" viewBox="0 0 ${a} ${o}"><defs><linearGradient id="gx" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="rgb(255,0,0)"/><stop offset="${f}" stop-color="rgb(128,0,0)"/><stop offset="${(1-Number(f)).toFixed(4)}" stop-color="rgb(128,0,0)"/><stop offset="1" stop-color="rgb(0,0,0)"/></linearGradient><linearGradient id="gy" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(0,255,0)"/><stop offset="${m}" stop-color="rgb(0,128,0)"/><stop offset="${(1-Number(m)).toFixed(4)}" stop-color="rgb(0,128,0)"/><stop offset="1" stop-color="rgb(0,0,0)"/></linearGradient><clipPath id="c"><rect width="${a}" height="${o}" rx="${n}"/></clipPath></defs><g clip-path="url(#c)"><rect width="${a}" height="${o}" fill="url(#gx)"/><rect width="${a}" height="${o}" fill="url(#gy)" style="mix-blend-mode:screen"/></g></svg>`;return`data:image/svg+xml;utf8,${encodeURIComponent(u)}`}function ie(d,e,t){let i=d.createElementNS(ht,e);for(let[a,o]of Object.entries(t))i.setAttribute(a,o);return i}function ut(d=document.documentElement){let e=d.ownerDocument??document,t=$t(),i="soft",a=null,o=null,r=[],n=null,l=null,f=v=>{let c=v.element.getBoundingClientRect(),p=Math.round(c.width),y=Math.round(c.height);if(p<12||y<12||p===v.lastW&&y===v.lastH)return;v.lastW=p,v.lastH=y;let g=e.defaultView?.getComputedStyle(v.element),b=g&&parseFloat(g.borderTopLeftRadius)||0,S=v.bevel>0?v.bevel:Math.max(6,Math.min(p,y)*.09);v.image.setAttribute("href",Xt(p,y,b,S)),v.image.setAttribute("width",String(p)),v.image.setAttribute("height",String(y));let P=Math.max(6,S*1.6);v.filter.querySelectorAll("feDisplacementMap").forEach((x,R)=>{x.setAttribute("scale",(P*(1-R*.07)).toFixed(2))})},m=()=>{d.classList.toggle("glass-dispersion",i==="dispersion"&&t);for(let v of r)i==="dispersion"&&t?(f(v),v.element.style.setProperty(Fe,`url(#${v.id}) blur(10px) saturate(1.2)`)):v.element.style.removeProperty(Fe)},u=()=>{l!==null&&window.clearTimeout(l),l=window.setTimeout(()=>{if(l=null,!(i!=="dispersion"||!t))for(let v of r)v.lastW=0,v.lastH=0,f(v)},120)};if(t){a=ie(e,"svg",{width:"0",height:"0","aria-hidden":"true",focusable:"false"}),a.style.position="absolute",o=ie(e,"defs",{}),a.appendChild(o),e.body.appendChild(a);let v=0;for(let c of Wt){let p=Array.from(e.querySelectorAll(c.selector));for(let y of p){let g=`glow-glass-${c.key}-${v++}`,b=ie(e,"filter",{id:g,x:"0",y:"0",width:"100%",height:"100%",filterUnits:"objectBoundingBox",primitiveUnits:"userSpaceOnUse","color-interpolation-filters":"sRGB"}),S=ie(e,"feImage",{x:"0",y:"0",width:"16",height:"16",preserveAspectRatio:"none",result:"map"});b.appendChild(S);let P=[];["R","G","B"].forEach((x,R)=>{let w=ie(e,"feDisplacementMap",{in:"SourceGraphic",in2:"map",scale:String(18-R*1.3),xChannelSelector:"R",yChannelSelector:"G",result:`d${x}`});b.appendChild(w),P.push(`d${x}`)});let M={R:"1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0",G:"0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0",B:"0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0"};for(let x of["R","G","B"])b.appendChild(ie(e,"feColorMatrix",{in:`d${x}`,type:"matrix",values:M[x],result:`c${x}`}));b.appendChild(ie(e,"feBlend",{in:"cR",in2:"cG",mode:"screen",result:"cRG"})),b.appendChild(ie(e,"feBlend",{in:"cRG",in2:"cB",mode:"screen"})),o.appendChild(b),r.push({element:y,id:g,filter:b,image:S,bevel:c.bevel??0,lastW:0,lastH:0})}}if(typeof ResizeObserver=="function"){n=new ResizeObserver(()=>u());for(let c of r)n.observe(c.element)}window.addEventListener("resize",u)}return{supported:t,setMode(v){if(!t){i="soft",m();return}i=v,m()},getMode(){return i},refresh(){u()},destroy(){l!==null&&window.clearTimeout(l),n?.disconnect(),window.removeEventListener("resize",u),a?.remove();for(let v of r)v.element.style.removeProperty(Fe);r.length=0}}}var qt=new Set(["serif","inter","simsun","times new roman","georgia","garamond","palatino"]),Kt={scene:"auto",backdrop_mode:"pure",mood_preset:"balanced",intensity:.68,mist:.42,refraction:.58,reactivity:.55,camera_motion:.45,glass_opacity:.52},pt={calm:{reactivity:.25,camera_motion:.18},balanced:{reactivity:.55,camera_motion:.45},expressive:{reactivity:.9,camera_motion:.8}},ne=88,be=108,Qt=60,Yt=15,jt=200,Jt=200,Zt=[16,12,10],ei=.38,ti=.58,ue=.94,ii=4.6,ai=3,mt=.38,ft=.62,oi=150,gt=.05,vt=.54,si="0.05",J={"zh-CN":{lyricHold:"\u4E0D\u81EA\u52A8\u6362\u53E5",lyricHoldOn:"\u5DF2\u505C\u6B62\u81EA\u52A8\u6362\u53E5",lyricReasonOffline:"\u79BB\u7EBF\u4E2D\uFF0C\u91D1\u53E5\u6682\u4E0D\u66F4\u65B0\u3002",lyricReasonEmpty:"\u8FD9\u4E00\u53F0\u6682\u65F6\u6CA1\u6709\u53EF\u663E\u793A\u7684\u6BB5\u843D\u3002",volumeAnnouncement:d=>`\u97F3\u91CF ${d}%`,mute:"\u9759\u97F3",unmute:"\u53D6\u6D88\u9759\u97F3",announcedMuted:"\u5DF2\u9759\u97F3",announcedUnmuted:"\u5DF2\u53D6\u6D88\u9759\u97F3"},"en-US":{lyricHold:"Keep the current line",lyricHoldOn:"Line updates are paused",lyricReasonOffline:"Offline, so the line stays as it is.",lyricReasonEmpty:"This station has no line to show right now.",volumeAnnouncement:d=>`Volume ${d}%`,mute:"Mute",unmute:"Unmute",announcedMuted:"Muted",announcedUnmuted:"Unmuted"}};function ri(d){let e=d.match(/-?\d*\.?\d+/g);if(!e||e.length<3)return null;let t=[Number(e[0]),Number(e[1]),Number(e[2])];return t.every(i=>Number.isFinite(i))?t:null}function ni(d){let e=d<=.0031308?d*12.92:1.055*Math.pow(d,.4166666666666667)-.055;return Math.min(255,Math.max(0,e*255))}function St(d,e,t){let i=e.map(ri);if(i.length===0||i.some(n=>n===null))return ue;let a=i.map(me),o=Math.min(1,Math.max(0,d)*1.15+.02),r=ni(o);for(let n=0;n<=100;n++){let l=n/100,f=[0,1,2].map(u=>r*(1-l)+Zt[u]*l),m=me(f);if(a.every(u=>He(u,m)>=t))return l}return ue}function li(d,e){return St(d,e,ii)}function bt(d,e){return St(d,e,ai)}var yt={fine:1,balanced:.6,eco:.32},xt="glowRadioFxPrefs";function U(d,e,t){return Number.isFinite(d)?Math.min(t,Math.max(e,d)):e}function he(d){return Math.round(U(d,ne,be)*10)/10}function di(d,e){let t=(d||"").split(",").map(i=>i.trim()).filter(i=>{let a=i.replace(/^['"]|['"]$/g,"").trim().toLowerCase();return a.length>0&&!qt.has(a)});if(e){let i=`"${e.replace(/["\\]/g,"")}"`;t.some(a=>a.replace(/^['"]|['"]$/g,"").toLowerCase()===e.toLowerCase())||t.unshift(i)}return t.length===0?'"LXGW WenKai", "Source Han Serif SC", "Noto Serif SC", "Songti SC", "Noto Serif CJK SC", "Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC", sans-serif':(t.some(i=>i.toLowerCase()==="sans-serif")||t.push("sans-serif"),t.join(", "))}var ye=class{constructor(e){s(this,"callbacks");s(this,"locale","zh-CN");s(this,"state",null);s(this,"stations",[]);s(this,"visual",{...Kt});s(this,"lampColor","amber");s(this,"lampMode","audio");s(this,"frozen",!1);s(this,"localPureGlow",!1);s(this,"loadedFontUrl",null);s(this,"loadedFontFamily",null);s(this,"fontLoadGen",0);s(this,"visualSlots",[]);s(this,"entryRitualDone",!1);s(this,"entryRitualTimers",[]);s(this,"topIdleTimer");s(this,"visualThrottleTimer");s(this,"pendingVisualEmit",!1);s(this,"activeDialPointerId",null);s(this,"dialDragging",!1);s(this,"dialDragStartX",0);s(this,"dialDragStartMhz",ne);s(this,"dialWheelTimer");s(this,"dialWheelPending",!1);s(this,"dialCommittedMhz",98.6);s(this,"previewMhz",98.6);s(this,"lastDialKeyChanged",!1);s(this,"clockTimer");s(this,"sleepHintShown",!1);s(this,"sleepHintText","");s(this,"lyricTimer");s(this,"pendingLyricText",null);s(this,"lastLyricText","");s(this,"lyricHold",!1);s(this,"lastLyricReason","");s(this,"rendererKind","webgl2");s(this,"backdropLuma",null);s(this,"backdropLumaObserver",null);s(this,"lastAnnounced","");s(this,"muted",!1);s(this,"dialHintDismissed",!1);s(this,"dialHintWanted",!1);s(this,"dialHintTimer");s(this,"root",document.documentElement);s(this,"stageCanvas",document.getElementById("radio-canvas"));s(this,"topBar",document.getElementById("top-bar"));s(this,"lyricCard",document.getElementById("lyric-card"));s(this,"stationFreq",document.getElementById("station-freq"));s(this,"stationName",document.getElementById("station-name"));s(this,"statusBadge",document.getElementById("status-badge"));s(this,"lyricLine",document.getElementById("lyric-line"));s(this,"lyricReason",document.getElementById("lyric-reason"));s(this,"btnLyricHold",document.getElementById("btn-lyric-hold"));s(this,"nowPlayingTitle",document.getElementById("now-playing-title"));s(this,"sourceHint",document.getElementById("source-hint"));s(this,"streamMeta",document.getElementById("stream-meta"));s(this,"pureGlowPill",document.getElementById("pure-glow-pill"));s(this,"sleepLabel",document.getElementById("sleep-label"));s(this,"topClock",document.getElementById("top-clock"));s(this,"rightToolbar",document.getElementById("right-toolbar"));s(this,"fxPopover",document.getElementById("fx-popover"));s(this,"stationPopover",document.getElementById("station-popover"));s(this,"stationList",document.getElementById("station-list"));s(this,"fmDial",document.getElementById("fm-dial"));s(this,"fmNeedle",document.getElementById("fm-needle"));s(this,"fmReadout",document.getElementById("fm-readout"));s(this,"volumeSlider",document.getElementById("volume-slider"));s(this,"volumeReadout",document.getElementById("volume-readout"));s(this,"volumeWrap",document.getElementById("volume-wrap"));s(this,"btnMute",document.getElementById("btn-mute"));s(this,"toastRegion",document.getElementById("toast-region"));s(this,"srLive",document.getElementById("sr-live"));s(this,"sleepHint",document.getElementById("sleep-hint"));s(this,"sleepHintExtend",document.getElementById("sleep-hint-extend"));s(this,"fmRibbon",document.getElementById("fm-ribbon"));s(this,"fmDialHint",document.getElementById("fm-dial-hint"));s(this,"btnBackShelf",document.getElementById("btn-back-shelf"));s(this,"btnBackReader",document.getElementById("btn-back-reader"));s(this,"btnToggleSidebar",document.getElementById("btn-toggle-sidebar"));s(this,"btnSleepTimer",document.getElementById("btn-sleep-timer"));s(this,"btnFreeze",document.getElementById("btn-freeze"));s(this,"btnPureGlow",document.getElementById("btn-pure-glow"));s(this,"btnExitPureGlow",document.getElementById("btn-exit-pure-glow"));s(this,"btnFavorite",document.getElementById("btn-favorite"));s(this,"btnPlayPause",document.getElementById("btn-play-pause"));s(this,"btnPrevStation",document.getElementById("btn-prev-station"));s(this,"btnNextStation",document.getElementById("btn-next-station"));s(this,"btnNextSegment",document.getElementById("btn-next-segment"));s(this,"btnSaveJournal",document.getElementById("btn-save-journal"));s(this,"btnFxConsole",document.getElementById("btn-fx-console"));s(this,"btnStationList",document.getElementById("btn-station-list"));s(this,"btnExploreDrawer",document.getElementById("btn-explore-drawer"));s(this,"btnPalette",document.getElementById("btn-palette"));s(this,"btnCloseFx",document.getElementById("btn-close-fx"));s(this,"btnCloseStations",document.getElementById("btn-close-stations"));s(this,"btnPickBackdrop",document.getElementById("btn-pick-backdrop"));s(this,"btnClearBackdrop",document.getElementById("btn-clear-backdrop"));s(this,"btnOpenExploreFromList",document.getElementById("btn-open-explore-from-list"));s(this,"slotNameInput",document.getElementById("slot-name-input"));s(this,"entryRitualHint",document.getElementById("entry-ritual-hint"));s(this,"btnDismissEntryHint",document.getElementById("btn-dismiss-entry-hint"));s(this,"sceneButtons",Array.from(document.querySelectorAll("[data-scene]")));s(this,"moodButtons",Array.from(document.querySelectorAll("[data-mood]")));s(this,"lampColorButtons",Array.from(document.querySelectorAll("[data-lamp-color]")));s(this,"lampModeButtons",Array.from(document.querySelectorAll("[data-lamp-mode]")));s(this,"backdropButtons",Array.from(document.querySelectorAll("[data-backdrop-mode]")));s(this,"glassButtons",Array.from(document.querySelectorAll("[data-glass]")));s(this,"densityButtons",Array.from(document.querySelectorAll("[data-density]")));s(this,"paramSliders",Array.from(document.querySelectorAll("input[data-param]")));s(this,"slotApplyButtons",Array.from(document.querySelectorAll("[data-slot-apply]")));s(this,"slotSaveButtons",Array.from(document.querySelectorAll("[data-slot-save]")));s(this,"glass",null);s(this,"glassMode","dispersion");s(this,"densityMode","fine");s(this,"autoSoftGlass",!1);s(this,"glassForced",!1);this.callbacks=e,this.loadFxPrefs(),this.applyLanguage("zh-CN"),this.applyLyricHoldState(),this.bindActions(),this.bindToolbarFocusgroupFallback(),this.bindPopovers(),this.bindSliders(),this.bindFmDial(),this.bindSleepHintExtend(),this.bindDialHint(),this.bindTopIdle(),this.bindTextRectObserver(),this.bindGlobalShortcuts(),this.initStaggerFallback(),this.initGlass(),this.bindBackdropLuma(),this.updateClock(),this.syncRangeVisuals(),this.scheduleFontWarmup()}scheduleFontWarmup(){let e=()=>{let i=document.fonts;if(!i?.load)return;let a=z(this.locale).defaultLyricLine;i.load('500 20px "LXGW WenKai"',a).catch(()=>{}),i.load('400 20px "LXGW WenKai"',a).catch(()=>{})},t=()=>{let i=window.requestIdleCallback;typeof i=="function"?i(e,{timeout:4e3}):window.setTimeout(e,1200)};requestAnimationFrame(()=>requestAnimationFrame(t))}loadFxPrefs(){try{let e=window.localStorage.getItem(xt);if(!e)return;let t=JSON.parse(e);(t.glass==="soft"||t.glass==="dispersion")&&(this.glassMode=t.glass),(t.density==="fine"||t.density==="balanced"||t.density==="eco")&&(this.densityMode=t.density),typeof t.holdLyric=="boolean"&&(this.lyricHold=t.holdLyric)}catch{}}saveFxPrefs(){try{window.localStorage.setItem(xt,JSON.stringify({glass:this.glassMode,density:this.densityMode,holdLyric:this.lyricHold}))}catch{}}initGlass(){let e=typeof window.matchMedia=="function"&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;this.glass=ut(this.root);let t=this.callbacks.getDebugSnapshot?.().softwareGl??!1;(e||!this.glass.supported||t)&&(this.glassMode="soft",this.autoSoftGlass=t),this.glass.supported&&new URLSearchParams(window.location.search).get("glass")==="dispersion"&&(this.glassMode="dispersion",this.autoSoftGlass=!1,this.glassForced=!0),this.applyGlassMode(),this.applyDensityMode()}applyGlassMode(){let e=this.autoSoftGlass?"soft":this.glassMode;this.glass?.setMode(e);for(let t of this.glassButtons){t.setAttribute("aria-pressed",String(t.dataset.glass===e));let i=t.dataset.glass==="dispersion"&&(!this.glass?.supported||this.autoSoftGlass);t.disabled=i,t.title=i?z(this.locale).glassSoft:""}}applyDensityMode(){for(let e of this.densityButtons)e.setAttribute("aria-pressed",String(e.dataset.density===this.densityMode));this.callbacks.onQualityChange?.(yt[this.densityMode])}setPerformancePressure(e){this.glassForced||this.autoSoftGlass===e||(this.autoSoftGlass=e,this.applyGlassMode())}setRendererKind(e){this.rendererKind=e,this.root.dataset.renderer=e,this.applyCardGlassFloor()}setActive(e){this.root.dataset.active=e?"true":"false",e&&!document.hidden?this.syncClockTimer():(this.stopClockTimer(),this.topIdleTimer!==void 0&&(clearTimeout(this.topIdleTimer),this.topIdleTimer=void 0))}syncClockTimer(){if(this.frozen||this.root.dataset.active==="false"||document.hidden){this.stopClockTimer();return}this.updateClock(),this.clockTimer===void 0&&(this.clockTimer=window.setInterval(()=>this.updateClock(),15e3))}stopClockTimer(){this.clockTimer!==void 0&&(clearInterval(this.clockTimer),this.clockTimer=void 0)}applyFrozenState(){this.root.dataset.frozen=this.frozen?"true":"false",this.syncClockTimer()}bindBackdropLuma(){let e=this.stageCanvas;if(!e||typeof MutationObserver!="function")return;let t=()=>{let i=e.dataset.backdropLuma,a=i===void 0||i===""?null:Number(i);this.backdropLuma=a!==null&&Number.isFinite(a)?a:null,this.applyCardGlassFloor()};this.backdropLumaObserver=new MutationObserver(t),this.backdropLumaObserver.observe(e,{attributes:!0,attributeFilter:["data-backdrop-luma"]}),t()}cardTextColors(){let e=[];for(let t of["lyric-line","station-meta","lyric-sub","station-freq","status-badge"]){let i=document.getElementById(t);if(!i)continue;let a=window.getComputedStyle(i).color;a&&e.push(a)}return e}toolbarIconColors(){let e=new Set;for(let t of Array.from(this.rightToolbar.querySelectorAll(".tool-btn:not(.tool-btn-primary)"))){let i=window.getComputedStyle(t).color;i&&e.add(i)}return[...e]}pillTextColors(){let e=new Set,t=Array.from(document.querySelectorAll(".top-btn, #pure-glow-pill, #entry-ritual-hint"));for(let i of t)for(let a of[i,...Array.from(i.querySelectorAll("*"))]){let o=window.getComputedStyle(a).color;o&&e.add(o)}return[...e]}applyCardGlassFloor(){let e=this.visual.backdrop_mode,t=e==="station"||e==="custom",i=this.rendererKind==="canvas2d"?ti:ei,a=t&&this.backdropLuma!==null?li(this.backdropLuma,this.cardTextColors()):i,o=Math.min(ue,Math.max(i,a));this.root.style.setProperty("--card-glass-floor",o.toFixed(3));let r=t&&this.backdropLuma!==null?bt(this.backdropLuma,this.toolbarIconColors()):mt,n=t?Math.min(ue,Math.max(ft,r)):mt;this.root.style.setProperty("--toolbar-glass-floor",n.toFixed(3));let l=t&&this.backdropLuma!==null?bt(this.backdropLuma,this.pillTextColors()):vt,f=t?Math.min(ue,Math.max(ft,l)):vt;this.root.style.setProperty("--pill-glass-floor",f.toFixed(3))}syncStations(e){this.stations=e,this.renderStationList()}syncState(e){let t=this.state,i=t?.station_id;this.state=e,this.localPureGlow=e.pure_glow,this.syncPureGlowChrome(),this.visual={...e.visual},this.visualSlots=(e.visual_slots??[]).slice(0,3),this.lampColor=e.lamp_color||"amber",this.lampMode=e.lamp_mode||"audio";let a=De(e.locale);(a!==this.locale||!t)&&this.applyLanguage(a),this.root.dataset.reducedMotion=e.reduced_motion?"true":"false",this.root.dataset.pureGlow=e.pure_glow?"true":"false",this.root.dataset.lampColor=e.lamp_color||"amber",this.root.dataset.scene=e.visual.scene||"auto",this.root.style.setProperty("--card-glass-alpha",String(U(e.visual.glass_opacity,0,1))),this.applyCardGlassFloor(),this.pureGlowPill.hidden=!e.pure_glow,this.btnBackReader.hidden=!e.can_back_to_reader,this.btnBackShelf.hidden=e.can_back_to_reader,this.btnToggleSidebar.setAttribute("aria-pressed",String(e.sidebar_hidden)),this.btnPureGlow.setAttribute("aria-pressed",String(e.pure_glow)),this.btnPlayPause.setAttribute("aria-pressed",String(e.playing&&!e.paused));let o=z(this.locale),r=e.playing&&!e.paused;this.btnPlayPause.setAttribute("aria-label",r?o.pause:o.play),this.btnPlayPause.title=r?o.pause:o.play;let n=e.sidebar_hidden?o.showSidebar:o.hideSidebar;this.btnToggleSidebar.setAttribute("aria-label",n),this.btnToggleSidebar.title=n;let l=this.btnToggleSidebar.querySelector(".btn-text");if(l&&l.textContent!==n&&(l.textContent=n),typeof e.sleep_remaining_secs=="number"&&e.sleep_remaining_secs>0){let p=Math.max(1,Math.ceil(e.sleep_remaining_secs/60));this.sleepLabel.textContent=o.sleepRemaining(p),this.btnSleepTimer.setAttribute("aria-pressed","true")}else this.sleepLabel.textContent=o.sleepOff,this.btnSleepTimer.setAttribute("aria-pressed","false");let m=!!this.stations.find(p=>p.id===e.station_id)?.is_favorite;this.btnFavorite.setAttribute("aria-pressed",String(m)),this.btnFavorite.setAttribute("aria-label",m?o.favoriteRemove:o.favoriteAdd),this.btnFavorite.title=m?o.favoriteRemove:o.favoriteAdd,this.stationFreq.textContent=`${e.frequency_mhz.toFixed(1)} MHz`,this.stationName.textContent=e.station_name||o.noStationSelected;let u=!!e.current_line&&!e.fallback_offline;u&&!this.lyricHold&&this.syncLyricLine(e.current_line),this.syncLyricReason(e,u),this.nowPlayingTitle.textContent=e.now_playing_title||"",this.sourceHint.textContent=e.source_hint||"",this.streamMeta.textContent=e.stream_meta||"",this.streamMeta.hidden=!e.stream_meta;let v=this.resolveStatusBadge(e);this.statusBadge.textContent=v,this.statusBadge.hidden=v.length===0,this.dialCommittedMhz=he(e.frequency_mhz),!this.dialDragging&&!this.dialWheelPending&&(this.previewMhz=this.dialCommittedMhz,this.renderFmDial(this.previewMhz));let c=U(e.volume,.05,1);this.muted=e.muted===!0,this.applyMuteChrome(),this.muted?this.showMutedVolume():(this.volumeSlider.value=c.toFixed(2),this.volumeReadout.textContent=`${Math.round(c*100)}%`,this.syncVolumeValueText(c)),this.syncSleepHint(e),this.syncVisualControls(e.visual,this.lampColor,this.lampMode,!!e.custom_bg_url),this.syncParamLabels(),this.renderVisualSlots(),this.syncRangeVisuals(),this.renderStationList(),this.syncFont(e.font_url,e.font_family),this.entryRitualDone||this.maybeRunFirstEntryRitual(e),i&&i!==e.station_id&&(this.callbacks.onScatter(),this.announce(z(this.locale).announcedStationLocked(e.frequency_mhz.toFixed(1),e.station_name))),requestAnimationFrame(()=>this.reportTextRect())}showToast(e,t){let i=document.createElement("div");i.className="radio-toast",i.dataset.error=t?"true":"false",i.setAttribute("role",t?"alert":"status"),i.textContent=e,this.toastRegion.appendChild(i),window.setTimeout(()=>{i.remove()},t?4800:3200)}isFrozen(){return this.frozen}destroy(){this.topIdleTimer!==void 0&&clearTimeout(this.topIdleTimer),this.visualThrottleTimer!==void 0&&clearTimeout(this.visualThrottleTimer),this.clockTimer!==void 0&&clearInterval(this.clockTimer),this.lyricTimer!==void 0&&clearTimeout(this.lyricTimer),this.dialHintTimer!==void 0&&clearTimeout(this.dialHintTimer),this.dialWheelTimer!==void 0&&clearTimeout(this.dialWheelTimer),this.lyricTimer=void 0,this.dialHintTimer=void 0,this.dialWheelTimer=void 0,this.backdropLumaObserver?.disconnect(),this.backdropLumaObserver=null;for(let e of this.entryRitualTimers)clearTimeout(e);this.entryRitualTimers=[],this.glass?.destroy(),this.glass=null}resolveStatusBadge(e){let t=z(this.locale);return this.frozen?t.statusFrozen:e.tuning?t.statusTuning:e.connecting?t.statusConnecting:e.fallback_offline?t.statusOffline:e.host_speaking?t.statusHostSpeaking:e.paused||!e.playing?t.statusPaused:""}applyLanguage(e){this.locale=ct(this.root,e);let t=z(this.locale);this.topBar.setAttribute("aria-label",t.topBarLabel),this.rightToolbar.setAttribute("aria-label",t.toolbarLabel),document.getElementById("lyric-stage")?.setAttribute("aria-label",t.stageLabel),document.getElementById("fm-ribbon")?.setAttribute("aria-label",t.fmRibbonLabel),this.fmDial.setAttribute("aria-label",t.fmSliderLabel),this.volumeSlider.setAttribute("aria-label",t.volumeLabel),this.applyMuteChrome();for(let o of Array.from(document.querySelectorAll("[data-i18n-text]"))){let r=o.dataset.i18nText;if(!r)continue;let n=t[r];if(typeof n=="string"){let l=o.querySelector(".btn-text");l?l.textContent=n:o.textContent=n}}for(let o of Array.from(document.querySelectorAll("[data-i18n-aria]"))){let r=o.dataset.i18nAria;if(!r)continue;let n=t[r];typeof n=="string"&&o.setAttribute("aria-label",n)}for(let o of Array.from(document.querySelectorAll("[data-i18n-title]"))){let r=o.dataset.i18nTitle;if(!r)continue;let n=t[r];typeof n=="string"&&o.setAttribute("title",n)}for(let o of Array.from(document.querySelectorAll("[data-shortcut]"))){let r=o.dataset.shortcut;if(!r)continue;let n=o.getAttribute("title");n&&o.setAttribute("title",`${n}\uFF08${r}\uFF09`);let l=o.getAttribute("aria-label");l&&o.setAttribute("aria-label",`${l}\uFF08${r}\uFF09`)}this.slotNameInput.placeholder=t.visualSlotNamePlaceholder;let i=J[this.locale]??J["zh-CN"],a=this.btnLyricHold.querySelector(".switch-text");a&&(a.textContent=i.lyricHold),this.updateFreezeButtonLabel(),this.syncParamLabels(),this.renderVisualSlots(),this.state&&(this.syncSleepHint(this.state),this.syncLyricReason(this.state,!!this.state.current_line&&!this.state.fallback_offline))}resolvedScene(){return le(this.visual.scene||"auto",this.state?.station_id??"lofi-rain")}syncParamLabels(){let e=z(this.locale),t=this.resolvedScene(),i=t==="rain_glass"?"rain":Se.includes(t)?"cloud":"base";for(let a of Array.from(document.querySelectorAll("[data-i18n-rain]"))){let o=i==="rain"?a.dataset.i18nRain:i==="cloud"?a.dataset.i18nCloud:a.dataset.i18nText;if(!o)continue;let r=e[o];typeof r=="string"&&(a.textContent=r)}}updateFreezeButtonLabel(){let e=z(this.locale),t=this.frozen?e.unfreezeFrame:e.freezeFrame,i=this.btnFreeze.querySelector(".btn-text");i&&(i.textContent=t),this.btnFreeze.title=t,this.btnFreeze.setAttribute("aria-pressed",String(this.frozen))}async syncFont(e,t){let i=++this.fontLoadGen;if(e&&e!==this.loadedFontUrl)try{let o="GlowRadioEditorial",r=new FontFace(o,`url("${e}")`);if(await r.load(),i!==this.fontLoadGen)return;document.fonts.add(r),this.loadedFontUrl=e,this.loadedFontFamily=o}catch{if(i!==this.fontLoadGen)return;this.loadedFontFamily=null}else e||(this.loadedFontUrl=null,this.loadedFontFamily=null);if(i!==this.fontLoadGen)return;let a=di(t,this.loadedFontFamily??void 0);this.root.style.setProperty("--font-editorial",a)}syncVisualControls(e,t,i,a){for(let o of this.sceneButtons)o.setAttribute("aria-pressed",String(o.dataset.scene===e.scene));for(let o of this.moodButtons)o.setAttribute("aria-pressed",String(o.dataset.mood===e.mood_preset));for(let o of this.lampColorButtons)o.setAttribute("aria-pressed",String(o.dataset.lampColor===t));for(let o of this.lampModeButtons)o.setAttribute("aria-pressed",String(o.dataset.lampMode===i));for(let o of this.backdropButtons)o.setAttribute("aria-pressed",String(o.dataset.backdropMode===e.backdrop_mode));this.btnClearBackdrop.hidden=!a;for(let o of this.paramSliders){let r=o.dataset.param;if(!r)continue;let n=Number(e[r]);if(Number.isFinite(n)){o.value=n.toFixed(2);let l=document.querySelector(`output[for="${o.id}"]`);l&&(l.textContent=`${Math.round(n*100)}%`)}}}syncRangeVisuals(){for(let e of Array.from(document.querySelectorAll('input[type="range"]'))){let t=Number(e.min||0),i=Number(e.max||1),a=Number(e.value||0),o=i>t?U((a-t)/(i-t)*100,0,100):0;e.style.setProperty("--slider-progress",`${o.toFixed(1)}%`)}}syncLyricLine(e){if(e!==this.lastLyricText){if(this.lastLyricText=e,this.frozen){this.pendingLyricText=null,this.lyricTimer!==void 0&&(clearTimeout(this.lyricTimer),this.lyricTimer=void 0),this.lyricLine.textContent=e;return}this.pendingLyricText=e,this.lyricTimer===void 0&&(this.lyricTimer=window.setTimeout(()=>{this.lyricTimer=void 0;let t=this.pendingLyricText;this.pendingLyricText=null,t!==null&&(this.lyricLine.textContent=t)},jt))}}applyLyricHoldState(){this.btnLyricHold.setAttribute("aria-checked",String(this.lyricHold)),this.lyricLine.setAttribute("aria-live",this.lyricHold?"off":"polite"),this.lyricHold&&this.lyricTimer!==void 0&&(clearTimeout(this.lyricTimer),this.lyricTimer=void 0,this.pendingLyricText=null,this.lastLyricText=this.lyricLine.textContent??"")}syncLyricReason(e,t){let i=J[this.locale]??J["zh-CN"],a="";e.fallback_offline?a=i.lyricReasonOffline:t?this.lyricHold&&(a=i.lyricHoldOn):a=i.lyricReasonEmpty,a!==this.lastLyricReason&&(this.lastLyricReason=a,this.lyricReason.textContent=a,this.lyricReason.hidden=a.length===0)}syncSleepHint(e){let t=typeof e.sleep_remaining_secs=="number"?e.sleep_remaining_secs:0,i=t>0&&t<=Qt,a=i?z(this.locale).sleepEndingHint:"";a!==this.sleepHintText&&(this.sleepHintText=a,this.sleepHint.textContent=a),i!==this.sleepHintShown&&(this.sleepHintShown=i,this.sleepHint.dataset.visible=i?"true":"false",this.sleepHintExtend.hidden=!i),i&&this.positionSleepHintExtend()}positionSleepHintExtend(){let e=this.sleepHint.getBoundingClientRect();e.height<=0||(this.sleepHintExtend.style.insetBlockStart=`${Math.round(e.bottom+8)}px`)}syncVolumeValueText(e){this.volumeSlider.setAttribute("aria-valuetext",`${Math.round(e*100)}%`)}syncPureGlowChrome(){let e=this.localPureGlow;this.topBar.toggleAttribute("inert",e),this.rightToolbar.toggleAttribute("inert",e),this.fmRibbon.toggleAttribute("inert",e)}emitAction(e){this.callbacks.onEmit({kind:"action",action:e})}bindSleepHintExtend(){this.sleepHintExtend.addEventListener("click",()=>{this.callbacks.onEmit({kind:"action",action:{extend_sleep_timer:{minutes:Yt}}})})}bindActions(){this.btnBackShelf.addEventListener("click",()=>this.emitAction("back_to_shelf")),this.btnBackReader.addEventListener("click",()=>this.emitAction("back_to_reader")),this.btnToggleSidebar.addEventListener("click",()=>this.emitAction("toggle_sidebar")),this.btnSleepTimer.addEventListener("click",()=>this.emitAction("cycle_sleep_timer")),this.btnFreeze.addEventListener("click",()=>{if(this.frozen=!this.frozen,this.updateFreezeButtonLabel(),this.applyFrozenState(),this.callbacks.onLocalFreezeChange(this.frozen),this.state){let i=this.resolveStatusBadge(this.state);this.statusBadge.textContent=i,this.statusBadge.hidden=i.length===0}let t=z(this.locale);this.announce(this.frozen?t.announcedFrozen:t.announcedUnfrozen)});let e=()=>{this.localPureGlow=!this.localPureGlow,this.root.dataset.pureGlow=this.localPureGlow?"true":"false",this.pureGlowPill.hidden=!this.localPureGlow,this.btnPureGlow.setAttribute("aria-pressed",String(this.localPureGlow)),this.syncPureGlowChrome(),this.reportTextRect(),this.emitAction("toggle_pure_glow");let t=z(this.locale);this.announce(this.localPureGlow?t.announcedPureGlowOn:t.announcedPureGlowOff)};this.btnPureGlow.addEventListener("click",e),this.btnExitPureGlow.addEventListener("click",e),this.btnFavorite.addEventListener("click",()=>{let t=this.state?.station_id;t&&this.callbacks.onEmit({kind:"toggle_favorite",station_id:t})}),this.btnPlayPause.addEventListener("click",()=>this.emitAction("toggle_play")),this.btnPrevStation.addEventListener("click",()=>this.emitAction("prev_station")),this.btnNextStation.addEventListener("click",()=>this.emitAction("next_station")),this.btnNextSegment.addEventListener("click",()=>this.emitAction("next_segment")),this.btnSaveJournal.addEventListener("click",()=>this.emitAction("save_line_to_journal")),this.btnExploreDrawer.addEventListener("click",()=>this.emitAction("open_explore_drawer")),this.btnOpenExploreFromList.addEventListener("click",()=>{this.closePopover(this.stationPopover),this.emitAction("open_explore_drawer")}),this.btnPalette.addEventListener("click",()=>this.emitAction("open_palette")),this.btnPickBackdrop.addEventListener("click",()=>this.emitAction("pick_custom_backdrop")),this.btnClearBackdrop.addEventListener("click",()=>this.emitAction("clear_custom_backdrop"));for(let t of this.sceneButtons)t.addEventListener("click",()=>{let i=t.dataset.scene;i&&(this.visual={...this.visual,scene:i},this.root.dataset.scene=i,this.syncParamLabels(),this.applyVisualUpdate(!0))});for(let t of this.moodButtons)t.addEventListener("click",()=>{let i=t.dataset.mood;if(!i||!(i in pt))return;let a=pt[i];this.visual={...this.visual,mood_preset:i,reactivity:a.reactivity,camera_motion:a.camera_motion},this.applyVisualUpdate(!0)});for(let t of this.lampColorButtons)t.addEventListener("click",()=>{let i=t.dataset.lampColor;if(i){this.lampColor=i,this.root.dataset.lampColor=i,this.applyCardGlassFloor();for(let a of this.lampColorButtons)a.setAttribute("aria-pressed",String(a===t));this.callbacks.onLocalLampChange(i,void 0),this.callbacks.onEmit({kind:"set_lamp",color:i})}});for(let t of this.lampModeButtons)t.addEventListener("click",()=>{let i=t.dataset.lampMode;if(i){this.lampMode=i;for(let a of this.lampModeButtons)a.setAttribute("aria-pressed",String(a===t));this.callbacks.onLocalLampChange(void 0,i),this.callbacks.onEmit({kind:"set_lamp",mode:i})}});for(let t of this.backdropButtons)t.addEventListener("click",()=>{let i=t.dataset.backdropMode;i&&(this.visual={...this.visual,backdrop_mode:i},this.applyVisualUpdate(!0))});for(let t of this.glassButtons)t.addEventListener("click",()=>{let i=t.dataset.glass;!i||i==="dispersion"&&(!this.glass?.supported||this.autoSoftGlass)||(this.glassMode=i,this.saveFxPrefs(),this.applyGlassMode())});for(let t of this.densityButtons)t.addEventListener("click",()=>{let i=t.dataset.density;!i||!(i in yt)||(this.densityMode=i,this.saveFxPrefs(),this.applyDensityMode())});for(let t of this.slotApplyButtons)t.addEventListener("click",()=>{let i=Number(t.dataset.slotApply),a=Number.isInteger(i)?this.visualSlots[i]:void 0;a&&(this.lampColor=a.lamp_color,this.lampMode=a.lamp_mode,this.visual={...a.params},this.root.dataset.lampColor=this.lampColor,this.root.dataset.scene=this.visual.scene||"auto",this.root.style.setProperty("--card-glass-alpha",String(U(this.visual.glass_opacity,0,1))),this.applyCardGlassFloor(),this.syncVisualControls(this.visual,this.lampColor,this.lampMode,!!this.state?.custom_bg_url),this.syncParamLabels(),this.syncRangeVisuals(),this.renderVisualSlots(),this.callbacks.onLocalLampChange(this.lampColor,this.lampMode),this.callbacks.onLocalVisualChange({...this.visual}),this.callbacks.onEmit({kind:"apply_visual_slot",index:i}),this.announce(z(this.locale).visualSlotApply(a.name)))});for(let t of this.slotSaveButtons)t.addEventListener("click",()=>{let i=Number(t.dataset.slotSave);if(!Number.isInteger(i)||i<0||i>2)return;let a=Math.min(i,this.visualSlots.length),o=z(this.locale),r=this.slotNameInput.value.replace(/[\u0000-\u001f\u007f]/g,"").trim(),n=o.visualSlotDefaultName(a,this.sceneLabelFor(this.visual.scene)),l=Array.from(r||n).slice(0,40).join("");this.slotNameInput.value="";let f={name:l,lamp_color:this.lampColor,lamp_mode:this.lampMode,params:{...this.visual}},m=[...this.visualSlots];a<m.length?m[a]=f:m.push(f),this.visualSlots=m.slice(0,3),this.renderVisualSlots(),this.callbacks.onEmit({kind:"save_visual_slot",index:a,name:l}),this.announce(o.visualSlotSavedNotice(l))});this.btnDismissEntryHint.addEventListener("click",()=>this.dismissEntryHint()),this.btnMute.addEventListener("click",()=>this.toggleMuted()),this.btnLyricHold.addEventListener("click",()=>{if(this.lyricHold=!this.lyricHold,this.saveFxPrefs(),this.applyLyricHoldState(),!this.state)return;let t=!!this.state.current_line&&!this.state.fallback_offline;!this.lyricHold&&t&&this.syncLyricLine(this.state.current_line),this.syncLyricReason(this.state,t)})}sceneLabelFor(e){let t=z(this.locale);switch(e){case"rain_glass":return t.sceneRainGlass;case"dust_particles":return t.sceneDustParticles;case"cover_mosaic":return t.sceneCoverMosaic;case"star_river":return t.sceneStarRiver;case"eclipse_halo":return t.sceneEclipseHalo;case"neon_drizzle":return t.sceneNeonDrizzle;case"prism_flock":return t.scenePrismFlock;case"abyssal_bloom":return t.sceneAbyssalBloom;case"sonic_topography":return t.sceneSonicTopography;case"vinyl_orbit":return t.sceneVinylOrbit;case"tunnel_drum":return t.sceneTunnelDrum;case"planet":return t.scenePlanet;case"pure_glass":return t.scenePureGlass;case"hearth_ember":return t.sceneHearthEmber;case"moonlit_caustics":return t.sceneMoonlitCaustics;case"aurora_veil":return t.sceneAuroraVeil;case"firefly_glade":return t.sceneFireflyGlade;case"mist_shafts":return t.sceneMistShafts;case"snowfall_hush":return t.sceneSnowfallHush;case"ink_wash_hills":return t.sceneInkWashHills;case"tide_lull":return t.sceneTideLull;case"jellyfish_drift":return t.sceneJellyfishDrift;case"sakura_drift":return t.sceneSakuraDrift;case"leaf_shadows":return t.sceneLeafShadows;case"tea_steam":return t.sceneTeaSteam;case"candle_screen":return t.sceneCandleScreen;default:return t.sceneAuto}}lampLabelFor(e){let t=z(this.locale);switch(e){case"ember":return t.lampEmber;case"starry":return t.lampStarry;case"rose":return t.lampRose;default:return t.lampAmber}}matchesVisualSlot(e){return e.lamp_color===this.lampColor&&e.lamp_mode===this.lampMode&&e.params.scene===this.visual.scene&&e.params.backdrop_mode===this.visual.backdrop_mode&&Math.abs(e.params.intensity-this.visual.intensity)<.015&&Math.abs(e.params.mist-this.visual.mist)<.015&&Math.abs(e.params.refraction-this.visual.refraction)<.015&&Math.abs(e.params.reactivity-this.visual.reactivity)<.015&&Math.abs(e.params.camera_motion-this.visual.camera_motion)<.015&&Math.abs(e.params.glass_opacity-this.visual.glass_opacity)<.015}renderVisualSlots(){let e=z(this.locale);for(let t=0;t<3;t++){let i=this.slotApplyButtons[t],a=this.slotSaveButtons[t],o=this.visualSlots[t];if(i){let r=i.querySelector(".slot-title"),n=i.querySelector(".slot-sub");if(o){i.disabled=!1,r&&(r.textContent=o.name),n&&(n.textContent=`${this.sceneLabelFor(o.params.scene)}, ${this.lampLabelFor(o.lamp_color)}`),i.setAttribute("aria-pressed",String(this.matchesVisualSlot(o)));let l=e.visualSlotApply(o.name);i.setAttribute("aria-label",l),i.title=l}else i.disabled=!0,r&&(r.textContent=e.visualSlotEmpty),n&&(n.textContent=""),i.setAttribute("aria-pressed","false"),i.removeAttribute("aria-label"),i.removeAttribute("title")}if(a){let r=Math.min(t,this.visualSlots.length),n=e.visualSlotSave(r);a.setAttribute("aria-label",n),a.title=n}}}initStaggerFallback(){if(window.CSS?.supports?.("animation-delay: calc(sibling-index() * 0.1s)"))return;Array.from(this.rightToolbar.querySelectorAll(".tool-btn")).forEach((t,i)=>{t.style.setProperty("--sibling-index",String(i))})}maybeRunFirstEntryRitual(e){this.entryRitualDone=!0;let t=typeof window.matchMedia=="function"&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;if(e.reduced_motion||t)return;try{if(window.sessionStorage.getItem("glowRadioEntryDone")==="1")return;window.sessionStorage.setItem("glowRadioEntryDone","1")}catch{}let i=he(e.frequency_mhz);this.fmNeedle.classList.remove("fm-needle-sweep"),this.fmNeedle.style.setProperty("--needle-ratio","0"),this.fmNeedle.offsetWidth,this.fmNeedle.classList.add("fm-needle-sweep"),requestAnimationFrame(()=>{this.renderFmDial(i)}),this.entryRitualTimers.push(window.setTimeout(()=>{this.fmNeedle.classList.remove("fm-needle-sweep")},1260)),this.root.dataset.entryRitual="true",this.entryRitualTimers.push(window.setTimeout(()=>{delete this.root.dataset.entryRitual},680)),this.entryRitualHint.hidden=!1,requestAnimationFrame(()=>{this.entryRitualHint.dataset.visible="true",this.entryRitualTimers.push(window.setTimeout(()=>{this.dismissEntryHint()},5e3))})}dismissEntryHint(){this.entryRitualHint.hidden||(this.entryRitualHint.dataset.visible="false",this.entryRitualTimers.push(window.setTimeout(()=>{this.entryRitualHint.hidden=!0},200)))}applyVisualUpdate(e){if(this.syncVisualControls(this.visual,this.lampColor,this.lampMode,!!this.state?.custom_bg_url),this.renderVisualSlots(),this.syncRangeVisuals(),this.root.style.setProperty("--card-glass-alpha",String(U(this.visual.glass_opacity,0,1))),this.applyCardGlassFloor(),this.callbacks.onLocalVisualChange({...this.visual}),e){this.visualThrottleTimer!==void 0&&(clearTimeout(this.visualThrottleTimer),this.visualThrottleTimer=void 0),this.pendingVisualEmit=!1,this.callbacks.onEmit({kind:"update_visual",params:{...this.visual}});return}this.pendingVisualEmit=!0,this.visualThrottleTimer===void 0&&(this.visualThrottleTimer=window.setTimeout(()=>{this.visualThrottleTimer=void 0,this.pendingVisualEmit&&(this.pendingVisualEmit=!1,this.callbacks.onEmit({kind:"update_visual",params:{...this.visual}}))},60))}bindSliders(){for(let e of this.paramSliders){let t=e.dataset.param;t&&(e.addEventListener("input",()=>{let i=U(Number(e.value),0,1),a={...this.visual,[t]:i};(t==="reactivity"||t==="camera_motion")&&(a.mood_preset="custom"),this.visual=a,this.applyVisualUpdate(!1)}),e.addEventListener("change",()=>{let i=U(Number(e.value),0,1),a={...this.visual,[t]:i};(t==="reactivity"||t==="camera_motion")&&(a.mood_preset="custom"),this.visual=a,this.applyVisualUpdate(!0)}))}this.volumeSlider.addEventListener("input",()=>{let e=U(Number(this.volumeSlider.value),.05,1);this.volumeReadout.textContent=`${Math.round(e*100)}%`,this.syncVolumeValueText(e),this.syncRangeVisuals()}),this.volumeSlider.addEventListener("change",()=>{let e=U(Number(this.volumeSlider.value),.05,1);this.muted&&(this.muted=!1,this.applyMuteChrome()),this.callbacks.onEmit({kind:"set_volume",volume:e})})}bindToolbarFocusgroupFallback(){if("focusGroup"in HTMLElement.prototype)return;let e=()=>Array.from(this.rightToolbar.querySelectorAll("button")).filter(i=>!i.hidden&&!i.disabled);e().forEach((i,a)=>{i.tabIndex=a===0?0:-1}),this.rightToolbar.addEventListener("focusin",i=>{let a=i.target;if(!(a instanceof HTMLButtonElement))return;let o=e();if(o.includes(a))for(let r of o)r.tabIndex=r===a?0:-1}),this.rightToolbar.addEventListener("keydown",i=>{let a=e();if(a.length===0)return;let o=document.activeElement instanceof HTMLButtonElement?document.activeElement:a[0],r=a.indexOf(o);if(r<0)return;let n=null;if(i.key==="ArrowDown"?n=(r+1)%a.length:i.key==="ArrowUp"?n=(r-1+a.length)%a.length:i.key==="Home"?n=0:i.key==="End"&&(n=a.length-1),n!==null){i.preventDefault();let l=a[n];for(let f of a)f.tabIndex=f===l?0:-1;l.focus()}})}supportsTopLayerExit(){return!!(window.CSS?.supports?.("overlay","auto")&&window.CSS?.supports?.("transition-behavior","allow-discrete"))}async closePopover(e){if(e.matches(":popover-open")){if(!this.supportsTopLayerExit()){e.setAttribute("data-closing","");let t=e.getAnimations({subtree:!0});t.length>0&&await Promise.race([Promise.allSettled(t.map(i=>i.finished)),new Promise(i=>window.setTimeout(i,400))]),e.removeAttribute("data-closing")}try{e.matches(":popover-open")&&e.hidePopover()}catch{}}}bindPopovers(){this.btnCloseFx.addEventListener("click",()=>{this.closePopover(this.fxPopover)}),this.btnCloseStations.addEventListener("click",()=>{this.closePopover(this.stationPopover)});let e=(t,i,a)=>{t.addEventListener("toggle",o=>{let r=o.newState==="open";i.setAttribute("aria-expanded",String(r));let n=z(this.locale),l=n[a];this.announce(r?n.announcedPanelOpened(l):n.announcedPanelClosed(l))})};e(this.fxPopover,this.btnFxConsole,"fxConsole"),e(this.stationPopover,this.btnStationList,"stationSwitcher")}renderStationList(){this.stationList.replaceChildren();let e=z(this.locale);if(this.stations.length===0){let i=document.createElement("div");i.className="station-empty",i.textContent=e.stationsEmpty,this.stationList.appendChild(i);return}let t=this.state?.station_id;for(let i of this.stations){let a=document.createElement("button");a.type="button",a.className="station-item",a.setAttribute("role","option"),a.setAttribute("aria-selected",String(i.id===t));let o=document.createElement("span");o.className="station-item-main";let r=document.createElement("span");r.className="station-item-title",r.textContent=i.name;let n=document.createElement("span");n.className="station-item-sub",n.textContent=i.subtitle||i.mood_line,o.append(r,n);let l=document.createElement("span");l.className="station-item-freq",l.textContent=`${i.frequency_mhz.toFixed(1)} MHz`,a.append(o,l),a.addEventListener("click",()=>{this.callbacks.onEmit({kind:"tune_station",station_id:i.id}),this.closePopover(this.stationPopover)}),this.stationList.appendChild(a)}}renderFmDial(e){let t=U((e-ne)/(be-ne),0,1);this.fmNeedle.style.setProperty("--needle-ratio",t.toFixed(4));let i=`${e.toFixed(1)} MHz`;this.fmReadout.textContent=i,this.fmDial.setAttribute("aria-valuenow",e.toFixed(1));let a=this.nearestStation(e);this.fmDial.setAttribute("aria-valuetext",a?z(this.locale).dialValueWithStation(e.toFixed(1),a.name):i)}nearestStation(e){let t,i=Number.POSITIVE_INFINITY;for(let a of this.stations){let o=Math.abs(a.frequency_mhz-e);o<i&&(i=o,t=a)}return i<=.6?t:void 0}stepStation(e){if(this.stations.length===0)return null;let t=[...new Set(this.stations.map(a=>a.frequency_mhz))].sort((a,o)=>a-o);return e>0?t.find(o=>o>this.previewMhz+.05)??t[t.length-1]:[...t].reverse().find(a=>a<this.previewMhz-.05)??t[0]}mhzFromDragDelta(e){let t=this.fmDial.getBoundingClientRect();if(t.width<=1)return this.previewMhz;let i=(e-this.dialDragStartX)/t.width*(be-ne);return he(this.dialDragStartMhz+i)}commitDialPreview(){this.previewMhz!==this.dialCommittedMhz&&(this.dialCommittedMhz=this.previewMhz,this.callbacks.onEmit({kind:"tune_mhz",mhz:this.previewMhz}))}bindFmDial(){this.fmDial.addEventListener("pointerdown",t=>{t.button===0&&(this.dismissDialHint(),this.activeDialPointerId=t.pointerId,this.dialDragging=!0,this.fmDial.setPointerCapture(t.pointerId),this.dialDragStartX=t.clientX,this.dialDragStartMhz=this.previewMhz)}),this.fmDial.addEventListener("pointermove",t=>{!this.dialDragging||t.pointerId!==this.activeDialPointerId||(this.previewMhz=this.mhzFromDragDelta(t.clientX),this.renderFmDial(this.previewMhz))});let e=(t,i)=>{!this.dialDragging||t.pointerId!==this.activeDialPointerId||(this.dialDragging=!1,this.activeDialPointerId=null,this.fmDial.hasPointerCapture(t.pointerId)&&this.fmDial.releasePointerCapture(t.pointerId),i&&(this.previewMhz=this.mhzFromDragDelta(t.clientX),this.renderFmDial(this.previewMhz),this.commitDialPreview()))};this.fmDial.addEventListener("pointerup",t=>e(t,!0)),this.fmDial.addEventListener("pointercancel",t=>e(t,!1)),this.fmDial.addEventListener("keydown",t=>{let i=0,a=null;switch(t.key){case"ArrowLeft":case"ArrowDown":i=-.1;break;case"ArrowRight":case"ArrowUp":i=.1;break;case"PageDown":{let o=this.stepStation(-1);o!==null?a=o:i=-1;break}case"PageUp":{let o=this.stepStation(1);o!==null?a=o:i=1;break}case"Home":a=ne;break;case"End":a=be;break;default:return}t.preventDefault(),this.previewMhz=a!==null?a:he(this.previewMhz+i),this.renderFmDial(this.previewMhz),this.lastDialKeyChanged=!0,this.dismissDialHint()}),this.fmDial.addEventListener("keyup",()=>{this.lastDialKeyChanged&&(this.lastDialKeyChanged=!1,this.commitDialPreview())}),this.fmDial.addEventListener("wheel",t=>{t.preventDefault();let i=t.deltaY>0||t.deltaX>0?.2:-.2;this.previewMhz=he(this.previewMhz+i),this.renderFmDial(this.previewMhz),this.dismissDialHint(),this.dialWheelPending=!0,this.dialWheelTimer!==void 0&&clearTimeout(this.dialWheelTimer),this.dialWheelTimer=window.setTimeout(()=>{this.dialWheelTimer=void 0,this.dialWheelPending=!1,this.commitDialPreview()},oi)},{passive:!1})}bindDialHint(){this.fmDial.addEventListener("focus",()=>{this.dialHintDismissed||this.showDialHint()}),this.fmDial.addEventListener("blur",()=>this.hideDialHint())}showDialHint(){this.dialHintTimer!==void 0&&(clearTimeout(this.dialHintTimer),this.dialHintTimer=void 0),this.dialHintWanted=!0,this.fmDialHint.hidden=!1,requestAnimationFrame(()=>{this.dialHintWanted&&(this.fmDialHint.dataset.visible="true")})}hideDialHint(){this.dialHintWanted=!1,!this.fmDialHint.hidden&&(this.fmDialHint.dataset.visible="false",this.dialHintTimer!==void 0&&clearTimeout(this.dialHintTimer),this.dialHintTimer=window.setTimeout(()=>{this.dialHintTimer=void 0,this.dialHintWanted||(this.fmDialHint.hidden=!0)},Jt))}dismissDialHint(){this.dialHintDismissed=!0,this.hideDialHint()}bindTopIdle(){let e=()=>{this.root.dataset.topIdle="false",this.topIdleTimer!==void 0&&clearTimeout(this.topIdleTimer),this.topIdleTimer=window.setTimeout(()=>{let t=this.fxPopover.matches(":popover-open")||this.stationPopover.matches(":popover-open"),i=this.topBar.contains(document.activeElement);!t&&!i&&(this.root.dataset.topIdle="true")},4e3)};window.addEventListener("pointermove",e,{passive:!0}),window.addEventListener("pointerdown",e,{passive:!0}),window.addEventListener("keydown",e,{passive:!0}),this.topBar.addEventListener("focusin",e),e()}bindTextRectObserver(){new ResizeObserver(()=>this.reportTextRect()).observe(this.lyricCard),window.addEventListener("resize",()=>this.reportTextRect())}reportTextRect(){if(this.localPureGlow){this.callbacks.onTextRectChange({x:0,y:0,w:0,h:0});return}let e=this.lyricCard.getBoundingClientRect(),t=Math.max(1,window.innerWidth),i=Math.max(1,window.innerHeight);if(e.width<=0||e.height<=0){this.callbacks.onTextRectChange({x:0,y:0,w:0,h:0});return}let a=U(e.left/t,0,1),o=U(1-e.bottom/i,0,1),r=U(e.width/t,0,1-a),n=U(e.height/i,0,1-o);this.callbacks.onTextRectChange({x:a,y:o,w:r,h:n})}bindGlobalShortcuts(){window.addEventListener("keydown",t=>{let i=t.target,a=i instanceof HTMLInputElement||i instanceof HTMLTextAreaElement||!!i?.isContentEditable;if(t.key==="Escape"){if(this.entryRitualHint.hidden||this.dismissEntryHint(),this.fxPopover.matches(":popover-open")){t.preventDefault(),this.closePopover(this.fxPopover);return}if(this.stationPopover.matches(":popover-open")){t.preventDefault(),this.closePopover(this.stationPopover);return}if(this.localPureGlow){t.preventDefault(),this.btnExitPureGlow.click();return}this.emitAction("escape");return}if((t.ctrlKey||t.metaKey)&&!t.altKey&&!t.shiftKey&&t.key.toLowerCase()==="k"){t.preventDefault(),this.emitAction("open_palette");return}if(a)return;if((t.key==="p"||t.key==="P")&&!t.ctrlKey&&!t.metaKey&&!t.altKey){t.preventDefault(),this.btnPureGlow.click();return}if((t.key==="m"||t.key==="M")&&!t.ctrlKey&&!t.metaKey&&!t.altKey){t.preventDefault(),this.toggleMuted();return}if(!t.ctrlKey&&!t.metaKey&&!t.altKey&&(t.key==="["||t.key==="]")){t.preventDefault(),this.cycleScene(t.key==="]"?1:-1);return}if((t.key==="g"||t.key==="G")&&!t.ctrlKey&&!t.metaKey&&!t.altKey){if(!this.glass?.supported||this.autoSoftGlass&&!this.glassForced)return;t.preventDefault(),this.glassMode=this.glassMode==="dispersion"?"soft":"dispersion",this.saveFxPrefs(),this.applyGlassMode(),this.announce(z(this.locale)[this.glassMode==="dispersion"?"glassDispersion":"glassSoft"]);return}if(!(i===this.fmDial||i instanceof HTMLElement&&(this.rightToolbar.contains(i)||this.stationList.contains(i)))&&!t.ctrlKey&&!t.metaKey&&!t.altKey&&(t.key==="ArrowUp"||t.key==="ArrowDown")){t.preventDefault(),this.nudgeVolume(t.key==="ArrowUp"?gt:-gt);return}t.key===" "&&!(i instanceof HTMLButtonElement)&&i!==this.fmDial&&(t.preventDefault(),this.emitAction("toggle_play"))});let e=document.getElementById("stage-shell");e?.addEventListener("dblclick",t=>{t.target===e&&this.btnPureGlow.click()})}cycleScene(e){let t=this.sceneButtons.map(o=>o.dataset.scene).filter(o=>!!o);if(t.length===0)return;let i=t.indexOf(this.visual.scene||"auto"),a=t[(i+e+t.length)%t.length];this.visual={...this.visual,scene:a},this.root.dataset.scene=a,this.syncParamLabels(),this.applyVisualUpdate(!0),this.announce(this.sceneLabelFor(a))}updateClock(){let e=new Date,t=String(e.getHours()).padStart(2,"0"),i=String(e.getMinutes()).padStart(2,"0");this.topClock.textContent=`${t}:${i}`}nudgeVolume(e){let t=this.muted&&this.state?U(this.state.volume,.05,1):U(Number(this.volumeSlider.value),.05,1),i=U(Math.round((t+e)*100)/100,.05,1);this.volumeSlider.value=i.toFixed(2),this.volumeReadout.textContent=`${Math.round(i*100)}%`,this.syncVolumeValueText(i),this.syncRangeVisuals(),this.muted&&(this.muted=!1,this.applyMuteChrome()),this.callbacks.onEmit({kind:"set_volume",volume:i});let a=J[this.locale]??J["zh-CN"];this.announce(a.volumeAnnouncement(Math.round(i*100)))}applyMuteChrome(){let e=J[this.locale]??J["zh-CN"],t=this.muted?e.unmute:e.mute;this.btnMute.setAttribute("aria-pressed",String(this.muted)),this.btnMute.setAttribute("aria-label",t),this.btnMute.title=t,this.volumeWrap.dataset.muted=String(this.muted)}showMutedVolume(){this.volumeSlider.value=si,this.volumeReadout.textContent="0%",this.syncVolumeValueText(0)}toggleMuted(){let e=!this.muted;if(this.muted=e,this.applyMuteChrome(),e)this.showMutedVolume();else{let i=U(this.state?.volume??Number(this.volumeSlider.value),.05,1);this.volumeSlider.value=i.toFixed(2),this.volumeReadout.textContent=`${Math.round(i*100)}%`,this.syncVolumeValueText(i)}this.syncRangeVisuals(),this.emitMuted(e);let t=J[this.locale]??J["zh-CN"];this.announce(e?t.announcedMuted:t.announcedUnmuted)}emitMuted(e){this.callbacks.onEmit({kind:"set_muted",muted:e})}announce(e){e!==this.lastAnnounced&&(this.lastAnnounced=e,this.srLive.textContent=e)}};var xe=new Float32Array(35);xe[B.breath_factor]=.35;xe[B.dim_factor]=1;function ci(){if(typeof window.__GLOW_RADIO_SESSION__=="string"&&window.__GLOW_RADIO_SESSION__.length>0)return window.__GLOW_RADIO_SESSION__;let d=new URLSearchParams(window.location.search).get("session");if(d&&d.length>0)return d;let e=document.querySelector('meta[name="glow-session"]')?.content;return e&&e.length>0?e:"test"}function Tt(){let d=new URLSearchParams(window.location.search).get("particleDensity");if(!d)return;let e=Number(d);return Number.isFinite(e)&&e>0&&e<=1?e:void 0}function hi(){let d=new URLSearchParams(window.location.search).get("renderScale");if(!d)return;let e=Number(d);return Number.isFinite(e)&&e>=.25&&e<=1?e:void 0}function ui(){return new URLSearchParams(window.location.search).get("fullDensity")==="1"}function Rt(){let d=document.getElementById("radio-canvas");if(!d)return;let e=ci(),t=0,i=0,a=0,o=[],r=null,n="",l,f=h=>{h.kind==="action"&&(h.action==="pick_custom_backdrop"||h.action==="clear_custom_backdrop")?(u.releaseMedia(),n=""):h.kind==="backdrop_error"&&(n="");let T={version:1,session:e,request_id:++t,...h};if(window.ipc&&typeof window.ipc.postMessage=="function")window.ipc.postMessage(JSON.stringify(T));else{let _=window.__glowRadioEvents??(window.__glowRadioEvents=[]);_.push(T),_.length>200&&_.splice(0,_.length-200)}},m,u=dt(d,{particleDensityScale:Tt(),renderScaleLock:hi(),fullDensity:ui(),onRendererKindChange:h=>{m?.setRendererKind(h)},onBackdropError:h=>{f({kind:"backdrop_error",reason:h.slice(0,512)})}});m=new ye({onEmit:f,onLocalVisualChange:h=>{r&&(r={...r,visual:h},u.setState(r,a),g(r))},onLocalLampChange:(h,T)=>{r&&(r={...r,lamp_color:h??r.lamp_color,lamp_mode:T??r.lamp_mode},u.setState(r,a))},onLocalFreezeChange:h=>{u.setFrozen(h)},onTextRectChange:h=>{u.setTextRect(h)},onScatter:()=>{u.triggerScatter()},onQualityChange:h=>{u.setParticleDensity(h)},getDebugSnapshot:()=>u.getDebugSnapshot()});let v=Tt();v!==void 0&&u.setParticleDensity(v);let c=!1,p,y=()=>{let h=c&&!document.hidden&&u.kind==="webgl2";h&&p===void 0?p=window.setInterval(()=>{u.kind==="webgl2"&&m.setPerformancePressure(u.getRenderScale()<.8)},2e3):!h&&p!==void 0&&(window.clearInterval(p),p=void 0)};document.addEventListener("visibilitychange",y),m.setRendererKind(u.kind);let g=h=>{let T=h.visual.backdrop_mode,_=null,C=!1,A=!1;T==="fluid"||T==="pure"?(_=null,C=!1,A=!1):T==="custom"&&h.custom_bg_url?(_=h.custom_bg_url,C=!0,A=!!h.custom_bg_is_video||_.toLowerCase().endsWith(".mp4")):(_=o.find(E=>E.id===h.station_id)?.scene_url||null,C=!1,A=!1);let D=`${A?"v":C?"1":"0"}:${_??""}`;if(D===n)return;n=D;let V=H=>{let E=H instanceof Error?H.message:String(H);f({kind:"backdrop_error",reason:E.slice(0,512)})};A&&u.setBackdropVideo?u.setBackdropVideo(_).catch(V):u.setBackdropImage(_,C).catch(V)},b=()=>{u.resize(window.innerWidth,window.innerHeight,window.devicePixelRatio||1)};b(),window.addEventListener("resize",b);let S=!1,P=.5,M=.5,x=performance.now(),R=(h,T,_)=>{let C=Math.max(1,window.innerWidth),A=Math.max(1,window.innerHeight),D=Math.min(1,Math.max(0,h/C)),V=Math.min(1,Math.max(0,1-T/A)),H=performance.now(),E=Math.max(1,H-x)/1e3,k=Math.hypot(D-P,V-M),L=Math.min(10,k/E);P=D,M=V,x=H,u.setPointer(D,V,_,L)},w=document.getElementById("stage-shell")??d;w.addEventListener("pointerdown",h=>{(h.target===w||h.target===d)&&(S=!0,R(h.clientX,h.clientY,!0))},{passive:!0}),w.addEventListener("pointermove",h=>{R(h.clientX,h.clientY,S)},{passive:!0}),w.addEventListener("pointerup",h=>{S&&(S=!1,R(h.clientX,h.clientY,!1))},{passive:!0}),w.addEventListener("pointercancel",h=>{S&&(S=!1,R(h.clientX,h.clientY,!1))},{passive:!0}),window.glowRadioReceive=h=>{if(!(!h||typeof h!="object"||h.version!==1)){if(typeof h.session=="string"&&h.session.length>0){if(e==="test")e=h.session;else if(h.session!==e)return}if(typeof h.request_id=="number"){if(h.request_id<=i)return;i=h.request_id}switch(h.kind){case"sync_stations":{o=h.stations,m.syncStations(o),r&&g(r);break}case"sync_state":{a=h.state_rev,r=h.state,u.setState(h.state,h.state_rev),m.syncState(h.state),g(h.state);break}case"set_active":{c=h.active,!h.active&&l!==void 0&&(clearTimeout(l),l=void 0,u.setTelemetry(xe)),u.setActive(h.active),m.setActive(h.active),y();break}case"toast":{m.showToast(h.message,h.is_error);break}}}},window.glowRadioTelemetry=h=>{!h||h.length<35||(l!==void 0&&clearTimeout(l),u.setTelemetry(h),l=window.setTimeout(()=>{l=void 0,u.setTelemetry(xe)},120))},window.__glowRadioDebug=()=>u.getDebugSnapshot(),window.addEventListener("pagehide",()=>{l!==void 0&&clearTimeout(l),p!==void 0&&(window.clearInterval(p),p=void 0),document.removeEventListener("visibilitychange",y),m.destroy(),u.destroy()}),f({kind:"action",action:"ready"})}document.readyState==="loading"?document.addEventListener("DOMContentLoaded",Rt,{once:!0}):Rt();})();
