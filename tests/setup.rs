use live_osu_coach::coach::Settings;
#[test]
fn validate_options() {
    let mut p=Settings::default(); assert!(p.valid());
    p.lang="xx".into();assert!(!p.valid());
    p.lang="en".into(); p.folder="relative".into(); assert!(!p.valid());
    p.folder.clear();p.goal="fc".into();p.device="tablet".into();assert!(p.valid());
}
#[test]
fn legacy_settings_require_setup_without_enabling_background_tasks() {
    let old: Settings = serde_json::from_str(r#"{"overlay":false}"#).unwrap();
    let prefs = serde_json::to_value(old).unwrap();
    assert_eq!(prefs["overlay"],false);
    assert_eq!(prefs["configured"],false);
    assert_eq!(prefs["lang"],"ar");
    assert_eq!(prefs["auto_start"],false);
    assert_eq!(prefs["updates"],false);
}
