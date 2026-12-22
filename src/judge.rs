//! Judgments modelled on osu!lazer (StartTimeOrderedHitPolicy + lazer hit windows floored - 0.5).
//! Validated against the 300/100/50/miss counts lazer itself stores in each replay header
//! (see bin/parity.rs). circlecore's stable notelock model over-counted misses on lazer replays.

use crate::beatmap::{Beatmap, Kind};
use crate::osr::{mods, Replay};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum JType { Hit300, Hit100, Hit50, Miss }

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MissWhy { None, Aim, Timing, NoPress }

#[derive(Debug, Clone)]
pub struct Judgment {
    pub kind: JType,
    pub obj_kind: Kind,
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub radius: f64,
    pub hit: Option<(f64, f64, f64)>, // press (time, x, y) that judged it
    pub why: MissWhy,
}

/// stable/lazer legacy hit radius (float32 maths, includes the 1.00041 fudge)
pub fn hit_radius(cs: f64) -> f64 {
    let d = ((cs as f32) as f64 - 5.0) as f32;
    let mut v = 0.7f32 * d;
    v /= 5.0f32;
    v = 1.0f32 - v;
    v *= 64.0f32;
    v /= 2.0f32;
    (v * 1.00041f32) as f64
}

/// lazer windows (great, ok, meh): DifficultyRange, floored, minus 0.5
pub fn hit_windows(od: f64) -> (f64, f64, f64) {
    let f = |v: f64| v.floor() - 0.5;
    (f(80.0 - 6.0 * od), f(140.0 - 8.0 * od), f(200.0 - 10.0 * od))
}

fn ar_to_ms(ar: f64) -> f64 { if ar >= 5.0 { 1950.0 - ar * 150.0 } else { 1800.0 - ar * 120.0 } }

/// keydown frames: M1/M2 bits newly pressed; duplicated when both at once.
pub fn keydowns(frames: &[(i64, f64, f64, i32)]) -> Vec<(f64, f64, f64)> {
    let mut out = vec![];
    let mut prev = 0;
    for &(t, x, y, k) in frames {
        let kp = k & 3;
        let kd = kp & !prev;
        prev = kp;
        if kd != 0 {
            out.push((t as f64, x, y));
            if kd == 3 { out.push((t as f64, x, y)); }
        }
    }
    out
}

pub fn judge(rep: &Replay, bm: &Beatmap) -> Vec<Judgment> {
    let ez = rep.mods & mods::EZ != 0;
    let hr = rep.mods & mods::HR != 0;
    let objs: Vec<_> = bm.hit_objects(ez, hr).into_iter().filter(|o| o.kind != Kind::Spinner).collect();
    let (w300, w100, w50) = hit_windows(bm.od_mod(ez, hr));
    let pre = ar_to_ms(bm.ar_mod(ez, hr));
    let rad = hit_radius(bm.cs_mod(ez, hr));
    let frames = crate::osr::frames(rep);
    let kds = keydowns(&frames);
    let end = frames.last().map(|f| f.0 as f64).unwrap_or(0.0);
    let n = objs.len();
    let mut res: Vec<Option<(JType, Option<(f64, f64, f64)>, MissWhy)>> = vec![None; n];
    let dist = |x: f64, y: f64, i: usize| ((x - objs[i].pos.x).powi(2) + (y - objs[i].pos.y).powi(2)).sqrt();
    let mut first = 0usize;
    let mut used = vec![false; kds.len()]; // presses that judged some object
    for (ki, &(kt, kx, ky)) in kds.iter().enumerate() {
        while first < n && (res[first].is_some() || objs[first].time + w50 < kt) {
            if res[first].is_none() { res[first] = Some((JType::Miss, None, MissWhy::NoPress)); }
            first += 1;
        }
        // press goes to the topmost (= earliest) hovered, alive, unjudged object
        let mut target = None;
        for i in first..n {
            if objs[i].time - pre > kt { break; }
            if res[i].is_none() && dist(kx, ky, i) <= rad { target = Some(i); break; }
        }
        let Some(ti) = target else { continue };
        let off = kt - objs[ti].time;
        if off.abs() > 400.0 { continue; } // outside the miss window: shake
        if (first..ti).any(|j| res[j].is_none() && kt < objs[j].time) { continue; } // blocked (notelock)
        let a = off.abs();
        let kind = if a <= w300 { JType::Hit300 } else if a <= w100 { JType::Hit100 } else if a <= w50 { JType::Hit50 } else { JType::Miss };
        let why = if kind == JType::Miss { MissWhy::Timing } else { MissWhy::None };
        res[ti] = Some((kind, Some((kt, kx, ky)), why));
        used[ki] = true;
        for j in first..ti {
            if res[j].is_none() { res[j] = Some((JType::Miss, None, MissWhy::NoPress)); }
        }
    }
    // Estimate causes separately from judgments; each spare press can explain one miss.
    let mut pairs = Vec::new();
    for (i,o) in objs.iter().enumerate() {
        if o.time > end { break; }
        if !matches!(res[i], None | Some((JType::Miss,None,MissWhy::NoPress))) { continue; }
        let lo = kds.partition_point(|k| k.0 < o.time - w50);
        for k in lo..kds.len() {
            let (t,x,y) = kds[k];
            if t > o.time + w50 { break; }
            let d = dist(x,y,i);
            if !used[k] && d > rad { pairs.push(((t-o.time).abs(),d,i,k)); }
        }
    }
    pairs.sort_by(|a,b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut assigned = vec![false; n];
    for (_,_,i,k) in pairs {
        if !used[k] && !assigned[i] { assigned[i] = true; used[k] = true; }
    }
    let mut out = Vec::with_capacity(n);
    for (i,o) in objs.iter().enumerate() {
        if o.time > end { break; }
        let (kind,hit,mut why) = res[i].unwrap_or((JType::Miss,None,MissWhy::NoPress));
        if assigned[i] { why = MissWhy::Aim; }
        out.push(Judgment { kind, obj_kind: o.kind, t: o.time, x: o.pos.x, y: o.pos.y, radius: rad, hit, why });
    }
    out
}