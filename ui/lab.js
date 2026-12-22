(()=>{
'use strict';
const q=s=>document.querySelector(s), lab=q('#p-lab');
const style=document.createElement('style'); style.textContent=`
#setup{border:1px solid var(--line2);width:min(570px,94vw);margin:auto;padding:26px;border-radius:22px;background:radial-gradient(ellipse at top right,#442040,transparent 52%),var(--card);color:var(--fg);box-shadow:0 30px 110px #0008;max-height:95vh}
#setup::backdrop{background:#080510c9;backdrop-filter:blur(7px)}
#setup h2{font-size:24px}#setup p,#setup small,.lab-note{font-size:13px;color:#c8b1d0;line-height:1.7}
#setup .row,.lab-top{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}#setup .row:first-child{margin-bottom:15px}
#setup label{display:block;font-size:14px;margin:14px 0 6px}#setup input[type=checkbox]{accent-color:var(--pink);margin-inline-end:7px;width:16px;height:16px;vertical-align:middle}
#setup input[type=text],#setup select,.lab-top select{background:var(--bg2);font:inherit;color:white;padding:10px 12px;border:1px solid var(--line2);border-radius:10px;max-width:100%;min-width:0}#setup input[type=text]{width:100%;font-size:13px}#setup select{padding:6px 12px}#setup .finish{margin-top:17px}#setup #problem{color:#ffa0b6}#setup button,.lab-top button{border:1px solid var(--line2);padding:8px 14px;background:#26192c;font-size:14px;border-radius:10px}#setup button[type=submit],.lab-top button[aria-pressed=true]{border-color:#ed77ae;background:#ff76b7;color:#291021;font-weight:700}
.lab-top{margin-bottom:16px}.lab-top select{max-width:40%;font-size:13px}.lab-top>div{display:flex;gap:6px}.lab-note{padding:15px 0}.picks{display:grid;grid-template-columns:repeat(auto-fit,minmax(290px,1fr));gap:16px}.pick{border:1px solid var(--line);background:var(--card);border-radius:15px;overflow:hidden}.pick header{display:block;padding:40px 17px 15px;background:linear-gradient(transparent,#110d19ee),var(--art),linear-gradient(120deg,#823668,#311d58);background-position:center;background-size:cover;z-index:auto;overflow-wrap:anywhere}.pick p{font-size:14px;line-height:1.7;color:var(--fg2);padding:14px 16px}.pick small{color:#ffd6ed}.pick strong{display:block;font-size:20px;margin:5px 0}.pick .acts{display:flex;gap:8px;padding:0 16px 16px;flex-wrap:wrap}.pick .acts button{border:1px solid var(--line2);padding:7px 13px;background:#26192c;font-size:13px;border-radius:9px}.pick .acts .dl{background:#ff76b7;color:#291021;border-color:#ed77ae;font-weight:700}.pick .acts .dl:disabled{opacity:.75;cursor:default}.pick .acts .dl.done{background:#3a2a40;color:#b9f5c8;border-color:#4b7a5a}.pick .bar{height:3px;background:linear-gradient(90deg,var(--pink) var(--p,0%),transparent 0)}.pick .stars{display:inline-block;padding:1px 8px;border-radius:99px;background:#ffffff1f;margin-inline-end:6px}.online-head{margin-top:30px}#ver{font:600 11px/1 Rubik,sans-serif;color:#d9c3e0;background:#ffffff14;border:1px solid var(--line2);padding:4px 7px;border-radius:99px;cursor:pointer;letter-spacing:.3px}#ver.ready{background:#ff76b7;color:#291021;border-color:#ed77ae}.lab-error{color:var(--pink2);padding:24px}`;document.head.append(style);
let prefs={lang:'ar'}, lang='ar', meta={}, mode='review', chosen='', last='',run=0;
const tr=(a,b)=>lang==='en'?b:a;
const get=async url=>{const r=await fetch(url);if(!r.ok)throw Error(r.status);return r.json()};
const dlg=document.createElement('dialog');dlg.id='setup';document.body.append(dlg);
function form(draft){
 const ar=lang==='ar';dlg.dir=ar?'rtl':'ltr';
 dlg.innerHTML=`<form><div class="row"><img src="/logo.svg" width="47" alt="Synora"><select id="language" aria-label="Language"><option value="ar">العربية</option><option value="en">English</option></select></div>
 <h2>${tr('اضبط Synora على لعبك','Set up Synora')}</h2><p>${tr('التحليل يتم على جهازك بعد نهاية كل ماب.','Replays are analysed locally after each play.')}</p>
 <label for="folder">${tr('مجلد بيانات osu!lazer','osu!lazer data folder')}</label><input dir="ltr" type="text" id="folder" autocomplete="off"><small>${tr('اتركه فاضي للاكتشاف التلقائي. تغيير المسار يحتاج إعادة تشغيل التطبيق.','Leave blank for auto-detection. Restart Synora after changing paths.')}</small>
 <div class="row"><div><label for="device">${tr('طريقة اللعب','Input device')}</label><select id="device"><option value="mouse">Mouse</option><option value="tablet">Tablet</option></select></div><div><label for="goal">${tr('هدف التدريب','Training goal')}</label><select id="goal"><option value="accuracy">${tr('رفع الدقة','Accuracy')}</option><option value="fc">Full Combo</option><option value="pp">Performance (PP)</option></select></div></div>
 <label><input type="checkbox" id="autostart">${tr('انتظر osu! بعد تسجيل الدخول إلى ويندوز وافتح Synora مصغّرًا','Wait for osu! at Windows sign-in and start Synora minimized')}</label>
 <label><input type="checkbox" id="updates">${tr('نزّل التحديثات تلقائيًا عند التشغيل وطبّقها للفتح الجاي','Automatically install updates at launch for the next restart')}</label><small>${tr('المصدر GitHub. الإصدارات الخاصة تتطلب صلاحية وصول وتسجيل دخول عبر gh.','Source: GitHub. Private releases require access and an authenticated gh CLI.')}</small>
 <p id="problem" role="status"></p><div class="row finish"><button type="button" id="later">${tr('إغلاق','Close')}</button><button type="submit">${tr('حفظ ومتابعة','Save and continue')}</button></div></form>`;
 const fields=()=>({...prefs,lang,device:q('#device').value,folder:q('#folder').value.trim(),goal:q('#goal').value,auto_start:q('#autostart').checked,updates:q('#updates').checked,overlay:S?.settings.overlay??prefs.overlay});
 q('#folder').placeholder=meta.detected||'';q('#folder').value=draft.folder||'';q('#goal').value=draft.goal;q('#device').value=draft.device;q('#language').value=lang;q('#updates').checked=draft.updates;q('#autostart').checked=draft.auto_start;
 q('#language').onchange=e=>{lang=e.target.value;form(fields())};q('#later').onclick=()=>dlg.close();
 dlg.querySelector('form').onsubmit=async e=>{e.preventDefault();const submit=dlg.querySelector('[type=submit]');submit.disabled=true;
 try{let cfg=fields();const r=await fetch('/api/setup',{method:'POST',headers:{'Content-Type':'application/json','X-Synora':'1'},body:JSON.stringify(cfg)});const data=await r.json();if(data.error){q('#problem').textContent=data.error==='folder'?tr('حدّد مجلد اللعبة اللي فيه files وlogs.','Choose the folder containing files and logs.'):tr('تعذّر الحفظ. تأكد من صلاحيات المجلد.','Could not save settings. Check folder permissions.');return}
 if(data.restart){location.hash='restart'}location.reload();
 }catch{q('#problem').textContent=tr('تعذر حفظ الإعدادات','Could not save settings')}finally{submit.disabled=false}};
}
dlg.onclose=()=>lang=prefs.lang;
function setup(){lang=prefs.lang;form(prefs);dlg.showModal()}
q('#preferences').onclick=setup;
const legal=document.createElement('dialog');legal.id='legal-view';document.body.append(legal);
const legalCss=document.createElement('style');legalCss.textContent=`#legal-view{margin:auto;inset:0;border:1px solid var(--line2);width:min(860px,94vw);height:min(720px,90vh);padding:0;border-radius:18px;background:var(--card);color:var(--fg);box-shadow:0 30px 110px #0008}#legal-view::backdrop{background:#080510c9;backdrop-filter:blur(7px)}#legal-view .lg{display:flex;flex-direction:column;height:100%}#legal-view .lh{padding:14px 16px 12px;border-bottom:1px solid var(--line)}#legal-view .lt{display:flex;align-items:center;justify-content:space-between;gap:10px;margin-bottom:12px}#legal-view .lt b{font-size:16px}#legal-view .tabs{display:flex;gap:6px;flex-wrap:wrap}#legal-view .lh button{border:1px solid var(--line2);padding:6px 12px;background:#26192c;font-size:13px;border-radius:9px}#legal-view .lh button[aria-pressed=true]{background:#ff76b7;color:#291021;border-color:#ed77ae;font-weight:700}#legal-view pre{flex:1;margin:0;padding:16px 18px;overflow:auto;white-space:pre-wrap;font:12.5px/1.6 Consolas,monospace;color:var(--fg2);direction:ltr;text-align:left}`;document.head.append(legalCss);
async function openLegal(which='license'){
 const tabs=[['license',tr('ترخيص Synora','Synora license')],['credits',tr('الحقوق والمساهمون','Credits')],['notices',tr('تراخيص المكتبات','Library notices')],['plex','IBM Plex Sans Arabic'],['rubik','Rubik']];
 legal.dir=tr('rtl','ltr');
 legal.innerHTML=`<div class="lg"><div class="lh"><div class="lt"><b>${tr('الحقوق والتراخيص','Rights & licenses')} · <bdi dir="ltr">© 2026 iNearo</bdi></b><button data-close aria-label="${tr('إغلاق','Close')}">✕</button></div><div class="tabs">${tabs.map(([k,t])=>`<button data-k="${k}" aria-pressed="${k===which}">${t}</button>`).join('')}</div></div><pre>${tr('جاري التحميل…','Loading…')}</pre></div>`;
 legal.querySelectorAll('[data-k]').forEach(b=>b.onclick=()=>openLegal(b.dataset.k));
 legal.querySelector('[data-close]').onclick=()=>legal.close();
 if(!legal.open)legal.showModal();
 try{const r=await fetch('/legal/'+which);if(!r.ok)throw 0;legal.querySelector('pre').textContent=await r.text()}catch{legal.querySelector('pre').textContent=tr('تعذر عرض الملف.','Could not load this file.')}
}
q('#legal').onclick=()=>openLegal();
function status(){let v=q('#ver');if(!v){v=document.createElement('span');v.id='ver';v.dir='ltr';q('#logo').append(v);v.onclick=()=>go('set')}
 const ready=meta.update==='ready';v.textContent='v'+meta.version+(ready?' ↻':'');v.classList.toggle('ready',ready);
 v.title=ready?tr('تم تنزيل تحديث. أقفل Synora وافتحه عشان يشتغل.','Update downloaded. Restart Synora to apply it.'):meta.update==='current'?tr('أحدث نسخة','Up to date'):meta.update==='checking'?tr('جاري التحقق من التحديثات','Checking for updates'):tr('رقم النسخة','Version');
const text={ready:tr('التحديث جاهز. أعد فتح Synora.','Update installed. Restart Synora.'),private:tr('تعذر الوصول للإصدار الخاص.','Private release unavailable.'),current:tr('النسخة محدثة','Up to date'),checking:tr('جاري التحقق من التحديثات','Checking for updates'),error:tr('تعذر التحديث','Update failed')};q('#ix').title=meta.running||'';let label=q('#build-info');if(!label){label=document.createElement('p');label.id='build-info';label.className='note';q('#preferences').after(label)}label.textContent=`Synora ${meta.version} · ${prefs.device} · ${prefs.goal} ${text[meta.update]||''}`}
function cards(out,items){if(!Array.isArray(items)||!items.length){out.textContent=tr('ما لقينا مابات مناسبة. تأكد إن الفهرسة اكتملت.','No matching maps yet. Check indexing.');return}
 const goal={accuracy:tr('الدقة','accuracy'),fc:'FC',pp:'PP'}[prefs.goal];out.innerHTML=`<h2>${tr('مابات من مكتبتك','From your collection')}</h2><p class="lab-note">${tr('هدفك','Goal')}: ${goal} · ${prefs.device} · ${tr('هذه اقتراحات تدريب، وليست توقعًا لنقاط الأداء.','Practice suggestions, not PP estimates.')}</p><div class="picks"></div>`;
 for(const m of items){const box=document.createElement('article');box.className='pick';const id=Number(m.set_id);if(Number.isSafeInteger(id)&&id>0)box.style.setProperty('--art',`url(https://assets.ppy.sh/beatmaps/${id}/covers/card@2x.jpg)`);else box.style.setProperty('--art','none');box.innerHTML=`<header dir="ltr"><small>${esc(m.artist)}</small><strong>${esc(m.song)}</strong><bdi>${esc(m.diff)}</bdi> · OD ${esc(m.od)} · AR ${esc(m.ar)}</header><p>${esc(tr(m.reason_ar,m.reason_en))}</p>`;out.querySelector('.picks').append(box)}
}
const fmt=t=>`${Math.floor(t/60)}:${String(Math.round(t%60)).padStart(2,'0')}`;
async function post(url,body){const r=await fetch(url,{method:'POST',headers:{'Content-Type':'application/json','X-Synora':'1'},body:JSON.stringify(body)});return r.json()}
let poll=0;
function paint(btn,j){
 const box=btn.closest('.pick'),bar=box.querySelector('.bar');btn.classList.remove('done');
 if(!j){btn.disabled=false;btn.textContent=tr('تحميل مباشر','Direct download');bar.style.removeProperty('--p');return false}
 const map={downloading:tr(`جاري التحميل ${j.progress||0}%`,`Downloading ${j.progress||0}%`),waiting:tr('بيضيفه بعد ما تخلص اللعبة','Adds after your play'),imported:tr('أُرسل إلى \u2066osu!\u2069 ✓','Sent to osu! ✓'),failed:tr('فشل التحميل، جرّب ثاني','Failed, try again')};
 btn.textContent=map[j.state];btn.disabled=j.state!=='failed';if(j.state==='imported')btn.classList.add('done');
 bar.style.setProperty('--p',j.state==='downloading'?(j.progress||0)+'%':j.state==='failed'?'0%':'100%');
 return j.state==='downloading'||j.state==='waiting'}
async function track(seq){clearTimeout(poll);if(seq!==run)return;let live=false;
 try{const j=await get('/api/downloads');lab.querySelectorAll('.dl').forEach(b=>{live=paint(b,j[b.dataset.set])||live})}catch{}
 if(live)poll=setTimeout(()=>track(seq),800)}
async function online(out,seq){
 const sec=document.createElement('section');sec.className='online-head';sec.innerHTML=`<h2>${tr('مابات جديدة للتحميل','New maps to download')}</h2><p class="lab-note">${tr('جاري البحث…','Searching…')}</p>`;out.append(sec);
 let data;try{data=await get('/api/online?id='+encodeURIComponent(chosen))}catch{data={error:'offline'}}
 if(seq!==run)return;const note=sec.querySelector('.lab-note');
 if(data.error||!data.maps?.length){note.textContent=data.error==='map'?tr('ما قدرنا نحسب صعوبة الماب.','Could not rate this map.'):data.error==='offline'?tr('تعذر الاتصال بموقع المابات. تأكد من الإنترنت.','Map mirror unavailable. Check your connection.'):tr('ما لقينا مابات جديدة بهالمستوى.','No new maps found at this level.');return}
 const L=t=>'\u2066'+t+'\u2069';note.textContent=`${tr('صعوبة لعبتك','Your play')} ${L(data.stars+'★')} · ${tr('نطاق الاقتراح','Suggested range')} ${L(data.range[0]+'–'+data.range[1]+'★')} · ${tr(`مابات Ranked من ${L('catboy.best')}، وتنضاف لـ ${L('osu!')} بعد ما تخلص اللعبة الحالية.`,'Ranked maps via catboy.best, added to osu! after your current play.')}`;
 const grid=document.createElement('div');grid.className='picks';sec.append(grid);
 for(const m of data.maps){const id=Number(m.set_id);if(!Number.isSafeInteger(id)||id<=0)continue;const box=document.createElement('article');box.className='pick';box.style.setProperty('--art',`url(https://assets.ppy.sh/beatmaps/${id}/covers/card@2x.jpg)`);
  box.innerHTML=`<header dir="ltr"><small>${esc(m.artist)} · ${esc(m.mapper)}</small><strong>${esc(m.song)}</strong><span class="stars">${esc(m.stars)}★</span><bdi>${esc(m.diff)}</bdi> · ${fmt(m.length)} · ${Math.round(m.bpm)} BPM · OD ${esc(m.od)} · AR ${esc(m.ar)}</header><div class="bar"></div><p>${esc(tr(m.reason_ar,m.reason_en))}</p><div class="acts"><button class="dl" data-set="${id}">${tr('تحميل مباشر','Direct download')}</button><button class="page">${tr('صفحة الماب','Beatmap page')}</button></div>`;
  box.querySelector('.dl').onclick=async e=>{const b=e.currentTarget;b.disabled=true;const r=await post('/api/download',{set_id:id}).catch(()=>({}));if(!r.ok){paint(b,{state:'failed'});return}track(run)};
  box.querySelector('.page').onclick=()=>post('/api/page',{set_id:id});grid.append(box)}
 track(seq)}
async function display(){
 const seq=++run;if(!S||lab.classList.contains('hide'))return;
 const h=S.history||[];if(!h.some(x=>x.id===chosen))chosen=h[0]?.id||'';
 const tabs=[['review',tr('الإعادة والخريطة','Replay & heatmap')],['progress',tr('المهارات والتطور','Skills & progress')],['training',tr('مابات مقترحة','Practice maps')]];
 lab.dir=tr('rtl','ltr');lab.innerHTML=`<div class="lab-top"><div>${tabs.map(([key,title])=>`<button data-mode="${key}" aria-pressed="${key===mode}">${title}</button>`).join('')}</div><select dir="ltr" aria-label="Play" ${mode==='progress'?'hidden':''}></select></div><div class="lab-content"></div>`;
 const sel=lab.querySelector('select'),out=lab.querySelector('.lab-content');for(const p of h)sel.add(new Option(`${p.song||p.title} · ${p.diff||''} · ${p.acc}% · ${new Date(p.when*1000).toLocaleString()}`,p.id));sel.value=chosen;sel.onchange=()=>{chosen=sel.value;display()};
 lab.querySelectorAll('[data-mode]').forEach(b=>b.onclick=()=>{mode=b.dataset.mode;display()});
 out.textContent=tr('جاري التحليل…','Analysing…');
 try{if(mode==='progress'){const data=await get('/api/progress');if(seq===run)window.progressView(out,data,lang);return}
 if(!chosen){out.textContent=tr('خلّص ماب أول عشان نحلل لعبك.','Finish a play to begin.');return}
 if(mode==='training'){const data=await get('/api/training?id='+encodeURIComponent(chosen));if(seq!==run)return;cards(out,data);await online(out,seq);return}
 const p=await getPlay(chosen);if(seq===run)await window.reviewView(out,p,lang);
 }catch(e){if(seq===run){out.className='lab-error';out.textContent=tr('تعذر التحليل، تأكد من توفر الماب والريبلاي.','Analysis unavailable. Check the map and replay.');console.error(e)}}
}
window.openReview=()=>{mode='review';chosen=view||S?.last?.id;go('lab')};
window.addEventListener('pagechange',e=>{if(e.detail==='lab')display();else{++run;lab.replaceChildren()}});
window.addEventListener('coachdata',()=>{if(last!==S.last?.id){last=S.last?.id;chosen=last;view=null;display()}});
(async()=>{meta=await get('/api/setup');prefs=meta.prefs;lang=prefs.lang;last=S?.last?.id;window.setCoachLang(lang);q('button[data-p=lab]').textContent=tr('التدريب','Training');q('#preferences').textContent=tr('اللغة وإعدادات التدريب','Language & coaching setup');q('#legal').textContent=tr('الحقوق والتراخيص','Rights & licenses');status();if(!prefs.configured)setup();if(location.hash==='#restart'){go('set');q('#build-info').textContent=tr('تم الحفظ. أقفل Synora وافتحه من جديد لتغيير المجلد.','Saved. Restart Synora to switch folders.');history.replaceState(null,'','/')}
 if(prefs.updates)setTimeout(async()=>{meta=await get('/api/setup');status()},20000);
})();
})();