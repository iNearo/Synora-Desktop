use live_osu_coach::analysis::{Play,tips};
#[test]
fn legacy_best_loads() {
    let p:Play=serde_json::from_str(r#"{"score":4321,"series":null}"#).unwrap();
    assert_eq!(p.score,4321);
    assert!(p.series.is_empty());
}

#[test]
fn half_is_not_most() {
    let p=Play{miss:2,miss_aim:1,miss_nopress:1,..Default::default()};
    assert!(!tips(&p,None,0).join(" ").contains("أغلب"));
}

#[test]
fn one_tap_cannot_explain_two_misses() {
    use live_osu_coach::{beatmap,judge,osr::Replay};
    let bm=beatmap::parse("osu file format v14\n[Difficulty]\nOverallDifficulty:5\nCircleSize:4\n[TimingPoints]\n0,500,4,2,0,100,1,0\n[HitObjects]\n120,200,1000,1,0\n300,200,1100,1,0\n").unwrap();
    let r=Replay{mode:0,version:30000018,beatmap_md5:String::new(),player:String::new(),n300:0,n100:0,n50:0,geki:0,katu:0,miss:2,score:0,combo:0,perfect:false,mods:0,when:0.,events:vec![(1,0.,0.,0),(899,0.,0.,0),(190,345.,200.,1),(300,345.,200.,0)]};
    let j=judge::judge(&r,&bm);
    assert_eq!(j.len(),2);
    assert_eq!(j.iter().filter(|x|x.why==judge::MissWhy::Aim).count(),1);
    assert_eq!(j[1].why,judge::MissWhy::Aim);
}
#[test]
fn score_record_is_not_accuracy_record() {
    let old=Play{score:200,acc:90.,..Default::default()};
    let p=Play{score:300,acc:89.,..Default::default()};
    let text=tips(&p,Some(&old),0).join(" ");
    assert!(!text.contains("أفضل دقة"));
    assert!(text.contains("سكور جديد"));
}
#[test]
fn late_drift_is_not_proof_of_fatigue() {
    use live_osu_coach::analysis::Quarter;
    let mut p=Play::default();
    p.quarters=(0..4).map(|i|Quarter{ur:None,mean:Some(i as f64 * 4.)}).collect();
    assert!(!tips(&p,None,0).join(" ").contains("هذي علامة تعب"));
}
