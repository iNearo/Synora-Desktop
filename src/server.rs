//! Local HTTP server for the UI (127.0.0.1 only). Static files are embedded in the exe.

use crate::coach::{BeatmapIndex, Shared};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Response, Server};

const INDEX: &str = include_str!("../ui/index.html");
const LOGO: &str = include_str!("../ui/logo.svg");
const OVERLAY: &str = include_str!("../ui/overlay.html");
const FONTS_CSS: &str = include_str!("../ui/fonts/fonts.css");
const FONTS: &[(&str, &[u8])] = &[
    ("IBMPlexSansArabic-arabic-400.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-arabic-400.woff2")),
    ("IBMPlexSansArabic-arabic-500.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-arabic-500.woff2")),
    ("IBMPlexSansArabic-arabic-600.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-arabic-600.woff2")),
    ("IBMPlexSansArabic-latin-400.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-latin-400.woff2")),
    ("IBMPlexSansArabic-latin-500.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-latin-500.woff2")),
    ("IBMPlexSansArabic-latin-600.woff2", include_bytes!("../ui/fonts/IBMPlexSansArabic-latin-600.woff2")),
    ("Rubik-arabic-400.woff2", include_bytes!("../ui/fonts/Rubik-arabic-400.woff2")),
    ("Rubik-latin-400.woff2", include_bytes!("../ui/fonts/Rubik-latin-400.woff2")),
];

const LEGAL: &[(&str, &str)] = &[
    ("license", include_str!("../LICENSE")),
    ("credits", include_str!("../CREDITS.md")),
    ("notices", include_str!("../THIRD-PARTY-NOTICES.txt")),
    ("plex", include_str!("../ui/fonts/ibmplexsansarabic-OFL.txt")),
    ("rubik", include_str!("../ui/fonts/rubik-OFL.txt")),
];

fn hdr(k: &str, v: &str) -> Header { Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap() }

pub fn start(coach: Shared, idx: Arc<Mutex<BeatmapIndex>>) -> u16 {
    let server = Server::http("127.0.0.1:0").expect("http server");
    let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(0);
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let local=format!("127.0.0.1:{port}");
            let header = |name: &'static str| req.headers().iter().find(|h|h.field.equiv(name)).map(|h|h.value.as_str());
            if header("Host")!=Some(local.as_str()) || (req.method()==&Method::Post &&
               (header("Origin")!=Some(format!("http://{local}").as_str()) || header("X-Synora")!=Some("1") || req.body_length().unwrap_or(8193)>8192)) {
                let _=req.respond(Response::empty(403)); continue;
            }
            let url = req.url().to_string();
            let (path, query) = url.split_once('?').unwrap_or((&url, ""));
            let json = |s: String| Response::from_data(s.into_bytes()).with_header(hdr("Content-Type", "application/json; charset=utf-8"));
            if req.method()==&Method::Get && matches!(path,"/api/review"|"/api/progress"|"/api/training"|"/api/online") {
                static BUSY:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
                use std::sync::atomic::Ordering::Relaxed;
                if BUSY.fetch_add(1,Relaxed)>=3 {BUSY.fetch_sub(1,Relaxed);let _=req.respond(Response::empty(429));continue;}
                let id=query.strip_prefix("id=").unwrap_or("").to_owned();
                let (route,c,index)=(path.to_owned(),coach.clone(),idx.clone());
                std::thread::spawn(move||{
                    let data=std::panic::catch_unwind(||crate::lab::query(&route,&id,c,index)).unwrap_or(serde_json::Value::Null);
                    BUSY.fetch_sub(1,Relaxed);
                    let _=req.respond(json(data.to_string()).with_header(hdr("Cache-Control","no-store")).with_header(hdr("Cross-Origin-Resource-Policy","same-origin")));
                });continue;
            }
            let js=|s:&str|Response::from_data(s.as_bytes().to_vec()).with_header(hdr("Content-Type","text/javascript; charset=utf-8"));
            let resp = match (req.method(), path) {
                (Method::Get,"/lab.js")=>js(include_str!("../ui/lab.js")),
                (Method::Get,"/progress.js")=>js(include_str!("../ui/progress.js")),
                (Method::Get,"/review.js")=>js(include_str!("../ui/review.js")),
                (Method::Get,"/english.js")=>js(include_str!("../ui/english.js")),
                // Rights travel inside the exe, so a standalone Synora.exe carries every notice.
                (Method::Get,p) if p.starts_with("/legal/")=>match LEGAL.iter().find(|(n,_)|p=="/legal/".to_owned()+n) {
                    Some((_,t))=>Response::from_data(t.as_bytes().to_vec()).with_header(hdr("Content-Type","text/plain; charset=utf-8")),
                    None=>Response::from_data(b"not found".to_vec()).with_status_code(404),
                },
                (Method::Get, "/") | (Method::Get, "/index.html") =>
                    Response::from_data(INDEX.as_bytes().to_vec()).with_header(hdr("Content-Type", "text/html; charset=utf-8")),
                (Method::Get, "/logo.svg") => Response::from_data(LOGO.as_bytes().to_vec()).with_header(hdr("Content-Type", "image/svg+xml")),
                (Method::Get, "/overlay") => Response::from_data(OVERLAY.as_bytes().to_vec()).with_header(hdr("Content-Type", "text/html; charset=utf-8")),
                (Method::Get, "/fonts/fonts.css") => Response::from_data(FONTS_CSS.as_bytes().to_vec()).with_header(hdr("Content-Type", "text/css")),
                (Method::Get, p) if p.starts_with("/fonts/") => match FONTS.iter().find(|(n, _)| p.ends_with(n)) {
                    Some((_, b)) => Response::from_data(b.to_vec()).with_header(hdr("Content-Type", "font/woff2")),
                    None => Response::from_data(b"not found".to_vec()).with_status_code(404),
                },
                (Method::Get, "/api/setup") => {
                    let c=coach.lock().unwrap();
                    json(serde_json::json!({"prefs":c.settings,"detected":crate::coach::detected_dir(),"running":c.root,"version":env!("CARGO_PKG_VERSION"),"update":crate::desktop::status()}).to_string())
                }
                (Method::Post, "/api/setup") => {
                    let mut body=String::new();
                    let _=req.as_reader().read_to_string(&mut body);
                    match serde_json::from_str::<crate::coach::Settings>(&body) {
                        Ok(mut prefs) if prefs.valid()=>{
                            let old=coach.lock().unwrap().settings.clone();
                            if old.auto_start!=prefs.auto_start && !crate::desktop::startup(prefs.auto_start) {
                                json(r#"{"error":"startup"}"#.into())
                            } else {
                                prefs.configured=true;
                                let mut c=coach.lock().unwrap();
                                let restart=c.root!=prefs.root();
                                c.settings=prefs; c.save_settings();
                                if serde_json::to_value(crate::coach::Settings::load()).ok()!=serde_json::to_value(&c.settings).ok(){
                                    c.settings=old;
                                    json(r#"{"error":"save"}"#.into())
                                }else{
                                    if c.settings.updates && !old.updates {crate::desktop::check();}
                                    json(serde_json::json!({"restart":restart}).to_string())
                                }
                            }
                        }, _=>json(r#"{"error":"folder"}"#.into())
                    }
                }
                (Method::Get, "/api/state") => {
                    let i = idx.lock().unwrap();
                    json(coach.lock().unwrap().api_state(&i).to_string())
                }
                (Method::Get, "/api/play") => {
                    let id = query.split('&').find_map(|kv| kv.strip_prefix("id=")).unwrap_or("");
                    let id = id.replace("%2D", "-");
                    let c = coach.lock().unwrap();
                    json(serde_json::to_string(&c.api_play(&id)).unwrap_or("null".into()))
                }
                (Method::Post, "/api/settings") => {
                    let mut body = String::new();
                    let _ = req.as_reader().read_to_string(&mut body);
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body) {
                        let mut c = coach.lock().unwrap();
                        if let Some(o) = v.get("overlay").and_then(|o| o.as_bool()) { c.settings.overlay = o; }
                        c.save_settings();
                    }
                    json("\"ok\"".into())
                }
                (Method::Get, "/api/downloads") => json(crate::online::jobs().to_string()),
                (Method::Post, "/api/download") | (Method::Post, "/api/page") => {
                    let mut body = String::new();
                    let _ = req.as_reader().read_to_string(&mut body);
                    let id = serde_json::from_str::<serde_json::Value>(&body).ok().and_then(|v| v["set_id"].as_i64()).unwrap_or(0);
                    let ok = if path == "/api/page" { crate::online::open_page(id) } else {
                        let c2 = coach.clone();
                        crate::online::download(id, crate::coach::data_dir().join("downloads"), move || c2.lock().map(|c| c.playing).unwrap_or(true))
                    };
                    json(serde_json::json!({"ok":ok}).to_string())
                }
                (Method::Get, "/api/ping") => json("\"ok\"".into()),
                _ => Response::from_data(b"not found".to_vec()).with_status_code(404),
            };
            let _ = req.respond(resp.with_header(hdr("Cache-Control", "no-store")).with_header(hdr("X-Frame-Options","DENY")).with_header(hdr("Cross-Origin-Resource-Policy","same-origin")).with_header(hdr("Referrer-Policy","no-referrer")));
        }
    });
    port
}
