//! Online practice maps: search a public beatmap mirror and download sets on request.
//! Only a star range is sent to the mirror. Downloads are imported after gameplay ends.

use crate::analysis::Play;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

const UA: &str = concat!("Synora/", env!("CARGO_PKG_VERSION"), " (+https://github.com/iNearo/Synora-Desktop)");
const SEARCH: &str = "https://catboy.best/api/v2/search";
const MD5: &str = "https://catboy.best/api/v2/md5/";
const MIRRORS: [&str; 2] = ["https://catboy.best/d/", "https://osu.direct/api/d/"];
const MAX_SET: u64 = 200 * 1024 * 1024;

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(UA)
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .timeout_global(Some(Duration::from_secs(120)))
        .timeout_connect(Some(Duration::from_secs(10)))
        .build()
        .into()
}

/// Lazer-equivalent star rating of the play, with rate and difficulty mods.
pub fn stars(p: &Play, osu: &Path) -> Option<f64> {
    let map = rosu_pp::Beatmap::from_path(osu).ok()?;
    let bits = p.mods.iter().fold(0u32, |b, m| b | match m.as_str() {
        "EZ" => 2, "HD" => 8, "HR" => 16, "DT" => 64, "HT" => 256, "NC" => 576, "FL" => 1024, _ => 0 });
    let s = rosu_pp::Difficulty::new().mods(bits).calculate(&map).stars();
    (s.is_finite() && s > 0.0).then_some(s)
}

/// Star window relative to the play, shaped by goal and how the play went.
pub fn window(stars: f64, p: &Play, goal: &str) -> (f64, f64) {
    let (lo, hi) = match goal {
        "fc" => (-0.9, -0.4),
        "accuracy" => (-0.6, -0.15),
        _ => (0.05, 0.4),
    };
    let shift = if p.acc > 0.0 && p.acc < 93.0 { -0.3 } else { 0.0 };
    let r = |v: f64| ((v * 100.0).round() / 100.0).max(0.5);
    (r(stars + lo + shift), r(stars + hi + shift))
}

#[derive(Clone)]
struct Pick { set: i64, id: i64, title: String, artist: String, diff: String, mapper: String,
    stars: f64, od: f64, ar: f64, bpm: f64, length: f64, circles: f64, cost: f64 }

/// Pick difficulties from search results. `skip` holds set ids the player already has or played.
fn choose(sets: &Value, lo: f64, hi: f64, p: &Play, goal: &str, skip: &HashSet<i64>) -> Vec<Pick> {
    let aim = p.miss > 0 && p.miss_aim * 2 > p.miss;
    let mut picks: Vec<Pick> = Vec::new();
    for s in sets.as_array().into_iter().flatten() {
        let set = s["id"].as_i64().unwrap_or(0);
        if set <= 0 || skip.contains(&set) || s["nsfw"].as_bool() == Some(true) || s["status"].as_str() != Some("ranked") { continue; }
        let best = s["beatmaps"].as_array().into_iter().flatten().filter_map(|b| {
            let stars = b["difficulty_rating"].as_f64()?;
            let objects = b["count_circles"].as_f64()? + b["count_sliders"].as_f64()?;
            if b["mode_int"].as_i64() != Some(0) || !(lo..=hi).contains(&stars) || objects < 50.0 { return None; }
            let length = b["total_length"].as_f64()?;
            let circles = b["count_circles"].as_f64()? / objects;
            let od = b["accuracy"].as_f64()?;
            let fit = ((lo + hi) / 2.0 - stars).abs();
            let shape = match goal {
                "fc" => (length - 150.0).max(0.0) / 120.0,
                "accuracy" => (od - p.od - 0.5).abs() * 0.3,
                _ => (length - 240.0).max(0.0) / 240.0,
            } + if aim { (0.6 - circles).max(0.0) } else { 0.0 } + if length < 45.0 { 1.0 } else { 0.0 };
            Some(Pick { set, id: b["id"].as_i64()?, title: s["title"].as_str()?.into(), artist: s["artist"].as_str()?.into(),
                diff: b["version"].as_str()?.into(), mapper: s["creator"].as_str().unwrap_or("").into(), stars, od,
                ar: b["ar"].as_f64()?, bpm: b["bpm"].as_f64().unwrap_or(0.0), length, circles, cost: 3.0 * fit + shape })
        }).min_by(|a, b| a.cost.total_cmp(&b.cost));
        if let Some(b) = best {
            if !picks.iter().any(|x| x.title.eq_ignore_ascii_case(&b.title) && x.artist.eq_ignore_ascii_case(&b.artist)) { picks.push(b); }
        }
    }
    picks.sort_by(|a, b| a.cost.total_cmp(&b.cost));
    picks.truncate(6);
    picks
}

fn reason(m: &Pick, goal: &str, aim: bool) -> (String, String) {
    let mins = format!("{}:{:02}", m.length as u32 / 60, m.length as u32 % 60);
    match goal {
        "fc" => (format!("أسهل بشوي من لعبتك وطولها {mins}، مناسبة تتمرن فيها على إنهاء الماب بدون ميس."),
                 format!("A little easier than your play and {mins} long, good for full-combo practice.")),
        "accuracy" => (format!("أسهل بشوي عشان تركّز على التوقيت، وفيها OD {:.1} قريب من مستواك.", m.od),
                       format!("Slightly easier so you can focus on timing at OD {:.1}.", m.od)),
        _ if aim && m.circles >= 0.6 => (format!("أصعب بشوي، وأغلبها دوائر ({:.0}%) تفيد التصويب والجمبات.", m.circles * 100.0),
                                         format!("A step harder with mostly circles ({:.0}%) for aim and jump practice.", m.circles * 100.0)),
        _ => (format!("أصعب بشوي من مستواك الحالي ({:.2}★) عشان ترفع الـPP تدريجيًا.", m.stars),
              format!("A small step up ({:.2}★) to push your performance gradually.", m.stars)),
    }
}

static CACHE: LazyLock<Mutex<HashMap<String, Value>>> = LazyLock::new(Default::default);

/// Online suggestions for one play. Cached per play and goal for this session.
pub fn suggest(p: &Play, osu: Option<&Path>, goal: &str, skip: HashSet<i64>) -> Value {
    let key = format!("{}|{goal}", p.id);
    if let Some(v) = CACHE.lock().unwrap().get(&key) { return v.clone(); }
    // The mirror filters on osu-web ratings, so anchor on the official rating of the played map
    // and use the local calculator only for the mod multiplier (or when the map is unknown online).
    let local = osu.and_then(|o| stars(p, o));
    let plain = osu.and_then(|o| stars(&Play { mods: Vec::new(), ..p.clone() }, o));
    let official = agent().get(&format!("{MD5}{}", p.bmd5)).call().ok()
        .and_then(|mut r| r.body_mut().read_to_vec().ok())
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|v| v["difficulty_rating"].as_f64()).filter(|s| s.is_finite() && *s > 0.0);
    let s = match (official, local, plain) {
        (Some(o), Some(l), Some(n)) if n > 0.0 => o * l / n,
        (Some(o), _, _) if p.mods.iter().all(|m| !matches!(m.as_str(), "EZ"|"HR"|"DT"|"NC"|"HT"|"FL")) => o,
        (_, Some(l), _) => l,
        _ => return json!({"error":"map"}),
    };
    let (lo, hi) = window(s, p, goal);
    let query = format!("stars>{lo} stars<{hi}");
    let mut sets = Vec::new();
    for offset in [0, 50] {
        let fetch = || agent().get(SEARCH).query("q", &query).query("m", "0").query("status", "1")
            .query("limit", "50").query("offset", offset.to_string()).call()
            .ok().and_then(|mut r| r.body_mut().with_config().limit(8 * 1024 * 1024).read_to_vec().ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        let page = fetch().or_else(|| { std::thread::sleep(Duration::from_millis(1500)); fetch() });
        match page { Some(Value::Array(v)) => sets.extend(v), _ if sets.is_empty() => return json!({"error":"offline"}), _ => break }
    }
    let aim = p.miss > 0 && p.miss_aim * 2 > p.miss;
    let mut skip = skip;
    skip.insert(p.set_id);
    let maps: Vec<Value> = choose(&Value::Array(sets), lo, hi, p, goal, &skip).into_iter().map(|m| {
        let (ar, en) = reason(&m, goal, aim);
        json!({"set_id":m.set,"id":m.id,"song":m.title,"artist":m.artist,"diff":m.diff,"mapper":m.mapper,
            "stars":(m.stars*100.0).round()/100.0,"od":m.od,"ar":m.ar,"bpm":m.bpm,"length":m.length,"reason_ar":ar,"reason_en":en})
    }).collect();
    let v = json!({"stars":(s*100.0).round()/100.0,"range":[lo,hi],"maps":maps});
    CACHE.lock().unwrap().insert(key, v.clone());
    v
}

// ---- downloads ----

#[derive(Clone, PartialEq, Debug)]
pub enum State { Downloading(u8), Waiting, Imported, Failed }

static JOBS: LazyLock<Mutex<HashMap<i64, State>>> = LazyLock::new(Default::default);

pub fn jobs() -> Value {
    let j = JOBS.lock().unwrap();
    Value::Object(j.iter().map(|(k, v)| (k.to_string(), match v {
        State::Downloading(p) => json!({"state":"downloading","progress":p}),
        State::Waiting => json!({"state":"waiting"}),
        State::Imported => json!({"state":"imported"}),
        State::Failed => json!({"state":"failed"}),
    })).collect())
}

fn set(id: i64, s: State) { JOBS.lock().unwrap().insert(id, s); }

/// Accept only real .osz archives from the mirror, within a size limit.
fn fetch(id: i64, dest: &Path) -> bool {
    for base in MIRRORS {
        let Ok(mut r) = agent().get(&format!("{base}{id}")).call() else { continue };
        let total = r.body().content_length().unwrap_or(0);
        if total > MAX_SET { continue; }
        let tmp = dest.with_extension("part");
        let Ok(mut out) = std::fs::File::create(&tmp) else { return false };
        let mut reader = r.body_mut().with_config().limit(MAX_SET).reader();
        let (mut done, mut buf, mut head) = (0u64, vec![0u8; 64 * 1024], Vec::new());
        let ok = loop {
            match reader.read(&mut buf) {
                Ok(0) => break true,
                Ok(n) => {
                    if head.len() < 4 { head.extend_from_slice(&buf[..n.min(4)]); }
                    if std::io::Write::write_all(&mut out, &buf[..n]).is_err() { break false; }
                    done += n as u64;
                    if total > 0 { set(id, State::Downloading((done * 100 / total).min(99) as u8)); }
                }
                Err(_) => break false,
            }
        };
        drop(out);
        if ok && head.starts_with(b"PK\x03\x04") && done > 1024 && std::fs::rename(&tmp, dest).is_ok() { return true; }
        let _ = std::fs::remove_file(&tmp);
    }
    false
}

/// Hand the archive to osu!lazer. Launch lazer itself: `.osz` is often shared with osu!stable,
/// so the shell association alone may pick the wrong client or prompt. A running lazer
/// receives the path over its single-instance IPC and imports it.
fn import(file: &Path) -> bool {
    if std::env::var_os("SYNORA_NO_IMPORT").is_some() { return file.exists(); }
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
    let verb = wide("open".as_ref());
    let lazer = std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("osulazer").join("current").join("osu!.exe")).filter(|e| e.exists());
    unsafe {
        if let Some(exe) = lazer {
            let (exe, arg) = (wide(exe.as_os_str()), wide(format!("\"{}\"", file.display()).as_ref()));
            return ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), exe.as_ptr(), arg.as_ptr(), std::ptr::null(), SW_SHOWNORMAL) as isize > 32;
        }
        let path = wide(file.as_os_str());
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), path.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) as isize > 32
    }
}

/// Start a download. `playing` reports whether a map is in progress; import waits for it.
pub fn download(id: i64, dir: PathBuf, playing: impl Fn() -> bool + Send + 'static) -> bool {
    if id <= 0 || id > 100_000_000 { return false; }
    {
        let mut j = JOBS.lock().unwrap();
        if matches!(j.get(&id), Some(State::Downloading(_) | State::Waiting | State::Imported)) { return true; }
        j.insert(id, State::Downloading(0));
    }
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join(format!("{id}.osz"));
        if !file.exists() && !fetch(id, &file) { return set(id, State::Failed); }
        set(id, State::Waiting);
        // Never pull focus during gameplay; lazer minimises on focus loss.
        let mut quiet = 0;
        while quiet < 3 { quiet = if playing() { 0 } else { quiet + 1 }; std::thread::sleep(Duration::from_secs(1)); }
        set(id, if import(&file) { State::Imported } else { State::Failed });
    });
    true
}

/// Open the official beatmap page in the default browser.
pub fn open_page(id: i64) -> bool {
    if id <= 0 { return false; }
    use std::os::windows::ffi::OsStrExt;
    let w = |s: &str| std::ffi::OsStr::new(s).encode_wide().chain([0]).collect::<Vec<u16>>();
    let (verb, url) = (w("open"), w(&format!("https://osu.ppy.sh/beatmapsets/{id}")));
    unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), url.as_ptr(), std::ptr::null(), std::ptr::null(),
            windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL) as isize > 32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(id: i64, title: &str, diffs: &[(f64, i64, f64, f64)]) -> Value {
        json!({"id":id,"title":title,"artist":"A","creator":"M","status":"ranked","nsfw":false,
            "beatmaps":diffs.iter().enumerate().map(|(i,&(st,mode,len,circ))| json!({"id":id*10+i as i64,"version":format!("D{i}"),
                "difficulty_rating":st,"mode_int":mode,"total_length":len,"count_circles":circ,"count_sliders":100.0-circ,
                "accuracy":8.0,"ar":9.0,"bpm":180.0})).collect::<Vec<_>>()})
    }

    #[test]
    fn window_follows_goal_and_struggle() {
        let p = Play { acc: 97.0, ..Play::default() };
        assert_eq!(window(5.0, &p, "pp"), (5.05, 5.4));
        assert_eq!(window(5.0, &p, "fc"), (4.1, 4.6));
        let bad = Play { acc: 90.0, ..Play::default() };
        assert_eq!(window(5.0, &bad, "pp"), (4.75, 5.1));
    }

    #[test]
    fn picks_in_range_standard_ranked_and_skips_known_sets() {
        let p = Play { od: 8.0, miss: 10, miss_aim: 8, ..Play::default() };
        let sets = json!([
            set(1, "Inside", &[(5.2, 0, 120.0, 80.0), (6.5, 0, 120.0, 80.0)]),
            set(2, "Taiko", &[(5.2, 1, 120.0, 80.0)]),
            set(3, "Owned", &[(5.2, 0, 120.0, 80.0)]),
            set(4, "Short", &[(5.2, 0, 30.0, 80.0)]),
            set(5, "Sliders", &[(5.2, 0, 120.0, 20.0)]),
        ]);
        let mut unranked = set(6, "Loved", &[(5.2, 0, 120.0, 80.0)]);
        unranked["status"] = json!("loved");
        let mut all = sets.as_array().unwrap().clone();
        all.push(unranked);
        let picks = choose(&Value::Array(all), 5.0, 5.4, &p, "pp", &HashSet::from([3]));
        let names: Vec<_> = picks.iter().map(|m| m.title.as_str()).collect();
        assert_eq!(names, ["Inside", "Sliders", "Short"]);
        assert_eq!(picks[0].stars, 5.2);
        assert!(reason(&picks[0], "pp", true).0.contains("دوائر"));
    }

    #[test]
    fn import_waits_until_gameplay_ends() {
        use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
        unsafe { std::env::set_var("SYNORA_NO_IMPORT", "1") };
        let dir = std::env::temp_dir().join("synora-online-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("4242.osz"), b"PK\x03\x04test").unwrap();
        let playing = Arc::new(AtomicBool::new(true));
        let flag = playing.clone();
        assert!(download(4242, dir.clone(), move || flag.load(Ordering::SeqCst)));
        std::thread::sleep(Duration::from_millis(4500));
        assert_eq!(JOBS.lock().unwrap().get(&4242), Some(&State::Waiting));
        playing.store(false, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(4500));
        assert_eq!(JOBS.lock().unwrap().get(&4242), Some(&State::Imported));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn rejects_bad_download_ids() {
        assert!(!download(0, std::env::temp_dir(), || false));
        assert!(!download(-5, std::env::temp_dir(), || false));
        assert!(!open_page(0));
    }
}