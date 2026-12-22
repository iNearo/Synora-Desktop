//! Synora map adapter. File decoding and slider geometry: rosu-map (MIT).
use rosu_map::section::{general::GameMode, hit_objects::HitObjectKind};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Circle,
    Slider,
    Spinner,
}
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
impl Point {
    fn near(self, b: Self) -> bool {
        (self.x - b.x).hypot(self.y - b.y) < 3.
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub pos: Point,
    pub time: f64,
    pub kind: Kind,
    tail: Point,
    finish: f64,
}
pub struct Beatmap {
    pub artist: String,
    pub title: String,
    pub creator: String,
    pub version: String,
    pub set_id: i64,
    pub map_id: i64,
    notes: Vec<Note>,
    difficulty: [f64; 3],
    leniency: f64,
}
pub fn parse(s: &str) -> Result<Beatmap, String> {
    let mut data = rosu_map::Beatmap::from_bytes(s.as_bytes()).map_err(|e| e.to_string())?;
    if data.mode != GameMode::Osu || data.hit_objects.is_empty() {
        return Err("Expected a standard beatmap".into());
    }
    let mut notes = Vec::new();
    for item in &mut data.hit_objects {
        let finish = item.end_time();
        let (kind, start, end) = match &mut item.kind {
            HitObjectKind::Circle(c) => (Kind::Circle, c.pos, c.pos),
            HitObjectKind::Slider(s) => {
                let tail = if s.span_count() % 2 == 0 {
                    s.pos
                } else {
                    s.pos + s.path.curve().position_at(1.)
                };
                (Kind::Slider, s.pos, tail)
            }
            _ => continue,
        };
        notes.push(Note {
            pos: Point {
                x: start.x.into(),
                y: start.y.into(),
            },
            tail: Point {
                x: end.x.into(),
                y: end.y.into(),
            },
            time: item.start_time,
            finish,
            kind,
        });
    }
    Ok(Beatmap {
        artist: data.artist,
        title: data.title,
        creator: data.creator,
        version: data.version,
        set_id: data.beatmap_set_id.into(),
        map_id: data.beatmap_id.into(),
        notes,
        difficulty: [
            data.circle_size.into(),
            data.overall_difficulty.into(),
            data.approach_rate.into(),
        ],
        leniency: data.stack_leniency.into(),
    })
}
fn adjusted(base: f64, e: bool, h: bool, factor: f64) -> f64 {
    if e {
        base * 0.5
    } else if h {
        (base * factor).min(10.)
    } else {
        base
    }
}
impl Beatmap {
    pub fn cs_mod(&self, e: bool, h: bool) -> f64 {
        adjusted(self.difficulty[0], e, h, 1.3)
    }
    pub fn od_mod(&self, e: bool, h: bool) -> f64 {
        adjusted(self.difficulty[1], e, h, 1.4)
    }
    pub fn ar_mod(&self, e: bool, h: bool) -> f64 {
        adjusted(self.difficulty[2], e, h, 1.4)
    }
    pub fn hit_objects(&self, e: bool, h: bool) -> Vec<Note> {
        let ar = self.ar_mod(e, h);
        let horizon = self.leniency * (1200. + (5. - ar) * if ar > 5. { 150. } else { 120. });
        let mut result = self.notes.clone();
        let mut levels = vec![0i32; result.len()];
        // Each overlapping head anchors the preceding head. A slider exit instead pushes later heads away.
        for j in (1..result.len()).rev() {
            let next = result[j];
            if levels[j] < 0 {
                continue;
            }
            for i in (0..j).rev().take(2048) {
                let prev = result[i];
                let anchor = if next.kind == Kind::Slider {
                    prev.time
                } else {
                    prev.finish
                };
                if next.time - anchor > horizon {
                    break;
                }
                if next.kind == Kind::Circle
                    && prev.kind == Kind::Slider
                    && prev.tail.near(next.pos)
                {
                    let delta = levels[j] + 1 - levels[i];
                    for k in i + 1..=j {
                        if prev.tail.near(result[k].pos) {
                            levels[k] -= delta;
                        }
                    }
                    break;
                }
                let contact = if next.kind == Kind::Slider {
                    prev.tail
                } else {
                    prev.pos
                };
                if contact.near(next.pos) {
                    levels[i] = levels[j] + 1;
                    break;
                }
            }
        }
        let step = 3.2 * (1. - 0.14 * (self.cs_mod(e, h) - 5.));
        for (n, z) in result.iter_mut().zip(levels) {
            let shift = step * f64::from(z);
            n.pos.x -= shift;
            n.pos.y = if h { 384. - n.pos.y } else { n.pos.y } - shift;
        }
        result
    }
}
