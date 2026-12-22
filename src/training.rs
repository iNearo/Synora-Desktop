use crate::analysis::Play;
use serde_json::{Value, json};
use std::io::Read;

// Local, unmodded practice heuristics, not a star or performance calculator.
#[derive(Default)]
struct Map {
    song: String, artist: String, diff: String, mapper: String,
    set_id: i64, id: i64, od: f64, ar: f64,
    count: u32, span: f64, jumps: u32, fast: u32,
}

impl Map {
    fn density(&self) -> f64 { (self.count - 1) as f64 / self.span }
}

// Scan object heads without allocating slider curves or computing stacking.
fn scan(text: &str) -> Option<Map> {
    let mut m = Map::default();
    let (mut od, mut ar) = (None, None);
    let mut section = "";
    let mut first = 0.0;
    let mut last = None;
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") { continue; }
        if line.starts_with('[') { section = line; continue; }
        if section == "[HitObjects]" {
            let mut fields = line.split(',').map(str::trim);
            let x = fields.next()?.parse::<i32>().ok()? as f64;
            let y = fields.next()?.parse::<i32>().ok()? as f64;
            let t = fields.next()?.parse::<f64>().ok()?;
            let kind = fields.next()?.parse::<u32>().ok()?;
            if !t.is_finite() { return None; }
            if kind & 8 != 0 { last = None; continue; }
            if kind & 3 == 0 { return None; }
            if m.count == 0 { first = t; }
            if let Some((pt, px, py, circle)) = last {
                let dt = t - pt;
                if dt < 0.0 { return None; }
                if dt > 0.0 && dt <= 150.0 { m.fast += 1; }
                // Never infer a jump from a slider's start instead of its tail.
                let distance_sq = (x - px) * (x - px) + (y - py) * (y - py);
                if circle && dt > 0.0 && dt <= 350.0 && distance_sq >= 160.0 * 160.0 {
                    m.jumps += 1;
                }
            }
            last = Some((t,x,y,kind & 1 != 0));
            m.span = (t - first) / 1000.0;
            m.count += 1;
        } else if let Some((key, value)) = line.split_once(':') {
            let v = value.trim();
            match (section, key.trim()) {
                ("[General]", "Mode") if v != "0" => return None,
                ("[Metadata]", "Artist") => m.artist = v.into(),
                ("[Metadata]", "Title") => m.song = v.into(),
                ("[Metadata]", "Version") => m.diff = v.into(),
                ("[Metadata]", "Creator") => m.mapper = v.into(),
                ("[Metadata]", "BeatmapSetID") => m.set_id = v.parse().ok()?,
                ("[Metadata]", "BeatmapID") => m.id = v.parse().ok()?,
                ("[Difficulty]", "OverallDifficulty") => od = Some(v.parse().ok()?),
                ("[Difficulty]", "ApproachRate") => ar = Some(v.parse().ok()?),
                _ => (),
            }
        }
    }
    m.od = od?;
    m.ar = ar.unwrap_or(m.od);
    (m.count >= 20 && m.span > 0.0 && !m.song.is_empty() && !m.artist.is_empty() && !m.diff.is_empty()
        && (0.0..=10.0).contains(&m.od) && (0.0..=10.0).contains(&m.ar)).then_some(m)
}

fn cost(m: &Map, p: &Play, goal: &str) -> Option<f64> {
    if (m.id > 0 && m.id == p.map_id) || (m.set_id > 0 && m.set_id == p.set_id)
        || (m.artist.eq_ignore_ascii_case(&p.artist) && m.song.eq_ignore_ascii_case(&p.song)) {
        return None;
    }
    // Play timestamps are in map time. Remove the lead-in when available.
    let span = p.length - p.series.first().map_or(0.0, |s| s.0);
    let density = m.density();
    let ratio = if span > 0.0 && p.objects > 1 {
        density * span / (p.objects - 1) as f64
    } else { 1.0 };
    let od = m.od - p.od;
    if !(0.45..=1.4).contains(&ratio) || !(-3.0..=1.5).contains(&od) { return None; }
    let jumps = m.jumps as f64 / m.count as f64;
    let fast = m.fast as f64 / m.count as f64;
    let struggling = p.acc > 0.0 && p.acc < 93.0;
    let (pace, target_od, pattern_cost) = match goal {
        "fc" => (0.83, -0.7, jumps + fast + 0.4 * m.count as f64 / p.objects.max(100) as f64),
        "accuracy" => (0.92, 0.0, jumps + 1.5 * fast),
        _ => (1.04, 0.2, -(jumps + 0.5 * fast).min(0.4)),
    };
    let target = if struggling { pace * 0.9 } else { pace };
    Some(4.0 * (ratio - target).abs() + 0.5 * (od - target_od).abs() + pattern_cost
        + 0.2 * (m.ar - p.od - 2.0).max(0.0))
}

fn suggestion(m: Map, goal: &str) -> Value {
    let density = m.density();
    let (ar, en) = match goal {
        "accuracy" => (
            format!("ثبّت توقيتك على OD {:.1}، عدد الفواصل اللي ما تتعدّى 150 ملّي ثانية: {}.", m.od,m.fast),
            format!("Practice timing at OD {:.1}: {} gaps of 150 ms or less between notes.", m.od,m.fast)),
        "fc" => (
            format!("حاول تحافظ على الكومبو على {} نوتة، بمعدّل {density:.1} في الثانية.", m.count),
            format!("Hold combo through {} notes at {density:.1} notes/s.", m.count)),
        _ if m.jumps == 0 => (
            format!("ركّز على الدقة والكومبو: {density:.1} نوتة في الثانية على OD {:.1}.", m.od),
            format!("Work on accuracy and combo at {density:.1} notes/s and OD {:.1}.", m.od)),
        _ => (
            format!("تدرّب على تثبيت الكومبو: معدّلها {density:.1} نوتة في الثانية، وعدد القفزات الواسعة والسريعة: {}.", m.jumps),
            format!("Practice combo consistency: {} quick wide jumps, {density:.1} notes/s overall.", m.jumps)),
    };
    json!({"song":m.song,"artist":m.artist,"diff":m.diff,"set_id":m.set_id,"mapper":m.mapper,
        "od":m.od,"ar":m.ar,"reason_ar":ar,"reason_en":en})
}

fn rank(maps: impl Iterator<Item=Map>, p: &Play, goal: &str) -> Value {
    let mut candidates: Vec<_> = maps.filter_map(|m| Some((cost(&m, p, goal)?, m))).collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut selected: Vec<Map> = Vec::new();
    for (_, m) in candidates {
        if selected.iter().any(|s| (s.id > 0 && s.id == m.id) || (s.set_id > 0 && s.set_id == m.set_id) ||
            (s.song.eq_ignore_ascii_case(&m.song) && s.artist.eq_ignore_ascii_case(&m.artist))) { continue; }
        selected.push(m);
        if selected.len() == 6 { break; }
    }
    Value::Array(selected.into_iter().map(|m| suggestion(m,goal)).collect())
}

pub fn recommend(mut paths: Vec<String>, p: &Play, goal: &str) -> Value {
    // Spread reads over the index, independent of HashMap iteration order.
    // Lazer uses extensionless paths; do not filter on file suffix.
    paths.sort_unstable();
    paths.dedup();
    let samples = paths.len().min(256);
    const LIMIT: u64 = 1024 * 1024;
    let mut text = String::new();
    let maps = (0..samples).filter_map(|i| {
        let path = &paths[i * paths.len() / samples];
        text.clear();
        let size = std::fs::File::open(path).ok()?.take(LIMIT + 1).read_to_string(&mut text).ok()?;
        if size as u64 > LIMIT { return None; }
        scan(&text)
    });
    rank(maps, p, goal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chart(id: i64, gap: usize, spacing: usize) -> String {
        let mut text = format!("osu file format v14\n[General]\nMode:0\n[Metadata]\nArtist:A\nTitle:T{id}\nCreator:M\nVersion:Hard\nBeatmapID:{id}\nBeatmapSetID:{id}\n[Difficulty]\nOverallDifficulty:7\nApproachRate:8\n[HitObjects]\n");
        for i in 0..101 {
            text.push_str(&format!("{},100,{},1,0\n", 50 + i % 2 * spacing, i * gap));
        }
        text
    }

    #[test]
    fn measures_standard_patterns_only() {
        let text = chart(1, 250, 200);
        let map = scan(&text).unwrap();
        assert_eq!(map.density(), 4.0);
        assert_eq!(map.jumps, 100);
        assert_eq!(scan(&chart(2, 250, 50)).unwrap().jumps, 0);
        assert!(scan(&text.replace("Mode:0", "Mode:3")).is_none());
        assert!(scan(&text.replace("Difficulty:7", "Difficulty:NaN")).is_none());
    }

    #[test]
    fn goals_change_order_and_use_observed_counts() {
        let p = Play { objects: 101, length: 25.0, od: 7.0, map_id: 1, acc: 98.0, ..Play::default() };
        let results = |goal| rank([chart(1,250,200),chart(2,250,100),chart(3,250,200),chart(4,300,60)]
            .iter().filter_map(|s| scan(s)), &p, goal);
        let pp = results("pp");
        assert_eq!(pp.as_array().unwrap().len(), 3);
        assert_eq!(pp[0]["song"], "T3");
        assert!(pp[0]["reason_en"].as_str().unwrap().contains("100"));
        assert_eq!(results("fc")[0]["song"], "T4");
        assert_ne!(results("accuracy")[0]["song"], "T3");
    }

    #[test]
    fn excludes_unpublished_replay_and_duplicate_sets() {
        let p = Play { song: "T1".into(), artist: "A".into(), diff: "Hard".into(), od: 7.0, ..Play::default() };
        let maps = (1..=4).chain(1..=4).filter_map(|id| scan(&chart(id,250,100)));
        assert_eq!(rank(maps,&p,"accuracy").as_array().unwrap().len(),3);
        let maps = (2..=12).filter_map(|id| scan(&chart(id,250,100)));
        assert_eq!(rank(maps,&p,"fc").as_array().unwrap().len(),6);
        assert_eq!(recommend(vec![],&p,"pp"),serde_json::json!([]));
    }
}
