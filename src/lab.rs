//! All analysis inputs come from recorded plays and the local index, never request paths.
use crate::coach::{BeatmapIndex,Shared};
use serde_json::{json,Value};
use std::sync::{Arc,Mutex,OnceLock};
use std::collections::HashMap;

pub fn query(route:&str,id:&str,coach:Shared,idx:Arc<Mutex<BeatmapIndex>>)->Value {
    if route=="/api/progress" {
        static CACHE: OnceLock<Mutex<HashMap<String,Value>>>=OnceLock::new();
        let mut store=CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e|e.into_inner());
        let plays=coach.lock().unwrap().plays.clone();
        let mut out=Vec::new();
        for mut p in plays.into_iter().rev() {
            let key=format!("{}:{}:{}",p.id,p.engine,p.replay);
            if !store.contains_key(&key) {
                let map=idx.lock().unwrap().get(&p.bmd5);
                if let Some(osu)=map {
                    let skills=crate::skills::profile(&p,&osu);
                    if !skills.is_null(){store.insert(key.clone(),skills);}
                }
            }
            p.series.clear();p.replay.clear();p.miss_times.clear();p.tips.clear();
            let mut row=json!(p);row["skills"]=store.get(&key).cloned().unwrap_or(Value::Null);
            out.push(row);
        }
        out.reverse();return Value::Array(out);
    }
    let (play,goal)={let c=coach.lock().unwrap();(c.api_play(id).cloned(),c.settings.goal.clone())};
    let Some(p)=play else {return json!({"error":"play"})};
    if route=="/api/online" {
        let skip=coach.lock().unwrap().plays.iter().map(|p|p.set_id).filter(|&s|s>0).collect();
        let path=idx.lock().unwrap().get(&p.bmd5);
        return crate::online::suggest(&p,path.as_deref(),&goal,skip);
    }
    if route=="/api/training" {
        let paths=idx.lock().unwrap().paths();
        return crate::training::recommend(paths,&p,&goal);
    }
    let path=idx.lock().unwrap().get(&p.bmd5);
    match path {Some(osu)=>crate::review::review(&p,&osu),None=>json!({"error":"map"})}
}
