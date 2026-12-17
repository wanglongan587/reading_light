"use strict";(()=>{var Qe=Object.defineProperty;var je=(c,t,e)=>t in c?Qe(c,t,{enumerable:!0,configurable:!0,writable:!0,value:e}):c[t]=e;var r=(c,t,e)=>je(c,typeof t!="symbol"?t+"":t,e);var F={rms:0,bass:1,mid:2,treble:3,onset:4,voice:5,piano_pulse:6,crackle_pulse:7,bands_start:8,bands_count:24,breath_factor:32,dim_factor:33,playing_bit:34};var fe=["dust_particles","cover_mosaic","star_river","eclipse_halo","neon_drizzle","prism_flock","abyssal_bloom","sonic_topography","vinyl_orbit","tunnel_drum","planet"],Se={amber:{primary:"#d9944e",primaryRgb:[217,148,78],coreRgb:[255,241,208],bgTop:"#16110e",bgBottom:"#1f1610",fluidA:"#102542",fluidB:"#bc7c44"},ember:{primary:"#e06d53",primaryRgb:[224,109,83],coreRgb:[255,210,157],bgTop:"#150f0d",bgBottom:"#211310",fluidA:"#1d1430",fluidB:"#c25a42"},starry:{primary:"#5a96bd",primaryRgb:[90,150,189],coreRgb:[216,243,255],bgTop:"#0f151e",bgBottom:"#161f2b",fluidA:"#0c1a34",fluidB:"#4a84ae"},rose:{primary:"#c97b84",primaryRgb:[201,123,132],coreRgb:[255,229,236],bgTop:"#161114",bgBottom:"#21171c",fluidA:"#201530",fluidB:"#be7682"}},Te=["rain_glass","dust_particles","star_river","eclipse_halo","vinyl_orbit","tunnel_drum","planet","hearth_ember","moonlit_caustics"];function Je(c){let t=2166136261;for(let e=0;e<c.length;e++)t^=c.charCodeAt(e),t=Math.imul(t,16777619);return t>>>0}function se(c,t){return c==="rain_glass"||c==="dust_particles"||c==="cover_mosaic"||c==="star_river"||c==="eclipse_halo"||c==="neon_drizzle"||c==="prism_flock"||c==="abyssal_bloom"||c==="sonic_topography"||c==="vinyl_orbit"||c==="tunnel_drum"||c==="planet"||c==="pure_glass"||c==="hearth_ember"||c==="moonlit_caustics"?c:t==="lofi-rain"||t==="offline-piano-rain"?"rain_glass":t==="glow-night-talk"?"dust_particles":t==="deep-space-sleep"?"planet":t==="local-tape-fm"?"vinyl_orbit":t==="midnight-jazz"?"hearth_ember":t==="classical-nocturne"||t==="book-echo-fm"?"moonlit_caustics":Te[Je(t)%Te.length]}var oe=class{constructor(t,e={},i=0){r(this,"kind","canvas2d");r(this,"canvas");r(this,"ctx");r(this,"options");r(this,"osReducedMotionQuery");r(this,"onReducedMotionChange");r(this,"width",1280);r(this,"height",720);r(this,"dpr",1);r(this,"active",!1);r(this,"frozen",!1);r(this,"stateRev",0);r(this,"state",null);r(this,"textRect",{x:0,y:0,w:0,h:0});r(this,"pointer",{px:.5,py:.5,down:!1,speed:0});r(this,"animTime",0);r(this,"lastStepTimeDelta",0);r(this,"lastRafAt",0);r(this,"rafId",null);r(this,"rafCount",0);r(this,"destroyed",!1);r(this,"onVisibilityChange");r(this,"lastTelemetryAt",0);r(this,"targetRms",0);r(this,"displayRms",0);r(this,"bass",0);r(this,"onset",0);r(this,"pianoPulse",0);r(this,"cracklePulse",0);r(this,"prevPiano",0);r(this,"prevOnset",0);r(this,"lastRippleTime",-1);r(this,"breathFactor",.35);r(this,"dimFactor",1);r(this,"bands",new Float32Array(24));r(this,"backdropToken",0);r(this,"backdropKind","none");r(this,"bitmap",null);r(this,"fetchAbort",null);r(this,"videoEl",null);r(this,"videoAbort",null);r(this,"videoReady",!1);r(this,"videoProbeTimer",null);r(this,"videoToken",0);r(this,"videoState","idle");r(this,"videoCommittedReadyState",0);r(this,"videoFramesPresented",0);r(this,"videoErrorCode",0);r(this,"videoLoadStartedAt",0);r(this,"videoLoadMs",0);r(this,"videoEvents",[]);r(this,"contextLostCount",0);r(this,"densityScale",1);r(this,"particles",[]);r(this,"rainDrops",[]);r(this,"mosaicCache",null);r(this,"ripples",Array.from({length:8},()=>({cx:.5,cy:.5,birthTime:0,strength:0})));r(this,"rippleCursor",0);r(this,"onRaf",t=>{if(this.rafId=null,this.destroyed||!this.active||this.isPageHidden()||this.frozen||this.isReducedMotion()||this.isPausedIdle()){this.lastStepTimeDelta=0;return}this.rafCount+=1;let e=Math.min(.05,Math.max(.001,(t-this.lastRafAt)/1e3));this.lastRafAt=t,this.applyTelemetryWatchdog(t);let i=e*this.getTimeScale();this.animTime+=i,this.lastStepTimeDelta=i,this.drawFrame(e),this.rafId=requestAnimationFrame(this.onRaf)});this.canvas=t,this.options=e,this.contextLostCount=i,this.ctx=t.getContext("2d",{alpha:!1}),this.osReducedMotionQuery=typeof window<"u"&&typeof window.matchMedia=="function"?window.matchMedia("(prefers-reduced-motion: reduce)"):null,this.onReducedMotionChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},this.osReducedMotionQuery?.addEventListener("change",this.onReducedMotionChange),this.onVisibilityChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},typeof document<"u"&&document.addEventListener("visibilitychange",this.onVisibilityChange),this.initParticles(),this.initRainDrops(),this.ripples[0]={cx:.42,cy:.55,birthTime:0,strength:.45},this.resize(t.clientWidth||1280,t.clientHeight||720,window.devicePixelRatio||1),this.drawFrame(0)}initParticles(){let t=Math.max(24,Math.round(96*this.densityScale));this.particles=[];for(let e=0;e<t;e++){let i=e*2654435761>>>0,o=(i&65535)/65536,a=(i>>>16&65535)/65536,s=((e+7)*1597334677>>>16)/65536;this.particles.push({x:o,y:a,vx:(s-.5)*.02,vy:.015+o*.04,size:1.5+s*4.5,alpha:.08+a*.22,phase:o*Math.PI*2})}}initRainDrops(){let i=[],o=49734321,a=()=>{o=o+1831565813>>>0;let s=o;return s=Math.imul(s^s>>>15,s|1),s^=s+Math.imul(s^s>>>7,s|61),((s^s>>>14)>>>0)/4294967296};for(let s=0;s<17;s++)for(let n=0;n<30;n++)i.push({x:(n+.15+a()*.7)/30,y:(s+.15+a()*.7)/17,r:2.6+Math.pow(a(),1.6)*6,phase:a(),rank:a(),slide:a()>.93?.6+a()*.8:0});this.rainDrops=i}pushRipple(t,e,i){this.ripples[this.rippleCursor]={cx:Math.max(.05,Math.min(.95,t)),cy:Math.max(.05,Math.min(.95,e)),birthTime:this.animTime,strength:Math.max(.15,Math.min(1,i))},this.rippleCursor=(this.rippleCursor+1)%8,this.lastRippleTime=this.animTime}isReducedMotion(){return!!(this.state?.reduced_motion||this.osReducedMotionQuery?.matches)}isPausedIdle(){if(!this.state)return!0;let t=!!(this.state.playing&&!this.state.paused),e=this.state.lamp_mode==="breathe_478";return!t&&!e}isPageHidden(){return typeof document<"u"&&!!document.hidden}getResolvedScene(){return se(this.state?.visual.scene??"auto",this.state?.station_id??"lofi-rain")}getTimeScale(){if(this.isReducedMotion()||this.frozen||!this.active||this.isPausedIdle()||this.isPageHidden())return 0;let t=this.state?.visual.mood_preset??"balanced";return t==="calm"?.55:t==="expressive"?1.35:1}setState(t,e){this.state=t,this.stateRev=e,this.dimFactor=Math.max(.08,Math.min(1,t.dim_factor??1)),t.visual.backdrop_mode==="fluid"?this.backdropKind="fluid":this.videoEl&&this.videoReady?this.backdropKind="custom_video":this.bitmap||(this.backdropKind="none"),this.syncLoopState(),this.syncVideoPlayback(),(this.isReducedMotion()||this.frozen||this.isPausedIdle()||!this.active)&&(this.lastStepTimeDelta=0,this.isPageHidden()||this.drawFrame(0))}setTelemetry(t){if(t.length<35)return;this.lastTelemetryAt=performance.now(),this.targetRms=Math.max(0,Math.min(1,Number(t[F.rms])||0)),this.bass=Math.max(0,Math.min(1,Number(t[F.bass])||0)),this.onset=Math.max(0,Math.min(1,Number(t[F.onset])||0)),this.pianoPulse=Math.max(0,Math.min(1,Number(t[F.piano_pulse])||0)),this.cracklePulse=Math.max(0,Math.min(1,Number(t[F.crackle_pulse])||0)),this.breathFactor=Math.max(0,Math.min(1,Number(t[F.breath_factor])||0));let e=Number(t[F.dim_factor]);Number.isFinite(e)&&e>0&&(this.dimFactor=Math.max(.08,Math.min(1,e)));for(let a=0;a<24;a++)this.bands[a]=Math.max(0,Math.min(1,Number(t[F.bands_start+a])||0));let i=this.pianoPulse>.24&&this.prevPiano<=.24,o=this.onset>.36&&this.prevOnset<=.36;if((i||o)&&this.animTime-this.lastRippleTime>.18){let a=this.rippleCursor*1664525+Math.floor(this.animTime*100)>>>0,s=.2+(a&255)/255*.6,n=.22+(a>>>8&255)/255*.56;this.pushRipple(s,n,Math.max(this.pianoPulse,this.onset*.85))}this.prevPiano=this.pianoPulse,this.prevOnset=this.onset,!this.isReducedMotion()&&!this.frozen&&(this.displayRms=this.targetRms)}setActive(t){this.active=t,this.syncLoopState(),this.syncVideoPlayback()}setFrozen(t){this.frozen=t,t&&(this.lastStepTimeDelta=0),this.syncLoopState(),this.syncVideoPlayback()}getRenderScale(){return 1}setParticleDensity(t){this.densityScale=Math.max(.05,Math.min(1.5,t)),this.initParticles(),this.initRainDrops()}setTextRect(t){this.textRect={...t},(this.isReducedMotion()||this.frozen)&&this.drawFrame(0)}setPointer(t,e,i,o){let a=i&&!this.pointer.down;this.pointer={px:t,py:e,down:i,speed:o},(a||i&&o>.7&&this.animTime-this.lastRippleTime>.14)&&this.pushRipple(t,e,a?.85:.55)}triggerScatter(){for(let t of this.particles)t.x=(t.x+Math.cos(t.phase)*.12+1)%1,t.y=(t.y+Math.sin(t.phase)*.12+1)%1}async setBackdropImage(t,e){let i=++this.backdropToken;if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,!t){this.bitmap?.close(),this.bitmap=null,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none",this.drawFrame(0);return}let o=new AbortController;this.fetchAbort=o;try{let a=await fetch(t,{mode:"cors",signal:o.signal});if(i!==this.backdropToken||o.signal.aborted||this.destroyed)return;if(!a.ok)throw new Error(`HTTP ${a.status}`);let s=await a.blob();if(i!==this.backdropToken||o.signal.aborted||this.destroyed)return;let n=await createImageBitmap(s);if(i!==this.backdropToken||o.signal.aborted||this.destroyed){n.close();return}this.bitmap?.close(),this.bitmap=n,this.backdropKind=e?"custom_image":"station_image",this.drawFrame(0)}catch(a){if(i!==this.backdropToken||o.signal.aborted||this.destroyed||a?.name==="AbortError")return;this.bitmap?.close(),this.bitmap=null,this.backdropKind="none",this.options.onBackdropError?.(a instanceof Error?a.message:String(a))}}async setBackdropVideo(t){let e=++this.backdropToken;if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.bitmap?.close(),this.bitmap=null,!t){this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none",this.drawFrame(0);return}let i=++this.videoToken,o=()=>i===this.videoToken&&e===this.backdropToken&&!this.destroyed,a=new AbortController;this.videoAbort=a;let s=document.createElement("video");s.crossOrigin="anonymous",s.muted=!0,s.loop=!0,s.playsInline=!0,s.preload="auto",this.videoEl=s,this.videoReady=!1,this.videoState="loading",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.videoLoadStartedAt=performance.now(),this.videoLoadMs=0;let n=(u,p=0)=>{o()&&(this.releaseVideoElement(),this.backdropKind="none",this.videoState="error",this.videoErrorCode=p,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.options.onBackdropError?.(u),this.drawFrame(0))};this.videoProbeTimer=window.setTimeout(()=>{!this.videoReady&&o()&&n("Video backdrop readiness probe timed out after 10s",s.error?.code??0)},1e4);let l=()=>{if(!(!o()||this.videoReady)&&!(s.readyState<2)){if(s.videoWidth<=0||s.videoHeight<=0||Math.max(s.videoWidth,s.videoHeight)>1920||Math.min(s.videoWidth,s.videoHeight)>1080){n(`Video backdrop exceeds 1080p (${s.videoWidth}x${s.videoHeight})`);return}this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoReady=!0,this.videoState="ready",this.videoCommittedReadyState=s.readyState,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.videoFramesPresented+=1,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"custom_video",this.syncVideoPlayback(),this.drawFrame(0)}};s.addEventListener("error",()=>{n("Video backdrop failed to load or decode",s.error?.code??0)},{signal:a.signal}),s.addEventListener("loadeddata",l,{signal:a.signal}),s.addEventListener("canplay",l,{signal:a.signal}),s.src=t,s.load(),s.readyState>=2&&l()}syncVideoPlayback(){let t=this.videoEl;!t||!this.videoReady||(this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isPausedIdle()?t.play().catch(()=>{}):t.pause())}releaseVideoElement(){this.videoToken+=1,this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoAbort?.abort(),this.videoAbort=null;let t=this.videoEl;this.videoEl=null,this.videoReady=!1,t&&(t.pause(),t.removeAttribute("src"),t.load())}releaseMedia(){this.backdropToken+=1,this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.bitmap?.close(),this.bitmap=null,this.backdropKind=this.state?.visual.backdrop_mode==="fluid"?"fluid":"none"}resize(t,e,i){this.width=Math.max(1,Math.round(t)),this.height=Math.max(1,Math.round(e)),this.dpr=Math.max(1,Math.min(2,i||1)),this.canvas.width=Math.max(1,Math.round(this.width*this.dpr)),this.canvas.height=Math.max(1,Math.round(this.height*this.dpr)),this.drawFrame(0)}warmUp(){}getDebugSnapshot(){this.applyTelemetryWatchdog(performance.now());let t=this.isReducedMotion()||this.frozen||!this.active||this.isPausedIdle()||this.isPageHidden();return{renderer:"canvas2d",scene:this.getResolvedScene(),compileOk:!0,linkOk:!0,glError:0,timeDelta:t?0:this.lastStepTimeDelta,displayRms:this.displayRms,renderScale:1,contextLostCount:this.contextLostCount,active:this.active,reducedMotion:this.isReducedMotion(),frozen:this.frozen,backdropKind:this.backdropKind,stateRev:this.stateRev,softwareGl:!0,rafCount:this.rafCount,videoState:this.videoState,videoReadyState:this.videoEl?.readyState??0,videoCommittedReadyState:this.videoCommittedReadyState,videoWidth:this.videoEl?.videoWidth??0,videoHeight:this.videoEl?.videoHeight??0,videoFramesPresented:this.videoFramesPresented,videoErrorCode:this.videoErrorCode,videoLoadMs:this.videoLoadMs,videoEvents:this.videoEvents.slice()}}destroy(){this.destroyed=!0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.osReducedMotionQuery?.removeEventListener("change",this.onReducedMotionChange),typeof document<"u"&&document.removeEventListener("visibilitychange",this.onVisibilityChange),this.releaseMedia()}syncLoopState(){if(this.destroyed)return;if(!(this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isPausedIdle())){this.lastStepTimeDelta=0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.isPageHidden()||this.drawFrame(0);return}this.rafId===null&&(this.lastRafAt=performance.now(),this.rafId=requestAnimationFrame(this.onRaf))}applyTelemetryWatchdog(t){if(this.lastTelemetryAt===0){this.displayRms=0;return}let e=t-this.lastTelemetryAt;if(e>145)this.targetRms=0,this.displayRms=0,this.bass=0,this.onset=0,this.pianoPulse=0,this.cracklePulse=0,this.bands.fill(0);else if(e>120){let i=Math.max(0,1-(e-120)/25);this.displayRms=this.targetRms*i}else!this.isReducedMotion()&&!this.frozen&&(this.displayRms+=(this.targetRms-this.displayRms)*.25)}drawCoverMedia(t,e,i,o,a,s,n=1,l=0){let u=i/Math.max(1,o),p=a/Math.max(1,s),h=a,m=s,b=0,x=0;p>u?(m=a/u,x=(s-m)*.5):(h=s*u,b=(a-h)*.5),t.save(),t.globalAlpha=n,l>.5&&"filter"in t&&(t.filter=`blur(${l.toFixed(1)}px)`),t.drawImage(e,b,x,h,m),t.restore()}drawFluid(t,e,i,o){let a=this.animTime*.05,s=Math.max(e,i);t.fillStyle="#050609",t.fillRect(0,0,e,i);let n=(b,x,P,T,E)=>{let L=t.createRadialGradient(b,x,0,b,x,P);L.addColorStop(0,`rgba(${T}, ${E})`),L.addColorStop(.55,`rgba(${T}, ${(E*.42).toFixed(3)})`),L.addColorStop(1,`rgba(${T}, 0)`),t.fillStyle=L,t.fillRect(0,0,e,i)},l=o.fluidA.replace("#",""),u=o.fluidB.replace("#",""),p=b=>`${parseInt(b.slice(0,2),16)}, ${parseInt(b.slice(2,4),16)}, ${parseInt(b.slice(4,6),16)}`,h=p(l),m=p(u);n(e*(.24+.07*Math.sin(a)),i*(.3+.06*Math.cos(a*.8)),s*.7,m,.26),n(e*(.82+.06*Math.cos(a*.7)),i*(.76+.07*Math.sin(a*.9)),s*.62,m,.2),n(e*(.78+.06*Math.sin(a*.6)),i*(.22+.05*Math.cos(a)),s*.66,h,.4),n(e*(.18+.06*Math.cos(a*.5)),i*(.82+.05*Math.sin(a*.7)),s*.58,h,.34)}drawPureStage(t,e,i,o){t.fillStyle="#050609",t.fillRect(0,0,e,i);let a=Math.max(e,i),s=this.animTime*.045,n=e*.24,l=i*.3,u=t.createRadialGradient(n,l,0,n,l,a*.62);u.addColorStop(0,`rgba(${o.primaryRgb[0]}, ${o.primaryRgb[1]}, ${o.primaryRgb[2]}, 0.10)`),u.addColorStop(1,"rgba(0, 0, 0, 0)"),t.fillStyle=u,t.fillRect(0,0,e,i);let p=t.createLinearGradient(0,i,e*.9,0),h=.5+Math.sin(s)*.12;p.addColorStop(Math.max(0,h-.28),"rgba(220, 235, 255, 0)"),p.addColorStop(h,"rgba(220, 235, 255, 0.022)"),p.addColorStop(Math.min(1,h+.28),"rgba(220, 235, 255, 0)"),t.fillStyle=p,t.fillRect(0,0,e,i)}drawPointCloud(t,e,i,o,a,s){let n=this.animTime,l=e/Math.max(1,i),u=Math.max(240,Math.round(1500*this.densityScale)),[p,h,m]=a.coreRgb,[b,x,P]=a.primaryRgb,T=k=>{let y=Math.sin(k*12.9898)*43758.5453;return y-Math.floor(y)},E=(k,y)=>Math.pow(.5+.5*Math.sin(n*y+k*6.2831),6),L=Math.max(1.5,2*this.dpr),V=this.textRect.w>.002&&this.textRect.h>.002,R=V?(this.textRect.x-.5)*l:0,S=V?1-(this.textRect.y+this.textRect.h*.5):.52;if(t.save(),t.globalCompositeOperation="lighter",o==="cover_mosaic"){let d=`${this.bitmap?"b"+this.bitmap.width:this.videoEl?"v":"n"}`;if(!this.mosaicCache||this.mosaicCache.key!==d){let M=document.createElement("canvas");M.width=96,M.height=54;let _=M.getContext("2d");if(_){_.fillStyle="#050609",_.fillRect(0,0,96,54);try{this.videoEl&&this.videoReady?_.drawImage(this.videoEl,0,0,96,54):this.bitmap&&_.drawImage(this.bitmap,0,0,96,54)}catch{}this.mosaicCache={key:d,data:_?_.getImageData(0,0,96,54).data:null}}}let v=this.mosaicCache?.data,C=e/96,A=i/54;for(let M=0;M<5184;M++){let _=M%96,O=Math.floor(M/96),I=v?v[M*4]:8,f=v?v[M*4+1]:9,g=v?v[M*4+2]:12,w=(.2126*I+.7152*f+.0722*g)/255,B=.42+.5*w,D=Math.max(1.5,Math.min(C,A)*(.22+.16*w));t.fillStyle=`rgba(${I}, ${f}, ${g}, ${B.toFixed(3)})`,t.fillRect((_+.5)*C-D/2,(O+.5)*A-D/2,D,D)}t.restore();return}for(let k=0;k<u;k++){let y=T(k*1.13+.1),d=T(k*2.71+1.7),v=T(k*3.97+4.1),C=T(k*5.31+9.2),A=y,M=d,_=0,O=L,I=`${p}, ${h}, ${m}`;if(o==="dust_particles"){let f=(y+n*.011*(.55+.45*(1-v))+.5)%1-.5,g=d-.5,w=-.1+Math.sin(f*2.6+n*.07)*.085+Math.sin(f*5.3-n*.05)*.03,B=Math.exp(-Math.pow((g-w)/(.085+.05*v),2));if(C>.15+s*.22+B*.46)continue;A=.5+f*1.1+Math.sin(n*.05+C*20)*.01,M=.5-g*1.1+Math.cos(n*.04+C*17)*.01,_=.3+.7*E(C,.5+v*1.4),O=L*(.8+Math.pow(v,2.8)*.75)}else if(o==="star_river"){let f=Math.floor(d*6);if(f<5){let g=(T(k*7.7+3.3)+n*(.026+v*.05+f*.005))%1;A=.5+(g-.5)*1.08;let w=f*1.31+v*.42,B=Math.sin(g*6.2831*(.9+f*.07)+w+n*.22),D=Math.sin(g*12.566+w*1.7-n*.13)*.22;M=.63+(f-2)*.099+(B+D)*(.039+f*.0055)+(d*6-f-.5)*.027+(C-.5)*.009,_=Math.min(1,g/.18)*Math.min(1,(1-g)/.18)*(.34+.66*E(C,.9+v*.7))}else A=y,M=.08+d*.42,_=v<.3+.4*s?.22+.62*E(C,.4+v):0}else if(o==="eclipse_halo"){let f=Math.floor(d*8),g=(f+.5)/8,w=d*8-f,B=y*6.2831+f*.47+n*(.035+g*.026),D=(.92+g*3.18+(w-.5)*.24+this.bass*.2)*.112,z=Math.cos(B)*D*(1.18+g*.1),W=Math.sin(B)*D*(.49+g*.2);A=.5+z/l,M=.52-W,_=.22+Math.exp(-Math.pow((w-.5)/.2,2))*.78,I=g>.5?"238, 184, 97":"122, 209, 255"}else if(o==="neon_drizzle"){let f=Math.floor(y*52),g=d*29-Math.floor(d*29),w=T(Math.floor(d*29)*13.7+f*3.3),B=(w+n*(.2+T(f*7.31)*.38)*.42)%1;A=(f+.5)/52+Math.sin(B*9+f*1.7)*.004,M=.6-B*1.2+g*(.045+v*.075),_=(1-g)*(.26+.58*(1-g)+.2*E(C,1.2+w)),I=w>.84?"255, 184, 77":w>.4?"255, 66, 161":"51, 224, 255"}else if(o==="prism_flock"){let f=Math.floor(d*12),g=T(f*23.73+4),w=f%4-1.5,B=Math.floor(f/4)-1,D=n*(.018+g*.018),z=(w*2.42+Math.sin(D+g*8)*.48)*.2,W=(B*2.1+Math.cos(D*.83+g*9)*.36)*.2,$=y<.5?-1:1,q=Math.abs(y*2%1-.5)*2,X=d*12-f,H=Math.sin(n*(.72+g*.35)+f*1.7)*.34,Y=$*q*(.9+.1*X),j=q*(.28+H*.55)*(1-X*.85)-X*.1,J=-.2+(g-.5)*.7,ce=Y*Math.cos(J)-j*Math.sin(J),Ye=Y*Math.sin(J)+j*Math.cos(J);A=.5+(z+ce*.165)/l,M=.5-(W+Ye*.165),_=.3+.6*Math.min(1,q*3)*(1-X),I=$<0?"107, 240, 209":"245, 158, 235"}else if(o==="abyssal_bloom"){let f=Math.pow(d,.72),g=y*6.2831+f*.72+n*.018,w=.5+.5*Math.cos(g*9-f*3.8),B=f*(3.3+this.bass*.3)*(.78+w*.34)*.118;A=.5+Math.cos(g)*B/l,M=.52-Math.sin(g)*B*.82,_=(.3+w*.4)*Math.min(1,f/.1),I=f>.64?"219, 247, 242":f>.3?"107, 92, 235":"13, 51, 87"}else if(o==="sonic_topography"){let f=d,g=Math.min(23,Math.floor(y*24)),w=(this.bands[g]??0)*.6,B=1-f*.46;A=.5+(y-.5)*1.7*B/l,M=.86-f*.44-w*.34*(1-f*.55),_=.38+w*.62,I=w>.35?"255, 77, 36":"13, 122, 255"}else if(o==="vinyl_orbit"){let g=.7407407407407407,w=Math.max(R-.3*.8,-.5*l+.3+.02),B=S+.035;if(d<.045)A=.5+(w+.335+(.3*.86-.335)*y)/l,M=B-(.205+(.3*.13-.205)*y),_=.3+.34*Math.max(0,(y-.9)*10),O=L*(.9+.7*Math.max(0,(y-.9)*10));else{let D=y*6.2831+n*.26,z;if(d<.27){z=Math.sqrt(4e-4+.0152*((d-.045)/.225))*g;let H=.5+.5*Math.sin(z*520+Math.sin(D*3)*1.6);I=`${Math.round(b+(p-b)*(.25+.55*H))}, ${Math.round(x+(h-x)*(.25+.55*H))}, ${Math.round(P+(m-P)*(.25+.55*H))}`,_=.34+.44*H}else{z=(.142+(.405-.142)*(Math.floor((d-.27)/.705*46)+.5)/46)*g;let H=z/g;if(H>.214&&H<.226||H>.306&&H<.318)continue;let Y=Math.pow(Math.abs(Math.cos(D-.95)),4),j=Math.exp(-Math.pow((H-n*.42%1*.46)/.016,2))*this.bass;_=.22+.7*Y+j*.5,I=Y>.5?"236, 228, 214":"153, 168, 199"}let W=Math.cos(D)*z,$=Math.sin(D)*z*.42,q=Math.cos(-.24),X=Math.sin(-.24);A=.5+(w+W*q-$*X)/l,M=B-(W*X+$*q)}}else if(o==="tunnel_drum"){let f=Math.floor(d*20),g=((f+.5)/20+n*.05)%1,w=.055+(1.28-.055)*g,B=y*6.2831+f*.24+n*.05;A=.5+Math.cos(B)*w/l,M=.5-Math.sin(B)*w*.94;let D=Math.pow(.5+.5*Math.cos(B-f*.9-n*.42),2);_=Math.min(1,g/.14)*Math.min(1,(1-g)/.16)*(.34+.66*D),O=L*(.9+.8*g),I=g>.55?`${p}, ${h}, ${m}`:"150, 168, 205"}else if(o==="planet"){let g=Math.max(R-.168-.03,-.5*l+.168+.07),w=S-.05,B=Math.cos(.36),D=Math.sin(.36);if(d<.6){let z=Math.asin(Math.max(-.999,Math.min(.999,d/.6*2-1))),W=y*6.2831+n*.14,$=Math.cos(z)*Math.cos(W),q=Math.sin(z),X=Math.cos(z)*Math.sin(W),H=$*B-q*D,Y=$*D+q*B,j=H*-.74+Y*.44+X*.5,J=Math.max(0,Math.min(1,(j+.1)/.72)),ce=.5+.5*Math.sin(z*13+Math.sin(W*2+n*.17)*.45);if(X<-.25)continue;A=.5+(g+H*.168)/l,M=w-Y*.168,_=(.05+.8*J)*(.55+.45*ce),I=ce>.5?"237, 204, 153":"102, 133, 184"}else{let z=(d-.6)/.4,W=y*6.2831+n*(.09-.035*z),$=(1.34+(2.22-1.34)*Math.pow(z,.85))*.168;if($>1.9*.168&&$<1.965*.168)continue;let q=Math.cos(W)*$,X=Math.sin(W)*$,H=-X*Math.sin(.4),Y=X*Math.cos(.4),j=q*B-H*D,J=q*D+H*B;if(Y<0&&Math.hypot(j,J)<.168)continue;A=.5+(g+j)/l,M=w-J,_=.2+.62*Math.pow(Math.abs(Math.cos(W-.55)),2),I="204, 230, 255"}}_<=.01||(t.fillStyle=`rgba(${I}, ${Math.min(1,_*(.55+.45*s)).toFixed(3)})`,t.fillRect(A*e-O/2,M*i-O/2,O,O))}t.restore()}drawBead(t,e,i,o,a){t.beginPath(),t.arc(e,i,o,0,Math.PI*2),t.fillStyle=`rgba(255, 255, 255, ${(.09*a).toFixed(3)})`,t.fill(),t.lineWidth=Math.max(.6,o*.13),t.strokeStyle=`rgba(6, 8, 12, ${(.3*a).toFixed(3)})`,t.stroke(),t.beginPath(),t.arc(e-o*.34,i-o*.34,Math.max(.5,o*.2),0,Math.PI*2),t.fillStyle=`rgba(255, 255, 255, ${(.45*a).toFixed(3)})`,t.fill()}drawRain(t,e,i,o,a){let s=this.animTime*.2,n=Math.min(e,i),l=.22+o*.78,[u,p,h]=a.coreRgb;for(let m of this.rainDrops){if(m.rank>l)continue;let b=(s+m.phase)%1,x=Math.min(1,b/.03)*Math.min(1,(1-b)/.03);if(x<=.02)continue;let P=m.r*this.dpr*(.65+.35*o),T=m.x*e,E=m.y*i;if(m.slide>0){let L=b<.85?b/.85:1-(b-.85)/.15,V=L*L*(3-2*L);E=(m.y+V*.14*m.slide)%1*i,T+=Math.sin(E/n*20+m.phase*6.2832)*3.5*this.dpr;let R=n*.05*m.slide,S=t.createLinearGradient(T,E-P,T,E-P-R);S.addColorStop(0,`rgba(${u}, ${p}, ${h}, ${(.09*x).toFixed(3)})`),S.addColorStop(1,`rgba(${u}, ${p}, ${h}, 0)`),t.strokeStyle=S,t.lineWidth=Math.max(1,P*.42),t.beginPath(),t.moveTo(T,E-P),t.lineTo(T,E-P-R),t.stroke()}this.drawBead(t,T,E,P,x)}}drawFrame(t){let e=this.ctx;if(!e)return;let i=this.canvas.width,o=this.canvas.height,a=Se[this.state?.lamp_color??"amber"]??Se.amber,s=this.getResolvedScene(),n=s==="rain_glass",l=Math.max(0,Math.min(1,this.state?.visual.intensity??.68)),u=Math.max(0,Math.min(1,this.state?.visual.mist??.42)),p=!!(this.videoEl&&this.videoReady||this.bitmap),h=this.state?.visual.backdrop_mode??"pure",m=fe.includes(s),b=s==="cover_mosaic";if(h==="pure"||!p&&h!=="fluid")this.drawPureStage(e,i,o,a);else if(h==="fluid"||!p)this.drawFluid(e,i,o,a);else{let R=n?u*9*this.dpr:0,S=b?.07*this.dimFactor:Math.max(.08,Math.min(1,this.dimFactor));if(this.videoEl&&this.videoReady&&this.videoEl.readyState>=2)try{this.drawCoverMedia(e,this.videoEl,this.videoEl.videoWidth||i,this.videoEl.videoHeight||o,i,o,S,R)}catch(k){this.releaseVideoElement(),this.backdropKind="none",this.options.onBackdropError?.(k instanceof Error?k.message:String(k))}else this.bitmap&&this.drawCoverMedia(e,this.bitmap,this.bitmap.width,this.bitmap.height,i,o,S,R)}let[x,P,T]=a.primaryRgb,[E,L,V]=a.coreRgb;if(!n&&!m&&s!=="pure_glass"){let R=i*.28,S=o*.32,k=Math.max(i,o)*(.48+.05*this.breathFactor),y=e.createRadialGradient(R,S,0,R,S,k),d=(.2+this.displayRms*.08)*this.dimFactor;y.addColorStop(0,`rgba(${E}, ${L}, ${V}, ${(d*.65).toFixed(3)})`),y.addColorStop(.45,`rgba(${x}, ${P}, ${T}, ${d.toFixed(3)})`),y.addColorStop(1,`rgba(${x}, ${P}, ${T}, 0)`),e.fillStyle=y,e.fillRect(0,0,i,o)}if(e.save(),s==="hearth_ember"){let R=Math.max(i,o)*.44,S=e.createRadialGradient(i*.5,o*.98,0,i*.5,o*.98,R),y=(.24+Math.min(.2,this.cracklePulse*.14+this.onset*.08))*this.dimFactor;S.addColorStop(0,`rgba(${E}, ${L}, ${V}, ${(y*.7).toFixed(3)})`),S.addColorStop(.45,`rgba(224, 109, 83, ${y.toFixed(3)})`),S.addColorStop(1,"rgba(224, 109, 83, 0)"),e.fillStyle=S,e.fillRect(0,0,i,o);let d=1+this.cracklePulse*.8+this.onset*.4;for(let v of this.particles){t>0&&(v.x=(v.x+Math.sin(this.animTime*1.1+v.phase+v.y*5)*.025*t+1)%1,v.y=(v.y-v.vy*1.15*d*t+1)%1);let C=Math.sin(v.y*Math.PI),A=Math.max(.03,v.alpha*1.3*C);e.fillStyle=v.phase>3.1?`rgba(${E}, ${L}, ${V}, ${A.toFixed(3)})`:`rgba(224, 118, 72, ${A.toFixed(3)})`,e.beginPath(),e.arc(v.x*i,v.y*o,Math.max(1.2,v.size*.72)*this.dpr,0,Math.PI*2),e.fill()}}else if(s==="moonlit_caustics"){let R=this.state?.visual.mist??.42,S=Math.round(24+R*18),k=i/S;for(let d=0;d<S;d++)e.fillStyle=d%2===0?"rgba(130, 168, 206, 0.045)":"rgba(22, 17, 14, 0.05)",e.fillRect(d*k,0,k*.55,o);if(this.state?.lamp_mode==="breathe_478"){let d=Math.min(i,o)*(.16+.16*this.breathFactor);e.strokeStyle=`rgba(148, 184, 218, ${(.22+.12*this.breathFactor).toFixed(3)})`,e.lineWidth=2*this.dpr,e.beginPath(),e.arc(i*.5,o*.5,d,0,Math.PI*2),e.stroke()}else for(let d of this.ripples){if(d.strength<=.001)continue;let v=this.animTime-d.birthTime;if(v<0||v>5.5)continue;let C=(.03+v*.24)*Math.min(i,o),A=Math.max(0,Math.exp(-v*.6)*.24*d.strength);A>.005&&(e.strokeStyle=`rgba(148, 184, 218, ${A.toFixed(3)})`,e.lineWidth=1.4*this.dpr,e.beginPath(),e.arc(d.cx*i,(1-d.cy)*o,C,0,Math.PI*2),e.stroke())}}else if(n)this.drawRain(e,i,o,l,a);else if(m)this.drawPointCloud(e,i,o,s,a,l);else for(let R of this.particles){t>0&&(R.x=(R.x+(R.vx+Math.sin(this.animTime*.5+R.phase)*.01)*t+1)%1,R.y=(R.y-R.vy*.35*t+1)%1);let S=R.x*i,k=R.y*o;e.fillStyle=`rgba(${x}, ${P}, ${T}, ${R.alpha.toFixed(3)})`,e.beginPath(),e.arc(S,k,R.size*this.dpr,0,Math.PI*2),e.fill()}if(!n&&!m&&s!=="pure_glass"&&this.displayRms>.005){e.strokeStyle=`rgba(${x}, ${P}, ${T}, ${(.12+this.displayRms*.14).toFixed(3)})`,e.lineWidth=1.2*this.dpr;for(let R=0;R<3;R++){let S=Math.min(i,o)*(.16+R*.08+this.displayRms*.04);e.beginPath(),e.arc(i*.5,o*.5,S,-.35*Math.PI,.35*Math.PI),e.stroke()}}if(e.restore(),this.textRect.w>.002&&this.textRect.h>.002){let R=this.textRect.x*i,S=(1-this.textRect.y-this.textRect.h)*o,k=this.textRect.w*i,y=this.textRect.h*o,d=Math.min(18*this.dpr,k*.1,y*.1);e.save(),e.beginPath(),e.roundRect(R,S,k,y,d),e.fillStyle=`rgba(22, 17, 14, ${(.56+(this.state?.visual.glass_opacity??.52)*.24).toFixed(2)})`,e.fill(),e.strokeStyle=`rgba(${x}, ${P}, ${T}, 0.28)`,e.lineWidth=Math.max(1,this.dpr),e.stroke(),e.restore()}}};var U=`#version 300 es
precision highp float;
precision highp int;
`,K=`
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
  vec4 uFluidA;       // r, g, b, unused (deep tone of the dual-colour gradient fluid)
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
`,te=`${U}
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
`,Ee=`${U}
${K}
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
`;var ie=256,re=144,he=ie*re,Ze=["star_dust","cover_mosaic","star_river","eclipse_halo","neon_drizzle","prism_flock","abyssal_bloom","sonic_topography","vinyl_orbit","tunnel_drum","planet"];function ge(c){let t=Ze.indexOf(c);return t<0?0:t}function ke(c=ie,t=re){let e=c*t,i=new Float32Array(e*4),o=49734321,a=()=>{o=o+1831565813|0;let l=Math.imul(o^o>>>15,1|o);return l=l+Math.imul(l^l>>>7,61|l)^l,((l^l>>>14)>>>0)/4294967296},s=.7548776662466927,n=.5698402909980532;for(let l=0;l<e;l++){let u=l*4,p=(.5+l*s+(a()-.5)*.02)%1,h=(.5+l*n+(a()-.5)*.02)%1;i[u]=p<0?p+1:p,i[u+1]=h<0?h+1:h,i[u+2]=a(),i[u+3]=a()}return i}var ve=`${U}
${K}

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

  // Media-first doctrine: when a real picture / video is the backdrop, the cloud thins into
  // a sparse veil (the artwork stays the hero) instead of painting a second dense picture.
  // The mosaic preset is exempt: rebuilding the artwork from points is its whole purpose.
  float media = mediaStage();
  bool mosaicMorph = (uPreset == 1) || (uMorph > 0.001 && uPrevPreset == 1);
  if (media > 0.5 && !mosaicMorph) {
    float keep = fract(seed.w * 57.31 + seed.x * 19.73);
    if (keep > 0.24) {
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
  float mistK = gStage.mist * mix(0.9, 0.22, media);
  sizePx *= 1.0 + mistK;
  alpha /= (1.0 + mistK) * (1.0 + mistK) * 0.65 + 0.35;
  alpha *= mix(1.0, 0.78, media);

  vec2 center = vec2(screen.x / aspect, screen.y) * 2.0;
  // Never smaller than a 1.6px quad: the core must land on at least one full pixel
  vec2 halfPx = vec2(max(sizePx, 1.6)) * 0.5;
  vec2 halfClip = halfPx * 2.0 / uViewport.xy;
  gl_Position = vec4(center + corner * halfClip, 0.0, 1.0);

  vColor = vec4(col, clamp(alpha, 0.0, 1.0));
}
`,we=ve.replace(U,`${U}
#define DUST_ONLY
`),Me=`${U}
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
`,_e=`${U}
${K}
${Q}

uniform sampler2D uBackdropTex;
uniform sampler2D uPointTex;
uniform vec4 uPointParams; // x = stage dim, y = point gain, z = dispersion px, w = unused

in vec2 vUv;
out vec4 fragColor;

void main() {
  vec3 stage = textureLod(uBackdropTex, vUv, 0.0).rgb * uPointParams.x;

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
`;var ae=64,ne=50,pe=ae*ne;function Pe(c=ae,t=ne){let e=c*t,i=new Float32Array(e*4),o=2654435769,a=()=>{o=o+1831565813|0;let l=Math.imul(o^o>>>15,1|o);return l=l+Math.imul(l^l>>>7,61|l)^l,((l^l>>>14)>>>0)/4294967296},s=.7548776662466927,n=.5698402909980532;for(let l=0;l<e;l++){let u=l*4,p=(.5+l*s+(a()-.5)*.06)%1,m=.5+((p<0?p+1:p)-.5)*(.68+.32*a()),b=(.5+l*n+(a()-.5)*.05)%1;i[u]=Math.max(.02,Math.min(.98,m)),i[u+1]=b<0?b+1:b,i[u+2]=Math.pow(a(),.72),i[u+3]=a()}return i}var Ae=`${U}
${K}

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

  // Media-first: over a real picture only a sparse, low plume of embers survives, so the
  // artwork (and its sky) stays clean instead of being peppered with sparks.
  float media = mediaStage();
  if (media > 0.5 && fract(rnd * 71.3 + homeX * 13.7) > 0.30) {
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
  float topFade = mix(0.58, 0.30, media);
  float topEnd = mix(0.98, 0.60, media);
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
  alpha *= mix(1.0, 0.58, media);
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
`,Le=`${U}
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
`,Ce=`${U}
${K}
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
  // A real picture is refracted only faintly: heavy shimmer smears the artwork
  float shimmerAmp = (0.004 + 0.016 * refraction) * heatZone * (0.75 + 0.45 * pulse) * mix(1.0, 0.30, media);
  vec2 heatUv = clamp(vUv + heatGrad * shimmerAmp, vec2(0.002), vec2(0.998));

  // Refracted exterior backdrop via WebGL2 native mipmaps (shown as authored, no tint veil)
  float bgLod = mix(0.0, 2.2, mist);
  vec3 bg = textureLod(uBackdropTex, heatUv, bgLod).rgb;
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
  // The hearth wash belongs to the procedural stage only: on a real picture it is a brown
  // haze that makes the artwork look dirty.
  float wash = 1.0 - media;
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
`;var Be=`${U}
${K}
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
  float fluteWeight = smoothstep(0.03, 0.95, mist) * (0.40 + 0.60 * refraction) * hasMedia * mix(1.0, 0.07, media);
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

  // Backdrop shown as authored; only a whisper of cool tint from the moonlit lamp
  vec3 moonTint = mix(vec3(0.42, 0.58, 0.76), uLampCore.rgb, 0.26);
  vec3 bg = exterior * mix(vec3(1.0), 0.90 + 0.14 * moonTint, 0.35);

  // 3. Dual-octave flowing water caustics light network warped by ripples
  vec2 causticPos = p + rippleNormal * 0.14 + vec2(fluteNormalX * 0.06, 0.0);
  float caustics = causticNetwork(causticPos, t * (0.75 + 0.45 * intensity));
  float audioCaustic = 1.0 + (bass * 0.18 + mid * 0.14) * reactivity;
  vec3 causticCol = mix(vec3(0.46, 0.65, 0.84), uLampCore.rgb, 0.28);
  bg += causticCol * pow(caustics, 2.4) * (0.10 + 0.12 * intensity) * audioCaustic * mix(1.0, 0.35, media);

  // Thin highlight along ripple crests & a whisper on the fluted glass ridges
  bg += mix(causticCol, uLampCore.rgb, 0.35) * pow(rippleCrest, 1.5) * (0.14 + 0.12 * reactivity) * mix(1.0, 0.55, media);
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
  bg += (uLampPrimary.rgb * 0.10 + uLampCore.rgb * 0.05) * lampGlint * (0.88 + 0.12 * breath) * localBoost * mix(1.0, 0.45, media);
  bg *= dimFactor;
  bg += (hash12(gl_FragCoord.xy) - 0.5) * 0.004;

  // Central optical frosted glass lyric card (uTextRect)
  vec3 col = applyOpticalGlassCard(bg, uBackdropTex, vUv);

  fragColor = vec4(cleanToneMap(col), 1.0);
}
`;var Fe=`${U}
${K}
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
`,De=`${U}
${K}
${Q}

uniform sampler2D uBackdropTex;
uniform sampler2D uMaskTex;

in vec2 vUv;
out vec4 fragColor;

#define HFS(a, b, t) smoothstep(a, b, t)

// --- Heartfelt hash helpers -------------------------------------------------

vec3 hfN13(float p) {
  vec3 p3 = fract(vec3(p) * vec3(0.1031, 0.11369, 0.13787));
  p3 += dot(p3, p3.yzx + 19.19);
  return fract(vec3((p3.x + p3.y) * p3.z, (p3.x + p3.z) * p3.y, (p3.y + p3.z) * p3.x));
}

float hfN(float t) {
  return fract(sin(t * 12345.564) * 7658.76);
}

// Window that is ~1 for t in [b, 1-b] with soft edges (drop linger / slide timing)
float hfSaw(float b, float t) {
  return HFS(0.0, b, t) * HFS(1.0, b, t);
}

// --- Heartfelt drop fields --------------------------------------------------

// One layer of sliding drops. Returns vec2(dropHeight, wipedTrail).
vec2 hfDropLayer(vec2 uv, float t) {
  vec2 UV = uv;

  uv.y += t * 0.75;
  vec2 a = vec2(6.0, 3.0);
  vec2 grid = a * 2.0;
  vec2 id = floor(uv * grid);

  float colShift = hfN(id.x);
  uv.y += colShift;

  id = floor(uv * grid);
  vec3 n = hfN13(id.x * 35.2 + id.y * 2376.1);
  vec2 st = fract(uv * grid) - vec2(0.5, 0.0);

  float x = n.x - 0.5;

  // Sinuous column path
  float y = UV.y * 20.0;
  float wiggle = sin(y + sin(y));
  x += wiggle * (0.5 - abs(x)) * (n.z - 0.5);
  x *= 0.7;

  // Linger, then slide
  float ti = fract(t + n.z);
  y = (hfSaw(0.85, ti) - 0.5) * 0.9 + 0.5;
  vec2 p = vec2(x, y);

  float d = length((st - p) * a.yx);
  float mainDrop = HFS(0.4, 0.0, d);

  // Tapered trail above the drop
  float r = sqrt(HFS(1.0, y, st.y));
  float cd = abs(st.x - x);
  float trail = HFS(0.23 * r, 0.15 * r * r, cd);
  float trailFront = HFS(-0.02, 0.02, st.y - y);
  trail *= trailFront * r * r;

  // Beads left behind inside the trail
  y = fract(UV.y * 10.0) + (st.y - 0.5);
  float dd = length(st - vec2(x, y));
  float droplets = HFS(0.3, 0.0, dd);
  float m = mainDrop + droplets * r * trailFront;

  return vec2(m, trail);
}

// Lingering beads: fade in, hold, fade out
float hfStaticDrops(vec2 uv, float t) {
  uv *= 40.0;

  vec2 id = floor(uv);
  uv = fract(uv) - 0.5;
  vec3 n = hfN13(id.x * 107.45 + id.y * 3543.654);
  vec2 p = (n.xy - 0.5) * 0.7;
  float d = length(uv - p);

  float fade = hfSaw(0.025, fract(t + n.z));
  float c = HFS(0.3, 0.0, d) * fract(n.z * 10.0) * fade;
  return c;
}

// Returns vec2(dropHeight, wipedTrail)
vec2 hfDrops(vec2 uv, float t, float l0, float l1, float l2) {
  float s = hfStaticDrops(uv, t) * l0;
  vec2 m1 = hfDropLayer(uv, t) * l1;
  vec2 m2 = hfDropLayer(uv * 1.85, t) * l2;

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

  // Heartfelt runs its clock at 0.2x so drops linger, gather, then slide
  float t = uTiming.x * 0.2;

  // Rain amount: slider first, audio only nudges it (WCAG 2.3.1: no flashing)
  float media = mediaStage();
  float rainAmount = clamp(intensity + (bass * 0.05 + onset * 0.04) * reactivity, 0.0, 1.0);
  // Media-first: a real picture keeps its clarity, so the pane carries fewer drops and
  // almost no steam (dense drops + fog turn the artwork into a muddy slab).
  rainAmount *= mix(1.0, 0.40, media);
  float l0 = HFS(-0.5, 1.0, rainAmount) * 2.0;
  float l1 = HFS(0.25, 0.75, rainAmount);
  float l2 = HFS(0.0, 0.5, rainAmount);

  vec2 c = hfDrops(p, t, l0, l1, l2);
  // The gradient only exists on water: bare glass skips the two extra field evaluations
  vec2 g = vec2(0.0);
  if (c.x > 0.0005) {
    // 2px step keeps the normal smooth at the drop rim (normalised to the classic 0.001 units)
    const float e = 0.002;
    float cx = hfDrops(p + vec2(e, 0.0), t, l0, l1, l2).x;
    float cy = hfDrops(p + vec2(0.0, e), t, l0, l1, l2).x;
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
  float fogBase = clamp(mist * (1.0 - 0.16 * breath), 0.0, 1.0) * mix(1.0, 0.30, media);
  float trailClear = trail * trail * 0.72;
  float clear = clamp(max(max(h, trailClear), wipe), 0.0, 1.0);
  float fog = fogBase * (1.0 - clear);

  // A drop minifies the scene ~10-100x at its rim: sample it through the mip chain so the
  // refracted image stays smooth instead of aliasing into a sawtooth outline
  float band = 4.0 * h * (1.0 - h);
  float inDrop = HFS(0.0, 0.06, h);
  float lod = mix(fog * 5.6, 0.7 + 2.3 * band, inDrop);
  vec3 col = fogSample(uvR, lod);

  // Condensation scatters a little of the exterior light; wiping the pane removes it.
  // Quadratic in the fog amount so the default pane stays clean and heavy steam reads clearly.
  col = mix(col, col * 1.10 + 0.022, fog * fog * mix(1.0, 0.35, media));

  // --- Water-drop relief: thin dark meniscus, caustic crescent, pinpoint lamp glint ---
  // Low-amplitude film (faint trail beads) gets almost no relief, so the pane stays clean
  float strength = HFS(0.0, 0.55, h);
  float rim = HFS(0.0, 0.32, h) * HFS(0.78, 0.32, h) * strength;
  vec2 gdir = g / max(length(g), 1e-5);
  float towardLight = -dot(gdir, vec2(-0.55, 0.835));
  col *= 1.0 - rim * (0.22 + 0.16 * max(towardLight, 0.0)) * mix(1.0, 0.45, media);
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
`;var ze={amber:{primary:[217/255,148/255,78/255],core:[255/255,241/255,208/255],stageBg:[22/255,17/255,14/255],fluidA:[16/255,37/255,66/255],fluidB:[188/255,124/255,68/255]},ember:{primary:[224/255,109/255,83/255],core:[255/255,210/255,157/255],stageBg:[21/255,15/255,13/255],fluidA:[29/255,20/255,48/255],fluidB:[194/255,90/255,66/255]},starry:{primary:[90/255,150/255,189/255],core:[216/255,243/255,255/255],stageBg:[15/255,21/255,30/255],fluidA:[12/255,26/255,52/255],fluidB:[74/255,132/255,174/255]},rose:{primary:[229/255,152/255,155/255],core:[255/255,229/255,236/255],stageBg:[22/255,17/255,20/255],fluidA:[32/255,21/255,48/255],fluidB:[190/255,118/255,130/255]}},be=[1,.85,.72,.58,.5],He=2/21;async function it(c){try{return await createImageBitmap(c,{imageOrientation:"flipY"})}catch{let t=await createImageBitmap(c);try{let e=document.createElement("canvas");e.width=t.width,e.height=t.height;let i=e.getContext("2d");return i?(i.translate(0,e.height),i.scale(1,-1),i.drawImage(t,0,0),t.close(),await createImageBitmap(e)):t}catch{return t}}}var ye=class{constructor(t,e,i={}){r(this,"canvas");r(this,"gl");r(this,"options");r(this,"osReducedMotionQuery");r(this,"onReducedMotionChange");r(this,"fallback",null);r(this,"destroyed",!1);r(this,"logicalWidth",1280);r(this,"logicalHeight",720);r(this,"dpr",1);r(this,"renderScale",1);r(this,"backingWidth",1280);r(this,"backingHeight",720);r(this,"resizeDebounceId",null);r(this,"fbosInitialized",!1);r(this,"hasExplicitResize",!1);r(this,"ewmaFrameMs",16);r(this,"governorSamples",0);r(this,"fastStreak",0);r(this,"active",!1);r(this,"frozen",!1);r(this,"stateRev",0);r(this,"state",null);r(this,"textRect",{x:0,y:0,w:0,h:0});r(this,"pointer",{px:.5,py:.5,down:!1,speed:0});r(this,"prevPointer",{px:.5,py:.5,hasPrev:!1});r(this,"animTime",0);r(this,"lastStepTimeDelta",0);r(this,"lastRafAt",0);r(this,"rafId",null);r(this,"rafCount",0);r(this,"scatterAmount",0);r(this,"onVisibilityChange");r(this,"lastTelemetryAt",0);r(this,"targetAudio",{rms:0,bass:0,mid:0,treble:0,onset:0,voice:0,piano:0,crackle:0,breath:.35,dim:1,playingBit:0});r(this,"smoothAudio",{rms:0,bass:0,mid:0,treble:0,onset:0,voice:0,piano:0,crackle:0,breath:.35,dim:1});r(this,"targetBands",new Float32Array(24));r(this,"smoothBands",new Float32Array(24));r(this,"wcagLumaMod",0);r(this,"ripples",new Float32Array(32));r(this,"rippleCursor",0);r(this,"prevPiano",0);r(this,"prevOnset",0);r(this,"lastRippleTime",-1);r(this,"backdropToken",0);r(this,"backdropUrl",null);r(this,"backdropIsCustom",!1);r(this,"backdropIsVideo",!1);r(this,"backdropKind","none");r(this,"hasBackdropTex",!1);r(this,"backdropAspect",16/9);r(this,"currentBitmap",null);r(this,"fetchAbort",null);r(this,"videoEl",null);r(this,"videoAbort",null);r(this,"videoRvfcId",null);r(this,"videoProbeTimer",null);r(this,"videoReady",!1);r(this,"videoLoading",!1);r(this,"videoHasRvfc",!1);r(this,"videoHasNewFrame",!1);r(this,"videoLastTime",-1);r(this,"videoToken",0);r(this,"videoState","idle");r(this,"videoCommittedReadyState",0);r(this,"videoFramesPresented",0);r(this,"videoErrorCode",0);r(this,"videoLoadStartedAt",0);r(this,"videoLoadMs",0);r(this,"videoEvents",[]);r(this,"contextLost",!1);r(this,"contextLostCount",0);r(this,"lossTimestamps",[]);r(this,"compileOk",!0);r(this,"linkOk",!0);r(this,"lastGlError",0);r(this,"softwareGl",!1);r(this,"uboData",new Float32Array(80));r(this,"ubo",null);r(this,"emptyVao",null);r(this,"progBackdrop",null);r(this,"progRainMask",null);r(this,"progRainGlass",null);r(this,"progPointCloud",null);r(this,"progPointCloudVariants",{dust:null,full:null});r(this,"progPointComposite",null);r(this,"progHearthEmber",null);r(this,"progHearthComposite",null);r(this,"progMoonlitCaustics",null);r(this,"imageTex",null);r(this,"backdropFbo",null);r(this,"backdropTex",null);r(this,"rainMaskFbos",[null,null]);r(this,"rainMaskTexs",[null,null]);r(this,"rainMaskPing",0);r(this,"maskWidth",0);r(this,"maskHeight",0);r(this,"pointSeedTex",null);r(this,"pointCount",he);r(this,"hearthSeedTex",null);r(this,"hearthEmberCount",pe);r(this,"particleFbo",null);r(this,"particleTex",null);r(this,"particleWidth",0);r(this,"particleHeight",0);r(this,"pointFbo",null);r(this,"pointTex",null);r(this,"dustOnly",!1);r(this,"firstPaintPending",!0);r(this,"parked",!1);r(this,"pointPreset",0);r(this,"pointPrevPreset",0);r(this,"pointMorph",0);r(this,"pointMorphStartAt",0);r(this,"warmed",!1);r(this,"handleContextLost",t=>{t.preventDefault(),this.contextLost=!0,this.contextLostCount+=1,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.resetGpuHandles();let e=Date.now();this.lossTimestamps.push(e),this.lossTimestamps=this.lossTimestamps.filter(i=>e-i<=6e4),this.lossTimestamps.length>=3&&this.switchToPermanentFallback2d()});r(this,"handleContextRestored",()=>{this.destroyed||this.fallback||(this.contextLost=!1,this.fbosInitialized=!1,this.initGpuResources(),this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.videoEl&&this.videoReady?this.uploadVideoToTexture(this.videoEl):this.currentBitmap&&this.uploadBitmapToTexture(this.currentBitmap),this.syncLoopState())});r(this,"onRaf",t=>{if(this.rafId=null,this.destroyed||this.contextLost||this.fallback)return;let e=this.softwareGl&&this.videoLoading;if(this.parked||this.isPageHidden()||e)return;if(this.firstPaintPending){this.firstPaintPending=!1,this.rafId=requestAnimationFrame(this.onRaf);return}if(!this.active||this.frozen||this.isReducedMotion()||this.isPausedIdle()){this.lastStepTimeDelta=0,this.renderFrame(0);return}this.rafCount+=1;let i=Math.min(.05,Math.max(.001,(t-this.lastRafAt)/1e3));this.lastRafAt=t;let o=this.getTimeScale(),a=i*o;this.animTime+=a,this.lastStepTimeDelta=a,this.scatterAmount>.001&&(this.scatterAmount*=Math.exp(-i*3.8),this.scatterAmount<.002&&(this.scatterAmount=0)),this.applyTelemetryWatchdog(t,i);let s=performance.now();this.renderFrame(i);let n=performance.now()-s;this.stepPerformanceGovernor(n),!this.destroyed&&this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isPausedIdle()&&!(this.softwareGl&&this.videoLoading)&&(this.rafId=requestAnimationFrame(this.onRaf))});this.canvas=t,this.gl=e,this.options=i;let o=Math.max(.05,Math.min(1.5,i.particleDensityScale??1));this.pointCount=Math.max(1,Math.round(he*o)),this.hearthEmberCount=Math.max(1,Math.round(pe*o)),i.renderScaleLock!==void 0&&(this.renderScale=Math.max(.25,Math.min(1,i.renderScaleLock))),this.ripples[0]=.42,this.ripples[1]=.56,this.ripples[2]=0,this.ripples[3]=.45,this.rippleCursor=1,this.osReducedMotionQuery=typeof window<"u"&&typeof window.matchMedia=="function"?window.matchMedia("(prefers-reduced-motion: reduce)"):null,this.onReducedMotionChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},this.osReducedMotionQuery?.addEventListener("change",this.onReducedMotionChange),this.onVisibilityChange=()=>{this.syncLoopState(),this.syncVideoPlayback()},typeof document<"u"&&document.addEventListener("visibilitychange",this.onVisibilityChange),this.canvas.addEventListener("webglcontextlost",this.handleContextLost,!1),this.canvas.addEventListener("webglcontextrestored",this.handleContextRestored,!1),this.detectSoftwareGl(),this.initGpuResources();let a=Math.round(t.clientWidth||0),s=Math.round(t.clientHeight||0);a>0&&s>0&&this.applyImmediateResize(a,s,Math.max(1,Math.min(2,window.devicePixelRatio||1))),this.warmUp(!0)}detectSoftwareGl(){try{let t=this.gl.getExtension("WEBGL_debug_renderer_info"),e=String(t?this.gl.getParameter(t.UNMASKED_RENDERER_WEBGL):this.gl.getParameter(this.gl.RENDERER));this.softwareGl=/swiftshader|llvmpipe|software|basic render/i.test(e)}catch{this.softwareGl=!1}}get kind(){return this.fallback?"canvas2d":"webgl2"}proceduralBackdrop(){let t=this.state?.visual.backdrop_mode;return t==="fluid"||t==="pure"?t:null}isReducedMotion(){return!!(this.state?.reduced_motion||this.osReducedMotionQuery?.matches)}isPausedIdle(){if(!this.state)return!0;let t=!!(this.state.playing&&!this.state.paused),e=this.state.lamp_mode==="breathe_478",i=this.pointMorph>.001||this.scatterAmount>.001;return!t&&!e&&!i}isPageHidden(){return typeof document<"u"&&!!document.hidden}recordVideoEvent(t){this.videoEvents.push(t),this.videoEvents.length>24&&this.videoEvents.splice(0,this.videoEvents.length-24)}getResolvedScene(){return se(this.state?.visual.scene??"auto",this.state?.station_id??"lofi-rain")}warmUp(t=!1){if(!(this.warmed||this.destroyed||this.contextLost||this.fallback)&&!(!t&&!this.isPageHidden())){this.warmed=!0;try{this.ensurePrograms(this.getResolvedScene())}catch{this.warmed=!1}}}getTimeScale(){if(this.isReducedMotion()||this.frozen||!this.active||this.isPausedIdle()||this.isPageHidden())return 0;let t=this.state?.visual.mood_preset??"balanced";return t==="calm"?.55:t==="expressive"?1.35:1}pushRipple(t,e,i){let o=this.rippleCursor*4;this.ripples[o]=Math.max(.04,Math.min(.96,t)),this.ripples[o+1]=Math.max(.04,Math.min(.96,e)),this.ripples[o+2]=this.animTime,this.ripples[o+3]=Math.max(.15,Math.min(1,i)),this.rippleCursor=(this.rippleCursor+1)%8,this.lastRippleTime=this.animTime}setState(t,e){if(this.fallback){this.fallback.setState(t,e);return}let i=this.state?.station_id;this.state=t,this.stateRev=e,i&&i!==t.station_id&&!this.isReducedMotion()&&this.triggerScatter();let o=Number(t.dim_factor);Number.isFinite(o)&&o>0&&(this.targetAudio.dim=Math.max(.08,Math.min(1,o)),this.smoothAudio.dim=this.targetAudio.dim),t.visual.backdrop_mode==="fluid"||t.visual.backdrop_mode==="pure"?this.backdropKind=t.visual.backdrop_mode:this.hasBackdropTex?this.backdropKind=this.backdropIsVideo?"custom_video":this.backdropIsCustom?"custom_image":"station_image":this.videoLoading||(this.backdropKind="none"),this.syncLoopState(),this.syncVideoPlayback()}setTelemetry(t){if(this.fallback){this.fallback.setTelemetry(t);return}if(t.length<35)return;this.lastTelemetryAt=performance.now();let e=l=>Number.isFinite(l)?Math.max(0,Math.min(1,l)):0;this.targetAudio.rms=e(Number(t[F.rms])),this.targetAudio.bass=e(Number(t[F.bass])),this.targetAudio.mid=e(Number(t[F.mid])),this.targetAudio.treble=e(Number(t[F.treble])),this.targetAudio.onset=e(Number(t[F.onset])),this.targetAudio.voice=e(Number(t[F.voice])),this.targetAudio.piano=e(Number(t[F.piano_pulse])),this.targetAudio.crackle=e(Number(t[F.crackle_pulse])),this.targetAudio.breath=e(Number(t[F.breath_factor]));let i=Number(t[F.dim_factor]);Number.isFinite(i)&&i>0&&(this.targetAudio.dim=Math.max(.08,Math.min(1,i))),this.targetAudio.playingBit=Number(t[F.playing_bit])>.5?1:0;for(let l=0;l<24;l++)this.targetBands[l]=e(Number(t[F.bands_start+l]));let o=this.targetAudio.piano,a=this.targetAudio.onset,s=o>.24&&this.prevPiano<=.24||o-this.prevPiano>.16,n=a>.36&&this.prevOnset<=.36||a-this.prevOnset>.22;if((s||n)&&this.animTime-this.lastRippleTime>.18){let l=this.rippleCursor*1664525+Math.floor(this.animTime*120)>>>0,u=.18+(l&255)/255*.64,p=.2+(l>>>8&255)/255*.6;this.pushRipple(u,p,Math.max(o,a*.85))}this.prevPiano=o,this.prevOnset=a}setActive(t){if(this.fallback){this.fallback.setActive(t);return}this.active=t,this.parked=!t,t?this.syncLoopState():(this.warmUp(),this.lastStepTimeDelta=0,this.rafId!==null&&cancelAnimationFrame(this.rafId),this.rafId=null),this.syncVideoPlayback()}setFrozen(t){if(this.fallback){this.fallback.setFrozen(t);return}this.frozen=t,t&&(this.lastStepTimeDelta=0),this.syncLoopState(),this.syncVideoPlayback()}getRenderScale(){return this.renderScale}setParticleDensity(t){let e=Math.max(.05,Math.min(1.5,t));this.pointCount=Math.max(1,Math.round(he*e)),this.hearthEmberCount=Math.max(1,Math.round(pe*e)),(this.isReducedMotion()||this.frozen)&&this.syncLoopState()}setTextRect(t){if(this.fallback){this.fallback.setTextRect(t);return}this.textRect={x:Number.isFinite(t.x)?t.x:0,y:Number.isFinite(t.y)?t.y:0,w:Number.isFinite(t.w)?t.w:0,h:Number.isFinite(t.h)?t.h:0},(this.isReducedMotion()||this.frozen)&&this.syncLoopState()}setPointer(t,e,i,o){if(this.fallback){this.fallback.setPointer(t,e,i,o);return}let a=Math.max(0,Math.min(1,t)),s=Math.max(0,Math.min(1,e)),n=i&&!this.pointer.down;i?this.pointer.down?this.prevPointer={px:this.pointer.px,py:this.pointer.py,hasPrev:!0}:this.prevPointer={px:a,py:s,hasPrev:!0}:this.prevPointer.hasPrev=!1,this.pointer={px:a,py:s,down:i,speed:Math.max(0,o)},(n||i&&o>.7&&this.animTime-this.lastRippleTime>.14)&&this.pushRipple(a,s,n?.9:.58)}triggerScatter(){if(this.fallback){this.fallback.triggerScatter();return}this.isReducedMotion()||(this.scatterAmount=1)}async setBackdropImage(t,e){let i=++this.backdropToken;if(this.backdropUrl=t,this.backdropIsCustom=e,this.backdropIsVideo=!1,this.fallback){await this.fallback.setBackdropImage(t,e);return}if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,!t){this.currentBitmap?.close(),this.currentBitmap=null,this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.uploadFallbackImagePixel(),this.syncLoopState();return}let o=new AbortController;this.fetchAbort=o;try{let a=await fetch(t,{mode:"cors",signal:o.signal});if(i!==this.backdropToken||o.signal.aborted||this.destroyed)return;if(!a.ok)throw new Error(`HTTP ${a.status}`);let s=await a.blob();if(i!==this.backdropToken||o.signal.aborted||this.destroyed)return;let n=await it(s);if(i!==this.backdropToken||o.signal.aborted||this.destroyed){n.close();return}this.currentBitmap?.close(),this.currentBitmap=n,this.backdropAspect=n.width/Math.max(1,n.height),this.hasBackdropTex=!0,this.backdropKind=this.proceduralBackdrop()??(e?"custom_image":"station_image"),!this.contextLost&&!this.fallback&&this.uploadBitmapToTexture(n),this.syncLoopState()}catch(a){if(i!==this.backdropToken||o.signal.aborted||this.destroyed||a?.name==="AbortError")return;this.currentBitmap?.close(),this.currentBitmap=null,this.hasBackdropTex=!1,this.backdropKind="none",this.uploadFallbackImagePixel(),this.options.onBackdropError?.(a instanceof Error?a.message:String(a)),this.syncLoopState()}}async setBackdropVideo(t){let e=++this.backdropToken;if(this.backdropUrl=t,this.backdropIsCustom=!!t,this.backdropIsVideo=!!t,this.fallback){await this.fallback.setBackdropVideo(t);return}if(this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,!t){this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.videoState="idle",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.uploadFallbackImagePixel(),this.syncLoopState();return}let i=++this.videoToken,o=()=>i===this.videoToken&&e===this.backdropToken&&!this.destroyed,a=new AbortController;this.videoAbort=a;let s=document.createElement("video");s.crossOrigin="anonymous",s.muted=!0,s.loop=!0,s.playsInline=!0,s.preload="auto",this.videoEl=s,this.videoReady=!1,this.videoLoading=!0,this.videoState="loading",this.videoCommittedReadyState=0,this.videoErrorCode=0,this.videoLoadStartedAt=performance.now(),this.videoLoadMs=0,this.videoHasNewFrame=!1,this.videoLastTime=-1,this.videoHasRvfc=typeof s.requestVideoFrameCallback=="function",this.recordVideoEvent(`start:${i}`),this.softwareGl&&this.syncLoopState();let n=(u,p=0)=>{o()&&(this.recordVideoEvent(`error:${p}:${u.slice(0,48)}`),this.releaseVideoElement(),this.backdropIsVideo=!1,this.backdropIsCustom=!1,this.hasBackdropTex=!1,this.backdropKind="none",this.videoState="error",this.videoErrorCode=p,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.uploadFallbackImagePixel(),this.options.onBackdropError?.(u),this.syncLoopState())};this.videoProbeTimer=window.setTimeout(()=>{!this.videoReady&&o()&&n("Video backdrop readiness probe timed out after 10s",s.error?.code??0)},1e4);let l=u=>{if(!o()||this.videoReady)return;if(s.readyState<2){this.recordVideoEvent(`${u}:rs${s.readyState}`);return}let p=s.videoWidth||0,h=s.videoHeight||0;if(p<=0||h<=0||Math.max(p,h)>1920||Math.min(p,h)>1080){n(`Video backdrop resolution exceeds 1080p guard (${p}x${h})`,0);return}this.uploadVideoToTexture(s)&&(this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.videoReady=!0,this.videoLoading=!1,this.videoState="ready",this.videoCommittedReadyState=s.readyState,this.videoErrorCode=0,this.videoLoadMs=Math.round(performance.now()-this.videoLoadStartedAt),this.videoFramesPresented+=1,this.backdropAspect=p/Math.max(1,h),this.hasBackdropTex=!0,this.backdropKind=this.proceduralBackdrop()??"custom_video",this.videoLastTime=s.currentTime,this.videoHasNewFrame=!1,this.recordVideoEvent(`ready:${u}:${p}x${h}:${this.videoLoadMs}ms`),this.syncLoopState(),this.syncVideoPlayback())};s.addEventListener("error",()=>{let u=s.error?.code??0;n(`Video backdrop failed to load or decode (code=${u})`,u)},{signal:a.signal}),s.addEventListener("loadedmetadata",()=>{o()&&(this.recordVideoEvent(`meta:${s.videoWidth}x${s.videoHeight}`),s.readyState>=2&&l("loadedmetadata"))},{signal:a.signal}),s.addEventListener("loadeddata",()=>l("loadeddata"),{signal:a.signal}),s.addEventListener("canplay",()=>l("canplay"),{signal:a.signal}),s.addEventListener("canplaythrough",()=>l("canplaythrough"),{signal:a.signal}),s.addEventListener("playing",()=>l("playing"),{signal:a.signal}),s.src=t,s.load(),s.play().catch(()=>{}),s.readyState>=2&&l("sync")}startVideoRvfc(){let t=this.videoEl;if(!t||!this.videoReady||!this.videoHasRvfc||this.videoRvfcId!==null||typeof t.requestVideoFrameCallback!="function")return;let e=this.videoToken,i=()=>{this.videoRvfcId=null,!(e!==this.videoToken||this.destroyed||!this.videoEl)&&(this.videoHasNewFrame=!0,this.videoFramesPresented+=1,!this.contextLost&&!this.fallback&&this.rafId===null&&this.videoReady&&this.uploadVideoToTexture(this.videoEl)&&this.renderFrame(0),this.shouldPlayVideo()&&(this.videoRvfcId=this.videoEl.requestVideoFrameCallback(i)))};this.videoRvfcId=t.requestVideoFrameCallback(i)}stopVideoRvfc(){let t=this.videoEl;t&&this.videoRvfcId!==null&&typeof t.cancelVideoFrameCallback=="function"&&t.cancelVideoFrameCallback(this.videoRvfcId),this.videoRvfcId=null}shouldPlayVideo(){return this.active&&!this.isPageHidden()&&!this.frozen&&!this.isReducedMotion()&&!this.isPausedIdle()}syncVideoPlayback(){let t=this.videoEl;!t||!this.videoReady||(this.shouldPlayVideo()?(t.play().catch(()=>{}),this.startVideoRvfc()):(t.pause(),this.stopVideoRvfc()))}releaseVideoElement(){this.videoToken+=1,this.videoLoading=!1,this.videoProbeTimer!==null&&(clearTimeout(this.videoProbeTimer),this.videoProbeTimer=null),this.stopVideoRvfc(),this.videoAbort?.abort(),this.videoAbort=null;let t=this.videoEl;this.videoEl=null,this.videoReady=!1,this.videoHasNewFrame=!1,this.videoLastTime=-1,t&&(t.pause(),t.removeAttribute("src"),t.load())}releaseMedia(){this.backdropToken+=1,this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,this.backdropIsVideo=!1,this.hasBackdropTex=!1,this.backdropKind=this.proceduralBackdrop()??"none",this.fallback?this.fallback.releaseMedia():this.contextLost||this.uploadFallbackImagePixel()}resize(t,e,i){if(this.fallback){this.fallback.resize(t,e,i);return}if(t<=0||e<=0)return;let o=Math.max(1,Math.round(t)),a=Math.max(1,Math.round(e)),s=Math.max(1,Math.min(2,i||1));if(!this.fbosInitialized||!this.hasExplicitResize){this.hasExplicitResize=!0,this.applyImmediateResize(o,a,s),this.syncLoopState();return}o===this.logicalWidth&&a===this.logicalHeight&&s===this.dpr||(this.logicalWidth=o,this.logicalHeight=a,this.dpr=s,this.resizeDebounceId!==null&&window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=window.setTimeout(()=>{this.resizeDebounceId=null,!this.destroyed&&!this.contextLost&&!this.fallback&&(this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.syncLoopState())},100))}getDebugSnapshot(){if(this.fallback)return this.fallback.getDebugSnapshot();if(this.applyTelemetryWatchdog(performance.now(),0),!this.contextLost){let e=this.gl.getError();e!==this.gl.NO_ERROR&&(this.lastGlError=e)}let t=this.isReducedMotion()||this.frozen||!this.active||this.isPausedIdle()||this.isPageHidden();return{renderer:"webgl2",scene:this.getResolvedScene(),compileOk:this.compileOk,linkOk:this.linkOk,glError:this.lastGlError,timeDelta:t?0:this.lastStepTimeDelta,displayRms:this.smoothAudio.rms,renderScale:this.renderScale,contextLostCount:this.contextLostCount,active:this.active,reducedMotion:this.isReducedMotion(),frozen:this.frozen,backdropKind:this.backdropKind,stateRev:this.stateRev,softwareGl:this.softwareGl,rafCount:this.rafCount,videoState:this.videoState,videoReadyState:this.videoEl?.readyState??0,videoCommittedReadyState:this.videoCommittedReadyState,videoWidth:this.videoEl?.videoWidth??0,videoHeight:this.videoEl?.videoHeight??0,videoFramesPresented:this.videoFramesPresented,videoErrorCode:this.videoErrorCode,videoLoadMs:this.videoLoadMs,videoEvents:this.videoEvents.slice()}}destroy(){this.destroyed=!0,this.rafId!==null&&(cancelAnimationFrame(this.rafId),this.rafId=null),this.resizeDebounceId!==null&&(window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=null),this.osReducedMotionQuery?.removeEventListener("change",this.onReducedMotionChange),typeof document<"u"&&document.removeEventListener("visibilitychange",this.onVisibilityChange),this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.releaseMedia(),this.fallback?(this.fallback.destroy(),this.fallback=null):this.disposeGpuResources()}resetGpuHandles(){this.fbosInitialized=!1,this.maskWidth=0,this.maskHeight=0,this.particleWidth=0,this.particleHeight=0,this.ubo=null,this.emptyVao=null,this.progBackdrop=null,this.progRainMask=null,this.progRainGlass=null,this.progPointCloud=null,this.progPointCloudVariants={dust:null,full:null},this.progPointComposite=null,this.progHearthEmber=null,this.progHearthComposite=null,this.progMoonlitCaustics=null,this.imageTex=null,this.backdropTex=null,this.backdropFbo=null,this.rainMaskTexs=[null,null],this.rainMaskFbos=[null,null],this.pointSeedTex=null,this.hearthSeedTex=null,this.particleTex=null,this.particleFbo=null,this.pointTex=null,this.pointFbo=null}switchToPermanentFallback2d(){if(this.fallback)return;this.resizeDebounceId!==null&&(window.clearTimeout(this.resizeDebounceId),this.resizeDebounceId=null),this.canvas.removeEventListener("webglcontextlost",this.handleContextLost),this.canvas.removeEventListener("webglcontextrestored",this.handleContextRestored),this.releaseVideoElement(),this.fetchAbort?.abort(),this.fetchAbort=null,this.currentBitmap?.close(),this.currentBitmap=null,this.resetGpuHandles();let t=this.canvas.cloneNode(!1);this.canvas.replaceWith(t),this.canvas=t;let e=new oe(t,this.options,this.contextLostCount);this.fallback=e,this.state&&e.setState(this.state,this.stateRev),e.setTextRect(this.textRect),e.setActive(this.active),e.setFrozen(this.frozen),e.resize(this.logicalWidth,this.logicalHeight,this.dpr),this.backdropUrl&&(this.backdropIsVideo?e.setBackdropVideo(this.backdropUrl):e.setBackdropImage(this.backdropUrl,this.backdropIsCustom)),this.options.onRendererKindChange?.("canvas2d")}compileShader(t,e,i){let o=this.gl,a=o.createShader(t);if(!a)return this.compileOk=!1,null;if(o.shaderSource(a,e),o.compileShader(a),!o.getShaderParameter(a,o.COMPILE_STATUS)){let s=o.getShaderInfoLog(a)||"unknown shader error";return console.error(`[RadioWebGL2] Shader compile failed (${i}): ${s}`),this.compileOk=!1,o.deleteShader(a),null}return a}buildProgram(t,e,i,o){let a=this.gl,s=this.compileShader(a.VERTEX_SHADER,t,`${o}.vert`),n=this.compileShader(a.FRAGMENT_SHADER,e,`${o}.frag`);if(!s||!n)return s&&a.deleteShader(s),n&&a.deleteShader(n),this.linkOk=!1,null;let l=a.createProgram();if(!l)return a.deleteShader(s),a.deleteShader(n),this.linkOk=!1,null;if(a.attachShader(l,s),a.attachShader(l,n),a.linkProgram(l),a.deleteShader(s),a.deleteShader(n),!a.getProgramParameter(l,a.LINK_STATUS)){let h=a.getProgramInfoLog(l)||"unknown link error";return console.error(`[RadioWebGL2] Program link failed (${o}): ${h}`),this.linkOk=!1,a.deleteProgram(l),null}let u=a.getUniformBlockIndex(l,"RadioUniforms");u!==a.INVALID_INDEX&&a.uniformBlockBinding(l,u,0);let p={};for(let h of i)p[h]=a.getUniformLocation(l,h);return{program:l,uniforms:p}}ensurePrograms(t){if(this.progBackdrop??(this.progBackdrop=this.buildProgram(te,Ee,["uImageTex"],"backdrop")),t==="rain_glass")this.progRainMask??(this.progRainMask=this.buildProgram(te,Fe,["uPrevMaskTex","uPrevPointer"],"rainMask")),this.progRainGlass??(this.progRainGlass=this.buildProgram(te,De,["uBackdropTex","uMaskTex"],"rainGlass"));else if(t==="hearth_ember")this.progHearthEmber??(this.progHearthEmber=this.buildProgram(Ae,Le,["uParticleSeedTex","uSeedTexWidth"],"hearthEmber")),this.progHearthComposite??(this.progHearthComposite=this.buildProgram(te,Ce,["uBackdropTex","uParticleTex"],"hearthComposite"));else if(t==="moonlit_caustics")this.progMoonlitCaustics??(this.progMoonlitCaustics=this.buildProgram(te,Be,["uBackdropTex","uRipples[0]","uRipples","uBreathe478"],"moonlitCaustics"));else{if(t!=="pure_glass"){let e=t==="dust_particles"&&this.pointPreset===0&&this.pointMorph===0,i=e?"dust":"full";this.progPointCloudVariants[i]||(this.progPointCloudVariants[i]=this.buildProgram(e?we:ve,Me,["uParticleSeedTex","uBackdropTex","uSeedTexWidth","uStride","uPreset","uPrevPreset","uMorph"],e?"pointCloudDust":"pointCloudFull")),this.dustOnly=e,this.progPointCloud=this.progPointCloudVariants[i]}this.progPointComposite??(this.progPointComposite=this.buildProgram(te,_e,["uBackdropTex","uPointTex","uPointParams"],"pointComposite"))}}initGpuResources(){let t=this.gl;for(this.compileOk=!0,this.linkOk=!0;t.getError()!==t.NO_ERROR;);this.emptyVao=t.createVertexArray(),t.bindVertexArray(this.emptyVao),this.ubo=t.createBuffer(),t.bindBuffer(t.UNIFORM_BUFFER,this.ubo),t.bufferData(t.UNIFORM_BUFFER,320,t.DYNAMIC_DRAW),t.bindBufferBase(t.UNIFORM_BUFFER,0,this.ubo),t.bindBuffer(t.UNIFORM_BUFFER,null),this.imageTex=t.createTexture(),this.uploadFallbackImagePixel(),this.pointSeedTex=t.createTexture(),t.bindTexture(t.TEXTURE_2D,this.pointSeedTex),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.NEAREST),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MAG_FILTER,t.NEAREST),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE),t.texImage2D(t.TEXTURE_2D,0,t.RGBA32F,ie,re,0,t.RGBA,t.FLOAT,ke(ie,re)),this.hearthSeedTex=t.createTexture(),t.bindTexture(t.TEXTURE_2D,this.hearthSeedTex),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.NEAREST),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MAG_FILTER,t.NEAREST),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE),t.texImage2D(t.TEXTURE_2D,0,t.RGBA32F,ae,ne,0,t.RGBA,t.FLOAT,Pe(ae,ne)),t.bindTexture(t.TEXTURE_2D,null)}uploadFallbackImagePixel(){if(!this.imageTex||this.contextLost)return;let t=this.gl;t.bindTexture(t.TEXTURE_2D,this.imageTex),t.pixelStorei(t.UNPACK_FLIP_Y_WEBGL,!1),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MIN_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_MAG_FILTER,t.LINEAR),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_S,t.CLAMP_TO_EDGE),t.texParameteri(t.TEXTURE_2D,t.TEXTURE_WRAP_T,t.CLAMP_TO_EDGE),t.texImage2D(t.TEXTURE_2D,0,t.RGBA8,1,1,0,t.RGBA,t.UNSIGNED_BYTE,new Uint8Array([22,17,14,255])),t.bindTexture(t.TEXTURE_2D,null)}uploadBitmapToTexture(t){if(!this.imageTex||this.contextLost)return;let e=this.gl;e.bindTexture(e.TEXTURE_2D,this.imageTex),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MAG_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_S,e.CLAMP_TO_EDGE),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_T,e.CLAMP_TO_EDGE),e.texImage2D(e.TEXTURE_2D,0,e.RGBA8,e.RGBA,e.UNSIGNED_BYTE,t),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.bindTexture(e.TEXTURE_2D,null)}uploadVideoToTexture(t){if(!this.imageTex||this.contextLost||t.readyState<2||t.videoWidth<=0||t.videoHeight<=0)return!1;let e=this.gl;try{return e.bindTexture(e.TEXTURE_2D,this.imageTex),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!0),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MIN_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_MAG_FILTER,e.LINEAR),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_S,e.CLAMP_TO_EDGE),e.texParameteri(e.TEXTURE_2D,e.TEXTURE_WRAP_T,e.CLAMP_TO_EDGE),e.texImage2D(e.TEXTURE_2D,0,e.RGBA8,e.RGBA,e.UNSIGNED_BYTE,t),e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.bindTexture(e.TEXTURE_2D,null),!0}catch(i){return e.pixelStorei(e.UNPACK_FLIP_Y_WEBGL,!1),e.bindTexture(e.TEXTURE_2D,null),this.releaseVideoElement(),this.backdropIsVideo=!1,this.backdropIsCustom=!1,this.hasBackdropTex=!1,this.backdropKind="none",this.uploadFallbackImagePixel(),this.options.onBackdropError?.(i instanceof Error?i.message:String(i)),!1}}createColorFbo(t,e,i,o,a){let s=this.gl,n=s.createTexture();s.bindTexture(s.TEXTURE_2D,n),s.texParameteri(s.TEXTURE_2D,s.TEXTURE_MIN_FILTER,a),s.texParameteri(s.TEXTURE_2D,s.TEXTURE_MAG_FILTER,s.LINEAR),s.texParameteri(s.TEXTURE_2D,s.TEXTURE_WRAP_S,s.CLAMP_TO_EDGE),s.texParameteri(s.TEXTURE_2D,s.TEXTURE_WRAP_T,s.CLAMP_TO_EDGE),s.texImage2D(s.TEXTURE_2D,0,i,t,e,0,o,s.UNSIGNED_BYTE,null),a===s.LINEAR_MIPMAP_LINEAR&&s.generateMipmap(s.TEXTURE_2D);let l=s.createFramebuffer();return s.bindFramebuffer(s.FRAMEBUFFER,l),s.framebufferTexture2D(s.FRAMEBUFFER,s.COLOR_ATTACHMENT0,s.TEXTURE_2D,n,0),s.clearColor(0,0,0,0),s.clear(s.COLOR_BUFFER_BIT),s.bindFramebuffer(s.FRAMEBUFFER,null),s.bindTexture(s.TEXTURE_2D,null),{fbo:l,tex:n}}applyImmediateResize(t,e,i){this.logicalWidth=Math.max(1,t),this.logicalHeight=Math.max(1,e),this.dpr=Math.max(1,Math.min(2,i));let o=Math.max(1,Math.round(this.logicalWidth*this.dpr*this.renderScale)),a=Math.max(1,Math.round(this.logicalHeight*this.dpr*this.renderScale));this.backingWidth=o,this.backingHeight=a,this.canvas.width=o,this.canvas.height=a,this.rebuildFramebuffers(o,a),this.fbosInitialized=!0}rebuildFramebuffers(t,e){if(this.contextLost)return;let i=this.gl;this.backdropFbo&&i.deleteFramebuffer(this.backdropFbo),this.backdropTex&&i.deleteTexture(this.backdropTex);let o=this.createColorFbo(t,e,i.RGBA8,i.RGBA,i.LINEAR_MIPMAP_LINEAR);this.backdropFbo=o.fbo,this.backdropTex=o.tex;let a=Math.max(1,Math.floor(t*.5)),s=Math.max(1,Math.floor(e*.5));this.particleFbo&&i.deleteFramebuffer(this.particleFbo),this.particleTex&&i.deleteTexture(this.particleTex);let n=this.createColorFbo(a,s,i.RGBA8,i.RGBA,i.LINEAR);this.particleFbo=n.fbo,this.particleTex=n.tex,this.particleWidth=a,this.particleHeight=s,this.pointFbo&&i.deleteFramebuffer(this.pointFbo),this.pointTex&&i.deleteTexture(this.pointTex);let l=this.createColorFbo(t,e,i.RGBA8,i.RGBA,i.LINEAR);this.pointFbo=l.fbo,this.pointTex=l.tex;let u=this.rainMaskFbos[this.rainMaskPing],p=this.maskWidth,h=this.maskHeight,m=1-this.rainMaskPing;this.rainMaskFbos[m]&&i.deleteFramebuffer(this.rainMaskFbos[m]),this.rainMaskTexs[m]&&i.deleteTexture(this.rainMaskTexs[m]);let b=this.createColorFbo(a,s,i.RG8,i.RG,i.LINEAR),x=this.createColorFbo(a,s,i.RG8,i.RG,i.LINEAR);u&&p>0&&h>0&&b.fbo&&(i.bindFramebuffer(i.READ_FRAMEBUFFER,u),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,b.fbo),i.blitFramebuffer(0,0,p,h,0,0,a,s,i.COLOR_BUFFER_BIT,i.LINEAR),i.bindFramebuffer(i.READ_FRAMEBUFFER,null),i.bindFramebuffer(i.DRAW_FRAMEBUFFER,null)),this.rainMaskFbos[this.rainMaskPing]&&i.deleteFramebuffer(this.rainMaskFbos[this.rainMaskPing]),this.rainMaskTexs[this.rainMaskPing]&&i.deleteTexture(this.rainMaskTexs[this.rainMaskPing]),this.rainMaskFbos=[b.fbo,x.fbo],this.rainMaskTexs=[b.tex,x.tex],this.rainMaskPing=0,this.maskWidth=a,this.maskHeight=s}disposeGpuResources(){let t=this.gl;this.ubo&&t.deleteBuffer(this.ubo),this.emptyVao&&t.deleteVertexArray(this.emptyVao);for(let e of[this.progBackdrop,this.progRainMask,this.progRainGlass,this.progPointCloud,this.progPointCloudVariants.dust,this.progPointCloudVariants.full,this.progPointComposite,this.progHearthEmber,this.progHearthComposite,this.progMoonlitCaustics])e?.program&&t.deleteProgram(e.program);for(let e of[this.imageTex,this.backdropTex,this.rainMaskTexs[0],this.rainMaskTexs[1],this.pointSeedTex,this.hearthSeedTex,this.particleTex,this.pointTex])e&&t.deleteTexture(e);for(let e of[this.backdropFbo,this.rainMaskFbos[0],this.rainMaskFbos[1],this.particleFbo,this.pointFbo])e&&t.deleteFramebuffer(e);this.ubo=null,this.emptyVao=null,this.progBackdrop=null,this.progRainMask=null,this.progRainGlass=null,this.progPointCloud=null,this.progPointCloudVariants={dust:null,full:null},this.progPointComposite=null,this.progHearthEmber=null,this.progHearthComposite=null,this.progMoonlitCaustics=null,this.imageTex=null,this.backdropTex=null,this.backdropFbo=null,this.rainMaskTexs=[null,null],this.rainMaskFbos=[null,null],this.pointSeedTex=null,this.hearthSeedTex=null,this.particleTex=null,this.particleFbo=null,this.pointTex=null,this.pointFbo=null}syncLoopState(){if(!(this.destroyed||this.contextLost||this.fallback)){if(!this.state||!this.fbosInitialized||this.parked||this.isPageHidden()||this.softwareGl&&this.videoLoading){this.lastStepTimeDelta=0,this.rafId!==null&&cancelAnimationFrame(this.rafId),this.rafId=null;return}this.rafId===null&&(this.lastRafAt=performance.now(),this.rafId=requestAnimationFrame(this.onRaf))}}stepPerformanceGovernor(t){if(this.options.renderScaleLock===void 0){if(this.governorSamples+=1,this.ewmaFrameMs=this.ewmaFrameMs*(1-He)+t*He,this.ewmaFrameMs>22){let e=this.ewmaFrameMs>80||this.softwareGl,i=e?3:this.ewmaFrameMs>40?8:20;if(this.governorSamples<i)return;let o=e?2:1,a=be.findIndex(s=>s<this.renderScale-.01);a!==-1&&(a=Math.min(be.length-1,a+o-1),this.renderScale=be[a],this.ewmaFrameMs=16,this.governorSamples=0,this.fastStreak=0,this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.renderFrame(0));return}t<13?(this.fastStreak+=1,this.fastStreak>=90&&this.renderScale<1&&(this.renderScale=Math.min(1,Math.round((this.renderScale+.1)*100)/100),this.fastStreak=0,this.ewmaFrameMs=12,this.applyImmediateResize(this.logicalWidth,this.logicalHeight,this.dpr),this.renderFrame(0))):this.fastStreak=0}}applyTelemetryWatchdog(t,e){if(this.lastTelemetryAt===0){this.zeroAllAudio();return}let i=t-this.lastTelemetryAt;if(i>145)this.zeroAllAudio();else if(i>120){let s=Math.max(0,1-(i-120)/25);this.smoothAudio.rms=this.targetAudio.rms*s,this.smoothAudio.bass=this.targetAudio.bass*s,this.smoothAudio.mid=this.targetAudio.mid*s,this.smoothAudio.treble=this.targetAudio.treble*s,this.smoothAudio.onset=this.targetAudio.onset*s,this.smoothAudio.voice=this.targetAudio.voice*s,this.smoothAudio.piano=this.targetAudio.piano*s,this.smoothAudio.crackle=this.targetAudio.crackle*s;for(let n=0;n<24;n++)this.smoothBands[n]=this.targetBands[n]*s}else{let s=e>0?1-Math.exp(-e*18):1,n=(l,u)=>l+(u-l)*s;this.smoothAudio.rms=n(this.smoothAudio.rms,this.targetAudio.rms),this.smoothAudio.bass=n(this.smoothAudio.bass,this.targetAudio.bass),this.smoothAudio.mid=n(this.smoothAudio.mid,this.targetAudio.mid),this.smoothAudio.treble=n(this.smoothAudio.treble,this.targetAudio.treble),this.smoothAudio.onset=n(this.smoothAudio.onset,this.targetAudio.onset),this.smoothAudio.voice=n(this.smoothAudio.voice,this.targetAudio.voice),this.smoothAudio.piano=n(this.smoothAudio.piano,this.targetAudio.piano),this.smoothAudio.crackle=n(this.smoothAudio.crackle,this.targetAudio.crackle),this.smoothAudio.breath=n(this.smoothAudio.breath,this.targetAudio.breath),this.smoothAudio.dim=n(this.smoothAudio.dim,this.targetAudio.dim);for(let l=0;l<24;l++)this.smoothBands[l]=n(this.smoothBands[l],this.targetBands[l])}let o=(this.smoothAudio.rms*.08+(this.smoothAudio.breath-.5)*.08)*(this.state?.visual.reactivity??.55),a=e>0?1-Math.exp(-2*Math.PI*.7*e):0;this.wcagLumaMod+=(o-this.wcagLumaMod)*a,this.wcagLumaMod=Math.max(-.12,Math.min(.12,this.wcagLumaMod))}zeroAllAudio(){this.targetAudio.rms=0,this.targetAudio.bass=0,this.targetAudio.mid=0,this.targetAudio.treble=0,this.targetAudio.onset=0,this.targetAudio.voice=0,this.targetAudio.piano=0,this.targetAudio.crackle=0,this.targetAudio.playingBit=0,this.targetBands.fill(0),this.smoothAudio.rms=0,this.smoothAudio.bass=0,this.smoothAudio.mid=0,this.smoothAudio.treble=0,this.smoothAudio.onset=0,this.smoothAudio.voice=0,this.smoothAudio.piano=0,this.smoothAudio.crackle=0,this.smoothBands.fill(0),this.wcagLumaMod=0}updateUbo(t){let e=this.gl,i=this.uboData,o=this.state?.visual,a=ze[this.state?.lamp_color??"amber"]??ze.amber,s=this.isReducedMotion()?1:0,n=this.getTimeScale(),l=o?.intensity??.68,u=o?.mist??.42,p=o?.refraction??.58,h=o?.reactivity??.55,m=o?.camera_motion??.45,b=o?.glass_opacity??.52,x=o?.backdrop_mode??"pure",P=x==="fluid"?1:x==="custom"?2:x==="pure"?3:0,T=Math.max(6,Math.min(14,14-u*8));i[0]=this.backingWidth,i[1]=this.backingHeight,i[2]=this.backingWidth/Math.max(1,this.backingHeight),i[3]=this.renderScale,i[4]=this.animTime,i[5]=n,i[6]=t,i[7]=s,i[8]=l,i[9]=u,i[10]=p,i[11]=h,i[12]=m,i[13]=b,i[14]=this.scatterAmount,i[15]=this.targetAudio.playingBit,i[16]=this.smoothAudio.rms,i[17]=this.smoothAudio.bass,i[18]=this.smoothAudio.mid,i[19]=this.smoothAudio.treble,i[20]=this.smoothAudio.onset,i[21]=this.smoothAudio.voice,i[22]=this.smoothAudio.piano,i[23]=this.smoothAudio.crackle,i[24]=this.smoothAudio.breath,i[25]=this.smoothAudio.dim,i[26]=this.hasBackdropTex?1:0,i[27]=this.backdropAspect,i[28]=a.primary[0],i[29]=a.primary[1],i[30]=a.primary[2],i[31]=T,i[32]=a.core[0],i[33]=a.core[1],i[34]=a.core[2],i[35]=this.wcagLumaMod,i[36]=a.stageBg[0],i[37]=a.stageBg[1],i[38]=a.stageBg[2],i[39]=P,i[40]=this.textRect.x,i[41]=this.textRect.y,i[42]=this.textRect.w,i[43]=this.textRect.h,i[44]=this.pointer.px,i[45]=this.pointer.py,i[46]=this.pointer.down?1:0,i[47]=this.pointer.speed,i[48]=a.fluidA[0],i[49]=a.fluidA[1],i[50]=a.fluidA[2],i[51]=0,i[52]=a.fluidB[0],i[53]=a.fluidB[1],i[54]=a.fluidB[2],i[55]=0;for(let E=0;E<24;E++)i[56+E]=this.smoothBands[E];e.bindBuffer(e.UNIFORM_BUFFER,this.ubo),e.bufferSubData(e.UNIFORM_BUFFER,0,i),e.bindBuffer(e.UNIFORM_BUFFER,null)}renderFrame(t){if(this.contextLost||this.fallback||!this.fbosInitialized||!this.compileOk||!this.linkOk)return;let e=this.gl;this.videoEl&&this.videoReady&&!this.proceduralBackdrop()&&(this.videoHasRvfc?this.videoHasNewFrame:this.videoEl.readyState>=2&&this.videoEl.currentTime!==this.videoLastTime)&&(this.videoHasNewFrame=!1,this.videoLastTime=this.videoEl.currentTime,this.uploadVideoToTexture(this.videoEl)),this.updateUbo(t);let i=this.getResolvedScene();if(this.ensurePrograms(i),!this.compileOk||!this.linkOk)return;if(i!=="rain_glass"&&i!=="hearth_ember"&&i!=="moonlit_caustics"){let a=i==="pure_glass"?this.pointPreset:ge(i);a!==this.pointPreset&&(this.pointPrevPreset=this.pointPreset,this.pointPreset=a,this.pointMorph=this.isReducedMotion()?0:1,this.pointMorphStartAt=performance.now())}if(this.pointMorph>0&&(this.pointMorph=Math.max(0,1-(performance.now()-this.pointMorphStartAt)/900)),e.bindVertexArray(this.emptyVao),e.disable(e.DEPTH_TEST),e.disable(e.CULL_FACE),e.disable(e.BLEND),this.progBackdrop&&this.backdropFbo&&this.backdropTex&&this.imageTex&&(e.bindFramebuffer(e.FRAMEBUFFER,this.backdropFbo),e.viewport(0,0,this.backingWidth,this.backingHeight),e.useProgram(this.progBackdrop.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.imageTex),e.uniform1i(this.progBackdrop.uniforms.uImageTex,0),e.drawArrays(e.TRIANGLES,0,3),e.bindFramebuffer(e.FRAMEBUFFER,null),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.generateMipmap(e.TEXTURE_2D),e.bindTexture(e.TEXTURE_2D,null)),i==="rain_glass"){let a=this.rainMaskPing,s=1-a,n=this.rainMaskTexs[a],l=this.rainMaskFbos[s];this.progRainMask&&n&&l&&(e.bindFramebuffer(e.FRAMEBUFFER,l),e.viewport(0,0,this.maskWidth,this.maskHeight),e.useProgram(this.progRainMask.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,n),e.uniform1i(this.progRainMask.uniforms.uPrevMaskTex,0),e.uniform4f(this.progRainMask.uniforms.uPrevPointer,this.prevPointer.px,this.prevPointer.py,this.prevPointer.hasPrev?1:0,0),e.drawArrays(e.TRIANGLES,0,3),this.rainMaskPing=s,e.bindFramebuffer(e.FRAMEBUFFER,null),e.bindTexture(e.TEXTURE_2D,null));let u=this.rainMaskTexs[this.rainMaskPing];this.progRainGlass&&this.backdropTex&&u&&(e.bindFramebuffer(e.FRAMEBUFFER,null),e.viewport(0,0,this.backingWidth,this.backingHeight),e.useProgram(this.progRainGlass.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.uniform1i(this.progRainGlass.uniforms.uBackdropTex,0),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,u),e.uniform1i(this.progRainGlass.uniforms.uMaskTex,1),e.drawArrays(e.TRIANGLES,0,3),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,null),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null))}else if(i==="hearth_ember")this.progHearthEmber&&this.particleFbo&&this.hearthSeedTex&&(e.bindFramebuffer(e.FRAMEBUFFER,this.particleFbo),e.viewport(0,0,this.particleWidth,this.particleHeight),e.clearColor(0,0,0,0),e.clear(e.COLOR_BUFFER_BIT),e.enable(e.BLEND),e.blendFunc(e.ONE,e.ONE_MINUS_SRC_ALPHA),e.useProgram(this.progHearthEmber.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.hearthSeedTex),e.uniform1i(this.progHearthEmber.uniforms.uParticleSeedTex,0),e.uniform1i(this.progHearthEmber.uniforms.uSeedTexWidth,ae),e.drawArraysInstanced(e.TRIANGLES,0,6,this.hearthEmberCount),e.disable(e.BLEND),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null),e.bindFramebuffer(e.FRAMEBUFFER,null)),this.progHearthComposite&&this.backdropTex&&this.particleTex&&(e.bindFramebuffer(e.FRAMEBUFFER,null),e.viewport(0,0,this.backingWidth,this.backingHeight),e.useProgram(this.progHearthComposite.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.uniform1i(this.progHearthComposite.uniforms.uBackdropTex,0),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,this.particleTex),e.uniform1i(this.progHearthComposite.uniforms.uParticleTex,1),e.drawArrays(e.TRIANGLES,0,3),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,null),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null));else if(i==="moonlit_caustics"){if(this.progMoonlitCaustics&&this.backdropTex){e.bindFramebuffer(e.FRAMEBUFFER,null),e.viewport(0,0,this.backingWidth,this.backingHeight),e.useProgram(this.progMoonlitCaustics.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.uniform1i(this.progMoonlitCaustics.uniforms.uBackdropTex,0);let a=this.progMoonlitCaustics.uniforms["uRipples[0]"]??this.progMoonlitCaustics.uniforms.uRipples;a&&e.uniform4fv(a,this.ripples);let s=this.progMoonlitCaustics.uniforms.uBreathe478;s&&e.uniform1f(s,this.state?.lamp_mode==="breathe_478"?1:0),e.drawArrays(e.TRIANGLES,0,3),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null)}}else{let a=i==="pure_glass"?-1:ge(i),s=a===1,n=this.softwareGl&&!this.options.fullDensity,l=n?6:this.renderScale<.75?2:1;if(this.progPointCloud&&this.pointFbo&&this.pointSeedTex&&this.backdropTex&&a>=0&&(e.bindFramebuffer(e.FRAMEBUFFER,this.pointFbo),e.viewport(0,0,this.backingWidth,this.backingHeight),e.clearColor(0,0,0,0),e.clear(e.COLOR_BUFFER_BIT),e.enable(e.BLEND),e.blendFunc(e.ONE,e.ONE),e.useProgram(this.progPointCloud.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.pointSeedTex),e.uniform1i(this.progPointCloud.uniforms.uParticleSeedTex,0),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.uniform1i(this.progPointCloud.uniforms.uBackdropTex,1),e.uniform1i(this.progPointCloud.uniforms.uSeedTexWidth,ie),e.uniform1i(this.progPointCloud.uniforms.uStride,l),e.uniform1i(this.progPointCloud.uniforms.uPreset,this.pointPreset),e.uniform1i(this.progPointCloud.uniforms.uPrevPreset,this.pointPrevPreset),e.uniform1f(this.progPointCloud.uniforms.uMorph,this.pointMorph),e.drawArraysInstanced(e.TRIANGLES,0,6,Math.max(1,Math.floor(this.pointCount/l))),e.disable(e.BLEND),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,null),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null),e.bindFramebuffer(e.FRAMEBUFFER,null)),this.progPointComposite&&this.backdropTex&&this.pointTex){e.bindFramebuffer(e.FRAMEBUFFER,null),e.viewport(0,0,this.backingWidth,this.backingHeight),e.useProgram(this.progPointComposite.program),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,this.backdropTex),e.uniform1i(this.progPointComposite.uniforms.uBackdropTex,0),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,this.pointTex),e.uniform1i(this.progPointComposite.uniforms.uPointTex,1);let u=this.state?.visual.refraction??.58,p=b=>b===1?.07:1,h=this.pointMorph,m=a<0?1:h>0?p(this.pointPrevPreset)*h+p(this.pointPreset)*(1-h):p(this.pointPreset);e.uniform4f(this.progPointComposite.uniforms.uPointParams,m,a<0?0:1.5,n?0:u*.9,0),e.drawArrays(e.TRIANGLES,0,3),e.activeTexture(e.TEXTURE1),e.bindTexture(e.TEXTURE_2D,null),e.activeTexture(e.TEXTURE0),e.bindTexture(e.TEXTURE_2D,null)}}let o=e.getError();this.lastGlError=o===e.NO_ERROR?0:o}};function Ge(c,t={}){let e=c.getContext("webgl2",{alpha:!1,antialias:!1,depth:!1,stencil:!1,preserveDrawingBuffer:!0,powerPreference:"high-performance"});return e?(t.onRendererKindChange?.("webgl2"),new ye(c,e,t)):(t.onRendererKindChange?.("canvas2d"),new oe(c,t,0))}function xe(c){return c&&c.toLowerCase().startsWith("en")?"en-US":"zh-CN"}var at={pageTitle:"\u5FAE\u5149\u6DF1\u591C\u7535\u53F0",backToShelf:"\u56DE\u5230\u4E66\u623F",backToReader:"\u8FD4\u56DE\u9605\u8BFB",toggleSidebar:"\u5207\u6362\u4FA7\u8FB9\u680F",showSidebar:"\u5C55\u5F00\u4FA7\u8FB9\u680F",hideSidebar:"\u6536\u8D77\u4FA7\u8FB9\u680F",sleepTimer:"\u7761\u7720\u5B9A\u65F6",sleepRemaining:c=>`${c} \u5206\u949F\u540E\u9759\u9ED8`,sleepOff:"\u5B9A\u65F6\u5173\u95ED",freezeFrame:"\u9759\u5E27\u62A4\u773C",unfreezeFrame:"\u6062\u590D\u52A8\u6001",pureGlowEnter:"\u7EAF\u4EAB\u5FAE\u5149",pureGlowExit:"\u9000\u51FA\u7EAF\u4EAB",play:"\u64AD\u653E\u7535\u53F0",pause:"\u6682\u505C\u7535\u53F0",prevStation:"\u4E0A\u4E00\u7535\u53F0",nextStation:"\u4E0B\u4E00\u7535\u53F0",nextSegment:"\u5207\u6362\u591C\u8BDD\u6BB5\u843D",saveToJournal:"\u6458\u5F55\u5230\u624B\u8D26",favoriteAdd:"\u6536\u85CF\u7535\u53F0",favoriteRemove:"\u53D6\u6D88\u6536\u85CF",fxConsole:"\u5149\u5F71\u63A7\u5236\u53F0",stationSwitcher:"\u7535\u53F0\u9891\u6BB5\u76EE\u5F55",exploreDrawer:"\u53D1\u73B0\u66F4\u591A\u7535\u53F0",commandPalette:"\u5FEB\u6377\u547D\u4EE4",closePanel:"\u5173\u95ED\u9762\u677F",topBarLabel:"\u7535\u53F0\u9876\u90E8\u63A7\u5236\u680F",toolbarLabel:"\u7535\u53F0\u821E\u53F0\u5DE5\u5177\u680F",toolbarGroupPlayback:"\u64AD\u653E\u63A7\u5236",toolbarGroupAtmosphere:"\u5149\u5F71\u4E0E\u9891\u9053",stageLabel:"\u6DF1\u591C\u7535\u53F0\u591C\u8BDD\u821E\u53F0",fmRibbonLabel:"\u8C03\u9891\u6807\u5C3A\u4E0E\u97F3\u91CF",fmSliderLabel:"\u8C03\u9891\u9891\u7387",volumeLabel:"\u7535\u53F0\u97F3\u91CF",statusTuning:"\u6B63\u5728\u8C03\u9891\u5BFB\u53F0",statusConnecting:"\u6B63\u5728\u63A5\u5165\u7535\u53F0\u4FE1\u53F7",statusOffline:"\u79BB\u7EBF\u6E29\u67D4\u7EED\u64AD\u4E2D",statusHostSpeaking:"\u591C\u8BDD\u64AD\u8BB2\u4E2D",statusPaused:"\u5DF2\u6682\u505C",statusFrozen:"\u753B\u9762\u5DF2\u5B9A\u683C",noStationSelected:"\u6DF1\u591C\u5FAE\u5149\u9891\u9053",defaultLyricLine:"\u7A97\u5916\u591C\u8272\u6B63\u6D53\uFF0C\u684C\u706F\u7559\u4E00\u76CF\u7ED9\u4F60\u3002",fxTitle:"\u7A97\u666F\u5149\u5F71\u8C03\u8282",sceneLabel:"\u610F\u5883\u7A97\u666F",sceneAuto:"\u968F\u53F0\u81EA\u52A8",sceneAutoDesc:"\u8DDF\u968F\u7535\u53F0\u5207\u6362\u610F\u5883",sceneRainGlass:"\u96E8\u591C\u73BB\u7483\u7A97",sceneRainGlassDesc:"\u96E8\u6EF4\u505C\u7559 \xB7 \u6C47\u805A \xB7 \u6ED1\u843D",sceneDustParticles:"\u661F\u5C18",sceneDustParticlesDesc:"\u6781\u7EC6\u661F\u70B9 \xB7 \u547C\u5438\u95EA\u70C1",sceneCoverMosaic:"\u5C01\u9762\u7C92\u5B50",sceneCoverMosaicDesc:"\u5E95\u666F\u5316\u4E3A\u70B9\u9635",sceneStarRiver:"\u661F\u6CB3",sceneStarRiverDesc:"\u4E94\u9053\u661F\u6D41 \xB7 \u968F\u58F0\u5FAE\u4EAE",sceneEclipseHalo:"\u6708\u8680\u5723\u73AF",sceneEclipseHaloDesc:"\u9ED1\u66DC\u8F68\u9053 \xB7 \u51B7\u91D1\u65E5\u5195",sceneNeonDrizzle:"\u96E8\u5E55\u9713\u8679",sceneNeonDrizzleDesc:"\u57CE\u5E02\u96E8\u4E1D \xB7 \u8272\u8C31\u6B8B\u5149",scenePrismFlock:"\u6298\u5149\u8776\u7FA4",scenePrismFlockDesc:"\u6298\u7EB8\u7FFC\u9635 \xB7 \u5149\u8C31\u8FC1\u5F99",sceneAbyssalBloom:"\u6DF1\u6D77\u7EFD\u653E",sceneAbyssalBloomDesc:"\u751F\u7269\u8367\u5149 \xB7 \u6F6E\u6C50\u82B1\u51A0",sceneSonicTopography:"\u97F3\u57DF\u56DE\u54CD",sceneSonicTopographyDesc:"\u4E8C\u5341\u56DB\u9891\u6BB5\u5730\u5F62",sceneVinylOrbit:"\u5531\u7247",sceneVinylOrbitDesc:"\u540C\u5FC3\u7EB9\u8DEF \xB7 \u8776\u5F62\u53CD\u5149",sceneTunnelDrum:"\u6EDA\u7B52",sceneTunnelDrumDesc:"\u73AF\u5F62\u96A7\u9053 \xB7 \u8FCE\u9762\u800C\u6765",scenePlanet:"\u661F\u7403",scenePlanetDesc:"\u706F\u7167\u6C14\u6001\u661F \xB7 \u65AD\u7EED\u661F\u73AF",scenePureGlass:"\u865A\u7A7A",scenePureGlassDesc:"\u65E0\u7C92\u5B50 \xB7 \u7EAF\u51C0\u73BB\u7483",sceneHearthEmber:"\u58C1\u7089\u4F59\u70EC",sceneHearthEmberDesc:"\u6696\u7089\u706B\u661F \xB7 \u70ED\u6D6A\u5FAE\u6F3E",sceneMoonlitCaustics:"\u6708\u5149\u7126\u6563",sceneMoonlitCausticsDesc:"\u957F\u8679\u73BB\u7483 \xB7 \u6D9F\u6F2A\u5E72\u6D89",moodLabel:"\u65F6\u95F4\u5F20\u529B",moodCalm:"\u5FAE\u6F9C",moodBalanced:"\u5300\u606F",moodExpressive:"\u6F6E\u6C50",moodCustom:"\u81EA\u5B9A\u4E49",paramIntensity:"\u5149\u5F71\u6D53\u5EA6",paramMist:"\u7A97\u96FE\u5F25\u6563",paramRefraction:"\u73BB\u7483\u6298\u5C04",paramIntensityRain:"\u96E8\u52BF",paramMistRain:"\u96FE\u6C14",paramRefractionRain:"\u6298\u5C04\u7387",paramIntensityCloud:"\u661F\u70B9\u4EAE\u5EA6",paramMistCloud:"\u5149\u6655",paramRefractionCloud:"\u8272\u6563",paramReactivity:"\u58F0\u5149\u5F8B\u52A8",paramCameraMotion:"\u955C\u5934\u547C\u5438",paramGlassOpacity:"\u8BCD\u5361\u900F\u5149",lampColorLabel:"\u706F\u8272\u6C14\u6C1B",lampAmber:"\u6696\u7425\u73C0",lampEmber:"\u58C1\u7089\u70AD",lampStarry:"\u661F\u7802\u84DD",lampRose:"\u66AE\u73AB\u7470",lampModeLabel:"\u706F\u5149\u5F8B\u52A8",lampModeAudio:"\u968F\u58F0\u5FAE\u6F3E",lampModeBreathe:"\u56DB\u4E03\u516B\u547C\u5438",lampModeSteady:"\u6052\u6E29\u957F\u4EAE",backdropLabel:"\u7A97\u5916\u5E95\u666F",backdropPure:"\u7EAF\u51C0\u73BB\u7483",backdropStation:"\u7535\u53F0\u539F\u753B",backdropFluid:"\u6E10\u53D8\u6D41\u4F53",backdropCustom:"\u81EA\u9009\u5E95\u666F",textureLabel:"\u73BB\u7483\u4E0E\u7C92\u5B50",glassDispersion:"\u8272\u6563\u73BB\u7483",glassSoft:"\u8F7B\u91CF\u6BDB\u73BB\u7483",densityFine:"\u7EC6\u817B",densityBalanced:"\u5747\u8861",densityEco:"\u8282\u80FD",hotkeyHint:"[ ] \u5207\u6362\u610F\u5883 \xB7 G \u5207\u6362\u73BB\u7483\u8272\u6563",pickCustomBackdrop:"\u4E0A\u4F20\u56FE\u7247\u6216\u89C6\u9891",clearCustomBackdrop:"\u6E05\u9664\u81EA\u9009\u5E95\u666F",visualSlotsLabel:"\u89C6\u89C9\u914D\u65B9\u69FD\u4F4D",visualSlotNameLabel:"\u914D\u65B9\u540D\u79F0",visualSlotNamePlaceholder:"\u7559\u7A7A\u81EA\u52A8\u547D\u540D\uFF08\u6700\u591A 40 \u5B57\uFF09",visualSlotEmpty:"\u7A7A\u914D\u65B9\u4F4D",visualSlotSave:c=>`\u4FDD\u5B58\u81F3\u69FD\u4F4D ${c+1}`,visualSlotApply:c=>`\u5E94\u7528\u914D\u65B9\uFF1A${c}`,visualSlotDefaultName:(c,t)=>`${t} ${c+1}`,visualSlotSavedNotice:c=>`\u5DF2\u4FDD\u5B58\u914D\u65B9\u300C${c}\u300D`,firstEntryHint:"\u62D6\u52A8\u4E0B\u65B9\u6807\u5C3A\u8C03\u9891\uFF0C\u70B9\u51FB\u53F3\u4FA7\u8C03\u97F3\u53F0\u8C03\u8282\u7A97\u666F\u4E0E\u706F\u8272",dismissHint:"\u5173\u95ED\u63D0\u793A",stationsTitle:"\u5DF2\u8C03\u8C10\u9891\u9053",stationsEmpty:"\u6682\u65E0\u53EF\u7528\u7535\u53F0\u9891\u9053",openExplore:"\u6D4F\u89C8\u5168\u90E8\u7535\u53F0\u4E0E\u81EA\u5B9A\u4E49",dismissToast:"\u5173\u95ED\u63D0\u793A",pureGlowHint:"\u6309 P \u6216\u53CC\u51FB\u753B\u9762\u9000\u51FA\u7EAF\u4EAB",announcedFrozen:"\u5DF2\u5B9A\u683C\u5F53\u524D\u753B\u9762",announcedUnfrozen:"\u5DF2\u6062\u590D\u610F\u5883\u753B\u9762",announcedPureGlowOn:"\u5DF2\u8FDB\u5165\u7EAF\u4EAB\u5FAE\u5149\u6A21\u5F0F",announcedPureGlowOff:"\u5DF2\u9000\u51FA\u7EAF\u4EAB\u5FAE\u5149\u6A21\u5F0F",announcedPanelOpened:c=>`\u5DF2\u6253\u5F00${c}`,announcedPanelClosed:c=>`\u5DF2\u5173\u95ED${c}`},ot={pageTitle:"Glow Late-Night Radio",backToShelf:"Back to Study",backToReader:"Back to Reader",toggleSidebar:"Toggle sidebar",showSidebar:"Show sidebar",hideSidebar:"Hide sidebar",sleepTimer:"Sleep timer",sleepRemaining:c=>`${c} min left`,sleepOff:"Timer off",freezeFrame:"Freeze frame",unfreezeFrame:"Resume motion",pureGlowEnter:"Pure glow",pureGlowExit:"Exit pure glow",play:"Play radio",pause:"Pause radio",prevStation:"Previous station",nextStation:"Next station",nextSegment:"Next voice segment",saveToJournal:"Save line to journal",favoriteAdd:"Favorite station",favoriteRemove:"Remove favorite",fxConsole:"Atmosphere console",stationSwitcher:"Station dial directory",exploreDrawer:"Explore stations",commandPalette:"Command palette",closePanel:"Close panel",topBarLabel:"Radio top controls",toolbarLabel:"Radio stage toolbar",toolbarGroupPlayback:"Playback controls",toolbarGroupAtmosphere:"Atmosphere and stations",stageLabel:"Late-night radio lyric stage",fmRibbonLabel:"FM tuning scale and volume",fmSliderLabel:"FM frequency",volumeLabel:"Radio volume",statusTuning:"Tuning frequency",statusConnecting:"Connecting stream",statusOffline:"Offline ambient fallback",statusHostSpeaking:"Host speaking",statusPaused:"Paused",statusFrozen:"Frame frozen",noStationSelected:"Midnight Sanctuary",defaultLyricLine:"Night settles outside the pane while one warm lamp stays lit.",fxTitle:"Window Atmosphere",sceneLabel:"Scene",sceneAuto:"Auto by station",sceneAutoDesc:"Follows the tuned station",sceneRainGlass:"Rain Glass",sceneRainGlassDesc:"Drops linger, gather, slide",sceneDustParticles:"Star Dust",sceneDustParticlesDesc:"Fine points, slow twinkle",sceneCoverMosaic:"Cover Mosaic",sceneCoverMosaicDesc:"Backdrop rebuilt from points",sceneStarRiver:"Star River",sceneStarRiverDesc:"Five streams, audio glow",sceneEclipseHalo:"Eclipse Halo",sceneEclipseHaloDesc:"Obsidian orbits, cold gold corona",sceneNeonDrizzle:"Neon Drizzle",sceneNeonDrizzleDesc:"City rain, spectral afterglow",scenePrismFlock:"Prism Flock",scenePrismFlockDesc:"Folded wings, spectral migration",sceneAbyssalBloom:"Abyssal Bloom",sceneAbyssalBloomDesc:"Bioluminescent petal crown",sceneSonicTopography:"Sonic Topography",sceneSonicTopographyDesc:"24-band audio terrain",sceneVinylOrbit:"Vinyl",sceneVinylOrbitDesc:"Fine grooves, bow-tie sheen",sceneTunnelDrum:"Drum Tunnel",sceneTunnelDrumDesc:"Rings flying past you",scenePlanet:"Planet",scenePlanetDesc:"Lamp-lit giant, gapped ring",scenePureGlass:"Void",scenePureGlassDesc:"No particles, pure glass",sceneHearthEmber:"Hearth Ember",sceneHearthEmberDesc:"Warm sparks, gentle heat",sceneMoonlitCaustics:"Moonlit Caustics",sceneMoonlitCausticsDesc:"Fluted glass, ripple interference",moodLabel:"Motion cadence",moodCalm:"Calm",moodBalanced:"Balanced",moodExpressive:"Expressive",moodCustom:"Custom",paramIntensity:"Light intensity",paramMist:"Window mist",paramRefraction:"Glass refraction",paramIntensityRain:"Rain amount",paramMistRain:"Mist",paramRefractionRain:"Refraction",paramIntensityCloud:"Point brightness",paramMistCloud:"Halo",paramRefractionCloud:"Dispersion",paramReactivity:"Audio response",paramCameraMotion:"Camera drift",paramGlassOpacity:"Card translucency",lampColorLabel:"Lamp hue",lampAmber:"Warm Amber",lampEmber:"Hearth Ember",lampStarry:"Starry Slate",lampRose:"Dusk Rose",lampModeLabel:"Lamp rhythm",lampModeAudio:"Audio sync",lampModeBreathe:"4-7-8 breath",lampModeSteady:"Steady glow",backdropLabel:"Backdrop source",backdropPure:"Pure glass",backdropStation:"Station art",backdropFluid:"Gradient fluid",backdropCustom:"Custom media",textureLabel:"Glass and particles",glassDispersion:"Dispersion glass",glassSoft:"Light frosted",densityFine:"Fine",densityBalanced:"Balanced",densityEco:"Eco",hotkeyHint:"[ ] cycle scenes \xB7 G toggle glass dispersion",pickCustomBackdrop:"Upload image or video",clearCustomBackdrop:"Clear custom media",visualSlotsLabel:"Visual preset slots",visualSlotNameLabel:"Preset name",visualSlotNamePlaceholder:"Optional name (max 40 chars)",visualSlotEmpty:"Empty slot",visualSlotSave:c=>`Save to slot ${c+1}`,visualSlotApply:c=>`Apply preset: ${c}`,visualSlotDefaultName:(c,t)=>`${t} ${c+1}`,visualSlotSavedNotice:c=>`Saved preset "${c}"`,firstEntryHint:"Drag the FM dial to tune, or open the console on the right to shape light and window mood",dismissHint:"Dismiss hint",stationsTitle:"Tuned Channels",stationsEmpty:"No radio stations available",openExplore:"Browse all stations and custom",dismissToast:"Dismiss notice",pureGlowHint:"Press P or double-click canvas to exit",announcedFrozen:"Frame frozen",announcedUnfrozen:"Frame resumed",announcedPureGlowOn:"Pure glow mode enabled",announcedPureGlowOff:"Pure glow mode exited",announcedPanelOpened:c=>`Opened ${c}`,announcedPanelClosed:c=>`Closed ${c}`};function G(c){return c==="en-US"?ot:at}function Ue(c,t){let e=xe(t);c.lang=e;let i=G(e);return document.title=i.pageTitle,e}var Ne="http://www.w3.org/2000/svg",Re="--glass-filter",st=[{key:"card",selector:"#lyric-card"},{key:"dock",selector:"#right-toolbar",bevel:10},{key:"ribbon",selector:"#fm-ribbon",bevel:12},{key:"pill",selector:".top-btn",bevel:8},{key:"clock",selector:".top-clock",bevel:8},{key:"popover",selector:".glass-popover",bevel:14},{key:"hint",selector:"#entry-ritual-hint",bevel:8},{key:"glowpill",selector:"#pure-glow-pill",bevel:8}];function rt(){try{return typeof CSS<"u"&&(CSS.supports("backdrop-filter","url(#glow-glass-probe)")||CSS.supports("-webkit-backdrop-filter","url(#glow-glass-probe)"))}catch{return!1}}function nt(c,t,e,i){let o=Math.max(16,Math.round(c)),a=Math.max(16,Math.round(t)),s=Math.min(o,a),n=Math.max(4,Math.min(Math.round(e),Math.round(s/2))),l=Math.max(3,Math.min(Math.round(i),Math.round(s*.4))),u=(l/o).toFixed(4),p=(l/a).toFixed(4),h=`<svg xmlns="${Ne}" width="${o}" height="${a}" viewBox="0 0 ${o} ${a}"><defs><linearGradient id="gx" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="rgb(255,0,0)"/><stop offset="${u}" stop-color="rgb(128,0,0)"/><stop offset="${(1-Number(u)).toFixed(4)}" stop-color="rgb(128,0,0)"/><stop offset="1" stop-color="rgb(0,0,0)"/></linearGradient><linearGradient id="gy" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="rgb(0,255,0)"/><stop offset="${p}" stop-color="rgb(0,128,0)"/><stop offset="${(1-Number(p)).toFixed(4)}" stop-color="rgb(0,128,0)"/><stop offset="1" stop-color="rgb(0,0,0)"/></linearGradient><clipPath id="c"><rect width="${o}" height="${a}" rx="${n}"/></clipPath></defs><g clip-path="url(#c)"><rect width="${o}" height="${a}" fill="url(#gx)"/><rect width="${o}" height="${a}" fill="url(#gy)" style="mix-blend-mode:screen"/></g></svg>`;return`data:image/svg+xml;utf8,${encodeURIComponent(h)}`}function Z(c,t,e){let i=c.createElementNS(Ne,t);for(let[o,a]of Object.entries(e))i.setAttribute(o,a);return i}function Oe(c=document.documentElement){let t=c.ownerDocument??document,e=rt(),i="soft",o=null,a=null,s=[],n=null,l=null,u=m=>{let b=m.element.getBoundingClientRect(),x=Math.round(b.width),P=Math.round(b.height);if(x<12||P<12||x===m.lastW&&P===m.lastH)return;m.lastW=x,m.lastH=P;let T=t.defaultView?.getComputedStyle(m.element),E=T&&parseFloat(T.borderTopLeftRadius)||0,L=m.bevel>0?m.bevel:Math.max(6,Math.min(x,P)*.09);m.image.setAttribute("href",nt(x,P,E,L)),m.image.setAttribute("width",String(x)),m.image.setAttribute("height",String(P));let V=Math.max(6,L*1.6);m.filter.querySelectorAll("feDisplacementMap").forEach((S,k)=>{S.setAttribute("scale",(V*(1-k*.07)).toFixed(2))})},p=()=>{c.classList.toggle("glass-dispersion",i==="dispersion"&&e);for(let m of s)i==="dispersion"&&e?(u(m),m.element.style.setProperty(Re,`url(#${m.id}) saturate(1)`)):m.element.style.removeProperty(Re)},h=()=>{l!==null&&window.clearTimeout(l),l=window.setTimeout(()=>{if(l=null,!(i!=="dispersion"||!e))for(let m of s)m.lastW=0,m.lastH=0,u(m)},120)};if(e){o=Z(t,"svg",{width:"0",height:"0","aria-hidden":"true",focusable:"false"}),o.style.position="absolute",a=Z(t,"defs",{}),o.appendChild(a),t.body.appendChild(o);let m=0;for(let b of st){let x=Array.from(t.querySelectorAll(b.selector));for(let P of x){let T=`glow-glass-${b.key}-${m++}`,E=Z(t,"filter",{id:T,x:"0",y:"0",width:"100%",height:"100%",filterUnits:"objectBoundingBox",primitiveUnits:"userSpaceOnUse","color-interpolation-filters":"sRGB"}),L=Z(t,"feImage",{x:"0",y:"0",width:"16",height:"16",preserveAspectRatio:"none",result:"map"});E.appendChild(L);let V=[];["R","G","B"].forEach((S,k)=>{let y=Z(t,"feDisplacementMap",{in:"SourceGraphic",in2:"map",scale:String(18-k*1.3),xChannelSelector:"R",yChannelSelector:"G",result:`d${S}`});E.appendChild(y),V.push(`d${S}`)});let R={R:"1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0",G:"0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0",B:"0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0"};for(let S of["R","G","B"])E.appendChild(Z(t,"feColorMatrix",{in:`d${S}`,type:"matrix",values:R[S],result:`c${S}`}));E.appendChild(Z(t,"feBlend",{in:"cR",in2:"cG",mode:"screen",result:"cRG"})),E.appendChild(Z(t,"feBlend",{in:"cRG",in2:"cB",mode:"screen"})),a.appendChild(E),s.push({element:P,id:T,filter:E,image:L,bevel:b.bevel??0,lastW:0,lastH:0})}}if(typeof ResizeObserver=="function"){n=new ResizeObserver(()=>h());for(let b of s)n.observe(b.element)}window.addEventListener("resize",h)}return{supported:e,setMode(m){if(!e){i="soft",p();return}i=m,p()},getMode(){return i},refresh(){h()},destroy(){l!==null&&window.clearTimeout(l),n?.disconnect(),window.removeEventListener("resize",h),o?.remove();for(let m of s)m.element.style.removeProperty(Re);s.length=0}}}var lt=new Set(["serif","inter","simsun","times new roman","georgia","garamond","palatino"]),dt={scene:"auto",backdrop_mode:"pure",mood_preset:"balanced",intensity:.68,mist:.42,refraction:.58,reactivity:.55,camera_motion:.45,glass_opacity:.52},Ve={calm:{reactivity:.25,camera_motion:.18},balanced:{reactivity:.55,camera_motion:.45},expressive:{reactivity:.9,camera_motion:.8}},ee=88,de=108,We={fine:1,balanced:.6,eco:.32},$e="glowRadioFxPrefs";function N(c,t,e){return Number.isFinite(c)?Math.min(e,Math.max(t,c)):t}function le(c){return Math.round(N(c,ee,de)*10)/10}function ct(c,t){let e=(c||"").split(",").map(i=>i.trim()).filter(i=>{let o=i.replace(/^['"]|['"]$/g,"").trim().toLowerCase();return o.length>0&&!lt.has(o)});if(t){let i=`"${t.replace(/["\\]/g,"")}"`;e.some(o=>o.replace(/^['"]|['"]$/g,"").toLowerCase()===t.toLowerCase())||e.unshift(i)}return e.length===0?'"LXGW WenKai", "Source Han Serif SC", "Noto Serif SC", "Songti SC", "Noto Serif CJK SC", "Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC", sans-serif':(e.some(i=>i.toLowerCase()==="sans-serif")||e.push("sans-serif"),e.join(", "))}var ue=class{constructor(t){r(this,"callbacks");r(this,"locale","zh-CN");r(this,"state",null);r(this,"stations",[]);r(this,"visual",{...dt});r(this,"lampColor","amber");r(this,"lampMode","audio");r(this,"frozen",!1);r(this,"localPureGlow",!1);r(this,"loadedFontUrl",null);r(this,"loadedFontFamily",null);r(this,"fontLoadGen",0);r(this,"visualSlots",[]);r(this,"entryRitualDone",!1);r(this,"entryRitualTimers",[]);r(this,"topIdleTimer");r(this,"visualThrottleTimer");r(this,"pendingVisualEmit",!1);r(this,"activeDialPointerId",null);r(this,"dialDragging",!1);r(this,"previewMhz",98.6);r(this,"lastDialKeyChanged",!1);r(this,"clockTimer");r(this,"root",document.documentElement);r(this,"topBar",document.getElementById("top-bar"));r(this,"lyricCard",document.getElementById("lyric-card"));r(this,"stationFreq",document.getElementById("station-freq"));r(this,"stationName",document.getElementById("station-name"));r(this,"statusBadge",document.getElementById("status-badge"));r(this,"lyricLine",document.getElementById("lyric-line"));r(this,"nowPlayingTitle",document.getElementById("now-playing-title"));r(this,"sourceHint",document.getElementById("source-hint"));r(this,"streamMeta",document.getElementById("stream-meta"));r(this,"pureGlowPill",document.getElementById("pure-glow-pill"));r(this,"sleepLabel",document.getElementById("sleep-label"));r(this,"topClock",document.getElementById("top-clock"));r(this,"rightToolbar",document.getElementById("right-toolbar"));r(this,"fxPopover",document.getElementById("fx-popover"));r(this,"stationPopover",document.getElementById("station-popover"));r(this,"stationList",document.getElementById("station-list"));r(this,"fmDial",document.getElementById("fm-dial"));r(this,"fmStationDots",document.getElementById("fm-station-dots"));r(this,"fmNeedle",document.getElementById("fm-needle"));r(this,"fmReadout",document.getElementById("fm-readout"));r(this,"volumeSlider",document.getElementById("volume-slider"));r(this,"volumeReadout",document.getElementById("volume-readout"));r(this,"toastRegion",document.getElementById("toast-region"));r(this,"srLive",document.getElementById("sr-live"));r(this,"btnBackShelf",document.getElementById("btn-back-shelf"));r(this,"btnBackReader",document.getElementById("btn-back-reader"));r(this,"btnToggleSidebar",document.getElementById("btn-toggle-sidebar"));r(this,"btnSleepTimer",document.getElementById("btn-sleep-timer"));r(this,"btnFreeze",document.getElementById("btn-freeze"));r(this,"btnPureGlow",document.getElementById("btn-pure-glow"));r(this,"btnExitPureGlow",document.getElementById("btn-exit-pure-glow"));r(this,"btnFavorite",document.getElementById("btn-favorite"));r(this,"btnPlayPause",document.getElementById("btn-play-pause"));r(this,"btnPrevStation",document.getElementById("btn-prev-station"));r(this,"btnNextStation",document.getElementById("btn-next-station"));r(this,"btnNextSegment",document.getElementById("btn-next-segment"));r(this,"btnSaveJournal",document.getElementById("btn-save-journal"));r(this,"btnFxConsole",document.getElementById("btn-fx-console"));r(this,"btnStationList",document.getElementById("btn-station-list"));r(this,"btnExploreDrawer",document.getElementById("btn-explore-drawer"));r(this,"btnPalette",document.getElementById("btn-palette"));r(this,"btnCloseFx",document.getElementById("btn-close-fx"));r(this,"btnCloseStations",document.getElementById("btn-close-stations"));r(this,"btnPickBackdrop",document.getElementById("btn-pick-backdrop"));r(this,"btnClearBackdrop",document.getElementById("btn-clear-backdrop"));r(this,"btnOpenExploreFromList",document.getElementById("btn-open-explore-from-list"));r(this,"slotNameInput",document.getElementById("slot-name-input"));r(this,"entryRitualHint",document.getElementById("entry-ritual-hint"));r(this,"btnDismissEntryHint",document.getElementById("btn-dismiss-entry-hint"));r(this,"sceneButtons",Array.from(document.querySelectorAll("[data-scene]")));r(this,"moodButtons",Array.from(document.querySelectorAll("[data-mood]")));r(this,"lampColorButtons",Array.from(document.querySelectorAll("[data-lamp-color]")));r(this,"lampModeButtons",Array.from(document.querySelectorAll("[data-lamp-mode]")));r(this,"backdropButtons",Array.from(document.querySelectorAll("[data-backdrop-mode]")));r(this,"glassButtons",Array.from(document.querySelectorAll("[data-glass]")));r(this,"densityButtons",Array.from(document.querySelectorAll("[data-density]")));r(this,"paramSliders",Array.from(document.querySelectorAll("input[data-param]")));r(this,"slotApplyButtons",Array.from(document.querySelectorAll("[data-slot-apply]")));r(this,"slotSaveButtons",Array.from(document.querySelectorAll("[data-slot-save]")));r(this,"glass",null);r(this,"glassMode","dispersion");r(this,"densityMode","fine");r(this,"autoSoftGlass",!1);r(this,"glassForced",!1);this.callbacks=t,this.loadFxPrefs(),this.applyLanguage("zh-CN"),this.bindActions(),this.bindToolbarFocusgroupFallback(),this.bindPopovers(),this.bindSliders(),this.bindFmDial(),this.bindTopIdle(),this.bindTextRectObserver(),this.bindGlobalShortcuts(),this.initStaggerFallback(),this.initGlass(),this.updateClock(),this.syncRangeVisuals()}loadFxPrefs(){try{let t=window.localStorage.getItem($e);if(!t)return;let e=JSON.parse(t);(e.glass==="soft"||e.glass==="dispersion")&&(this.glassMode=e.glass),(e.density==="fine"||e.density==="balanced"||e.density==="eco")&&(this.densityMode=e.density)}catch{}}saveFxPrefs(){try{window.localStorage.setItem($e,JSON.stringify({glass:this.glassMode,density:this.densityMode}))}catch{}}initGlass(){let t=typeof window.matchMedia=="function"&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;this.glass=Oe(this.root);let e=this.callbacks.getDebugSnapshot?.().softwareGl??!1;(t||!this.glass.supported||e)&&(this.glassMode="soft",this.autoSoftGlass=e),this.glass.supported&&new URLSearchParams(window.location.search).get("glass")==="dispersion"&&(this.glassMode="dispersion",this.autoSoftGlass=!1,this.glassForced=!0),this.applyGlassMode(),this.applyDensityMode()}applyGlassMode(){let t=this.autoSoftGlass?"soft":this.glassMode;this.glass?.setMode(t);for(let e of this.glassButtons){e.setAttribute("aria-pressed",String(e.dataset.glass===t));let i=e.dataset.glass==="dispersion"&&(!this.glass?.supported||this.autoSoftGlass);e.disabled=i,e.title=i?G(this.locale).glassSoft:""}}applyDensityMode(){for(let t of this.densityButtons)t.setAttribute("aria-pressed",String(t.dataset.density===this.densityMode));this.callbacks.onQualityChange?.(We[this.densityMode])}setPerformancePressure(t){this.glassForced||this.autoSoftGlass===t||(this.autoSoftGlass=t,this.applyGlassMode())}setRendererKind(t){this.root.dataset.renderer=t}setActive(t){this.root.dataset.active=t?"true":"false",t&&!document.hidden?(this.updateClock(),this.clockTimer===void 0&&(this.clockTimer=window.setInterval(()=>this.updateClock(),15e3))):(this.clockTimer!==void 0&&(clearInterval(this.clockTimer),this.clockTimer=void 0),this.topIdleTimer!==void 0&&(clearTimeout(this.topIdleTimer),this.topIdleTimer=void 0))}syncStations(t){this.stations=t,this.renderStationDots(),this.renderStationList()}syncState(t){let e=this.state,i=e?.station_id;this.state=t,this.localPureGlow=t.pure_glow,this.visual={...t.visual},this.visualSlots=(t.visual_slots??[]).slice(0,3),this.lampColor=t.lamp_color||"amber",this.lampMode=t.lamp_mode||"audio";let o=xe(t.locale);(o!==this.locale||!e)&&this.applyLanguage(o),this.root.dataset.reducedMotion=t.reduced_motion?"true":"false",this.root.dataset.pureGlow=t.pure_glow?"true":"false",this.root.dataset.lampColor=t.lamp_color||"amber",this.root.dataset.scene=t.visual.scene||"auto",this.root.style.setProperty("--card-glass-alpha",String(N(t.visual.glass_opacity,0,1))),this.pureGlowPill.hidden=!t.pure_glow,this.btnBackReader.hidden=!t.can_back_to_reader,this.btnToggleSidebar.setAttribute("aria-pressed",String(t.sidebar_hidden)),this.btnPureGlow.setAttribute("aria-pressed",String(t.pure_glow)),this.btnPlayPause.setAttribute("aria-pressed",String(t.playing&&!t.paused));let a=G(this.locale),s=t.playing&&!t.paused;if(this.btnPlayPause.setAttribute("aria-label",s?a.pause:a.play),this.btnPlayPause.title=s?a.pause:a.play,this.btnToggleSidebar.setAttribute("aria-label",t.sidebar_hidden?a.showSidebar:a.hideSidebar),this.btnToggleSidebar.title=t.sidebar_hidden?a.showSidebar:a.hideSidebar,typeof t.sleep_remaining_secs=="number"&&t.sleep_remaining_secs>0){let h=Math.max(1,Math.ceil(t.sleep_remaining_secs/60));this.sleepLabel.textContent=a.sleepRemaining(h),this.btnSleepTimer.setAttribute("aria-pressed","true")}else this.sleepLabel.textContent=a.sleepOff,this.btnSleepTimer.setAttribute("aria-pressed","false");let l=!!this.stations.find(h=>h.id===t.station_id)?.is_favorite;this.btnFavorite.setAttribute("aria-pressed",String(l)),this.btnFavorite.setAttribute("aria-label",l?a.favoriteRemove:a.favoriteAdd),this.btnFavorite.title=l?a.favoriteRemove:a.favoriteAdd,this.stationFreq.textContent=`${t.frequency_mhz.toFixed(1)} MHz`,this.stationName.textContent=t.station_name||a.noStationSelected,this.lyricLine.textContent=t.current_line||a.defaultLyricLine,this.nowPlayingTitle.textContent=t.now_playing_title||"",this.sourceHint.textContent=t.source_hint||"",this.streamMeta.textContent=t.stream_meta||"",this.streamMeta.hidden=!t.stream_meta;let u=this.resolveStatusBadge(t);this.statusBadge.textContent=u,this.statusBadge.hidden=u.length===0,this.dialDragging||(this.previewMhz=le(t.frequency_mhz),this.renderFmDial(this.previewMhz));let p=N(t.volume,.05,1);this.volumeSlider.value=p.toFixed(2),this.volumeReadout.textContent=`${Math.round(p*100)}%`,this.syncVisualControls(t.visual,this.lampColor,this.lampMode,!!t.custom_bg_url),this.syncParamLabels(),this.renderVisualSlots(),this.syncRangeVisuals(),this.renderStationDots(),this.renderStationList(),this.syncFont(t.font_url,t.font_family),this.entryRitualDone||this.maybeRunFirstEntryRitual(t),i&&i!==t.station_id&&this.callbacks.onScatter(),requestAnimationFrame(()=>this.reportTextRect())}showToast(t,e){let i=document.createElement("div");i.className="radio-toast",i.dataset.error=e?"true":"false",i.setAttribute("role",e?"alert":"status"),i.textContent=t,this.toastRegion.appendChild(i),window.setTimeout(()=>{i.remove()},e?4800:3200)}isFrozen(){return this.frozen}destroy(){this.topIdleTimer!==void 0&&clearTimeout(this.topIdleTimer),this.visualThrottleTimer!==void 0&&clearTimeout(this.visualThrottleTimer),this.clockTimer!==void 0&&clearInterval(this.clockTimer);for(let t of this.entryRitualTimers)clearTimeout(t);this.entryRitualTimers=[],this.glass?.destroy(),this.glass=null}resolveStatusBadge(t){let e=G(this.locale);return this.frozen?e.statusFrozen:t.tuning?e.statusTuning:t.connecting?e.statusConnecting:t.fallback_offline?e.statusOffline:t.host_speaking?e.statusHostSpeaking:t.paused||!t.playing?e.statusPaused:""}applyLanguage(t){this.locale=Ue(this.root,t);let e=G(this.locale);this.topBar.setAttribute("aria-label",e.topBarLabel),this.rightToolbar.setAttribute("aria-label",e.toolbarLabel),document.getElementById("lyric-stage")?.setAttribute("aria-label",e.stageLabel),document.getElementById("fm-ribbon")?.setAttribute("aria-label",e.fmRibbonLabel),this.fmDial.setAttribute("aria-label",e.fmSliderLabel),this.volumeSlider.setAttribute("aria-label",e.volumeLabel);for(let i of Array.from(document.querySelectorAll("[data-i18n-text]"))){let o=i.dataset.i18nText;if(!o)continue;let a=e[o];if(typeof a=="string"){let s=i.querySelector(".btn-text");s?s.textContent=a:i.textContent=a}}for(let i of Array.from(document.querySelectorAll("[data-i18n-aria]"))){let o=i.dataset.i18nAria;if(!o)continue;let a=e[o];typeof a=="string"&&i.setAttribute("aria-label",a)}for(let i of Array.from(document.querySelectorAll("[data-i18n-title]"))){let o=i.dataset.i18nTitle;if(!o)continue;let a=e[o];typeof a=="string"&&i.setAttribute("title",a)}this.slotNameInput.placeholder=e.visualSlotNamePlaceholder,this.updateFreezeButtonLabel(),this.syncParamLabels(),this.renderVisualSlots()}resolvedScene(){return se(this.visual.scene||"auto",this.state?.station_id??"lofi-rain")}syncParamLabels(){let t=G(this.locale),e=this.resolvedScene(),i=e==="rain_glass"?"rain":fe.includes(e)?"cloud":"base";for(let o of Array.from(document.querySelectorAll("[data-i18n-rain]"))){let a=i==="rain"?o.dataset.i18nRain:i==="cloud"?o.dataset.i18nCloud:o.dataset.i18nText;if(!a)continue;let s=t[a];typeof s=="string"&&(o.textContent=s)}}updateFreezeButtonLabel(){let t=G(this.locale),e=this.frozen?t.unfreezeFrame:t.freezeFrame,i=this.btnFreeze.querySelector(".btn-text");i&&(i.textContent=e),this.btnFreeze.title=e,this.btnFreeze.setAttribute("aria-pressed",String(this.frozen))}async syncFont(t,e){let i=++this.fontLoadGen;if(t&&t!==this.loadedFontUrl)try{let a="GlowRadioEditorial",s=new FontFace(a,`url("${t}")`);if(await s.load(),i!==this.fontLoadGen)return;document.fonts.add(s),this.loadedFontUrl=t,this.loadedFontFamily=a}catch{if(i!==this.fontLoadGen)return;this.loadedFontFamily=null}else t||(this.loadedFontUrl=null,this.loadedFontFamily=null);if(i!==this.fontLoadGen)return;let o=ct(e,this.loadedFontFamily??void 0);this.root.style.setProperty("--font-editorial",o)}syncVisualControls(t,e,i,o){for(let a of this.sceneButtons)a.setAttribute("aria-pressed",String(a.dataset.scene===t.scene));for(let a of this.moodButtons)a.setAttribute("aria-pressed",String(a.dataset.mood===t.mood_preset));for(let a of this.lampColorButtons)a.setAttribute("aria-pressed",String(a.dataset.lampColor===e));for(let a of this.lampModeButtons)a.setAttribute("aria-pressed",String(a.dataset.lampMode===i));for(let a of this.backdropButtons)a.setAttribute("aria-pressed",String(a.dataset.backdropMode===t.backdrop_mode));this.btnClearBackdrop.hidden=!o;for(let a of this.paramSliders){let s=a.dataset.param;if(!s)continue;let n=Number(t[s]);if(Number.isFinite(n)){a.value=n.toFixed(2);let l=document.querySelector(`output[for="${a.id}"]`);l&&(l.textContent=`${Math.round(n*100)}%`)}}}syncRangeVisuals(){for(let t of Array.from(document.querySelectorAll('input[type="range"]'))){let e=Number(t.min||0),i=Number(t.max||1),o=Number(t.value||0),a=i>e?N((o-e)/(i-e)*100,0,100):0;t.style.setProperty("--slider-progress",`${a.toFixed(1)}%`)}}emitAction(t){this.callbacks.onEmit({kind:"action",action:t})}bindActions(){this.btnBackShelf.addEventListener("click",()=>this.emitAction("back_to_shelf")),this.btnBackReader.addEventListener("click",()=>this.emitAction("back_to_reader")),this.btnToggleSidebar.addEventListener("click",()=>this.emitAction("toggle_sidebar")),this.btnSleepTimer.addEventListener("click",()=>this.emitAction("cycle_sleep_timer")),this.btnFreeze.addEventListener("click",()=>{if(this.frozen=!this.frozen,this.updateFreezeButtonLabel(),this.callbacks.onLocalFreezeChange(this.frozen),this.state){let i=this.resolveStatusBadge(this.state);this.statusBadge.textContent=i,this.statusBadge.hidden=i.length===0}let e=G(this.locale);this.announce(this.frozen?e.announcedFrozen:e.announcedUnfrozen)});let t=()=>{this.localPureGlow=!this.localPureGlow,this.root.dataset.pureGlow=this.localPureGlow?"true":"false",this.pureGlowPill.hidden=!this.localPureGlow,this.btnPureGlow.setAttribute("aria-pressed",String(this.localPureGlow)),this.reportTextRect(),this.emitAction("toggle_pure_glow");let e=G(this.locale);this.announce(this.localPureGlow?e.announcedPureGlowOn:e.announcedPureGlowOff)};this.btnPureGlow.addEventListener("click",t),this.btnExitPureGlow.addEventListener("click",t),this.btnFavorite.addEventListener("click",()=>{let e=this.state?.station_id;e&&this.callbacks.onEmit({kind:"toggle_favorite",station_id:e})}),this.btnPlayPause.addEventListener("click",()=>this.emitAction("toggle_play")),this.btnPrevStation.addEventListener("click",()=>this.emitAction("prev_station")),this.btnNextStation.addEventListener("click",()=>this.emitAction("next_station")),this.btnNextSegment.addEventListener("click",()=>this.emitAction("next_segment")),this.btnSaveJournal.addEventListener("click",()=>this.emitAction("save_line_to_journal")),this.btnExploreDrawer.addEventListener("click",()=>this.emitAction("open_explore_drawer")),this.btnOpenExploreFromList.addEventListener("click",()=>{this.closePopover(this.stationPopover),this.emitAction("open_explore_drawer")}),this.btnPalette.addEventListener("click",()=>this.emitAction("open_palette")),this.btnPickBackdrop.addEventListener("click",()=>this.emitAction("pick_custom_backdrop")),this.btnClearBackdrop.addEventListener("click",()=>this.emitAction("clear_custom_backdrop"));for(let e of this.sceneButtons)e.addEventListener("click",()=>{let i=e.dataset.scene;i&&(this.visual={...this.visual,scene:i},this.root.dataset.scene=i,this.syncParamLabels(),this.applyVisualUpdate(!0))});for(let e of this.moodButtons)e.addEventListener("click",()=>{let i=e.dataset.mood;if(!i||!(i in Ve))return;let o=Ve[i];this.visual={...this.visual,mood_preset:i,reactivity:o.reactivity,camera_motion:o.camera_motion},this.applyVisualUpdate(!0)});for(let e of this.lampColorButtons)e.addEventListener("click",()=>{let i=e.dataset.lampColor;if(i){this.lampColor=i,this.root.dataset.lampColor=i;for(let o of this.lampColorButtons)o.setAttribute("aria-pressed",String(o===e));this.callbacks.onLocalLampChange(i,void 0),this.callbacks.onEmit({kind:"set_lamp",color:i})}});for(let e of this.lampModeButtons)e.addEventListener("click",()=>{let i=e.dataset.lampMode;if(i){this.lampMode=i;for(let o of this.lampModeButtons)o.setAttribute("aria-pressed",String(o===e));this.callbacks.onLocalLampChange(void 0,i),this.callbacks.onEmit({kind:"set_lamp",mode:i})}});for(let e of this.backdropButtons)e.addEventListener("click",()=>{let i=e.dataset.backdropMode;i&&(this.visual={...this.visual,backdrop_mode:i},this.applyVisualUpdate(!0))});for(let e of this.glassButtons)e.addEventListener("click",()=>{let i=e.dataset.glass;!i||i==="dispersion"&&(!this.glass?.supported||this.autoSoftGlass)||(this.glassMode=i,this.saveFxPrefs(),this.applyGlassMode())});for(let e of this.densityButtons)e.addEventListener("click",()=>{let i=e.dataset.density;!i||!(i in We)||(this.densityMode=i,this.saveFxPrefs(),this.applyDensityMode())});for(let e of this.slotApplyButtons)e.addEventListener("click",()=>{let i=Number(e.dataset.slotApply),o=Number.isInteger(i)?this.visualSlots[i]:void 0;o&&(this.lampColor=o.lamp_color,this.lampMode=o.lamp_mode,this.visual={...o.params},this.root.dataset.lampColor=this.lampColor,this.root.dataset.scene=this.visual.scene||"auto",this.root.style.setProperty("--card-glass-alpha",String(N(this.visual.glass_opacity,0,1))),this.syncVisualControls(this.visual,this.lampColor,this.lampMode,!!this.state?.custom_bg_url),this.syncParamLabels(),this.syncRangeVisuals(),this.renderVisualSlots(),this.callbacks.onLocalLampChange(this.lampColor,this.lampMode),this.callbacks.onLocalVisualChange({...this.visual}),this.callbacks.onEmit({kind:"apply_visual_slot",index:i}),this.announce(G(this.locale).visualSlotApply(o.name)))});for(let e of this.slotSaveButtons)e.addEventListener("click",()=>{let i=Number(e.dataset.slotSave);if(!Number.isInteger(i)||i<0||i>2)return;let o=Math.min(i,this.visualSlots.length),a=G(this.locale),s=this.slotNameInput.value.replace(/[\u0000-\u001f\u007f]/g,"").trim(),n=a.visualSlotDefaultName(o,this.sceneLabelFor(this.visual.scene)),l=Array.from(s||n).slice(0,40).join("");this.slotNameInput.value="";let u={name:l,lamp_color:this.lampColor,lamp_mode:this.lampMode,params:{...this.visual}},p=[...this.visualSlots];o<p.length?p[o]=u:p.push(u),this.visualSlots=p.slice(0,3),this.renderVisualSlots(),this.callbacks.onEmit({kind:"save_visual_slot",index:o,name:l}),this.announce(a.visualSlotSavedNotice(l))});this.btnDismissEntryHint.addEventListener("click",()=>this.dismissEntryHint())}sceneLabelFor(t){let e=G(this.locale);switch(t){case"rain_glass":return e.sceneRainGlass;case"dust_particles":return e.sceneDustParticles;case"cover_mosaic":return e.sceneCoverMosaic;case"star_river":return e.sceneStarRiver;case"eclipse_halo":return e.sceneEclipseHalo;case"neon_drizzle":return e.sceneNeonDrizzle;case"prism_flock":return e.scenePrismFlock;case"abyssal_bloom":return e.sceneAbyssalBloom;case"sonic_topography":return e.sceneSonicTopography;case"vinyl_orbit":return e.sceneVinylOrbit;case"tunnel_drum":return e.sceneTunnelDrum;case"planet":return e.scenePlanet;case"pure_glass":return e.scenePureGlass;case"hearth_ember":return e.sceneHearthEmber;case"moonlit_caustics":return e.sceneMoonlitCaustics;default:return e.sceneAuto}}lampLabelFor(t){let e=G(this.locale);switch(t){case"ember":return e.lampEmber;case"starry":return e.lampStarry;case"rose":return e.lampRose;default:return e.lampAmber}}matchesVisualSlot(t){return t.lamp_color===this.lampColor&&t.lamp_mode===this.lampMode&&t.params.scene===this.visual.scene&&t.params.backdrop_mode===this.visual.backdrop_mode&&Math.abs(t.params.intensity-this.visual.intensity)<.015&&Math.abs(t.params.mist-this.visual.mist)<.015&&Math.abs(t.params.refraction-this.visual.refraction)<.015&&Math.abs(t.params.reactivity-this.visual.reactivity)<.015&&Math.abs(t.params.camera_motion-this.visual.camera_motion)<.015&&Math.abs(t.params.glass_opacity-this.visual.glass_opacity)<.015}renderVisualSlots(){let t=G(this.locale);for(let e=0;e<3;e++){let i=this.slotApplyButtons[e],o=this.slotSaveButtons[e],a=this.visualSlots[e];if(i){let s=i.querySelector(".slot-title"),n=i.querySelector(".slot-sub");if(a){i.disabled=!1,s&&(s.textContent=a.name),n&&(n.textContent=`${this.sceneLabelFor(a.params.scene)}, ${this.lampLabelFor(a.lamp_color)}`),i.setAttribute("aria-pressed",String(this.matchesVisualSlot(a)));let l=t.visualSlotApply(a.name);i.setAttribute("aria-label",l),i.title=l}else i.disabled=!0,s&&(s.textContent=t.visualSlotEmpty),n&&(n.textContent=""),i.setAttribute("aria-pressed","false"),i.removeAttribute("aria-label"),i.removeAttribute("title")}if(o){let s=Math.min(e,this.visualSlots.length),n=t.visualSlotSave(s);o.setAttribute("aria-label",n),o.title=n}}}initStaggerFallback(){if(window.CSS?.supports?.("animation-delay: calc(sibling-index() * 0.1s)"))return;Array.from(this.rightToolbar.querySelectorAll(".tool-btn")).forEach((e,i)=>{e.style.setProperty("--sibling-index",String(i))})}maybeRunFirstEntryRitual(t){this.entryRitualDone=!0;let e=typeof window.matchMedia=="function"&&window.matchMedia("(prefers-reduced-motion: reduce)").matches;if(t.reduced_motion||e)return;try{if(window.sessionStorage.getItem("glowRadioEntryDone")==="1")return;window.sessionStorage.setItem("glowRadioEntryDone","1")}catch{}let i=le(t.frequency_mhz);this.fmNeedle.classList.remove("fm-needle-sweep"),this.fmNeedle.style.setProperty("--needle-ratio","0"),this.fmNeedle.offsetWidth,this.fmNeedle.classList.add("fm-needle-sweep"),requestAnimationFrame(()=>{this.renderFmDial(i)}),this.entryRitualTimers.push(window.setTimeout(()=>{this.fmNeedle.classList.remove("fm-needle-sweep")},1260)),this.root.dataset.entryRitual="true",this.entryRitualTimers.push(window.setTimeout(()=>{delete this.root.dataset.entryRitual},680)),this.entryRitualHint.hidden=!1,requestAnimationFrame(()=>{this.entryRitualHint.dataset.visible="true",this.entryRitualTimers.push(window.setTimeout(()=>{this.dismissEntryHint()},5e3))})}dismissEntryHint(){this.entryRitualHint.hidden||(this.entryRitualHint.dataset.visible="false",this.entryRitualTimers.push(window.setTimeout(()=>{this.entryRitualHint.hidden=!0},200)))}applyVisualUpdate(t){if(this.syncVisualControls(this.visual,this.lampColor,this.lampMode,!!this.state?.custom_bg_url),this.renderVisualSlots(),this.syncRangeVisuals(),this.root.style.setProperty("--card-glass-alpha",String(N(this.visual.glass_opacity,0,1))),this.callbacks.onLocalVisualChange({...this.visual}),t){this.visualThrottleTimer!==void 0&&(clearTimeout(this.visualThrottleTimer),this.visualThrottleTimer=void 0),this.pendingVisualEmit=!1,this.callbacks.onEmit({kind:"update_visual",params:{...this.visual}});return}this.pendingVisualEmit=!0,this.visualThrottleTimer===void 0&&(this.visualThrottleTimer=window.setTimeout(()=>{this.visualThrottleTimer=void 0,this.pendingVisualEmit&&(this.pendingVisualEmit=!1,this.callbacks.onEmit({kind:"update_visual",params:{...this.visual}}))},60))}bindSliders(){for(let t of this.paramSliders){let e=t.dataset.param;e&&(t.addEventListener("input",()=>{let i=N(Number(t.value),0,1),o={...this.visual,[e]:i};(e==="reactivity"||e==="camera_motion")&&(o.mood_preset="custom"),this.visual=o,this.applyVisualUpdate(!1)}),t.addEventListener("change",()=>{let i=N(Number(t.value),0,1),o={...this.visual,[e]:i};(e==="reactivity"||e==="camera_motion")&&(o.mood_preset="custom"),this.visual=o,this.applyVisualUpdate(!0)}))}this.volumeSlider.addEventListener("input",()=>{let t=N(Number(this.volumeSlider.value),.05,1);this.volumeReadout.textContent=`${Math.round(t*100)}%`,this.syncRangeVisuals()}),this.volumeSlider.addEventListener("change",()=>{let t=N(Number(this.volumeSlider.value),.05,1);this.callbacks.onEmit({kind:"set_volume",volume:t})})}bindToolbarFocusgroupFallback(){if("focusGroup"in HTMLElement.prototype)return;let t=()=>Array.from(this.rightToolbar.querySelectorAll("button")).filter(i=>!i.hidden&&!i.disabled);t().forEach((i,o)=>{i.tabIndex=o===0?0:-1}),this.rightToolbar.addEventListener("focusin",i=>{let o=i.target;if(!(o instanceof HTMLButtonElement))return;let a=t();if(a.includes(o))for(let s of a)s.tabIndex=s===o?0:-1}),this.rightToolbar.addEventListener("keydown",i=>{let o=t();if(o.length===0)return;let a=document.activeElement instanceof HTMLButtonElement?document.activeElement:o[0],s=o.indexOf(a);if(s<0)return;let n=null;if(i.key==="ArrowDown"?n=(s+1)%o.length:i.key==="ArrowUp"?n=(s-1+o.length)%o.length:i.key==="Home"?n=0:i.key==="End"&&(n=o.length-1),n!==null){i.preventDefault();let l=o[n];for(let u of o)u.tabIndex=u===l?0:-1;l.focus()}})}supportsTopLayerExit(){return!!(window.CSS?.supports?.("overlay","auto")&&window.CSS?.supports?.("transition-behavior","allow-discrete"))}async closePopover(t){if(t.matches(":popover-open")){if(!this.supportsTopLayerExit()){t.setAttribute("data-closing","");let e=t.getAnimations({subtree:!0});e.length>0&&await Promise.race([Promise.allSettled(e.map(i=>i.finished)),new Promise(i=>window.setTimeout(i,400))]),t.removeAttribute("data-closing")}try{t.matches(":popover-open")&&t.hidePopover()}catch{}}}bindPopovers(){this.btnCloseFx.addEventListener("click",()=>{this.closePopover(this.fxPopover)}),this.btnCloseStations.addEventListener("click",()=>{this.closePopover(this.stationPopover)});let t=(e,i,o)=>{e.addEventListener("toggle",a=>{let s=a.newState==="open";i.setAttribute("aria-expanded",String(s));let n=G(this.locale),l=n[o];this.announce(s?n.announcedPanelOpened(l):n.announcedPanelClosed(l))})};t(this.fxPopover,this.btnFxConsole,"fxConsole"),t(this.stationPopover,this.btnStationList,"stationSwitcher")}renderStationDots(){this.fmStationDots.replaceChildren();let t=this.state?.station_id;for(let e of this.stations){let i=document.createElement("span");i.className="fm-station-dot",i.dataset.active=String(e.id===t);let o=N((e.frequency_mhz-ee)/(de-ee),0,1);i.style.setProperty("inset-inline-start",`${(o*100).toFixed(2)}%`),this.fmStationDots.appendChild(i)}}renderStationList(){this.stationList.replaceChildren();let t=G(this.locale);if(this.stations.length===0){let i=document.createElement("div");i.className="station-empty",i.textContent=t.stationsEmpty,this.stationList.appendChild(i);return}let e=this.state?.station_id;for(let i of this.stations){let o=document.createElement("button");o.type="button",o.className="station-item",o.setAttribute("role","option"),o.setAttribute("aria-selected",String(i.id===e));let a=document.createElement("span");a.className="station-item-main";let s=document.createElement("span");s.className="station-item-title",s.textContent=i.name;let n=document.createElement("span");n.className="station-item-sub",n.textContent=i.subtitle||i.mood_line,a.append(s,n);let l=document.createElement("span");l.className="station-item-freq",l.textContent=`${i.frequency_mhz.toFixed(1)} MHz`,o.append(a,l),o.addEventListener("click",()=>{this.callbacks.onEmit({kind:"tune_station",station_id:i.id}),this.closePopover(this.stationPopover)}),this.stationList.appendChild(o)}}renderFmDial(t){let e=N((t-ee)/(de-ee),0,1);this.fmNeedle.style.setProperty("--needle-ratio",e.toFixed(4));let i=`${t.toFixed(1)} MHz`;this.fmReadout.textContent=i,this.fmDial.setAttribute("aria-valuenow",t.toFixed(1)),this.fmDial.setAttribute("aria-valuetext",i)}mhzFromClientX(t){let e=this.fmDial.getBoundingClientRect();if(e.width<=1)return this.previewMhz;let i=N((t-e.left)/e.width,0,1);return le(ee+i*(de-ee))}bindFmDial(){this.fmDial.addEventListener("pointerdown",e=>{e.button===0&&(this.activeDialPointerId=e.pointerId,this.dialDragging=!0,this.fmDial.setPointerCapture(e.pointerId),this.previewMhz=this.mhzFromClientX(e.clientX),this.renderFmDial(this.previewMhz))}),this.fmDial.addEventListener("pointermove",e=>{!this.dialDragging||e.pointerId!==this.activeDialPointerId||(this.previewMhz=this.mhzFromClientX(e.clientX),this.renderFmDial(this.previewMhz))});let t=(e,i)=>{!this.dialDragging||e.pointerId!==this.activeDialPointerId||(this.dialDragging=!1,this.activeDialPointerId=null,this.fmDial.hasPointerCapture(e.pointerId)&&this.fmDial.releasePointerCapture(e.pointerId),i&&(this.previewMhz=this.mhzFromClientX(e.clientX),this.renderFmDial(this.previewMhz),this.callbacks.onEmit({kind:"tune_mhz",mhz:this.previewMhz})))};this.fmDial.addEventListener("pointerup",e=>t(e,!0)),this.fmDial.addEventListener("pointercancel",e=>t(e,!1)),this.fmDial.addEventListener("keydown",e=>{let i=0,o=null;switch(e.key){case"ArrowLeft":case"ArrowDown":i=-.1;break;case"ArrowRight":case"ArrowUp":i=.1;break;case"PageDown":i=-1;break;case"PageUp":i=1;break;case"Home":o=ee;break;case"End":o=de;break;default:return}e.preventDefault(),this.previewMhz=o!==null?o:le(this.previewMhz+i),this.renderFmDial(this.previewMhz),this.lastDialKeyChanged=!0}),this.fmDial.addEventListener("keyup",()=>{this.lastDialKeyChanged&&(this.lastDialKeyChanged=!1,this.callbacks.onEmit({kind:"tune_mhz",mhz:this.previewMhz}))}),this.fmDial.addEventListener("wheel",e=>{e.preventDefault();let i=e.deltaY>0||e.deltaX>0?.2:-.2;this.previewMhz=le(this.previewMhz+i),this.renderFmDial(this.previewMhz),this.callbacks.onEmit({kind:"tune_mhz",mhz:this.previewMhz})},{passive:!1})}bindTopIdle(){let t=()=>{this.root.dataset.topIdle="false",this.topIdleTimer!==void 0&&clearTimeout(this.topIdleTimer),this.topIdleTimer=window.setTimeout(()=>{let e=this.fxPopover.matches(":popover-open")||this.stationPopover.matches(":popover-open"),i=this.topBar.contains(document.activeElement);!e&&!i&&(this.root.dataset.topIdle="true")},4e3)};window.addEventListener("pointermove",t,{passive:!0}),window.addEventListener("pointerdown",t,{passive:!0}),window.addEventListener("keydown",t,{passive:!0}),this.topBar.addEventListener("focusin",t),t()}bindTextRectObserver(){new ResizeObserver(()=>this.reportTextRect()).observe(this.lyricCard),window.addEventListener("resize",()=>this.reportTextRect())}reportTextRect(){if(this.localPureGlow){this.callbacks.onTextRectChange({x:0,y:0,w:0,h:0});return}let t=this.lyricCard.getBoundingClientRect(),e=Math.max(1,window.innerWidth),i=Math.max(1,window.innerHeight);if(t.width<=0||t.height<=0){this.callbacks.onTextRectChange({x:0,y:0,w:0,h:0});return}let o=N(t.left/e,0,1),a=N(1-t.bottom/i,0,1),s=N(t.width/e,0,1-o),n=N(t.height/i,0,1-a);this.callbacks.onTextRectChange({x:o,y:a,w:s,h:n})}bindGlobalShortcuts(){window.addEventListener("keydown",e=>{let i=e.target,o=i instanceof HTMLInputElement||i instanceof HTMLTextAreaElement||!!i?.isContentEditable;if(e.key==="Escape"){if(this.entryRitualHint.hidden||this.dismissEntryHint(),this.fxPopover.matches(":popover-open")){e.preventDefault(),this.closePopover(this.fxPopover);return}if(this.stationPopover.matches(":popover-open")){e.preventDefault(),this.closePopover(this.stationPopover);return}if(this.localPureGlow){e.preventDefault(),this.btnExitPureGlow.click();return}this.emitAction("escape");return}if(!o){if((e.key==="p"||e.key==="P")&&!e.ctrlKey&&!e.metaKey&&!e.altKey){e.preventDefault(),this.btnPureGlow.click();return}if(!e.ctrlKey&&!e.metaKey&&!e.altKey&&(e.key==="["||e.key==="]")){e.preventDefault(),this.cycleScene(e.key==="]"?1:-1);return}if((e.key==="g"||e.key==="G")&&!e.ctrlKey&&!e.metaKey&&!e.altKey){if(!this.glass?.supported||this.autoSoftGlass&&!this.glassForced)return;e.preventDefault(),this.glassMode=this.glassMode==="dispersion"?"soft":"dispersion",this.saveFxPrefs(),this.applyGlassMode(),this.announce(G(this.locale)[this.glassMode==="dispersion"?"glassDispersion":"glassSoft"]);return}e.key===" "&&!(i instanceof HTMLButtonElement)&&i!==this.fmDial&&(e.preventDefault(),this.emitAction("toggle_play"))}});let t=document.getElementById("stage-shell");t?.addEventListener("dblclick",e=>{e.target===t&&this.btnPureGlow.click()})}cycleScene(t){let e=this.sceneButtons.map(a=>a.dataset.scene).filter(a=>!!a);if(e.length===0)return;let i=e.indexOf(this.visual.scene||"auto"),o=e[(i+t+e.length)%e.length];this.visual={...this.visual,scene:o},this.root.dataset.scene=o,this.syncParamLabels(),this.applyVisualUpdate(!0),this.announce(this.sceneLabelFor(o))}updateClock(){let t=new Date,e=String(t.getHours()).padStart(2,"0"),i=String(t.getMinutes()).padStart(2,"0");this.topClock.textContent=`${e}:${i}`}announce(t){this.srLive.textContent="",this.srLive.offsetWidth,this.srLive.textContent=t}};var me=new Float32Array(35);me[F.breath_factor]=.35;me[F.dim_factor]=1;function ht(){if(typeof window.__GLOW_RADIO_SESSION__=="string"&&window.__GLOW_RADIO_SESSION__.length>0)return window.__GLOW_RADIO_SESSION__;let c=new URLSearchParams(window.location.search).get("session");if(c&&c.length>0)return c;let t=document.querySelector('meta[name="glow-session"]')?.content;return t&&t.length>0?t:"test"}function Xe(){let c=new URLSearchParams(window.location.search).get("particleDensity");if(!c)return;let t=Number(c);return Number.isFinite(t)&&t>0&&t<=1?t:void 0}function pt(){let c=new URLSearchParams(window.location.search).get("renderScale");if(!c)return;let t=Number(c);return Number.isFinite(t)&&t>=.25&&t<=1?t:void 0}function ut(){return new URLSearchParams(window.location.search).get("fullDensity")==="1"}function qe(){let c=document.getElementById("radio-canvas");if(!c)return;let t=ht(),e=0,i=0,o=0,a=[],s=null,n="",l,u=d=>{d.kind==="action"&&(d.action==="pick_custom_backdrop"||d.action==="clear_custom_backdrop")?(h.releaseMedia(),n=""):d.kind==="backdrop_error"&&(n="");let v={version:1,session:t,request_id:++e,...d};if(window.ipc&&typeof window.ipc.postMessage=="function")window.ipc.postMessage(JSON.stringify(v));else{let C=window.__glowRadioEvents??(window.__glowRadioEvents=[]);C.push(v),C.length>200&&C.splice(0,C.length-200)}},p,h=Ge(c,{particleDensityScale:Xe(),renderScaleLock:pt(),fullDensity:ut(),onRendererKindChange:d=>{p?.setRendererKind(d)},onBackdropError:d=>{u({kind:"backdrop_error",reason:d.slice(0,512)})}});p=new ue({onEmit:u,onLocalVisualChange:d=>{s&&(s={...s,visual:d},h.setState(s,o),T(s))},onLocalLampChange:(d,v)=>{s&&(s={...s,lamp_color:d??s.lamp_color,lamp_mode:v??s.lamp_mode},h.setState(s,o))},onLocalFreezeChange:d=>{h.setFrozen(d)},onTextRectChange:d=>{h.setTextRect(d)},onScatter:()=>{h.triggerScatter()},onQualityChange:d=>{h.setParticleDensity(d)},getDebugSnapshot:()=>h.getDebugSnapshot()});let m=Xe();m!==void 0&&h.setParticleDensity(m);let b=!1,x,P=()=>{let d=b&&!document.hidden&&h.kind==="webgl2";d&&x===void 0?x=window.setInterval(()=>{h.kind==="webgl2"&&p.setPerformancePressure(h.getRenderScale()<.8)},2e3):!d&&x!==void 0&&(window.clearInterval(x),x=void 0)};document.addEventListener("visibilitychange",P),p.setRendererKind(h.kind);let T=d=>{let v=d.visual.backdrop_mode,C=null,A=!1,M=!1;v==="fluid"||v==="pure"?(C=null,A=!1,M=!1):v==="custom"&&d.custom_bg_url?(C=d.custom_bg_url,A=!0,M=!!d.custom_bg_is_video||C.toLowerCase().endsWith(".mp4")):(C=a.find(f=>f.id===d.station_id)?.scene_url||null,A=!1,M=!1);let _=`${M?"v":A?"1":"0"}:${C??""}`;if(_===n)return;n=_;let O=I=>{let f=I instanceof Error?I.message:String(I);u({kind:"backdrop_error",reason:f.slice(0,512)})};M&&h.setBackdropVideo?h.setBackdropVideo(C).catch(O):h.setBackdropImage(C,A).catch(O)},E=()=>{h.resize(window.innerWidth,window.innerHeight,window.devicePixelRatio||1)};E(),window.addEventListener("resize",E);let L=!1,V=.5,R=.5,S=performance.now(),k=(d,v,C)=>{let A=Math.max(1,window.innerWidth),M=Math.max(1,window.innerHeight),_=Math.min(1,Math.max(0,d/A)),O=Math.min(1,Math.max(0,1-v/M)),I=performance.now(),f=Math.max(1,I-S)/1e3,g=Math.hypot(_-V,O-R),w=Math.min(10,g/f);V=_,R=O,S=I,h.setPointer(_,O,C,w)},y=document.getElementById("stage-shell")??c;y.addEventListener("pointerdown",d=>{(d.target===y||d.target===c)&&(L=!0,k(d.clientX,d.clientY,!0))},{passive:!0}),y.addEventListener("pointermove",d=>{k(d.clientX,d.clientY,L)},{passive:!0}),y.addEventListener("pointerup",d=>{L&&(L=!1,k(d.clientX,d.clientY,!1))},{passive:!0}),y.addEventListener("pointercancel",d=>{L&&(L=!1,k(d.clientX,d.clientY,!1))},{passive:!0}),window.glowRadioReceive=d=>{if(!(!d||typeof d!="object"||d.version!==1)){if(typeof d.session=="string"&&d.session.length>0){if(t==="test")t=d.session;else if(d.session!==t)return}if(typeof d.request_id=="number"){if(d.request_id<=i)return;i=d.request_id}switch(d.kind){case"sync_stations":{a=d.stations,p.syncStations(a),s&&T(s);break}case"sync_state":{o=d.state_rev,s=d.state,h.setState(d.state,d.state_rev),p.syncState(d.state),T(d.state);break}case"set_active":{b=d.active,!d.active&&l!==void 0&&(clearTimeout(l),l=void 0,h.setTelemetry(me)),h.setActive(d.active),p.setActive(d.active),P();break}case"toast":{p.showToast(d.message,d.is_error);break}}}},window.glowRadioTelemetry=d=>{!d||d.length<35||(l!==void 0&&clearTimeout(l),h.setTelemetry(d),l=window.setTimeout(()=>{l=void 0,h.setTelemetry(me)},120))},window.__glowRadioDebug=()=>h.getDebugSnapshot(),window.addEventListener("pagehide",()=>{l!==void 0&&clearTimeout(l),x!==void 0&&(window.clearInterval(x),x=void 0),document.removeEventListener("visibilitychange",P),p.destroy(),h.destroy()}),u({kind:"action",action:"ready"})}document.readyState==="loading"?document.addEventListener("DOMContentLoaded",qe,{once:!0}):qe();})();
