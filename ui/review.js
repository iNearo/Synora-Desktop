(() => {
  'use strict';
  const css = `
  .syn-review{container-type:inline-size;display:grid;gap:16px;font-size:13px;color:var(--fg2);font-variant-numeric:tabular-nums}
  .syn-review .rv-card{background:linear-gradient(120deg,#25152d66,transparent 60%),var(--card);border:1px solid var(--line);border-radius:16px;padding:18px;min-width:0}
  .syn-review .rv-row,.syn-review .rv-title{display:flex;align-items:center;gap:10px}
  .syn-review .rv-title{font-size:17px;font-weight:600;margin-bottom:14px;flex-wrap:wrap}
  .syn-review .rv-title:before{content:'';height:18px;width:4px;border-radius:3px;background:var(--pink);box-shadow:0 0 12px var(--pinkd)}
  .syn-review .rv-song{margin-inline-start:auto;max-width:60%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:13px;color:var(--mut);font-weight:400}
  .syn-review .rv-count{background:var(--glow);color:var(--pink2);font-size:12px;padding:3px 9px;border-radius:20px}
  .syn-review .rv-grid{display:grid;grid-template-columns:minmax(190px,1fr) minmax(0,1.65fr) minmax(210px,1fr);gap:16px}
  .syn-review .rv-list{position:relative;min-height:180px}
  .syn-review .rv-list>div{position:absolute;inset:0;overflow:auto;padding-inline-end:5px;scrollbar-width:thin;scrollbar-color:var(--line2) transparent}
  .syn-review button,.syn-review select{background:var(--bg2);border:1px solid var(--line);border-radius:9px;padding:7px 10px;color:var(--fg2);font:inherit;cursor:pointer}
  .syn-review button:hover,.syn-review select:hover{border-color:var(--pinkd)}
  .syn-review button[aria-pressed=true],.syn-review button.rv-play{background:var(--glow);border-color:var(--pinkd);color:var(--pink2)}
  .syn-review .rv-list button{display:flex;align-items:center;text-align:start;gap:9px;width:100%;margin-bottom:6px;min-height:42px}
  .syn-review .rv-list span{margin-inline-start:auto;font-size:12px}
  .syn-review .rv-hint,.syn-review small{color:var(--mut);font-size:12px;line-height:1.6}
  .syn-review .rv-center{text-align:center;padding:25px 0;color:var(--mut)}
  .syn-review canvas{display:block;width:100%;height:auto;aspect-ratio:4/3;border-radius:12px;background:radial-gradient(ellipse at center,#25172e,#100a15);border:1px solid var(--line);direction:ltr}
  .syn-review .rv-controls{margin-top:10px;direction:ltr;gap:8px}
  .syn-review input{width:0;flex:1;accent-color:var(--pink);cursor:pointer}
  .syn-review output{min-width:64px;text-align:right}
  .syn-review .rv-legend{flex-wrap:wrap;justify-content:center;color:var(--mut);font-size:12px;margin-top:10px;gap:6px 14px}
  .syn-review .rv-legend i{font-style:normal;font-weight:bold;margin-inline-end:5px}
  .syn-review .rv-info{display:grid;align-content:start;gap:12px}
  .syn-review .rv-stat{padding:10px 12px;background:#100a1588;border-radius:10px;border:1px solid var(--line)}
  .syn-review .rv-stat strong{display:block;margin-top:4px;font-size:18px;font-weight:500}
  .syn-review .rv-accent{color:var(--pink2)}
  .syn-review .rv-heat{grid-template-columns:minmax(0,1fr) minmax(0,1.15fr)}
  .syn-review .rv-rates{display:grid;align-content:start;gap:10px}
  .syn-review .rv-bins{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}
  .syn-review .rv-bin{border-radius:9px;background:var(--bg2);padding:9px 10px;position:relative;overflow:hidden}
  .syn-review .rv-bin>div{justify-content:space-between;flex-wrap:wrap;gap:3px}
  .syn-review .rv-bin:after{content:'';position:absolute;bottom:0;left:0;height:3px;width:var(--rate);background:linear-gradient(90deg,#ad74ff,var(--pink))}
  .syn-review .rv-hot{box-shadow:inset 0 0 0 1px var(--pinkd);background:var(--glow)}
  @container (max-width:830px){.syn-review .rv-grid:not(.rv-heat){grid-template-columns:1fr 2fr}.syn-review .rv-info{grid-column:1/-1;grid-template-columns:repeat(3,1fr)}.syn-review .rv-info>.rv-hint{grid-column:1/-1}}
  @container (max-width:600px){.syn-review .rv-grid:not(.rv-heat),.syn-review .rv-heat,.syn-review .rv-info{grid-template-columns:1fr}.syn-review .rv-list{min-height:108px}.syn-review .rv-card{padding:12px}}
  `;
  const pink = '#ff75b6', blue = '#70dcff', gold = '#ffd575', violet = '#b69aff';
  const num = value => `<bdi dir="ltr">${value}</bdi>`; // numeric values and fixed units only
  const signed = v => (v > 0 ? '+' : '') + v;
  const clock = t => `${Math.floor(t / 60000)}:${(t % 60000 / 1000).toFixed(3).padStart(6, '0')}`;
  const legend = items => `<div class="rv-row rv-legend">${items.map(([color,mark,title]) =>
    `<span><i style="color:${color}">${mark}</i>${title}</span>`).join('')}</div>`;
  const canvas = label => `<canvas width="1024" height="768" role="img" aria-label="${label}"></canvas>`;

  function field(node) {
    const g = node.getContext('2d');
    g.setTransform(2,0,0,2,0,0);
    g.clearRect(0,0,512,384);
    g.beginPath();
    for (let i=32;i<512;i+=32) {
      g.moveTo(i,0); g.lineTo(i,384);
      g.moveTo(0,i); g.lineTo(512,i);
    }
    g.strokeStyle='#ffffff0c'; g.lineWidth=1; g.stroke();
    return g;
  }
  function dot(g,x,y,r,color,stroke,width=2) {
    g.beginPath(); g.arc(x,y,r,0,Math.PI*2);
    if (color) { g.fillStyle=color; g.fill(); }
    if (stroke) { g.strokeStyle=stroke; g.lineWidth=width; g.stroke(); }
  }
  function segment(g,x,y,u,v,color,width) {
    g.beginPath(); g.moveTo(x,y); g.lineTo(u,v);
    g.lineWidth=width; g.strokeStyle=color; g.stroke();
  }
  function cross(g,x,y,r,color) {
    segment(g,x-r,y-r,x+r,y+r,color,2.5);
    segment(g,x-r,y+r,x+r,y-r,color,2.5);
  }
  function drawReplay(node,m,time) {
    const g=field(node), {x,y,t,r,press,frames}=m;
    g.lineCap='round';
    for (const [at,u,v] of m.objects) {
      if (at===t && u===x && v===y) continue;
      dot(g,u,v,r,'#ffffff06',at<=time?'#70dcff60':'#ffffff36',1.5);
    }
    dot(g,x,y,r,pink+'25',pink,3);
    dot(g,x,y,2.5,pink);
    if (time<t) dot(g,x,y,r*(1+Math.min(2,(t-time)/260)),null,pink+'99');
    // Split the segment crossing object time, even between replay samples.
    let cursor=frames[0];
    for (let i=1;i<frames.length;i++) {
      const [a,u,v,k]=frames[i-1], [b,w,z]=frames[i];
      const lerp = at => [at,u+(w-u)*(at-a)/(b-a),v+(z-v)*(at-a)/(b-a),k];
      if (a<t && t<b) {
        const [,cx,cy]=lerp(t);
        segment(g,u,v,cx,cy,blue,2.5); segment(g,cx,cy,w,z,violet,2.5);
      } else segment(g,u,v,w,z,b<=t?blue:violet,2.5);
      if (b<=time) cursor=frames[i];
      else if (a<=time) cursor=lerp(time);
    }
    if (press) {
      const [at,u,v]=press;
      g.setLineDash([4,4]); segment(g,x,y,u,v,gold,1.5); g.setLineDash([]);
      cross(g,u,v,6,gold);
      if (Math.abs(at-time)<45) dot(g,u,v,12,null,gold);
    }
    if (cursor) {
      const [,u,v,keys]=cursor;
      dot(g,u,v,8,keys?gold+'66':'#ffffff22','#fff');
      dot(g,u,v,2.5,'#fff');
    }
  }

  function replay(card,misses,L) {
    if (!misses.length) {
      card.insertAdjacentHTML('beforeend',`<div class="rv-center">${L('No misses in this play','ما عندك ميسات في هذي اللعبة')}</div>`);
      return;
    }
    function why(m) {
      switch (String(m.why).toLowerCase().replace(/[_ -]/g,'')) {
        case 'aim': return L('Aim','التصويب');
        case 'timing': return L('Timing','التوقيت');
        case 'nopress': case 'noinput': return L('No press','بدون ضغطة');
        default: return L('Miss','ميس');
      }
    }
    card.insertAdjacentHTML('beforeend',`<div class="rv-grid">
      <div class="rv-list"><div>${misses.map((m,i)=>`<button type="button" data-i="${i}" aria-pressed="false"><small>${num('#'+(i+1))}</small>${num(clock(m.t))}<span>${why(m)}</span></button>`).join('')}</div></div>
      <div>${canvas(L('Cursor path at the miss','مسار المؤشر عند الميس'))}
      <div class="rv-row rv-controls"><button type="button" class="rv-play"></button>
        <input type="range" step="any" aria-label="${L('Replay time','وقت الإعادة')}">
        <output></output><select aria-label="${L('Playback speed','سرعة الإعادة')}">${[0.25,0.5,1].map(n=>`<option value="${n}">${n}×</option>`).join('')}</select>
      </div>${legend([[blue,'━',L('Before','قبل')],[violet,'━',L('After','بعد')],[pink,'◯',L('Target','الهدف')],[gold,'×',L('Press','الضغطة')],['white','◎',L('Cursor','المؤشر')]])}</div>
      <div class="rv-info"></div></div>`);
    const $=s=>card.querySelector(s), list=$('.rv-list>div'), node=$('canvas'), play=$('.rv-play');
    const seek=$('input'), speed=$('select'), output=$('output');
    let current, selected, time, start, end, raf, last;
    function paint(at) {
      time=at; seek.value=at; output.value=signed(Math.round(at-current.t))+' ms';
      drawReplay(node,current,time);
    }
    function playing(on) {
      cancelAnimationFrame(raf); raf=null;
      play.textContent=on?'Ⅱ':'▶';
      play.setAttribute('aria-label',on?L('Pause','إيقاف مؤقت'):L('Play replay','تشغيل الإعادة'));
      if (!on) return;
      if (time>=end) paint(start);
      last=performance.now(); raf=requestAnimationFrame(tick);
    }
    function tick(now) {
      if (!card.isConnected || !card.getClientRects().length || document.hidden) return playing(false);
      paint(Math.min(end,time+Math.max(0,now-last)*Number(speed.value))); last=now;
      if (time>=end) playing(false); else raf=requestAnimationFrame(tick);
    }
    function select(btn) {
      playing(false);
      selected?.setAttribute('aria-pressed','false'); selected=btn; btn.setAttribute('aria-pressed','true');
      const m=current=misses[Number(btn.dataset.i)], {t,press,frames,along}=m;
      start=Math.min(t,frames[0]?.[0]??t,press?.[0]??t);
      end=Math.max(t,frames.at(-1)?.[0]??t,press?.[0]??t);
      seek.min=start; seek.max=end; play.disabled=seek.disabled=speed.disabled=end<=start || frames.length<2;
      const stat=(name,value)=>`<div class="rv-stat"><small>${name}</small><strong>${value}</strong></div>`;
      const projection=along>0?L('Overshoot','تجاوزت الهدف'):along<0?L('Undershoot','وقفت قبل الهدف'):L('Along jump','على محور القفزة');
      $('.rv-info').innerHTML=stat(L('Press offset','فرق توقيت الضغطة'),press?num(signed(Math.round(press[0]-t))+' ms'):L('No matched press','ما لقينا ضغطة مطابقة'))+
        stat(L('Press to center','بعد الضغطة عن المركز'),press?num(Math.hypot(press[1]-m.x,press[2]-m.y).toFixed(1)+' px'):'—')+
        stat(projection,Number.isFinite(along)?num(Math.abs(along).toFixed(1)+' px'):'—')+
        `<div class="rv-hint">${L('Estimated cause','السبب المحتمل')}: <b class="rv-accent">${why(m)}</b><br>${L('Circle radius','نصف قطر الدائرة')}: ${num(m.r.toFixed(1)+' px')}<br>${frames.length<2?L('Not enough cursor samples','بيانات المؤشر غير كافية'):L('0 ms marks the object time.','وقت الدائرة عند '+num('0 ms')+'.')}</div>`;
      paint(t);
    }
    list.onclick=e=>{const btn=e.target.closest('button'); if (btn) select(btn);};
    seek.oninput=()=>{playing(false); paint(Number(seek.value));};
    play.onclick=()=>{if (raf==null && time===current.t) paint(start); playing(raf==null);};
    select(list.firstElementChild);
  }

  function heat(card,hits,L) {
    if (!hits.length) {card.insertAdjacentHTML('beforeend',`<div class="rv-center">${L('No hit data','ما فيه بيانات ضربات')}</div>`); return;}
    const bins=Array.from({length:10},()=>({n:0,miss:0}));
    const add=(i,miss)=>{bins[i].n++; if (miss) bins[i].miss++;};
    for (const [,,miss,d,a] of hits) {
      if (!(d>0)) continue;
      add(d<150?8:9,miss);
      if (Number.isFinite(a)) add((Math.round(a/45)%8+8)%8,miss);
    }
    const eligible=bins.slice(0,8).filter(b=>b.n>=5);
    const high=Math.max(0,...eligible.map(b=>b.miss/b.n));
    const arrows=['→','↘','↓','↙','←','↖','↑','↗'];
    function bin(i,label) {
      const b=bins[i], rate=b.n?b.miss/b.n:0;
      const hot=i<8 && eligible.length>=2 && high>0 && b.n>=5 && rate===high;
      return `<div class="rv-bin${hot?' rv-hot':''}" style="--rate:${rate*100}%"><div class="rv-row"><b>${label}</b><small>${num(b.miss+' / '+b.n)}</small><b class="rv-accent">${b.n?num((100*rate).toFixed(1)+'%'):'—'}</b></div></div>`;
    }
    card.insertAdjacentHTML('beforeend',`<div class="rv-grid rv-heat"><div>${canvas(L('Hit and miss locations','أماكن الضربات والميسات'))}
      ${legend([[blue,'●',L('Hit','إصابة')],[pink,'×',L('Miss','ميس')],[pink,'◉',L('Miss density','كثافة الميسات')]])}</div>
      <div class="rv-rates"><b>${L('Jump direction · misses / attempts','اتجاه القفزة · الميسات من المحاولات')}</b>
      <div class="rv-bins" dir="ltr">${arrows.map((s,i)=>bin(i,num(s+' '+i*45+'°'))).join('')}</div>
      <div class="rv-hint">${L('Pink highlights the highest miss rate when at least two directions have 5+ jumps each.','الإطار الوردي يحدد أعلى نسبة ميس إذا كان فيه اتجاهين على الأقل بكل واحد ٥ قفزات أو أكثر.')}</div>
      <b>${L('Jump distance','مسافة القفزة')}</b><div class="rv-bins">${bin(8,L('Short','قصيرة')+' '+num('&lt;150 px'))}${bin(9,L('Long','طويلة')+' '+num('≥150 px'))}</div>
      <div class="rv-hint">${L('Angles run clockwise from the right. Stationary notes are excluded from jump rates.','الزوايا تبدأ من اليمين مع عقارب الساعة. النوتات الثابتة ما تدخل في نسب القفزات.')}</div></div></div>`);
    const g=field(card.querySelector('canvas'));
    for (const [x,y,miss] of hits) if (!miss) dot(g,x,y,2.6,blue+'66');
    for (const [x,y,miss] of hits) if (miss) {
      const glow=g.createRadialGradient(x,y,0,x,y,40);
      glow.addColorStop(0,'#ff386f8c'); glow.addColorStop(1,'#ff386f00');
      g.fillStyle=glow; g.fillRect(x-40,y-40,80,80);
    }
    for (const [x,y,miss] of hits) if (miss) cross(g,x,y,5,'#ffabcc');
  }

  window.reviewView=async function(el,p,lang) {
    const ar=lang==='ar', L=(en,arabic)=>ar?arabic:en;
    const root=document.createElement('div');
    root.className='syn-review'; root.dir=ar?'rtl':'ltr'; root.lang=ar?'ar':'en';
    el.replaceChildren(root);
    const message=text=>{root.innerHTML=`<style>${css}</style><div class="rv-card rv-center" role="status">${text}</div>`;};
    if (!p?.id) return message(L('Select a play to review.','اختر لعبة عشان تراجعها.'));
    message(L('Loading replay…','جاري تحميل الإعادة…'));
    let data;
    try {
      const response=await fetch('/api/review?id='+encodeURIComponent(p.id));
      if (!response.ok) throw Error();
      data=await response.json();
      if (!Array.isArray(data?.misses) || !Array.isArray(data.hits)) throw Error();
    } catch {
      if (root.parentNode!==el) return;
      message(L('Replay unavailable.','الإعادة غير متاحة.'));
      const retry=document.createElement('button'); retry.type='button'; retry.textContent=L('Retry','حاول مرة ثانية');
      retry.onclick=()=>window.reviewView(el,p,lang); root.lastElementChild.append(' ',retry); return;
    }
    if (root.parentNode!==el) return;
    root.lastElementChild.remove();
    function panel(title,count) {
      const card=document.createElement('section'); card.className='rv-card';
      card.innerHTML=`<div class="rv-title">${title}<span class="rv-count">${num(count)}</span><span class="rv-song" dir="auto"></span></div>`;
      card.querySelector('.rv-song').textContent=[p.song||p.title,p.diff].filter(Boolean).join(' · ');
      root.append(card); return card;
    }
    replay(panel(L('Miss Replay','إعادة الميسات'),data.misses.length),data.misses,L);
    heat(panel(L('Aim Heatmap','خريطة التصويب الحرارية'),data.hits.length),data.hits,L);
  };
})();
