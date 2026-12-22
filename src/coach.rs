//! Log watcher → replay finder → analysis → storage. Read-only towards the game.

use crate::analysis::{self, Play};
use crate::report::{self, Report};
use crate::{beatmap, osr};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn data_dir() -> PathBuf {
    let d = PathBuf::from(std::env::var("APPDATA").unwrap_or_else(|_| ".".into())).join("LiveOsuCoach");
    let _ = fs::create_dir_all(&d);
    d
}

pub fn osu_dir() -> PathBuf { Settings::load().root() }

pub fn detected_dir() -> PathBuf {
    let appdata = PathBuf::from(std::env::var("APPDATA").unwrap_or_default());
    if let Ok(s) = fs::read_to_string(appdata.join("osu").join("storage.ini")) {
        for l in s.lines() {
            if let Some((k, v)) = l.split_once('=') {
                if k.trim().eq_ignore_ascii_case("fullpath") { return PathBuf::from(v.trim()); }
            }
        }
    }
    appdata.join("osu")
}

/// lazer's ScoreDisplayMode from <data>/game.ini ("Classic" or "Standardised")
pub fn score_mode(root: &Path) -> String {
    fs::read_to_string(root.join("game.ini")).ok().and_then(|s| s.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "ScoreDisplayMode").then(|| v.trim().to_string())
    })).unwrap_or_else(|| "Standardised".into())
}

/// fill client-dependent score fields using the player's own display setting
pub fn apply_score_mode(a: &mut Play, root: &Path) {
    if a.client == "lazer" {
        let mode = score_mode(root);
        let judgements = a.n300 + a.n100 + a.n50 + a.miss;
        a.score_display = analysis::display_score(a.score, judgements, &mode, true);
        a.score_mode = if mode.eq_ignore_ascii_case("classic") { "Classic".into() } else { "Standardised".into() };
    }
}

fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }
fn mtime(p: &Path) -> f64 {
    fs::metadata(p).and_then(|m| m.modified()).ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}
fn read_json<T: for<'a> Deserialize<'a>>(p: &Path) -> Option<T> { serde_json::from_slice(&fs::read(p).ok()?).ok() }
fn write_json<T: Serialize>(p: &Path, v: &T) {
    let tmp = p.with_extension("tmp");
    if let Ok(b) = serde_json::to_vec(v) {
        if fs::write(&tmp, b).is_ok() { let _ = fs::rename(&tmp, p); }
    }
}

/// "YYYY-MM-DD HH:MM:SS" (UTC) -> unix seconds
fn parse_ts(s: &str) -> Option<f64> {
    if s.len() < 19 { return None; }
    let n = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d, hh, mm, ss) = (n(0, 4)?, n(5, 7)?, n(8, 10)?, n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some((days * 86400 + hh * 3600 + mm * 60 + ss) as f64)
}

// ------------------------------------------------------------ beatmap index
#[derive(Default, Serialize, Deserialize)]
struct IndexFile { md5: HashMap<String, String>, seen: Vec<String> }

pub struct BeatmapIndex {
    dir: PathBuf,
    md5: HashMap<String, String>,
    seen: HashSet<String>,
    pub building: bool,
    pub progress: String,
}
impl BeatmapIndex {
    pub fn load(dir: PathBuf) -> Self {
        let mut f: IndexFile = read_json(&data_dir().join("beatmap_index.json")).unwrap_or_default();
        if f.md5.values().any(|p| !Path::new(p).starts_with(&dir)) { f = IndexFile::default(); }
        BeatmapIndex { dir, md5: f.md5, seen: f.seen.into_iter().collect(), building: false, progress: String::new() }
    }
    fn save(&self) {
        let mut seen: Vec<&String> = self.seen.iter().collect();
        seen.sort();
        write_json(&data_dir().join("beatmap_index.json"), &json!({"md5": self.md5, "seen": seen}));
    }
    pub fn len(&self) -> usize { self.md5.len() }
    pub fn paths(&self) -> Vec<String> { self.md5.values().cloned().collect() }
    pub fn get(&self, md5: &str) -> Option<PathBuf> {
        self.md5.get(md5).map(PathBuf::from).filter(|p| p.exists())
    }
}

/// Scan files never seen before. Locks the index only briefly per batch.
pub fn scan_index(idx: &Arc<Mutex<BeatmapIndex>>) {
    let dir = {
        let mut i = idx.lock().unwrap();
        i.building = true;
        i.dir.clone()
    };
    let mut stack = vec![dir];
    let mut found: Vec<(String, String)> = vec![];
    let mut new_seen: Vec<String> = vec![];
    let mut n = 0usize;
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { stack.push(p); continue; }
            n += 1;
            let ps = p.to_string_lossy().to_string();
            if idx.lock().unwrap().seen.contains(&ps) { continue; }
            new_seen.push(ps.clone());
            let mut head = [0u8; 24];
            let is_osu = fs::File::open(&p).ok().and_then(|mut fh| {
                use std::io::Read;
                let n = fh.read(&mut head).ok()?;
                let h = &head[..n];
                let h = if h.starts_with(&[0xef, 0xbb, 0xbf]) { &h[3..] } else { h };
                Some(h.starts_with(b"osu file format"))
            }).unwrap_or(false);
            if is_osu {
                if let Ok(b) = fs::read(&p) { found.push((Md5::digest(&b).iter().map(|x| format!("{x:02x}")).collect::<String>(), ps)); }
            }
            if new_seen.len() % 2000 == 0 {
                idx.lock().unwrap().progress = format!("أفهرس الـbeatmaps... {n} ملف");
            }
        }
    }
    let mut i = idx.lock().unwrap();
    for (m, p) in found { i.md5.insert(m, p); }
    for s in new_seen { i.seen.insert(s); }
    i.save();
    i.building = false;
    i.progress = format!("{} beatmap مفهرسة", i.md5.len());
}

/// Replay files written after `since`: only level-2 dirs whose mtime changed are listed.
pub fn newest_replays(files: &Path, since: f64) -> Vec<PathBuf> {
    let mut out: Vec<(f64, PathBuf)> = vec![];
    let Ok(a) = fs::read_dir(files) else { return vec![] };
    for a in a.flatten() {
        let Ok(b) = fs::read_dir(a.path()) else { continue };
        for b in b.flatten() {
            let bp = b.path();
            if !bp.is_dir() || mtime(&bp) < since { continue; }
            let Ok(c) = fs::read_dir(&bp) else { continue };
            for f in c.flatten() {
                let fp = f.path();
                let mt = mtime(&fp);
                if mt < since { continue; }
                let Ok(md) = f.metadata() else { continue };
                if md.len() < 500 { continue; }
                let mut head = [0u8; 5];
                if let Ok(mut fh) = fs::File::open(&fp) {
                    use std::io::Read;
                    if fh.read_exact(&mut head).is_ok() && osr::is_replay(&head) { out.push((mt, fp)); }
                }
            }
        }
    }
    out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    out.into_iter().map(|x| x.1).collect()
}

// ------------------------------------------------------------ coach
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub overlay: bool, pub lang: String, pub device: String, pub goal: String,
    pub folder: String, pub configured: bool, pub auto_start: bool, pub updates: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { overlay:true, lang:"ar".into(), device:"mouse".into(), goal:"accuracy".into(),
               folder:String::new(), configured:false, auto_start:false, updates:false }
    }
}
impl Settings {
    pub fn load() -> Self { read_json(&data_dir().join("settings.json")).unwrap_or_default() }
    pub fn root(&self) -> PathBuf {
        if self.folder.is_empty() { detected_dir() } else { PathBuf::from(&self.folder) }
    }
    pub fn valid(&self) -> bool {
        matches!(self.lang.as_str(),"ar"|"en") && matches!(self.device.as_str(),"mouse"|"tablet")
            && matches!(self.goal.as_str(),"accuracy"|"pp"|"fc")
            && (self.folder.is_empty() || valid_root(Path::new(&self.folder)))
    }
}
pub fn valid_root(root: &Path) -> bool {
    root.is_absolute() && !root.to_string_lossy().starts_with(r"\")
        && root.join("files").is_dir() && root.join("logs").is_dir()
}

pub enum UiEvent { Result(Play), Report(Report), Hide }

pub struct Coach {
    pub root: PathBuf,
    pub plays: Vec<Play>,
    pub best: HashMap<String, Value>,
    pub reports: Vec<Report>,
    pub settings: Settings,
    pub status: String,
    pub map: Option<String>,
    pub busy: bool,
    attempts: HashMap<String, u32>,
    claimed: HashSet<String>,
    done: HashSet<String>,
    started: f64,
    active_result: Option<String>,
    cur_map: Option<String>,
    /// A map is being played right now (from the runtime log).
    pub playing: bool,
}

pub type Shared = Arc<Mutex<Coach>>;

impl Coach {
    pub fn new() -> Self {
        let d = data_dir();
        let plays: Vec<Play> = read_json(&d.join("plays.json")).unwrap_or_default();
        let claimed = plays.iter().rev().take(50).map(|p| p.replay.clone()).collect();
        Coach {
            root: osu_dir(), plays,
            best: read_json(&d.join("best.json")).unwrap_or_default(),
            reports: read_json(&d.join("reports.json")).unwrap_or_default(),
            settings: read_json(&d.join("settings.json")).unwrap_or_default(),
            status: "بدء التشغيل...".into(), map: None, busy: false,
            attempts: HashMap::new(), claimed, done: HashSet::new(), started: now(), active_result: None, cur_map: None, playing: false,
        }
    }
    fn save(&self) {
        let d = data_dir();
        let start = self.plays.len().saturating_sub(1000);
        write_json(&d.join("plays.json"), &self.plays[start..].to_vec());
        write_json(&d.join("best.json"), &self.best);
        write_json(&d.join("reports.json"), &self.reports);
    }
    /// every EVERY plays, rebuild the trend report from all stored plays
    pub fn maybe_report(&mut self, force: bool) -> Option<Report> {
        let n = self.plays.len();
        if n < report::EVERY { return None; }
        if !force && n % report::EVERY != 0 { return None; }
        if self.reports.last().is_some_and(|r| r.plays == n) { return None; }
        let r = report::build(&self.plays);
        self.reports.push(r.clone());
        Some(r)
    }
    pub fn save_settings(&self) { write_json(&data_dir().join("settings.json"), &self.settings); }

    pub fn api_state(&self, idx: &BeatmapIndex) -> Value {
        let hist: Vec<Value> = self.plays.iter().rev().take(200).map(|p| json!({
            "id": p.id, "title": p.title, "artist": p.artist, "song": p.song, "diff": p.diff, "set_id": p.set_id, "mapper": p.mapper, "grade": p.grade, "client": p.client, "score_display": p.score_display, "score_mode": p.score_mode, "acc": p.acc, "ur": p.ur, "mean": p.mean, "miss": p.miss,
            "combo": p.combo, "mods": p.mods, "when": p.when, "improved": p.improved})).collect();
        let mut best: Vec<Value> = self.best.values().map(|b| json!({
            "bmd5": b["bmd5"], "title": b["title"], "artist": b["artist"], "song": b["song"], "diff": b["diff"], "set_id": b["set_id"], "mapper": b["mapper"], "grade": b["grade"], "client": b["client"], "score_display": b["score_display"], "score_mode": b["score_mode"], "acc": b["acc"], "score": b["score"], "ur": b["ur"],
            "miss": b["miss"], "combo": b["combo"], "mods": b["mods"], "when": b["when"],
            "prev_best": b.get("prev_best").cloned().unwrap_or(Value::Null), "plays": b.get("plays").cloned().unwrap_or(json!(1))})).collect();
        best.sort_by(|a, b| b["when"].as_f64().unwrap_or(0.0).partial_cmp(&a["when"].as_f64().unwrap_or(0.0)).unwrap());
        json!({
            "state": {"status": self.status, "map": self.map, "index": idx.progress, "indexing": idx.building},
            "last": self.plays.last(), "settings": self.settings, "history": hist, "best": best,
            "report": self.reports.last(), "reports": self.reports.len(),
            "next_report_in": report::EVERY - self.plays.len() % report::EVERY, "plays": self.plays.len(),
        })
    }
    pub fn api_play(&self, id: &str) -> Option<&Play> { self.plays.iter().find(|p| p.id == id) }
}

pub fn osu_running() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE { return false; }
        let mut e: PROCESSENTRY32W = std::mem::zeroed();
        e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        if Process32FirstW(snap, &mut e) != 0 {
            loop {
                let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                let name = String::from_utf16_lossy(&e.szExeFile[..len]);
                if name.eq_ignore_ascii_case("osu!.exe") { found = true; break; }
                if Process32NextW(snap, &mut e) == 0 { break; }
            }
        }
        CloseHandle(snap);
        found
    }
}

pub const ENGINE: &str = "lazer-model-8";

/// Re-analyze plays stored by an older engine so history/best use the current hit model.
fn migrate(coach: &Shared, idx: &Arc<Mutex<BeatmapIndex>>) {
    let todo: Vec<(usize, String)> = {
        let c = coach.lock().unwrap();
        c.plays.iter().enumerate().filter(|(_, p)| p.engine != ENGINE).map(|(i, p)| (i, p.replay.clone())).collect()
    };
    if todo.is_empty() { return; }
    for (i, path) in todo {
        let Ok(b) = fs::read(&path) else { continue };
        let Ok(rep) = osr::parse(&b) else { continue };
        let Some(osu) = idx.lock().unwrap().get(&rep.beatmap_md5) else { continue };
        let Ok(text) = fs::read(&osu) else { continue };
        let Ok(bm) = beatmap::parse(&String::from_utf8_lossy(&text)) else { continue };
        let Some(mut a) = analysis::analyze(&rep, &bm) else { continue };
        let mut c = coach.lock().unwrap();
        let old = c.plays[i].clone();
        a.id = old.id.clone(); a.replay = old.replay.clone(); a.log_map = old.log_map.clone();
        a.first = old.first; a.improved = old.improved;
        a.tips = analysis::tips(&a, None, 0);
        let root = c.root.clone();
        apply_score_mode(&mut a, &root);
        if let Some(v) = c.best.get_mut(&a.bmd5) {
            if v.get("id").and_then(|x| x.as_str()) == Some(a.id.as_str()) {
                let keep = (v.get("prev_best").cloned(), v.get("plays").cloned());
                let mut nv = serde_json::to_value(&a).unwrap();
                nv["series"] = json!([]);
                nv["prev_best"] = keep.0.unwrap_or(Value::Null);
                nv["plays"] = keep.1.unwrap_or(json!(1));
                *v = nv;
            }
        }
        c.plays[i] = a;
    }
    coach.lock().unwrap().save();
}

pub fn run(coach: Shared, idx: Arc<Mutex<BeatmapIndex>>, ui: Sender<UiEvent>) {
    migrate(&coach, &idx);
    {
        let mut c = coach.lock().unwrap();
        if c.reports.is_empty() && c.maybe_report(true).is_some() { c.save(); }
    }
    {
        let i2 = idx.clone();
        let c2 = coach.clone();
        std::thread::spawn(move || {
            if i2.lock().unwrap().len() == 0 { c2.lock().unwrap().status = "أول تشغيل: أفهرس الـbeatmaps (مرة وحدة)".into(); }
            scan_index(&i2);
        });
    }
    let logs = coach.lock().unwrap().root.join("logs");
    let mut logf: Option<PathBuf> = None;
    let mut pos: u64 = 0;
    loop {
        if let Ok(rd) = fs::read_dir(&logs) {
            let newest = rd.flatten().map(|e| e.path())
                .filter(|p| p.to_string_lossy().ends_with(".runtime.log"))
                .max_by(|a, b| mtime(a).partial_cmp(&mtime(b)).unwrap());
            if newest != logf { logf = newest; pos = 0; }
        }
        if let Some(lf) = &logf {
            if let Ok(b) = fs::read(lf) {
                if (b.len() as u64) < pos { pos = 0; }
                let chunk = &b[pos as usize..];
                // only consume complete lines
                if let Some(last_nl) = chunk.iter().rposition(|&c| c == b'\n') {
                    let text = String::from_utf8_lossy(&chunk[..=last_nl]).to_string();
                    pos += last_nl as u64 + 1;
                    let name = lf.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    for line in text.lines() { on_line(&coach, &idx, &ui, line, &name); }
                }
            }
        }
        let running = osu_running();
        {
            let mut c = coach.lock().unwrap();
            if !running { c.status = "بانتظار osu!lazer".into(); c.playing = false; }
            else if !c.busy { c.status = "يتابع لعبك".into(); }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn on_line(coach: &Shared, idx: &Arc<Mutex<BeatmapIndex>>, ui: &Sender<UiEvent>, line: &str, logname: &str) {
    let Some(ts) = parse_ts(line) else { return };
    let mut c = coach.lock().unwrap();
    let fresh = ts >= c.started - 5.0; // never act on events from before the app started
    if let Some(i) = line.find("Game-wide working beatmap updated to ") {
        let m = line[i + 37..].trim().to_string();
        c.cur_map = Some(m.clone());
        c.map = Some(m);
        return;
    }
    if line.contains("entered SoloPlayer#") || line.contains("exit from SoloResultsScreen#") || line.contains("suspended SoloResultsScreen#") {
        c.active_result = None;
        let _ = ui.send(UiEvent::Hide);
    }
    if line.contains("entered SoloPlayer#") { c.playing = true; }
    else if line.contains("exit from SoloPlayer#") || line.contains("suspended SoloPlayer#") { c.playing = false; }
    if line.contains("entered SoloPlayer#") {
        if fresh {
            let k = c.cur_map.clone().unwrap_or_default();
            *c.attempts.entry(k).or_default() += 1;
        }
        return;
    }

    if let (Some(_), Some(j)) = (line.find("suspended SoloPlayer#"), line.find("(waiting on SoloResultsScreen#")) {
        let id: String = line[j + 30..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let pid = format!("{logname}#{id}");
        if fresh && c.done.insert(pid.clone()) {
            c.active_result = Some(pid.clone());
            let (coach, idx, ui) = (coach.clone(), idx.clone(), ui.clone());
            let map = c.cur_map.clone();
            std::thread::spawn(move || process(coach, idx, ui, ts, map, pid));
        }
    }
}

fn process(coach: Shared, idx: Arc<Mutex<BeatmapIndex>>, ui: Sender<UiEvent>, ts: f64, map: Option<String>, pid: String) {
    let files = { let mut c = coach.lock().unwrap(); c.busy = true; c.status = "أحلل اللعبة...".into(); c.root.join("files") };
    let fail = |msg: &str| { let mut c = coach.lock().unwrap(); c.status = msg.into(); c.busy = false; };
    let mut path = None;
    for _ in 0..20 {
        let cands = newest_replays(&files, ts - 10.0);
        {
            let mut c = coach.lock().unwrap();
            if let Some(p) = cands.into_iter().rev().find(|p| !c.claimed.contains(&p.to_string_lossy().to_string())) {
                c.claimed.insert(p.to_string_lossy().to_string());
                path = Some(p);
            }
        }
        if path.is_some() { break; }
        std::thread::sleep(Duration::from_secs(1));
    }
    let Some(path) = path else { return fail("ما لقيت ريبلاي لهاللعبة") };
    let Ok(bytes) = fs::read(&path) else { return fail("ما قدرت أقرا الريبلاي") };
    let Ok(rep) = osr::parse(&bytes) else { return fail("الريبلاي تالف") };
    if rep.mode != 0 { return fail("اللعبة مو standard"); }
    let mut osu = idx.lock().unwrap().get(&rep.beatmap_md5);
    if osu.is_none() {
        scan_index(&idx);
        osu = idx.lock().unwrap().get(&rep.beatmap_md5);
    }
    let Some(osu) = osu else { return fail("ما لقيت ملف الماب") };
    let Ok(text) = fs::read(&osu) else { return fail("ما قدرت أقرا الماب") };
    let Ok(bm) = beatmap::parse(&String::from_utf8_lossy(&text)) else { return fail("ملف الماب تالف") };
    let Some(mut a) = analysis::analyze(&rep, &bm) else { return fail("الريبلاي قصير جداً") };
    a.replay = path.to_string_lossy().to_string();
    a.log_map = map.clone().unwrap_or_default();
    a.id = format!("{}-{}", a.when as i64, &a.bmd5[..8.min(a.bmd5.len())]);
    let mut c = coach.lock().unwrap();
    let root = c.root.clone();
    apply_score_mode(&mut a, &root);
    let prev: Option<Play> = c.best.get(&a.bmd5).and_then(|v| serde_json::from_value(v.clone()).ok());
    let attempts = c.attempts.get(&a.log_map).copied().unwrap_or(0);
    a.tips = analysis::tips(&a, prev.as_ref(), attempts);
    a.first = prev.is_none();
    a.improved = prev.as_ref().map(|p| a.score > p.score).unwrap_or(false);
    let plays_n = c.best.get(&a.bmd5).and_then(|v| v.get("plays")).and_then(|v| v.as_u64()).unwrap_or(1);
    if prev.is_none() || a.improved {
        let mut v = serde_json::to_value(&a).unwrap();
        v["series"] = json!([]); // keep best.json small
        v["prev_best"] = prev.as_ref().map(|p| json!({"acc": p.acc, "score": p.score, "ur": p.ur, "miss": p.miss})).unwrap_or(Value::Null);
        v["plays"] = json!(if prev.is_some() { plays_n + 1 } else { 1 });
        c.best.insert(a.bmd5.clone(), v);
    } else if let Some(v) = c.best.get_mut(&a.bmd5) {
        v["plays"] = json!(plays_n + 1);
    }
    c.plays.push(a.clone());
    let rep = c.maybe_report(false);
    c.save();
    c.busy = false;
    // Serialize display with Hide under the same lock, even when analysis finishes late.
    if c.settings.overlay && c.active_result.as_ref() == Some(&pid) {
        let _ = ui.send(UiEvent::Result(a));
        if let Some(r) = rep { let _ = ui.send(UiEvent::Report(r)); }
    }
}
