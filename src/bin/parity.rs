//! Accuracy check against ground truth: the 300/100/50/miss counts lazer writes into every replay.
//! usage: parity <osu files dir> <beatmap_index.json> [max]
use live_osu_coach::{beatmap, judge, osr};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let idx: serde_json::Value = serde_json::from_slice(&std::fs::read(&a[2]).unwrap()).unwrap();
    let md5 = idx["md5"].as_object().unwrap();
    let max: usize = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    let mut files = vec![];
    for x in std::fs::read_dir(&a[1]).unwrap().flatten() {
        for y in std::fs::read_dir(x.path()).into_iter().flatten().flatten() {
            for z in std::fs::read_dir(y.path()).into_iter().flatten().flatten() { files.push(z.path()); }
        }
    }
    let (mut n, mut exact_miss, mut exact_all) = (0, 0, 0);
    let (mut e_miss, mut e100, mut e50, mut t_miss, mut t100, mut t50) = (0i64, 0i64, 0i64, 0i64, 0i64, 0i64);
    let mut worst = vec![];
    for p in files {
        if n >= max { break; }
        let Ok(b) = std::fs::read(&p) else { continue };
        if b.len() < 3000 || !osr::is_replay(&b) { continue; }
        let Ok(rep) = osr::parse(&b) else { continue };
        if rep.mode != 0 || rep.version < 30_000_000 { continue; }
        let Some(bp) = md5.get(&rep.beatmap_md5).and_then(|v| v.as_str()) else { continue };
        let Ok(bm) = beatmap::parse(&String::from_utf8_lossy(&std::fs::read(bp).unwrap_or_default())) else { continue };
        let js = judge::judge(&rep, &bm);
        let c = |k: judge::JType| js.iter().filter(|j| j.kind == k).count() as i64;
        let (m, h1, h5) = (c(judge::JType::Miss), c(judge::JType::Hit100), c(judge::JType::Hit50));
        let (tm, th1, th5) = (rep.miss as i64, rep.n100 as i64, rep.n50 as i64);
        n += 1;
        e_miss += (m - tm).abs(); e100 += (h1 - th1).abs(); e50 += (h5 - th5).abs();
        t_miss += tm; t100 += th1; t50 += th5;
        if m == tm { exact_miss += 1; }
        if m == tm && h1 == th1 && h5 == th5 { exact_all += 1; }
        worst.push(((m - tm).abs(), format!("miss {m}/{tm} 100 {h1}/{th1} 50 {h5}/{th5} mods {}", rep.mods)));
    }
    worst.sort_by(|a, b| b.0.cmp(&a.0));
    for w in worst.iter().take(5) { println!("worst: {}", w.1); }
    println!("lazer replays: {n} | miss exact {exact_miss}/{n} | miss+100+50 exact {exact_all}/{n}");
    println!("abs error  miss {e_miss}/{t_miss}  100 {e100}/{t100}  50 {e50}/{t50}");
}
