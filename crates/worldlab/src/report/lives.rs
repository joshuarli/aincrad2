//! A life in the space of a few words: someone's level over the run as a small drawing,
//! on scales every such drawing shares, so that a column of them shows who climbed, who
//! stalled and when the dying came without a word being read.
use std::fmt::Write;
use a2_base::fixed::mul_div;
use a2_base::ids::PlayerId;
use a2_sim::state::Life;
use super::escape;
use super::sheets::Ctx;
use super::timeline::day_start;

/// One life's drawing, in its own units: every one is the same days across and the same levels up.
const WIDTH:i64=100;
const HEIGHT:i64=26;

impl Ctx<'_> {
    /// Someone's level from the first day to the history's moment as a stepped line,
    /// ending in a dot for the living and a red tick where a death ended it. The days run
    /// to the history's moment and the levels to the highest anyone holds, for everyone.
    pub(super) fn life_spark(&self,id:PlayerId)->String {
        let world=&self.saved.world;let player=&world.players[id.index()];
        // A later tab draws the stretch it tells and no more, as its timeline does.
        let from=self.since.map_or(0,|since|since.0);
        let end=i64::from(world.time.0.max(from+1));
        let highest=world.players.iter().map(|player|i64::from(player.body.level)).max().unwrap_or(1).max(2);
        let x=|minute:u32|mul_div(i64::from(minute.max(from)).min(end)-i64::from(from),WIDTH,end-i64::from(from));
        let y=|level:i64|HEIGHT-3-mul_div(level-1,HEIGHT-6,highest-1);
        let until=match player.life {Life::Dead {at,..}=>at.0,Life::Alive=>world.time.0};
        let mut path=String::new();
        // Marks before the stretch all fall on its first minute, so the line begins at the level held then.
        for mark in &player.days {
            let at=x(day_start(u32::from(mark.day)).0.min(until));
            if path.is_empty()||at==0 {path=format!("M0 {}",y(i64::from(mark.level)));} else {write!(path,"H{at}V{}",y(i64::from(mark.level))).expect("string write");}
        }
        if path.is_empty() {write!(path,"M0 {}",y(i64::from(player.body.level))).expect("string write");}
        write!(path,"H{}",x(until)).expect("string write");
        let now=y(i64::from(player.body.level));
        let (close,said)=match player.life {
            Life::Dead {at,..}=>(format!("<path class=\"tl-died\" d=\"M{} {}v8\"/>",x(at.0).clamp(1,WIDTH-1),now-4),format!("Level {} when they died on day {}",player.body.level,at.day())),
            Life::Alive=>(format!("<circle class=\"life-now\" cx=\"{}\" cy=\"{now}\" r=\"2\"/>",WIDTH-2),format!("Level {} on day {}",player.body.level,world.time.day())),
        };
        format!("<svg class=\"life-spark\" viewBox=\"0 0 {WIDTH} {HEIGHT}\" role=\"img\"><title>{}</title><path class=\"tl-rule\" d=\"M0 {}.5H{WIDTH}\"/><path class=\"tl-line\" d=\"{path}\"/>{close}</svg>",escape(&said),HEIGHT-1)
    }
}
