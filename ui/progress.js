(() => {
  'use strict';
  const finite = Number.isFinite;
  const b = text => `<bdi dir="ltr">${text}</bdi>`;
  const fmt = (value, digits = 0, unit = '') => b(finite(value) ? value.toFixed(digits) + unit : '—');
  const acc = value => fmt(value, 2, '%');
  const esc = text => String(text).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
  const validTime = p => finite(p.when) && p.when > 0 && finite(new Date(p.when * 1000).getTime());
  const pad = n => String(n).padStart(2, '0');
  function period(p, unit) {
    const d = new Date(p.when * 1000);
    if (unit === 'week') d.setDate(d.getDate() - (d.getDay() + 6) % 7);
    const month = `${d.getFullYear()}-${pad(d.getMonth() + 1)}`;
    const date = month + '-' + pad(d.getDate());
    if (unit === 'month') return month;
    if (unit === 'session') return `${date} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
    return date;
  }
  function stats(rows) {
    const values = key => rows.map(p => p[key]).filter(finite);
    const sum = list => list.reduce((s, v) => s + v, 0);
    function mean(key) {
      const list = values(key);
      return list.length ? sum(list) / list.length : null;
    }
    const misses = values('miss');
    return {count: rows.length, acc: mean('acc'), ur: mean('ur'), miss: mean('miss'),
      total: misses.length ? sum(misses) : null};
  }

  const style = `<style>
    .synProgress{display:grid;gap:14px;font-variant-numeric:tabular-nums;grid-template-columns:minmax(0,1fr)}
    .synProgress .pgTop{display:grid;grid-template-columns:1.2fr 1fr;gap:14px;min-width:0}
    .synProgress .pgSide{display:grid;gap:14px;min-width:0}
    .synProgress .pgRadar{display:grid;grid-template-columns:1.1fr 1fr;align-items:center;gap:12px}
    .synProgress svg{width:100%;display:block;max-height:300px;direction:ltr}
    .synProgress .pgKey{display:grid;grid-template-columns:1fr auto auto;align-items:center;gap:9px 12px;font-size:13px;color:var(--fg2)}
    .synProgress .pgKey bdi{text-align:center;font-weight:600}
    .synProgress .pgNow,.synProgress .pgRecords strong{color:var(--pink2)}
    .synProgress .pgThen{color:var(--c300)}
    .synProgress .pgRecords{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px}
    .synProgress .pgRecords>div{padding:9px 12px;border-radius:10px;background:linear-gradient(125deg,var(--glow),var(--bg2));min-width:0;font-size:12px;color:var(--fg2)}
    .synProgress .pgRecords strong{font-size:21px;display:block;margin:3px 0}
    .synProgress .pgRecords small{display:block;white-space:nowrap;text-overflow:ellipsis;overflow:hidden;color:var(--mut);font-size:12px}
    .synProgress p{color:var(--mut);font-size:13px;line-height:1.65;margin-top:8px}
    .synProgress .pgControls{display:flex;gap:5px;align-items:center;flex-wrap:wrap;margin-bottom:10px}
    .synProgress .pgControls h3{margin:0;margin-inline-end:auto}
    .synProgress label{position:relative;cursor:pointer;font-size:13px}
    .synProgress input{position:absolute;opacity:0;width:1px;height:1px}
    .synProgress label span{display:block;padding:6px 13px;border:1px solid var(--line);border-radius:9px;color:var(--mut)}
    .synProgress label:hover span,.synProgress input:checked+span{background:var(--glow);color:var(--pink2);border-color:var(--pinkd)}
    .synProgress input:focus-visible+span{outline:2px solid var(--pink)}
    .synProgress .pgPeriod{display:none}
    .synProgress .box:has(input[value=day]:checked) .pgDay,.synProgress .box:has(input[value=week]:checked) .pgWeek,.synProgress .box:has(input[value=month]:checked) .pgMonth{display:block}
    .synProgress .pgScroll{overflow:auto;max-height:290px}
    .synProgress th,.synProgress td{text-align:start;white-space:nowrap;padding:9px 10px}
    .synProgress th{background:var(--card);position:sticky;top:0;color:var(--mut);font-size:12px}
    .synProgress tbody tr:first-child td{color:var(--pink2);background:rgba(255,102,170,.055)}
    .synProgress tbody tr:hover{background:var(--glow)}
    @media(prefers-reduced-motion:no-preference){.synProgress .box{animation:up .28s ease-out}}
    @media(max-width:850px){.synProgress .pgTop{grid-template-columns:minmax(0,1fr)}}
    @media(max-width:480px){.synProgress .pgRadar{grid-template-columns:1fr}}
  </style>`;

  function radar(plays, t) {
    const axes = [['aim','Aim','التصويب'],['speed','Speed','السرعة'],['accuracy','Accuracy','الدقة'],
      ['reading','Reading','القراءة'],['stamina','Stamina','التحمّل'],['streams','Streams','الستريمات'],
      ['jumps','Jumps','القفزات'],['consistency','Consistency','الثبات']];
    const scores = index => axes.map(([key]) => plays.at(index)?.skills?.[key]);
    const now = scores(-1), then = scores(-2);
    const point = (i, r) => {
      const a = i * Math.PI / 4;
      return `${(140 + r * Math.sin(a)).toFixed(2)},${(140 - r * Math.cos(a)).toFixed(2)}`;
    };
    function shape(values, color, previous) {
      // Missing axes are gaps, not zero scores. Only fill complete profiles.
      const complete = values.every(finite);
      const polygon = complete ? `<polygon points="${values.map((v,i) => point(i,v)).join(' ')}" fill="${color}" fill-opacity="${previous ? .07 : .19}"/>` : '';
      return `<g stroke="${color}" fill="${color}" stroke-width="2" ${previous ? 'stroke-dasharray="4 4"' : ''}>${polygon}${values.map((v,i) => {
        if (!finite(v)) return '';
        const [x,y] = point(i,v).split(',');
        const next = values[(i+1)%8];
        const edge = !complete && finite(next) ? `<path d="M${x},${y}L${point(i+1,next)}"/>` : '';
        return `${edge}<circle cx="${x}" cy="${y}" r="3.5" stroke="var(--card)" stroke-dasharray="none" stroke-width="1"/>`;
      }).join('')}</g>`;
    }
    const heading = t('Skill profile','مستوى المهارات');
    const available = now.some(finite) || then.some(finite);
    return `<div class="box"><h3>${heading}<span class="sp">${t('Last two plays','آخر لعبتين')} · ${b('0–100')}</span></h3>
      <div class="pgRadar"><svg viewBox="-16 0 312 280" role="img" aria-label="${heading}">
      <g fill="none" stroke="var(--line2)">${[25,50,75,100].map(r => `<polygon points="${axes.map((_,i) => point(i,r)).join(' ')}"/>`).join('')}
      ${axes.map((_,i) => `<path d="M140 140L${point(i,100)}"/>`).join('')}</g>
      ${shape(then,'var(--c300)',true)}${shape(now,'var(--pink)',false)}
      ${axes.map(([key,en,ar],i) => {
        const [x,y] = point(i,119).split(',');
        return `<text x="${x}" y="${y}" dy=".35em" font-size="12" text-anchor="middle" fill="var(--fg2)">${t(en,ar)}</text>`;
      }).join('')}</svg>
      <div class="pgKey"><span></span><span class="pgNow">${t('Latest','الأخيرة')}</span><span class="pgThen">${t('Previous','السابقة')}</span>
      ${axes.map(([,en,ar],i) => `<span>${t(en,ar)}</span><span class="pgNow">${fmt(now[i])}</span><span class="pgThen">${fmt(then[i])}</span>`).join('')}</div></div>
      <p>${!available ? t('No skill measurements for these plays yet.','ما فيه قياسات مهارات لهاللعبات حالياً.') : t('Dashed line: previous play. A dash means no measurement.','الخط المتقطّع للعبة السابقة. الشرطة تعني إن القياس غير متوفر.')}</p></div>`;
  }

  function records(plays, t) {
    const fields = [['acc',1,t('Highest accuracy','أعلى دقة'),acc],['ur',-1,t('Lowest UR','أقل '+b('UR')),v => fmt(v,1)],
      ['miss',-1,t('Fewest misses','أقل ميس'),v => fmt(v)],['combo',1,t('Longest combo','أعلى كومبو'),v => fmt(v,0,'×')]];
    return `<div class="box"><h3>${t('Personal records','أفضل أرقامك')}<span class="sp">${t('Recorded plays','اللعبات المسجّلة')} · ${fmt(plays.length)}</span></h3><div class="pgRecords">${fields.map(([key,sign,label,format]) => {
      const best = plays.reduce((a,p) => finite(p[key]) && (!a || sign*p[key] >= sign*a[key]) ? p : a, null);
      const map = esc(best?.title || [best?.song,best?.diff].filter(Boolean).join(' · ') || '—');
      return `<div>${label}<strong>${format(best?.[key])}</strong><small dir="auto" title="${map}">${map}</small></div>`;
    }).join('')}</div></div>`;
  }

  function trend(plays,t) {
    const recent = plays.slice(-15);
    const groups = [];
    for (let end=recent.length; end>=5; end-=5) groups.unshift(stats(recent.slice(end-5,end)).acc);
    let summary = t('Compare two groups of 5 plays after 10 plays.','بعد 10 لعبات نقارن آخر 5 باللي قبلها.');
    if (groups.length >= 2 && recent.slice(-groups.length*5).every(p => finite(p.acc))) {
      const delta = groups.at(-1) - groups.at(-2);
      const plateau = groups.length === 3 && Math.max(...groups)-Math.min(...groups) < .5;
      const label = plateau ? t('Possible plateau','ثبات محتمل') : Math.abs(delta)<.01 ? t('Steady','مستقرة') : delta>0 ? t('Accuracy up','الدقة ارتفعت') : t('Accuracy down','الدقة انخفضت');
      summary = `<strong class="pgNow">${label}</strong> · ${b((delta >= .005 ? '+' : '')+delta.toFixed(2))} ${t('percentage points','نقطة مئوية')}<br>${b(groups.map(v => v.toFixed(2)+'%').join(' → '))} · ${t('5 plays per average','كل متوسط من 5 لعبات')}`;
      if (plateau) summary += `<br>${t('Three averages within half a point.','الفرق بين أعلى وأقل متوسط في آخر 3 مجموعات أقل من نصف نقطة.')}`;
    }
    return `<div class="box"><h3>${t('Accuracy trend','اتجاه الدقة')}</h3>${summary}<p>${t('Map difficulty can affect these averages.','صعوبة المابات ممكن تأثر على المتوسطات.')}</p></div>`;
  }

  function history(plays,t) {
    const dated = plays.filter(validTime);
    if (!dated.length) return `<div class="box">${t('No dated plays yet.','ما فيه لعبات بتاريخ معروف.')}</div>`;
    const sessions = [];
    dated.forEach((p,i) => {
      if (!i || p.when - dated[i-1].when >= 1800) sessions.push([]);
      sessions.at(-1).push(p);
    });
    function table(groups, first) {
      const headers = [first,t('Plays','اللعبات'),t('Avg accuracy','متوسط الدقة'),t('Avg UR','متوسط '+b('UR')),t('Misses / play','ميس لكل لعبة'),t('Total misses','مجموع الميس'),t('Best accuracy','أفضل دقة')];
      return `<div class="pgScroll"><table><thead><tr>${headers.map(h => `<th>${h}</th>`).join('')}</tr></thead><tbody>${groups.reverse().map(([key,rows]) => {
        const s = stats(rows);
        const best = rows.reduce((a,p) => finite(p.acc) ? Math.max(a,p.acc) : a,-Infinity);
        return `<tr>${[b(key),fmt(s.count),acc(s.acc),fmt(s.ur,1),fmt(s.miss,2),fmt(s.total),acc(best)].map(v => `<td>${v}</td>`).join('')}</tr>`;
      }).join('')}</tbody></table></div>`;
    }
    const units = [['day',t('Daily','يومي')],['week',t('Weekly','أسبوعي')],['month',t('Monthly','شهري')]];
    const periods = units.map(([unit,label]) => {
      const groups = new Map();
      for (const p of dated) {
        const key = period(p,unit);
        if (!groups.has(key)) groups.set(key,[]);
        groups.get(key).push(p);
      }
      return `<div class="pgPeriod pg${unit[0].toUpperCase()+unit.slice(1)}">${table([...groups],unit==='week' ? t('Week of (Mon)','بداية الأسبوع (الإثنين)') : t('Date','التاريخ'))}</div>`;
    }).join('');
    return `<div class="box"><div class="pgControls"><h3>${t('Performance over time','أداؤك مع الوقت')}</h3>${units.map(([unit,label]) => `<label><input type="radio" name="synora-period" value="${unit}" ${unit==='day'?'checked':''}><span>${label}</span></label>`).join('')}</div>${periods}</div>
      <div class="box"><h3>${t('Session comparison','مقارنة الجلسات')}<span class="sp">${t('New session after a 30-minute gap between results','جلسة جديدة إذا مرّت 30 دقيقة بين نتيجتين')}</span></h3>
      ${table(sessions.map(rows => [period(rows[0],'session'),rows]),t('First result','أول نتيجة'))}
      ${sessions.length===1 ? `<p>${t('Your next session will appear here for comparison.','جلستك الجاية بتظهر هنا للمقارنة.')}</p>` : ''}</div>`;
  }

  window.progressView = function progressView(el, plays, lang) {
    const ar = lang === 'ar';
    const t = (en,arabic) => ar ? arabic : en;
    const content = plays?.length ? `<div class="pgTop">${radar(plays,t)}<div class="pgSide">${records(plays,t)}${trend(plays,t)}</div></div>${history(plays,t)}` :
      `<div class="empty"><img src="/logo.svg" alt=""><b>${t('No plays yet','ما فيه لعبات للحين')}</b>${t('Finish a play to start tracking your progress.','خلّص أول لعبة عشان تتابع تطوّرك هنا.')}</div>`;
    const selected = el.querySelector?.('.synProgress input:checked')?.value;
    el.innerHTML = `${style}<div class="synProgress" lang="${ar?'ar':'en'}" dir="${ar?'rtl':'ltr'}">${content}</div>`;
    if (plays?.length && (selected === 'week' || selected === 'month')) {
      const radio = el.querySelector(`.synProgress input[value="${selected}"]`);
      if (radio) radio.checked = true;
    }
  };
})();
