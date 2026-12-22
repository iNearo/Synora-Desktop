(() => {
  'use strict';

  // Exact text only. The original B() wraps numbers and Latin terms in <bdi>,
  // so coaching entries match the text nodes between those protected values.
  const labels = {
    "آخر لعبة": "Last play",
    "التقرير": "Report",
    "أفضل سكوراتي": "Best scores",
    "السجل": "History",
    "الإعدادات": "Settings",
    "أفضل سكور لكل ماب": "Best score by map",
    "يتحدث تلقائياً إذا سويت سكور أعلى": "Updates when you beat your score",
    "كل لعباتك": "All plays",
    "اضغط على أي لعبة لتحليلها": "Select a play to see its analysis",
    "نافذة صغيرة فوق اللعبة في شاشة النتيجة": "Show an overlay on the results screen",
    "مع Fullscreen الحصري، ويندوز أحياناً يخفي النافذة. مع Borderless تطلع دايم.": "Windows may hide the overlay in exclusive fullscreen. Use borderless mode to keep it visible.",
    "البرنامج يقرأ بس ملفات الريبلاي وسجل اللعبة بعد ما تخلص. ما يلمس اللعبة ولا ذاكرتها ولا يتدخل أثناء اللعب.": "Synora reads only replay files and game logs after you finish. It never accesses game memory or interferes with gameplay.",
    "جاهز، العب ماب وخلّصها": "Ready when you are",
    "التحليل يطلع هنا تلقائياً بعد شاشة النتيجة.": "Finish a map and your analysis will appear here after the results screen.",
    "السكورات القديمة ما تنقرأ، بس اللي تلعبه والبرنامج شغال.": "Only plays completed while Synora is running are tracked.",
    "سكور أعلى ↑": "New best ↑",
    "أول مرة": "First play",
    "طلع تقرير جديد بعد": "New report after",
    "لعبات:": "plays:",
    "ما فيه مشكلة واضحة": "No clear issue",
    "اعرض التقرير": "View report",
    "الدقة": "Accuracy",
    "كل ما قل كان أثبت": "Lower is more consistent",
    "متوسط الخطأ": "Mean offset",
    "تضرب بدري": "Hitting early",
    "تضرب متأخر": "Hitting late",
    "في الوسط": "On time",
    "ميس تصويب محتمل": "Likely aim misses",
    "المؤشر برا الدائرة · توقيت": "Off target · Timing",
    "· غير محسوم": "· Unclear",
    "توقف قبل المركز": "Undershoot",
    "تتعدى المركز": "Overshoot",
    "من نصف قطر الدائرة": "of the circle radius",
    "توقيت ضرباتك": "Hit timing",
    "ضربة": "Hit",
    "بعيدة عن الوسط": "Far from center",
    "ميس": "Miss",
    "النصايح": "Tips",
    "UR لكل ربع من الماب": "UR by quarter",
    "الماب": "Map",
    "الرتبة": "Grade",
    "السكور": "Score",
    "المودات": "Mods",
    "قبل": "Previous",
    "اللعبات": "Plays",
    "لا يوجد بعد": "No plays yet",
    "الوقت": "Time",
    "الخطأ": "Offset",
    "عدد اللعبات": "Total plays",
    "متوسط الدقة": "Average accuracy",
    "آخر 5:": "Last 5:",
    "متوسط UR": "Average UR",
    "مابات مختلفة": "Unique maps",
    "التقرير الأول بعد": "First report in",
    "لعبات": "plays",
    "كل 5 لعبات أرجع لكل لعباتك وأحدد مشكلتك المتكررة.": "Every 5 plays, I review your full history for recurring issues.",
    "▲ أحسن": "▲ Better",
    "▼ أسوأ": "▼ Worse",
    "مشكلتك الأساسية · بعد": "Main issue after",
    "وش تسوي": "What to practice",
    "ما فيه مشكلة متكررة واضحة": "No clear recurring issue",
    "التقرير الجاي بعد": "Next report in",
    "مشاكل ثانية": "Other issues",
    "ما فيه غيرها حالياً.": "Nothing else for now.",
    "آخر 5 لعبات مقارنة باللي قبل": "Last 5 plays vs. earlier plays",
    "المقياس": "Metric",
    "آخر 5": "Last 5",
    "ميس لكل 100 نوتة": "Misses per 100 notes",
    "بُعد الضربة عن المركز": "Distance from center",
    "أفهرس الـbeatmaps...": "Indexing beatmaps…",
    "يتابع لعبك": "Tracking plays",
    "معاينة (بيانات تجريبية)": "Preview (sample data)",
    "البرنامج مقفل": "Synora is offline",
    "بدء التشغيل...": "Starting…",
    "أول تشغيل: أفهرس الـbeatmaps (مرة وحدة)": "First run: indexing beatmaps once",
    "بانتظار osu!lazer": "Waiting for osu!lazer",
    "أحلل اللعبة...": "Analyzing play…",
    "ما لقيت ريبلاي لهاللعبة": "Replay not found for this play",
    "ما قدرت أقرا الريبلاي": "Could not read replay",
    "الريبلاي تالف": "Invalid replay",
    "اللعبة مو standard": "Not an osu!standard play",
    "ما لقيت ملف الماب": "Beatmap not found",
    "ما قدرت أقرا الماب": "Could not read beatmap",
    "ملف الماب تالف": "Invalid beatmap file",
    "الريبلاي قصير جداً": "Replay too short"
  };
  const coaching = {
    "ميسك الوحيد غالبًا سببه": "Your only miss was likely due to",
    "الميسين غالبًا سببهم": "Both misses were likely due to",
    "كل ميساتك (": "All your misses (",
    ") غالبًا سببها": ") were likely due to",
    "أغلب ميساتك (": "Most of your misses (",
    "من": "of",
    ": ضغطت في وقتها بس المؤشر برا الدائرة. ركّز على دقة الحركة مو على التوقيت.": ": you tapped on time but outside the circle. Focus on aim precision rather than timing.",
    "التوقيت: كنت على الدائرة بس ضغطت بدري أو متأخر مرة. خفف السرعة وثبّت الإيقاع.": "timing: you were on target but tapped too early or late. Slow down and keep a steady rhythm.",
    "غياب ضغطة واضحة للنوتة. جرّب تتدرّب على نفس المقطع بسرعة أبطأ.": "a lack of clear taps for the notes. Practice that section at a slower speed.",
    "ميساتك متوزعة:": "Miss breakdown:",
    "، و": ", ",
    "توقيت، و": "timing, and ",
    "بدون ضغطة واضحة.": "with no clear tap.",
    "توقف قبل مركز النوت بنسبة": "You stop short of center by",
    "من نصف القطر (": "of the radius (",
    "). كمّل حركتك لين المركز، أو ارفع الحساسية شوي.": "). Follow through to the center or raise your sensitivity slightly.",
    "تتعدى مركز النوت بنسبة": "You go past center by",
    "). هدّي آخر الحركة، أو نزّل الحساسية شوي.": "). Slow down near the end of each movement or lower your sensitivity slightly.",
    "تضرب بدري بمتوسط": "You hit early by an average of",
    "تضرب متأخر بمتوسط": "You hit late by an average of",
    "عدّل الأوفست أو اضبط إيقاعك.": "Adjust your offset or work on your rhythm.",
    "توقيتك يتأخر مع الوقت: من": "Your timing drifts later, from",
    "أول الماب إلى": "at the start to",
    "آخرها. ممكن يكون تعب أو إن النهاية أصعب.": "at the end. Fatigue or a harder ending could explain the change.",
    "ثباتك يقل آخر الماب: يرتفع من": "Your timing gets less consistent near the end, rising from",
    "إلى": "to",
    "). تدرّب على مابات أطول بصعوبة أقل.": "). Practice longer, easier maps.",
    "ضرباتك متفرقة (": "Your timing varies widely (",
    "). العب أسهل شوي وركّز على الإيقاع.": "). Try easier maps and focus on rhythm.",
    "ثباتك ممتاز (": "Excellent consistency (",
    "). جاهز ترفع الصعوبة.": "). Try a harder map.",
    "ضربة جت على طرف الدائرة. المؤشر يلحق بالكاد، وهذي أول ميسات بتجيك لو زادت الصعوبة.": "hits landed near the edge. These are the most likely to become misses on harder maps.",
    "أعلى كومبو": "Peak combo:",
    "من حوالي": "out of about",
    "نوتة، يعني الكومبو ينكسر بدري. حاول تجيب": "notes. Your combo breaks early. Try for an",
    "على ماب أسهل.": "on an easier map.",
    "دقتك مع أعلى سكور سابق كانت": "Accuracy on your previous best score:",
    "، وفرق الدقة": "; change:",
    "نقطة.": "percentage points.",
    "حققت سكور جديد 👏": "New high score! 👏",
    "نقطة. حققت سكور جديد 👏": "percentage points. New high score! 👏",
    "لعبت هالماب": "You played this map",
    "مرات ورا بعض. خذ استراحة أو غيّر الماب، التكرار الكثير يثبّت الأخطاء.": "times in a row. Take a break or switch maps to avoid reinforcing mistakes.",
    "لعبة نظيفة، ما فيه شي واضح يحتاج تعديل. كمّل.": "Clean play. Nothing stands out to fix. Keep it up!",
    "ميساتك": "Misses:",
    "كانت": "were due to",
    ": ضغطت في الوقت الصح بس الماوس برا الدائرة. التايمنج مو المشكلة، ركّز على دقة الحركة.": ": you tapped on time but outside the circle. Focus on aim precision, not timing.",
    "توقف قبل النوت (": "You stop short (",
    "من نصف القطر). كمّل حركتك لين المركز، أو ارفع الحساسية شوي.": "of the radius). Follow through to the center or raise your sensitivity slightly.",
    "تبدأ": "You start at",
    "وتخلص": "and finish at",
    ": تتأخر مع الوقت، علامة تعب.": ": your timing drifts later, possibly due to fatigue.",
    "التصويب سبب محتمل للميسات": "Aim may explain your misses",
    "كل ميساتك في كل لعباتك (": "All recorded misses (",
    ") كانت": ") point to",
    "من أصل": "of",
    "ميس في كل لعباتك كانت": "misses across all plays point to",
    "(المؤشر برا الدائرة وقت الضغط)، وهذا تكرر في كل اللعبات. معدل الميس": "(cursor outside the circle on tap). This happened in every play. Miss rate:",
    "(المؤشر برا الدائرة وقت الضغط)، وهذا تكرر في": "(cursor outside the circle on tap). This happened in",
    "لعبات. معدل الميس": "plays. Miss rate:",
    "لكل": "per",
    "نوتة.": "notes.",
    "العب مابات": "Practice maps with",
    "أسهل بنجمة من مستواك، وركّز توصل لمركز الدائرة قبل لا تضغط.": "one star below your usual level. Reach the center before tapping. Spend",
    "دقيقة قبل ما تلعب مابات صعبة.": "minutes on this before playing harder maps.",
    "الميسات سببها التوقيت": "Timing misses",
    "ميس كنت فيها على الدائرة بس ضغطت بدري أو متأخر مرة.": "misses were on target but too early or late.",
    "العب نفس المابات بـ": "Try the same maps with ",
    "أو مابات أبطأ، وركّز تضغط مع الصوت مو مع دائرة الاقتراب.": "or play slower maps. Tap to the music rather than the approach circle.",
    "ميسات بدون ضغطة واضحة": "Misses without a clear tap",
    "ميس ما قدرنا نربطها بضغطة مستقلة.": "misses could not be matched to a distinct tap.",
    "العب مابات بـ": "Play maps with ",
    "أقل شوي من المعتاد، وبعدها ارجع لـ": "slightly below your usual setting, then return to your normal ",
    "حقك. ولا تثبّت نظرك على المؤشر.": ". Avoid staring at the cursor.",
    "توقف قبل مركز النوت": "Undershooting",
    "في": "In",
    "لعبات توقفت قبل المركز، بمتوسط": "plays, you stopped short of center by an average of",
    "من نصف القطر.": "of the radius.",
    "ارفع الحساسية شوي (مثلاً": "Raise sensitivity slightly (e.g. by",
    ")، أو تعمّد تكمّل الحركة لين المركز في مابات": "), or follow through to the center when practicing",
    "سهلة.": "on easy maps.",
    "تتعدى مركز النوت": "Overshooting",
    "لعبات تعديت المركز، بمتوسط": "plays, you overshot the center by an average of",
    "نزّل الحساسية شوي، وهدّي آخر الحركة. مابات": "Lower your sensitivity slightly and slow down as you approach each target. Practicing",
    "بطيئة تساعد.": "on slower maps can help.",
    "تضرب بدري بشكل ثابت": "Consistently early",
    "تضرب متأخر بشكل ثابت": "Consistently late",
    "لعبات كنت تضرب بدري، بمتوسط": "plays, you hit early by an average of",
    "لعبات كنت تضرب متأخر، بمتوسط": "plays, you hit late by an average of",
    "شغّل معالج الأوفست في إعدادات الصوت مرة وحدة، وهو يحسب لك القيمة الصح بنفسه.": "Run the offset wizard in audio settings once to calculate your offset.",
    "ضرباتك متفرقة (ثبات التوقيت)": "Inconsistent timing",
    "معدل": "Average",
    "في كل لعباتك، و": "across all plays; ",
    "لعبات فوق": "plays above",
    "انزل نجمة وحدة عن مستواك لين يصير": "Drop one star below your usual level until your",
    "تحت": "falls below",
    "، بعدها ارفع. المابات الصعبة الحين تخرّب ثباتك.": ", then work back up. Hard maps are hurting your consistency right now.",
    "ثبات التوقيت آخر الماب": "Late-map timing consistency",
    "لعبات تغيّر توقيتك أو قل ثباتك بآخر ربع. متوسط فرق": "plays, your timing shifted or became less consistent in the final quarter. Average change in",
    "بين آخر ربع وأوله:": "from first to last quarter:",
    "ممكن تكون النهاية أصعب أو يكون تعب.": "This could be due to a harder ending or fatigue.",
    "مابات أطول (": "Try longer maps (",
    "دقايق وأكثر) بصعوبة أقل، وخذ استراحة قصيرة كل": "minutes or more) at a lower difficulty. Take a short break every",
    "دقيقة لعب.": "minutes.",
    "المؤشر يلحق بالكاد": "Hits near the edge",
    "لعبات أكثر من": "plays, more than",
    "من ضرباتك على طرف الدائرة.": "of your hits landed near the edge.",
    "هذا يعني الصعوبة فوق راحتك في الـ": "The difficulty may be stretching your ",
    "العب مابات أسهل شوي لين تصير ضرباتك قريبة من المركز.": "Try easier maps until your hits land closer to center.",
    "الكومبو ينكسر بدري": "Early combo breaks",
    "لعبات أعلى كومبو أقل من ثلث الماب.": "plays, your best combo covered less than a third of the map.",
    "اختار مابات تقدر تجيب فيها": "Choose maps where you can get an",
    "، والهدف": ". Aim for an",
    "مو الدقة. الكومبو يجي مع الثقة.": "rather than accuracy. Confidence helps you hold combo.",
    "بعد": "After",
    "لعبات ما فيه مشكلة متكررة واضحة. كمّل وارفع الصعوبة تدريجياً.": "plays, no clear pattern stands out. Keep going and gradually raise the difficulty."
  };

  const skip = 'script,style,noscript,textarea,#p-lab,#mapnow,.mcard,.mapc,.username,.player-name,[data-username],[data-n]';
  const prose = '.tip,.ev,.drill,.other,.main-f h2,.banner b';
  const arabic = /[\u0600-\u06ff]/;
  let observer;

  function translate(node) {
    const raw = node.data;
    if (!arabic.test(raw)) return;
    const parent = node.parentElement;
    if (!parent || parent.closest(skip)) return;
    const key = raw.trim();
    let value = labels[key];
    if (value == null && parent.closest(prose)) {
      value = coaching[key];
      // A timing or unmatched-tap explanation shares a node with its lead-in.
      if (value == null) {
        for (const lead of ['ميسك الوحيد غالبًا سببه', 'الميسين غالبًا سببهم', ') غالبًا سببها']) {
          if (!key.startsWith(lead + ' ')) continue;
          const explanation = coaching[key.slice(lead.length + 1)];
          if (explanation) value = coaching[lead] + ' ' + explanation;
          break;
        }
      }
    }
    if (value == null) {
      if (parent.matches('#ht tr.click td:first-child,.ring .sub')) {
        // when() uses Intl's Arabic day/month/year and 12-hour time.
        value = key.replace(/[٠-٩]/g, n => String(n.charCodeAt(0) - 0x660))
          .replace(/[\u200f\u200e]/g, '').replace('،', ',').replace(/ص$/, 'AM').replace(/م$/, 'PM');
      } else {
        value = key.replace(/^الربع ([1-4])$/, 'Q$1')
          .replace(/^تقرير بعد (\d+) لعبات$/, 'Report after $1 plays')
          .replace(/^أفهرس الـbeatmaps\.\.\. (\d+) ملف$/, 'Indexing beatmaps… $1 files')
          .replace(/^(\d+) beatmap مفهرسة$/, '$1 beatmaps indexed');
      }
    }
    if (key === 'لعبات' && parent.previousElementSibling?.textContent === '1') value = 'play';
    if (value === key) return;
    const next = raw.replace(key, value).replace(/^ +(?=[.,;])/, '');
    if (next !== raw) node.data = next;
  }

  function walk(root) {
    if (root.nodeType === Node.TEXT_NODE) return translate(root);
    if (root.nodeType !== Node.ELEMENT_NODE || root.closest(skip)) return;
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, node => {
      if (node.nodeType === Node.TEXT_NODE) return NodeFilter.FILTER_ACCEPT;
      return node.matches(skip) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_SKIP;
    });
    while (walker.nextNode()) translate(walker.currentNode);
  }

  window.setCoachLang = lang => {
    if (lang === 'ar') {
      if (observer) {
        observer.disconnect();
        location.reload(); // The caller persists the preference before switching.
      }
      return;
    }
    if (lang !== 'en' || observer) return;
    const root = document.documentElement;
    root.lang = 'en';
    root.dir = 'ltr';
    // Score positioning is physical (left), but the card padding is logical.
    const style = document.createElement('style');
    style.textContent = '#p-live > .mcard{direction:rtl}';
    document.head.append(style);
    walk(root);
    observer = new MutationObserver(records => {
      for (const record of records) {
        if (!record.target.isConnected) continue;
        // Our own characterData writes contain no translatable Arabic.
        if (record.type === 'characterData') translate(record.target);
        else for (const node of record.addedNodes) walk(node);
      }
    });
    observer.observe(root, { subtree: true, childList: true, characterData: true });
  };
})();
