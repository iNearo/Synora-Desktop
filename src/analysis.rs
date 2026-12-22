//! Turns judgments into the play summary + Arabic tips (same fields the UI expects).

use crate::beatmap::Beatmap;
use crate::judge::{self, JType, MissWhy};
use crate::osr::{mods, Replay};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Quarter { pub ur: Option<f64>, pub mean: Option<f64> }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Play {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub song: String,
    pub diff: String,
    pub set_id: i64,
    pub map_id: i64,
    pub mapper: String,
    pub mods: Vec<String>,
    pub od: f64,
    pub cs: f64,
    pub engine: String,
    pub n300: u32,
    pub n100: u32,
    pub n50: u32,
    pub miss: u32,
    pub combo: u32,
    pub score: i64,
    /// "lazer" or "stable" (from the replay version)
    pub client: String,
    pub client_version: i32,
    /// score in the mode the player uses in-game (lazer ScoreDisplayMode)
    pub score_display: i64,
    pub score_mode: String,
    pub grade: String,
    pub objects: u32,
    pub bmd5: String,
    pub when: f64,
    pub ur: f64,
    pub mean: f64,
    pub early: f64,
    pub edge_hits: u32,
    pub aim_dist: f64,
    pub acc: f64,
    pub shoot: f64,
    pub miss_aim: u32,
    pub miss_nopress: u32,
    pub miss_timing: u32,
    pub miss_times: Vec<f64>,
    pub quarters: Vec<Quarter>,
    #[serde(deserialize_with = "nullable_series")]
    pub series: Vec<(f64, Option<f64>)>,
    pub length: f64,
    pub tips: Vec<String>,
    pub replay: String,
    pub log_map: String,
    pub improved: bool,
    pub first: bool,
}

fn r1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn r2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn mean(v: &[f64]) -> f64 { v.iter().sum::<f64>() / v.len() as f64 }
fn pstdev(v: &[f64]) -> f64 {
    let m = mean(v);
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
}

fn nullable_series<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<(f64, Option<f64>)>, D::Error> {
    Ok(Option::<Vec<_>>::deserialize(d)?.unwrap_or_default())
}

pub fn is_lazer(version: i32) -> bool { version >= 30_000_000 }

/// lazer: standardised score (max 1,000,000) -> "Classic" display value (ScoreInfoExtensions.GetDisplayScore, osu ruleset)
pub fn display_score(standardised: i64, judgements: u32, mode: &str, lazer: bool) -> i64 {
    if !lazer || !mode.eq_ignore_ascii_case("classic") { return standardised; }
    let n = judgements as f64;
    ((n * n * 32.57 + 100_000.0) * standardised as f64 / 1_000_000.0).round() as i64
}

/// Grade. lazer: accuracy thresholds (S needs no miss). stable: 300-ratio rules.
pub fn grade(rep: &Replay, acc: f64) -> String {
    let (n3, n1, n5, nm) = (rep.n300 as f64, rep.n100 as f64, rep.n50 as f64, rep.miss as f64);
    let tot = n3 + n1 + n5 + nm;
    let g = if is_lazer(rep.version) {
        if acc >= 100.0 { "SS" } else if acc >= 95.0 && nm == 0.0 { "S" } else if acc >= 90.0 { "A" }
        else if acc >= 80.0 { "B" } else if acc >= 70.0 { "C" } else { "D" }
    } else {
        let r3 = if tot > 0.0 { n3 / tot } else { 0.0 };
        let r5 = if tot > 0.0 { n5 / tot } else { 0.0 };
        if r3 >= 1.0 { "SS" } else if r3 > 0.9 && r5 <= 0.01 && nm == 0.0 { "S" }
        else if (r3 > 0.8 && nm == 0.0) || r3 > 0.9 { "A" }
        else if (r3 > 0.7 && nm == 0.0) || r3 > 0.8 { "B" } else if r3 > 0.6 { "C" } else { "D" }
    };
    g.to_string()
}

pub fn analyze(rep: &Replay, bm: &Beatmap) -> Option<Play> {
    let ez = rep.mods & mods::EZ != 0;
    let hr = rep.mods & mods::HR != 0;
    let od = bm.od_mod(ez, hr);
    let cs = bm.cs_mod(ez, hr);
    let rate = if rep.mods & (mods::DT | mods::NC) != 0 { 1.5 } else if rep.mods & mods::HT != 0 { 0.75 } else { 1.0 };
    let mut js = judge::judge(rep, bm);
    js.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(std::cmp::Ordering::Equal));
    struct O { t: f64, err: Option<f64>, dist: Option<f64>, along: Option<f64>, why: Option<MissWhy> }
    let mut res: Vec<O> = vec![];
    let mut last: Option<(f64, f64)> = None;
    for j in &js {
        let rad = if j.radius > 0.0 { j.radius } else { 1.0 };
        let mut o = O { t: j.t, err: None, dist: None, along: None, why: None };
        if let (JType::Hit300 | JType::Hit100 | JType::Hit50, Some((ht, hx, hy))) = (j.kind, j.hit) {
            o.err = Some((ht - j.t) / rate);
            o.dist = Some(((hx - j.x).powi(2) + (hy - j.y).powi(2)).sqrt() / rad);
            if let Some((lx, ly)) = last {
                let (dx, dy) = (j.x - lx, j.y - ly);
                let l = (dx * dx + dy * dy).sqrt();
                if l > rad * 2.0 { o.along = Some(((hx - j.x) * dx + (hy - j.y) * dy) / l / rad); }
            }
        } else {
            o.why = Some(j.why);
        }
        res.push(o);
        last = Some((j.x, j.y));
    }
    let errs: Vec<f64> = res.iter().filter_map(|o| o.err).collect();
    if errs.len() < 5 { return None; }
    let tot = (rep.n300 + rep.n100 + rep.n50 + rep.miss) as f64;
    let acc = if tot > 0.0 { 100.0 * (300.0 * rep.n300 as f64 + 100.0 * rep.n100 as f64 + 50.0 * rep.n50 as f64) / (300.0 * tot) } else { 0.0 };
    let al: Vec<f64> = res.iter().filter_map(|o| o.along).collect();
    let dists: Vec<f64> = res.iter().filter_map(|o| o.dist).collect();
    let n = res.len();
    let quarters = (0..4).map(|i| {
        let seg: Vec<f64> = res[i * n / 4..(i + 1) * n / 4].iter().filter_map(|o| o.err).collect();
        Quarter {
            ur: if seg.len() > 2 { Some((10.0 * pstdev(&seg)).round()) } else { None },
            mean: if seg.is_empty() { None } else { Some(r1(mean(&seg))) },
        }
    }).collect();
    let step = (n / 400).max(1);
    let series = res.iter().step_by(step).map(|o| (r2(o.t / 1000.0), o.err.map(r1))).collect();
    let misses: Vec<&O> = res.iter().filter(|o| o.why.is_some()).collect();
    let cnt = |w: MissWhy| misses.iter().filter(|o| o.why == Some(w)).count() as u32;
    let (miss_aim, miss_timing, miss_nopress) = (cnt(MissWhy::Aim), cnt(MissWhy::Timing), cnt(MissWhy::NoPress));
    Some(Play {
        title: format!("{} - {} [{}]", bm.artist, bm.title, bm.version),
        mapper: bm.creator.clone(),
        artist: bm.artist.clone(), song: bm.title.clone(), diff: bm.version.clone(),
        set_id: bm.set_id, map_id: bm.map_id,
        mods: mods::names(rep.mods),
        od: r1(od), cs: r1(cs),
        engine: crate::coach::ENGINE.into(),
        n300: rep.n300 as u32, n100: rep.n100 as u32, n50: rep.n50 as u32, miss: rep.miss as u32,
        combo: rep.combo as u32, score: rep.score as i64, objects: n as u32,
        client: if is_lazer(rep.version) { "lazer".into() } else { "stable".into() },
        client_version: rep.version,
        score_display: rep.score as i64,
        score_mode: if is_lazer(rep.version) { "Standardised".into() } else { "ScoreV1".into() },
        grade: grade(rep, acc),
        bmd5: rep.beatmap_md5.clone(), when: rep.when,
        ur: r1(10.0 * pstdev(&errs)), mean: r1(mean(&errs)),
        early: (100.0 * errs.iter().filter(|&&e| e < 0.0).count() as f64 / errs.len() as f64).round(),
        edge_hits: res.iter().filter(|o| o.dist.unwrap_or(0.0) > 0.7).count() as u32,
        aim_dist: (100.0 * mean(&dists)).round(),
        acc: r2(acc),
        shoot: if al.is_empty() { 0.0 } else { (100.0 * mean(&al)).round() },
        miss_aim, miss_nopress, miss_timing,
        miss_times: misses.iter().map(|o| r1(o.t / 1000.0)).collect(),
        quarters, series,
        length: r1(res.last().map(|o| o.t).unwrap_or(0.0) / 1000.0),
        ..Default::default()
    })
}

pub fn tips(a: &Play, best_prev: Option<&Play>, attempts: u32) -> Vec<String> {
    // Wording rule: never glue Arabic "الـ" to a Latin word, keep each Latin/number group together
    // (the UI isolates them with <bdi>), and say ranges as "من X إلى Y".
    let mut t = vec![];
    let m = a.miss_aim + a.miss_nopress + a.miss_timing;
    if m > 0 {
        let top = [(a.miss_aim, 0), (a.miss_timing, 1), (a.miss_nopress, 2)].into_iter().max_by_key(|x| x.0).unwrap();
        let majority = top.0 > m / 2;
        // "all" when every miss has the same cause, "most (X of Y)" otherwise; singular for one miss
        let q = if top.0 == m {
            if m == 1 { "ميسك الوحيد غالبًا سببه".to_string() } else if m == 2 { "الميسين غالبًا سببهم".to_string() } else { format!("كل ميساتك ({}) غالبًا سببها", m) }
        } else { format!("أغلب ميساتك ({} من {}) غالبًا سببها", top.0, m) };
        match top.1 {
            0 if majority => t.push(format!("{} aim: ضغطت في وقتها بس المؤشر برا الدائرة. ركّز على دقة الحركة مو على التوقيت.", q)),
            1 if majority => t.push(format!("{} التوقيت: كنت على الدائرة بس ضغطت بدري أو متأخر مرة. خفف السرعة وثبّت الإيقاع.", q)),
            2 if majority => t.push(format!("{} غياب ضغطة واضحة للنوتة. جرّب تتدرّب على نفس المقطع بسرعة أبطأ.", q)),
            _ => t.push(format!("ميساتك متوزعة: {} aim، و{} توقيت، و{} بدون ضغطة واضحة.", a.miss_aim, a.miss_timing, a.miss_nopress)),
        }
    }
    if a.shoot <= -12.0 {
        t.push(format!("توقف قبل مركز النوت بنسبة {}% من نصف القطر (undershoot). كمّل حركتك لين المركز، أو ارفع الحساسية شوي.", a.shoot.abs()));
    } else if a.shoot >= 12.0 {
        t.push(format!("تتعدى مركز النوت بنسبة {}% من نصف القطر (overshoot). هدّي آخر الحركة، أو نزّل الحساسية شوي.", a.shoot));
    }
    if a.mean.abs() >= 4.0 {
        t.push(format!("تضرب {} بمتوسط {:.1}ms. عدّل الأوفست أو اضبط إيقاعك.", if a.mean < 0.0 { "بدري" } else { "متأخر" }, a.mean.abs()));
    }
    let q = &a.quarters;
    if q.len() == 4 {
        if let (Some(m0), Some(m3)) = (q[0].mean, q[3].mean) {
            if m3 - m0 >= 6.0 { t.push(format!("توقيتك يتأخر مع الوقت: من {:+.1}ms أول الماب إلى {:+.1}ms آخرها. ممكن يكون تعب أو إن النهاية أصعب.", m0, m3)); }
        }
        if let (Some(u0), Some(u3)) = (q[0].ur, q[3].ur) {
            if u3 - u0 >= 20.0 { t.push(format!("ثباتك يقل آخر الماب: يرتفع من {} إلى {} (UR). تدرّب على مابات أطول بصعوبة أقل.", u0, u3)); }
        }
    }
    if a.ur >= 140.0 { t.push(format!("ضرباتك متفرقة (UR {:.0}). العب أسهل شوي وركّز على الإيقاع.", a.ur)); }
    else if a.ur <= 95.0 { t.push(format!("ثباتك ممتاز (UR {:.0}). جاهز ترفع الصعوبة.", a.ur)); }
    if a.edge_hits as f64 >= 0.08 * a.objects as f64 {
        t.push(format!("{} ضربة جت على طرف الدائرة. المؤشر يلحق بالكاد، وهذي أول ميسات بتجيك لو زادت الصعوبة.", a.edge_hits));
    }
    if (a.combo as f64) < 0.3 * a.objects as f64 && a.miss > 0 {
        t.push(format!("أعلى كومبو {} من حوالي {} نوتة، يعني الكومبو ينكسر بدري. حاول تجيب FC على ماب أسهل.", a.combo, a.objects));
    }
    if let Some(b) = best_prev {
        let d = a.acc - b.acc;
        t.push(format!("دقتك مع أعلى سكور سابق كانت {:.2}%، وفرق الدقة {:+.2} نقطة.{}", b.acc, d, if a.score > b.score { " حققت سكور جديد 👏" } else { "" }));
    }
    if attempts >= 8 {
        t.push(format!("لعبت هالماب {} مرات ورا بعض. خذ استراحة أو غيّر الماب، التكرار الكثير يثبّت الأخطاء.", attempts));
    }
    if t.is_empty() { t.push("لعبة نظيفة، ما فيه شي واضح يحتاج تعديل. كمّل.".into()); }
    t
}