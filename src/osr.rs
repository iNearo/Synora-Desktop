//! Standard replay format: https://osu.ppy.sh/wiki/en/Client/File_formats/osr_(file_format)
use std::io::{Cursor, Read, Write};
type Sample = (i64, f64, f64, i32);
#[derive(Debug, Clone)]
pub struct Replay {
    pub mode: u8,
    pub version: i32,
    pub beatmap_md5: String,
    pub player: String,
    pub n300: u16,
    pub n100: u16,
    pub n50: u16,
    pub geki: u16,
    pub katu: u16,
    pub miss: u16,
    pub score: i32,
    pub combo: u16,
    pub perfect: bool,
    pub mods: i32,
    pub when: f64,
    pub events: Vec<Sample>,
}
pub mod mods {
    pub const EZ: i32 = 2;
    pub const HR: i32 = 16;
    pub const DT: i32 = 64;
    pub const HT: i32 = 256;
    pub const NC: i32 = 512;
    pub fn names(bits: i32) -> Vec<String> {
        [
            "NF", "EZ", "TD", "HD", "HR", "SD", "DT", "RX", "HT", "NC", "FL", "AT", "SO", "AP",
            "PF",
        ]
        .iter()
        .enumerate()
        .filter(|(i, _)| {
            bits & (1 << i) != 0 && !(*i == 6 && bits & NC != 0 || *i == 5 && bits & 16384 != 0)
        })
        .map(|(_, s)| s.to_string())
        .collect()
    }
}
struct Packet<'a>(&'a [u8]);
impl Packet<'_> {
    fn take<const N: usize>(&mut self) -> Result<[u8; N], String> {
        let mut v = [0; N];
        self.0.read_exact(&mut v).map_err(|e| e.to_string())?;
        Ok(v)
    }
    fn text(&mut self) -> Result<String, String> {
        match self.take::<1>()?[0] {
            0 => Ok(String::new()),
            11 => {
                let mut len = 0usize;
                for shift in [0, 7, 14, 21] {
                    let b = self.take::<1>()?[0];
                    len |= usize::from(b & 127) << shift;
                    if b < 128 {
                        if len > self.0.len() || len > 8388608 {
                            break;
                        }
                        let (val, rest) = self.0.split_at(len);
                        self.0 = rest;
                        return Ok(String::from_utf8_lossy(val).into_owned());
                    }
                }
                Err("invalid string size".into())
            }
            _ => Err("invalid string marker".into()),
        }
    }
}
pub fn is_replay(data: &[u8]) -> bool {
    matches!(data,[0,a,b,c,d,..] if (20000000..40000000).contains(&i32::from_le_bytes([*a,*b,*c,*d])))
}
struct Output(Vec<u8>);
impl Write for Output {
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + b.len() > 64 * 1024 * 1024 {
            return Err(std::io::Error::other("Replay too large"));
        }
        self.0.extend_from_slice(b);
        Ok(b.len())
    }
}
pub fn parse(data: &[u8]) -> Result<Replay, String> {
    if !is_replay(data) {
        return Err("not a standard replay".into());
    }
    let mut p = Packet(data);
    let [mode] = p.take()?;
    let version = i32::from_le_bytes(p.take()?);
    let beatmap_md5 = p.text()?;
    let player = p.text()?;
    p.text()?;
    let mut stats = [0; 6];
    for n in &mut stats {
        *n = u16::from_le_bytes(p.take()?)
    }
    let [n300, n100, n50, geki, katu, miss] = stats;
    let score = i32::from_le_bytes(p.take()?);
    let combo = u16::from_le_bytes(p.take()?);
    let perfect = p.take::<1>()?[0] != 0;
    let mods = i32::from_le_bytes(p.take()?);
    p.text()?;
    let when = i64::from_le_bytes(p.take()?) as f64 / 10_000_000. - 62_135_596_800.;
    let size = u32::from_le_bytes(p.take()?) as usize;
    let block = p.0.get(..size).ok_or("missing replay data")?;
    let mut output = Output(Vec::new());
    let limits = lzma_rs::decompress::Options {
        memlimit: Some(67108864),
        ..Default::default()
    };
    lzma_rs::lzma_decompress_with_options(&mut Cursor::new(block), &mut output, &limits)
        .map_err(|e| e.to_string())?;
    let stream = std::str::from_utf8(&output.0).map_err(|e| e.to_string())?;
    let mut events = Vec::new();
    for row in stream.split_terminator(',').filter(|s| !s.is_empty()) {
        let mut parts = row.split('|');
        let dt = parts
            .next()
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or("invalid delta")?;
        if dt == -12345 {
            continue;
        }
        let mut number = || {
            parts
                .next()
                .and_then(|s| s.parse::<f64>().ok())
                .filter(|v| v.is_finite())
                .ok_or("invalid sample")
        };
        if events.len() >= 2000000 {
            return Err("too many samples".into());
        }
        events.push((dt, number()?, number()?, number()? as i32));
    }
    if events.is_empty() {
        return Err("empty replay".into());
    }
    Ok(Replay {
        mode,
        version,
        beatmap_md5,
        player,
        n300,
        n100,
        n50,
        geki,
        katu,
        miss,
        score,
        combo,
        perfect,
        mods,
        when,
        events,
    })
}
/// Keep input order for simultaneous taps. Ignore samples inside rewound clock intervals.
pub fn frames(r: &Replay) -> Vec<Sample> {
    let mut last = i64::MIN;
    let mut clock = 0i64;
    r.events
        .iter()
        .filter_map(|&(dt, x, y, k)| {
            if dt == -12345 {
                return None;
            }
            clock = clock.saturating_add(dt);
            if clock < last {
                return None;
            }
            last = clock;
            Some((clock, x, y, k))
        })
        .collect()
}
