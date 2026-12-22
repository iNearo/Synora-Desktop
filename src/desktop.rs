//! Opt-in Windows integration. No admin, no system-wide changes.
use crate::coach::{self, Settings};
use std::{process::Command,os::windows::process::CommandExt,sync::Mutex};
static UPDATE:Mutex<&'static str> = Mutex::new("idle");
pub fn status()-> &'static str { *UPDATE.lock().unwrap() }
fn ps(script:&str) -> Option<String> {
    let path=std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let r=Command::new(path).args(["-NoProfile","-NonInteractive","-Command",script])
        .env("SYNORA_EXE",std::env::current_exe().ok()?).env("SYNORA_VER",env!("CARGO_PKG_VERSION"))
        .creation_flags(0x08000000).output().ok()?;
    r.status.success().then(||String::from_utf8_lossy(&r.stdout).trim().to_owned())
}
pub fn startup(enable:bool)->bool {
    if std::env::var_os("LOC_HEADLESS").is_some() || std::env::var_os("LOC_TEST_CLOSE").is_some() {return false;}
    let setting=if enable {"$true"} else {"$false"};
    ps(&["$enable=",setting,r#"
$ErrorActionPreference='Stop'
$file=Join-Path ([Environment]::GetFolderPath('Startup')) 'Synora - osu.lnk'
$s=(New-Object -ComObject WScript.Shell).CreateShortcut($file)
if ((Test-Path -LiteralPath $file) -and $s.Arguments -ne '--wait-osu') { throw 'Shortcut conflict' }
if ($enable) {
 $s.TargetPath=$env:SYNORA_EXE; $s.WorkingDirectory=Split-Path $env:SYNORA_EXE; $s.Arguments='--wait-osu'; $s.Save()
} elseif (Test-Path -LiteralPath $file) {Remove-Item -LiteralPath $file}
if ((Test-Path -LiteralPath $file) -ne $enable) {throw 'Not saved'}
'OK'
"#].concat()).as_deref()==Some("OK")
}
pub fn check() {
    if std::env::var_os("LOC_HEADLESS").is_some() || std::env::var_os("LOC_TEST_CLOSE").is_some() {return;}
    let mut state=UPDATE.lock().unwrap();
    if matches!(*state,"checking"|"ready"){return;}
    *state="checking";
    std::thread::spawn(|| {
        let status=match ps(include_str!("update.ps1")).as_deref(){
            Some("ready")=>"ready",Some("current")=>"current",Some("private")=>"private",_=>"error"
        };
        *UPDATE.lock().unwrap()=status;
    });
}
pub fn wait_for_game()->bool {
    while Settings::load().auto_start {
        if coach::osu_running(){return true;}
        std::thread::sleep(std::time::Duration::from_secs(5));
    }
    false
}
