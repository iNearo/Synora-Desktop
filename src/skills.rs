//! Per-play execution percentages, not difficulty-normalized player ratings.
//! Pattern cutoffs select samples only; no score is inferred for unobserved patterns.
use crate::analysis::Play;
use crate::beatmap::{self, Kind};
use crate::judge::{self, JType, Judgment};
use crate::osr::{self, mods};
use md5::{Digest, Md5};
use std::path::Path;

pub fn profile(p: &Play, osu: &Path) -> serde_json::Value {
    let mut scores = replay_scores(p, osu).unwrap_or_default();
    // Header judgments remain authoritative even when replay files are gone.
    let total = p.n300 as f64 + p.n100 as f64 + p.n50 as f64 + p.miss as f64;
    if total > 0.0 {
        let points = 6.0 * p.n300 as f64 + 2.0 * p.n100 as f64 + p.n50 as f64;
        scores.accuracy = Some((10000.0 * points / (6.0 * total)).round() / 100.0);
    }
    serde_json::json!(scores)
}

fn replay_scores(p: &Play, osu: &Path) -> Option<Scores> {
    let replay = osr::parse(&std::fs::read(&p.replay).ok()?).ok()?;
    if replay.mode != 0 || !replay.beatmap_md5.eq_ignore_ascii_case(&p.bmd5) {
        return None;
    }
    let bytes = std::fs::read(osu).ok()?;
    let hash: String = Md5::digest(&bytes)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect();
    if !hash.eq_ignore_ascii_case(&p.bmd5) {
        return None;
    }
    let map = beatmap::parse(&String::from_utf8_lossy(&bytes)).ok()?;
    let rate = if replay.mods & (mods::DT | mods::NC) != 0 {
        1.5
    } else if replay.mods & mods::HT != 0 {
        0.75
    } else {
        1.0
    };
    Some(estimate(&judge::judge(&replay, &map), rate))
}

#[derive(Default, serde::Serialize)]
struct Scores {
    aim: Option<f64>,
    speed: Option<f64>,
    accuracy: Option<f64>,
    reading: Option<f64>,
    stamina: Option<f64>,
    streams: Option<f64>,
    jumps: Option<f64>,
    consistency: Option<f64>,
}

#[derive(Default)]
struct Sample {
    sum: f64,
    n: usize,
}
impl Sample {
    fn add(&mut self, fraction: f64) {
        self.sum += fraction;
        self.n += 1;
    }
    fn percent(self, min: usize) -> Option<f64> {
        (self.n >= min).then(|| (1000.0 * self.sum / self.n as f64).round() / 10.0)
    }
}

fn estimate(notes: &[Judgment], rate: f64) -> Scores {
    let mut aim = Sample::default();
    let mut jumps = Sample::default();
    let mut reading = Sample::default();
    let mut consistency = Sample::default();
    let mut last_gap: Option<f64> = None;
    let mut speed = Sample::default();
    let mut streams = Sample::default();
    let mut stamina = Sample::default();
    let mut fast_ms = 0.0;
    let mut close_run = 0;
    for pair in notes.windows(2) {
        let (prev, cur) = (&pair[0], &pair[1]);
        let gap = (cur.t - prev.t) / rate;
        let distance = (cur.x - prev.x).hypot(cur.y - prev.y) / cur.radius;
        let quality = match cur.kind {
            JType::Hit300 => 1.0,
            JType::Hit100 => 1.0 / 3.0,
            JType::Hit50 => 1.0 / 6.0,
            JType::Miss => 0.0,
        };
        let transition = prev.obj_kind == Kind::Circle && gap > 0.0 && gap <= 500.0;
        if transition && distance >= 2.0 {
            // Fraction of the radius left before the edge; misses earn no credit.
            if cur.kind == JType::Miss {
                aim.add(0.0);
            } else if let Some((_, x, y)) = cur.hit {
                aim.add((1.0 - (cur.x - x).hypot(cur.y - y) / cur.radius).clamp(0.0, 1.0));
            }
            if distance >= 5.0 && gap <= 300.0 {
                jumps.add(quality);
            }
        }
        // Reading proxy: accuracy at substantial cadence changes, excluding breaks.
        if transition && last_gap.is_some_and(|old| gap.max(old) >= 1.5 * gap.min(old)) {
            reading.add(quality);
        }
        last_gap = transition.then_some(gap);
        // Fast = at least 8 taps/s. A slider head isn't a slider exit.
        if prev.obj_kind == Kind::Circle
            && cur.obj_kind == Kind::Circle
            && gap > 0.0
            && gap <= 125.0
        {
            speed.add(quality);
            fast_ms += gap;
            if fast_ms >= 3000.0 {
                stamina.add(quality);
            }
            close_run = if distance <= 3.0 { close_run + 1 } else { 0 };
            if close_run >= 4 {
                streams.add(quality);
            }
        } else {
            fast_ms = 0.0;
            close_run = 0;
        }
    }
    // Share of rolling eight-note windows with uninterrupted great judgments.
    for window in notes.windows(8) {
        consistency.add(if window.iter().all(|j| j.kind == JType::Hit300) {
            1.0
        } else {
            0.0
        });
    }
    Scores {
        aim: aim.percent(8),
        jumps: jumps.percent(8),
        reading: reading.percent(8),
        consistency: consistency.percent(25),
        speed: speed.percent(8),
        streams: streams.percent(8),
        stamina: stamina.percent(8),
        ..Default::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::judge::MissWhy;

    fn pattern(n: usize, gap: f64, spacing: f64) -> Vec<Judgment> {
        (0..n)
            .map(|i| {
                let x = 80.0 + (i % 2) as f64 * spacing;
                let t = i as f64 * gap;
                Judgment {
                    kind: JType::Hit300,
                    obj_kind: Kind::Circle,
                    t,
                    x,
                    y: 100.0,
                    radius: 32.0,
                    hit: Some((t, x, 100.0)),
                    why: MissWhy::None,
                }
            })
            .collect()
    }

    #[test]
    fn clock_rate_changes_which_patterns_are_fast() {
        let notes = pattern(48, 150.0, 44.0);
        let slow = estimate(&notes, 0.75);
        assert_eq!(slow.speed, None);
        assert_eq!(slow.streams, None);
        let fast = estimate(&notes, 1.5);
        assert_eq!(fast.speed, Some(100.0));
        assert_eq!(fast.streams, Some(100.0));
        assert_eq!(fast.stamina, Some(100.0));
        assert_eq!(fast.jumps, None);
    }

    #[test]
    fn spaced_notes_use_cursor_and_judgments() {
        let mut notes = pattern(33, 180.0, 200.0);
        for note in &mut notes {
            note.hit = Some((note.t, note.x + 16.0, note.y));
        }
        notes[1].kind = JType::Miss;
        notes[1].hit = None;
        let s = estimate(&notes, 1.0);
        assert_eq!(s.jumps, Some(96.9));
        assert_eq!(s.aim, Some(48.4));
        assert_eq!(s.reading, None);
        assert_eq!(s.consistency, Some(92.3));
    }

    #[test]
    fn reading_samples_rhythm_changes_not_constant_tempo() {
        let mut notes = pattern(20, 150.0, 44.0);
        for note in notes.iter_mut().skip(1).step_by(2) {
            note.t += 50.0;
        }
        assert_eq!(estimate(&notes, 1.0).reading, Some(100.0));
        for note in notes.iter_mut().step_by(2) {
            note.obj_kind = Kind::Slider;
        }
        let s = estimate(&notes, 1.0);
        assert_eq!(s.reading, None);
        assert_eq!(s.streams, None);
    }
    #[test]
    fn missing_files_keep_only_recorded_accuracy() {
        let mut p = Play::default();
        let empty = profile(&p, Path::new(""));
        let fields = empty.as_object().unwrap();
        assert_eq!(fields.len(), 8);
        assert!(fields.values().all(serde_json::Value::is_null));
        p.n300 = 3;
        p.miss = 1;
        let result = profile(&p, Path::new(""));
        assert_eq!(result["accuracy"], 75.0);
        assert!(result["aim"].is_null());
    }
}
