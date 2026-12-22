#![windows_subsystem = "windows"]
//! Synora (Rust). Main window = WebView2 app window; small overlay on the results screen.

use live_osu_coach::analysis;
use live_osu_coach::coach::{self, BeatmapIndex, Coach, UiEvent};
use live_osu_coach::{beatmap, osr, server};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tao::dpi::{LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use wry::{WebContext, WebViewBuilder};

enum User { Show(String), Report(String), Hide }

fn analyze_cli(path: &str) {
    let out = coach::data_dir().join("analyze_out.json");
    let res = (|| -> Result<String, String> {
        let rep = osr::parse(&std::fs::read(path).map_err(|e| e.to_string())?)?;
        let idx = BeatmapIndex::load(coach::osu_dir().join("files"));
        let osu = idx.get(&rep.beatmap_md5).ok_or("beatmap not in index")?;
        let bm = beatmap::parse(&String::from_utf8_lossy(&std::fs::read(osu).map_err(|e| e.to_string())?))?;
        let mut a = analysis::analyze(&rep, &bm).ok_or("too short")?;
        a.tips = analysis::tips(&a, None, 0);
        coach::apply_score_mode(&mut a, &coach::osu_dir());
        a.series.clear();
        serde_json::to_string_pretty(&a).map_err(|e| e.to_string())
    })();
    let _ = std::fs::write(out, res.unwrap_or_else(|e| format!("{{\"error\":{:?}}}", e)));
}

fn existing_port() -> Option<u16> {
    let p: u16 = std::fs::read_to_string(coach::data_dir().join("port")).ok()?.trim().parse().ok()?;
    std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], p).into(), Duration::from_millis(400)).ok()?;
    Some(p)
}

fn no_activate(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let hwnd = window.hwnd() as windows_sys::Win32::Foundation::HWND;
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT) as isize);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--analyze") {
        if let Some(p) = args.get(i + 1) { analyze_cli(p); }
        return;
    }
    let automatic = args.iter().any(|s| s == "--wait-osu");
    if automatic && !live_osu_coach::desktop::wait_for_game() { return; }
    let headless = std::env::var("LOC_HEADLESS").is_ok();
    let test_close: Option<u64> = std::env::var("LOC_TEST_CLOSE").ok().and_then(|v| v.parse().ok());

    // single instance: if already running, just show a window onto it
    let reuse = existing_port();
    if automatic && reuse.is_some() { return; }
    if reuse.is_none() && coach::Settings::load().updates { live_osu_coach::desktop::check(); }
    let (port, ui_rx) = match reuse {
        Some(p) => (p, None),
        None => {
            let coach = Arc::new(Mutex::new(Coach::new()));
            let idx = Arc::new(Mutex::new(BeatmapIndex::load(coach.lock().unwrap().root.join("files"))));
            let port = server::start(coach.clone(), idx.clone());
            let _ = std::fs::write(coach::data_dir().join("port"), port.to_string());
            let (tx, rx) = mpsc::channel::<UiEvent>();
            std::thread::spawn(move || coach::run(coach, idx, tx));
            (port, Some(rx))
        }
    };
    if headless {
        loop { std::thread::sleep(Duration::from_secs(3600)); }
    }

    let event_loop = EventLoopBuilder::<User>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    if let Some(rx) = ui_rx {
        std::thread::spawn(move || {
            for ev in rx {
                let _ = proxy.send_event(match ev {
                    UiEvent::Result(p) => User::Show(serde_json::to_string(&p).unwrap_or_default()),
                    UiEvent::Report(r) => User::Report(serde_json::to_string(&r).unwrap_or_default()),
                    UiEvent::Hide => User::Hide,
                });
            }
        });
    }
    let icon = {
        use tao::platform::windows::IconExtWindows;
        Icon::from_resource(1, None).ok()
    };
    let mut wb = WindowBuilder::new()
        .with_title("Synora")
        .with_inner_size(LogicalSize::new(1240.0, 860.0))
        .with_min_inner_size(LogicalSize::new(960.0, 620.0))
        .with_window_icon(icon);
    if automatic { wb = wb.with_focused(false).with_visible(false); }
    if test_close.is_some() { wb = wb.with_visible(false).with_focused(false); }
    let main = wb.build(&event_loop).expect("window");
    let mut ctx = WebContext::new(Some(coach::data_dir().join("webview-rs")));
    let url = format!("http://127.0.0.1:{port}/");
    let _web = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_focused(!automatic && test_close.is_none())
        .with_url(&url)
        .with_background_color((28, 18, 32, 255))
        .build(&main)
        .expect("webview");

    if automatic {
        use tao::platform::windows::WindowExtWindows;
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow,SW_SHOWMINNOACTIVE};
        unsafe { ShowWindow(main.hwnd() as _,SW_SHOWMINNOACTIVE); }
    }
    // overlay: undecorated, transparent, always on top, never focused, hidden until a result
    let overlay = {
        use tao::platform::windows::WindowBuilderExtWindows;
        WindowBuilder::new()
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top(true)
            .with_focused(false)
            .with_focusable(false)
            .with_visible(false)
            .with_skip_taskbar(true)
            .with_undecorated_shadow(false)
            .with_resizable(false)
            .with_inner_size(LogicalSize::new(540.0, 210.0))
            .build(&event_loop)
            .expect("overlay")
    };

    if let Some(m) = overlay.current_monitor() {
        let s = m.size();
        let o = overlay.outer_size();
        overlay.set_outer_position(PhysicalPosition::new(24, s.height as i32 - o.height as i32 - 70));
    }
    let ov_web = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_focused(false)
        .with_url(format!("{url}overlay"))
        .with_transparent(true)
        .build(&overlay)
        .expect("overlay webview");
    // Apply after WebView2 creates its child window. Never change the system cursor.
    let _ = overlay.set_ignore_cursor_events(true);
    no_activate(&overlay);

    let started = Instant::now();
    let mut hide_at: Option<Instant> = None;
    event_loop.run(move |event, _, flow| {
        *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(500));
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, window_id, .. } if window_id == main.id() => {
                if reuse.is_none() { let _ = std::fs::remove_file(coach::data_dir().join("port")); }
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(User::Show(json)) => {
                let _ = ov_web.evaluate_script(&format!("show({json})"));
                no_activate(&overlay);
                overlay.set_visible(true);
                hide_at = Some(Instant::now() + Duration::from_secs(30));
            }
            Event::UserEvent(User::Report(json)) => {
                // show the play first, then the report a few seconds later
                let _ = ov_web.evaluate_script(&format!("scheduleReport({json})"));
                no_activate(&overlay);
                overlay.set_visible(true);
                hide_at = Some(Instant::now() + Duration::from_secs(40));
            }
            Event::UserEvent(User::Hide) => {
                let _ = ov_web.evaluate_script("hide()");
                overlay.set_visible(false);
                hide_at = None;
            }
            _ => {}
        }
        if hide_at.is_some_and(|t| Instant::now() > t) {
            let _ = ov_web.evaluate_script("hide()");
            overlay.set_visible(false);
            hide_at = None;
        }
        if let Some(s) = test_close {
            if started.elapsed() > Duration::from_secs(s) {
                if reuse.is_none() { let _ = std::fs::remove_file(coach::data_dir().join("port")); }
                *flow = ControlFlow::Exit;
            }
        }
    });
}
