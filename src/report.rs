//! Every N plays: look at ALL stored plays and name the recurring problem, with evidence and a drill.
//! Pure statistics over the per-play analysis; numbers come only from the replays.

use crate::analysis::Play;
use serde::{Deserialize, Serialize};

pub const EVERY: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Finding {
    pub key: String,
    pub title: String,
    pub evidence: String,
    pub drill: String,
    /// share of plays where this showed up (0..1) — used for ranking
    pub share: f64,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Trend { pub name: String, pub before: f64, pub recent: f64, pub better_when_lower: bool, pub unit: String }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Report {
    pub id: String,
    pub when: f64,
    pub plays: usize,
    pub main: Option<Finding>,
    pub others: Vec<Finding>,
    pub trends: Vec<Trend>,
    pub summary: String,
}

fn mean(v: &[f64]) -> f64 { if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } }
fn r1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }
fn pct(n: usize, d: usize) -> f64 { if d == 0 { 0.0 } else { n as f64 / d as f64 } }

fn misses(p: &Play) -> u32 { p.miss_aim + p.miss_timing + p.miss_nopress }
fn miss_rate(p: &Play) -> f64 { if p.objects == 0 { 0.0 } else { 100.0 * p.miss as f64 / p.objects as f64 } }
fn fatigue_ur(p: &Play) -> Option<f64> {
    let q = &p.quarters;
    if q.len() != 4 { return None; }
    Some(q[3].ur? - q[0].ur?)
}
fn drift(p: &Play) -> Option<f64> {
    let q = &p.quarters;
    if q.len() != 4 { return None; }
    Some(q[3].mean? - q[0].mean?)
}

pub fn build(all: &[Play]) -> Report {
    let n = all.len();
    let mut f: Vec<Finding> = vec![];

    // --- miss causes, pooled over all plays
    let (ma, mt, mn): (u32, u32, u32) = all.iter().fold((0, 0, 0), |a, p| (a.0 + p.miss_aim, a.1 + p.miss_timing, a.2 + p.miss_nopress));
    let mtot = (ma + mt + mn) as usize;
    let avg_miss_rate = mean(&all.iter().map(miss_rate).collect::<Vec<_>>());
    let aim_plays = all.iter().filter(|p| misses(p) > 0 && p.miss_aim > misses(p) / 2).count();
    if mtot > 0 && pct(ma as usize, mtot) >= 0.55 {
        f.push(Finding {
            key: "aim".into(),
            title: "التصويب سبب محتمل للميسات".into(),
            evidence: format!("{} aim (المؤشر برا الدائرة وقت الضغط)، و{}. معدل الميس {} لكل 100 نوتة.",
                if ma as usize == mtot { format!("كل ميساتك في كل لعباتك ({}) كانت", mtot) } else { format!("{} من أصل {} ميس في كل لعباتك كانت", ma, mtot) },
                if aim_plays == n { "هذا تكرر في كل اللعبات".to_string() } else { format!("هذا تكرر في {} من {} لعبات", aim_plays, n) },
                r1(avg_miss_rate)),
            drill: "العب مابات jumps أسهل بنجمة من مستواك، وركّز توصل لمركز الدائرة قبل لا تضغط. 15 دقيقة قبل ما تلعب مابات صعبة.".into(),
            share: pct(aim_plays, n), score: pct(ma as usize, mtot) * (1.0 + avg_miss_rate / 3.0),
        });
    }
    if mtot > 0 && pct(mt as usize, mtot) >= 0.35 {
        f.push(Finding {
            key: "timing".into(), title: "الميسات سببها التوقيت".into(),
            evidence: format!("{} من {} ميس كنت فيها على الدائرة بس ضغطت بدري أو متأخر مرة.", mt, mtot),
            drill: "العب نفس المابات بـHT أو مابات أبطأ، وركّز تضغط مع الصوت مو مع دائرة الاقتراب.".into(),
            share: pct(all.iter().filter(|p| p.miss_timing > 0).count(), n), score: pct(mt as usize, mtot) * 1.2,
        });
    }
    if mtot > 0 && pct(mn as usize, mtot) >= 0.35 {
        f.push(Finding {
            key: "reading".into(), title: "ميسات بدون ضغطة واضحة".into(),
            evidence: format!("{} من {} ميس ما قدرنا نربطها بضغطة مستقلة.", mn, mtot),
            drill: "العب مابات بـAR أقل شوي من المعتاد، وبعدها ارجع لـAR حقك. ولا تثبّت نظرك على المؤشر.".into(),
            share: pct(all.iter().filter(|p| p.miss_nopress > 0).count(), n), score: pct(mn as usize, mtot) * 1.2,
        });
    }

    // --- undershoot / overshoot
    let under = all.iter().filter(|p| p.shoot <= -8.0).count();
    let over = all.iter().filter(|p| p.shoot >= 8.0).count();
    let avg_shoot = mean(&all.iter().map(|p| p.shoot).collect::<Vec<_>>());
    if pct(under, n) >= 0.6 {
        f.push(Finding {
            key: "undershoot".into(), title: "توقف قبل مركز النوت".into(),
            evidence: format!("في {} من {} لعبات توقفت قبل المركز، بمتوسط {}% من نصف القطر.", under, n, r1(avg_shoot.abs())),
            drill: "ارفع الحساسية شوي (مثلاً 0.05)، أو تعمّد تكمّل الحركة لين المركز في مابات jumps سهلة.".into(),
            share: pct(under, n), score: pct(under, n) * (avg_shoot.abs() / 12.0).min(1.5),
        });
    } else if pct(over, n) >= 0.6 {
        f.push(Finding {
            key: "overshoot".into(), title: "تتعدى مركز النوت".into(),
            evidence: format!("في {} من {} لعبات تعديت المركز، بمتوسط {}% من نصف القطر.", over, n, r1(avg_shoot)),
            drill: "نزّل الحساسية شوي، وهدّي آخر الحركة. مابات flow aim بطيئة تساعد.".into(),
            share: pct(over, n), score: pct(over, n) * (avg_shoot / 12.0).min(1.5),
        });
    }

    // --- offset (consistent sign)
    let early = all.iter().filter(|p| p.mean <= -3.0).count();
    let late = all.iter().filter(|p| p.mean >= 3.0).count();
    let avg_mean = mean(&all.iter().map(|p| p.mean).collect::<Vec<_>>());
    if pct(early.max(late), n) >= 0.7 && avg_mean.abs() >= 3.0 {
        let side = if early > late { "بدري" } else { "متأخر" };
        f.push(Finding {
            key: "offset".into(), title: format!("تضرب {} بشكل ثابت", side),
            evidence: format!("في {} من {} لعبات كنت تضرب {}، بمتوسط {:.1}ms.", early.max(late), n, side, avg_mean.abs()),
            drill: "شغّل معالج الأوفست في إعدادات الصوت مرة وحدة، وهو يحسب لك القيمة الصح بنفسه.".into(),
            share: pct(early.max(late), n), score: pct(early.max(late), n) * (avg_mean.abs() / 5.0).min(1.3),
        });
    }

    // --- consistency (UR)
    let urs: Vec<f64> = all.iter().map(|p| p.ur).collect();
    let avg_ur = mean(&urs);
    let high_ur = all.iter().filter(|p| p.ur >= 130.0).count();
    if avg_ur >= 130.0 {
        f.push(Finding {
            key: "ur".into(), title: "ضرباتك متفرقة (ثبات التوقيت)".into(),
            evidence: format!("معدل UR {} في كل لعباتك، و{} من {} لعبات فوق 130.", avg_ur.round(), high_ur, n),
            drill: "انزل نجمة وحدة عن مستواك لين يصير UR تحت 120، بعدها ارفع. المابات الصعبة الحين تخرّب ثباتك.".into(),
            share: pct(high_ur, n), score: pct(high_ur, n) * (avg_ur / 130.0),
        });
    }

    // --- fatigue
    let fat = all.iter().filter(|p| fatigue_ur(p).is_some_and(|d| d >= 15.0) || drift(p).is_some_and(|d| d >= 6.0)).count();
    if n >= 3 && pct(fat, n) >= 0.5 {
        let avg_d = mean(&all.iter().filter_map(fatigue_ur).collect::<Vec<_>>());
        f.push(Finding {
            key: "stamina".into(), title: "ثبات التوقيت آخر الماب".into(),
            evidence: format!("في {} من {} لعبات تغيّر توقيتك أو قل ثباتك بآخر ربع. متوسط فرق UR بين آخر ربع وأوله: {:+}. ممكن تكون النهاية أصعب أو يكون تعب.", fat, n, avg_d.round()),
            drill: "مابات أطول (4 دقايق وأكثر) بصعوبة أقل، وخذ استراحة قصيرة كل 20 دقيقة لعب.".into(),
            share: pct(fat, n), score: pct(fat, n) * 1.1,
        });
    }

    // --- edge hits
    let edge = all.iter().filter(|p| p.objects > 0 && p.edge_hits as f64 >= 0.08 * p.objects as f64).count();
    if pct(edge, n) >= 0.6 {
        f.push(Finding {
            key: "edge".into(), title: "المؤشر يلحق بالكاد".into(),
            evidence: format!("في {} من {} لعبات أكثر من 8% من ضرباتك على طرف الدائرة.", edge, n),
            drill: "هذا يعني الصعوبة فوق راحتك في الـaim. العب مابات أسهل شوي لين تصير ضرباتك قريبة من المركز.".into(),
            share: pct(edge, n), score: pct(edge, n) * 0.8,
        });
    }

    // --- combo breaks early
    let early_break = all.iter().filter(|p| p.miss > 0 && (p.combo as f64) < 0.3 * p.objects as f64).count();
    if pct(early_break, n) >= 0.6 {
        f.push(Finding {
            key: "combo".into(), title: "الكومبو ينكسر بدري".into(),
            evidence: format!("في {} من {} لعبات أعلى كومبو أقل من ثلث الماب.", early_break, n),
            drill: "اختار مابات تقدر تجيب فيها FC، والهدف FC مو الدقة. الكومبو يجي مع الثقة.".into(),
            share: pct(early_break, n), score: pct(early_break, n) * 0.7,
        });
    }

    f.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

    // --- trends: last EVERY vs everything before
    let mut trends = vec![];
    if n > EVERY {
        let (before, recent) = all.split_at(n - EVERY);
        let t = |name: &str, unit: &str, lower: bool, g: &dyn Fn(&Play) -> f64| Trend {
            name: name.into(), unit: unit.into(), better_when_lower: lower,
            before: r1(mean(&before.iter().map(g).collect::<Vec<_>>())),
            recent: r1(mean(&recent.iter().map(g).collect::<Vec<_>>())),
        };
        trends.push(t("الدقة", "%", false, &|p| p.acc));
        trends.push(t("UR", "", true, &|p| p.ur));
        trends.push(t("ميس لكل 100 نوتة", "", true, &miss_rate));
        trends.push(t("بُعد الضربة عن المركز", "%", true, &|p| p.aim_dist));
    }

    let main = f.first().cloned();
    let summary = match &main {
        Some(m) => format!("بعد {} لعبات، مشكلتك الأساسية: {}.", n, m.title),
        None => format!("بعد {} لعبات ما فيه مشكلة متكررة واضحة. كمّل وارفع الصعوبة تدريجياً.", n),
    };
    Report {
        id: format!("r{n}"),
        when: all.last().map(|p| p.when).unwrap_or(0.0),
        plays: n,
        others: f.iter().skip(1).take(2).cloned().collect(),
        main, trends, summary,
    }
}