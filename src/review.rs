use crate::{beatmap, judge::{self, JType, Judgment, MissWhy}, osr};
use serde_json::{json, Value};
type Frame = (i64, f64, f64, i32);
type Press = (f64, f64, f64);

/// Only expose playfield data. Never forward paths, player names or parser errors.
pub fn review(p: &crate::analysis::Play, osu: &std::path::Path) -> Value {
    let load = || {
        let rep = osr::parse(&std::fs::read(&p.replay).ok()?).ok()?;
        if rep.mode != 0 || (!p.bmd5.is_empty() && !rep.beatmap_md5.eq_ignore_ascii_case(&p.bmd5)) {
            return None;
        }
        let bytes = std::fs::read(osu).ok()?;
        let bm = beatmap::parse(&String::from_utf8_lossy(&bytes)).ok()?;
        let od = bm.od_mod(rep.mods & osr::mods::EZ != 0, rep.mods & osr::mods::HR != 0);
        let js = judge::judge(&rep, &bm);
        Some(render(&js, &osr::frames(&rep), judge::hit_windows(od).2))
    };
    load().unwrap_or_else(|| json!({"misses": [], "hits": []}))
}

// The judge records which misses had spare presses, but not their coordinates.
// Replay its stable greedy ordering for those misses only. Each simultaneous
// keydown has its own index; reserve actual hits and timing misses first.
fn matched_presses(js: &[Judgment], frames: &[Frame], window: f64) -> Vec<Option<Press>> {
    let mut presses: Vec<_> = js.iter().map(|j| j.hit).collect();
    if !js.iter().any(|j| j.why == MissWhy::Aim) {
        return presses;
    }
    let keys = judge::keydowns(frames);
    let mut used = vec![false; keys.len()];
    for &press in presses.iter().flatten() {
        let start = keys.partition_point(|k| k.0 < press.0);
        for k in start..keys.len() {
            if keys[k].0 != press.0 { break; }
            if !used[k] && keys[k] == press {
                used[k] = true;
                break;
            }
        }
    }
    let mut pairs = Vec::new();
    for (i, j) in js.iter().enumerate() {
        if j.why != MissWhy::Aim { continue; }
        let start = keys.partition_point(|k| k.0 < j.t - window);
        for k in start..keys.len() {
            let (t, x, y) = keys[k];
            if t > j.t + window { break; }
            if used[k] { continue; }
            let d = ((x - j.x).powi(2) + (y - j.y).powi(2)).sqrt();
            if d > j.radius { pairs.push(((t - j.t).abs(), d, i, k)); }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    for (_, _, i, k) in pairs {
        if !used[k] && presses[i].is_none() {
            presses[i] = Some(keys[k]);
            used[k] = true;
        }
    }
    presses
}

fn render(js: &[Judgment], frames: &[Frame], window: f64) -> Value {
    const CLIP_MS: f64 = 750.;
    let presses = matched_presses(js, frames, window);
    let mut misses = Vec::new();
    let mut hits = Vec::with_capacity(js.len());
    for (i, j) in js.iter().enumerate() {
        let prev = if i == 0 { j } else { &js[i - 1] };
        let (dx, dy) = (j.x - prev.x, j.y - prev.y);
        let jump = dx.hypot(dy);
        // Clockwise from right in osu! screen coordinates (positive Y down).
        let angle = dy.atan2(dx).to_degrees().rem_euclid(360.);
        let missed = j.kind == JType::Miss;
        hits.push(json!([j.x, j.y, missed, jump, angle]));
        if !missed { continue; }
        let why = match j.why {
            MissWhy::Aim => "aim",
            MissWhy::Timing => "timing",
            MissWhy::NoPress | MissWhy::None => "nopress",
        };
        let press = presses[i];
        let along = press.filter(|_| jump > 0.).map(|(_, x, y)| {
            ((x - j.x) * dx + (y - j.y) * dy) / jump
        });
        let (lo, hi) = (j.t - CLIP_MS, j.t + CLIP_MS);
        let start = frames.partition_point(|f| (f.0 as f64) < lo);
        let end = frames.partition_point(|f| f.0 as f64 <= hi);
        let first = js.partition_point(|o| o.t < lo);
        let objects: Vec<_> = js[first..].iter().take_while(|o| o.t <= hi)
            .map(|o| (o.t, o.x, o.y)).collect();
        misses.push(json!({
            "t": j.t, "x": j.x, "y": j.y, "r": j.radius, "why": why,
            "frames": &frames[start..end], "objects": objects, "press": press, "along": along
        }));
    }
    let mut out = json!({});
    out["misses"] = Value::Array(misses);
    out["hits"] = Value::Array(hits);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserve_hits_and_timing_presses_before_matching_aim() {
        let mut hit = miss(1000., 100., MissWhy::None);
        hit.kind = JType::Hit300;
        hit.hit = Some((1010., 100., 100.));
        let aim = miss(1050., 200., MissWhy::Aim);
        let mut timing = miss(1300., 300., MissWhy::Timing);
        timing.hit = Some((1060., 300., 100.));
        let frames = [(1, 0., 0., 0), (1010, 100., 100., 1), (1020, 100., 100., 0),
            (1060, 300., 100., 2), (1070, 300., 100., 0), (1140, 155., 100., 1)];
        let v = render(&[hit, aim, timing], &frames, 149.5);
        assert_eq!(v["hits"][0], json!([100., 100., false, 0., 0.]));
        assert_eq!(v["misses"][0]["frames"][0][0], 1010);
        assert_eq!(v["misses"][0]["press"][0], 1140.);
        assert_eq!(v["misses"][1]["why"], "timing");
        assert_eq!(v["misses"][1]["press"][0], 1060.);
    }

    #[test]
    fn no_files_return_empty_arrays_without_metadata() {
        let play = crate::analysis::Play { title: "private".into(), ..Default::default() };
        assert_eq!(review(&play, std::path::Path::new("")), json!({"misses": [], "hits": []}));
    }

    fn miss(t: f64, x: f64, why: MissWhy) -> Judgment {
        Judgment { kind: JType::Miss, obj_kind: beatmap::Kind::Circle, t, x, y: 100., radius: 30., hit: None, why }
    }

    #[test]
    fn overlapping_windows_preserve_no_tap_and_assign_nearest_once() {
        let js = [miss(1000., 100., MissWhy::NoPress), miss(1100., 200., MissWhy::Aim), miss(1200., 300., MissWhy::Aim)];
        let frames = [(1080, 250., 100., 5), (1100, 250., 100., 0), (1170, 255., 100., 2)];
        let v = render(&js, &frames, 149.5);
        let m = &v["misses"];
        assert_eq!(m.as_array().unwrap().len(), 3);
        assert_eq!(m[0]["why"], "nopress");
        assert_eq!(m[0]["press"], Value::Null);
        assert_eq!(m[0]["along"], Value::Null);
        assert_eq!(m[1]["press"], json!([1080., 250., 100.]));
        assert_eq!(m[1]["along"], 50.);
        assert_eq!(m[2]["along"], -45.);
        assert_eq!(m[1]["frames"], json!(frames));
        assert_eq!(m[1]["objects"][0], json!([1000., 100., 100.]));
        assert_eq!(v["hits"][1], json!([200., 100., true, 100., 0.]));
    }
}
