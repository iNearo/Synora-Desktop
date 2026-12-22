use live_osu_coach::{beatmap, osr};
#[test]
fn keep_first_valid_sample_and_drop_seed() {
    let r = osr::Replay {
        mode: 0,
        version: 30000019,
        beatmap_md5: String::new(),
        player: String::new(),
        n300: 0,
        n100: 0,
        n50: 0,
        geki: 0,
        katu: 0,
        miss: 0,
        score: 0,
        combo: 0,
        perfect: false,
        mods: 0,
        when: 0.,
        events: vec![(20, 10., 10., 1), (10, 11., 11., 0), (-12345, 0., 0., 0)],
    };
    assert_eq!(osr::frames(&r), vec![(20, 10., 10., 1), (30, 11., 11., 0)]);
}
#[test]
fn reject_non_standard() {
    assert!(
        beatmap::parse("osu file format v14\n[General]\nMode:3\n[HitObjects]\n200,120,1000,1,0\n")
            .is_err()
    );
}
#[test]
fn mirror_and_stack() {
    let m=beatmap::parse("osu file format v14\n[Difficulty]\nCircleSize:4\n[HitObjects]\n200,120,1000,1,0\n200,120,1200,1,0\n").unwrap();
    let v = m.hit_objects(false, true);
    assert!(v[0].pos.x < v[1].pos.x);
    assert_eq!(v[1].pos.y, 264.);
}
