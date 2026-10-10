//! One person's history with a way of life they came by since the first day.
use a2_analysis::{character,scales};
use a2_base::ids::{PlayerId,TraitId};
use a2_content::runtime::ChronicleName;
use minijinja::context;
use super::super::assets::html;
use super::super::codex::Term;
use super::super::sheets::{Ctx,Entry,Facts,Ref};

impl Ctx<'_> {
    /// The grade someone holds a way of life at, where they hold it: from their leisure or from their journal.
    fn way_grade(&self,who:PlayerId,kind:TraitId)->Option<u8> {
        let player=&self.saved.world.players[who.index()];
        player.nerve.leisure.lifestyle.iter().chain(&player.whimsy.ways).find(|(held,_)|*held==kind).map(|(_,grade)|*grade)
    }
    /// The way's word at the grade this person holds it: "Clinging", or what the pack calls it further on.
    fn way_word(&self,who:PlayerId,kind:TraitId)->String {
        let def=&self.saved.content.traits[kind.index()];
        self.way_grade(who,kind).map_or_else(||def.title.clone(),|grade|character::word(def,grade).to_owned())
    }
    pub(in super::super) fn way_label(&self,who:PlayerId,kind:TraitId)->String {
        format!("{}: {}",self.label(Ref::Player(who)),self.way_word(who,kind).to_lowercase())
    }
    /// What gave it, deepened it and took it away, as the chronicle tells each: a nerve
    /// test that left it, a name earned by how leisure was spent, a journal that widened.
    pub(in super::super) fn way_sheet(&self,who:PlayerId,kind:TraitId)->Entry {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let player=&world.players[who.index()];
        let of_way=|event:&a2_sim::state::ChronicleEvent|match content.runtime.chronicle_name(event.kind) {
            Some(ChronicleName::LifestyleEarned|ChronicleName::LifestyleLost|ChronicleName::WayEarned|ChronicleName::WayLost)=>event.value==i32::from(kind.0),
            // A test broken or held names the entry it was a test of, and the entry the way it leaves.
            Some(ChronicleName::Broke|ChronicleName::Held)=>usize::try_from(event.value).ok().and_then(|entry|content.nerve_entries.get(entry)).is_some_and(|entry|entry.mark==kind),
            _=>false,
        };
        let history:Vec<_>=self.events_led_by(who).iter().copied().filter(|event|of_way(event)).map(|event|context! {day=>format!("Day {}",event.time.day()),told=>html(self.told_event(event)+&self.why_of(event))}).collect();
        // What each nerve test that left it came of, and how deep it went.
        let marks:Vec<String>=player.nerve.course.marks.iter().filter(|mark|content.nerve_entries[mark.entry.index()].mark==kind)
            .map(|mark|format!("day {}: {} — {}, to {}",mark.day,super::super::escape(&content.stress_causes[mark.cause.index()].title.to_lowercase()),super::super::escape(&content.nerve_entries[mark.entry.index()].title.to_lowercase()),scales::numeral(mark.grade))).collect();
        let word=self.way_word(who,kind);
        let grade=self.way_grade(who,kind);
        let lede=self.say_html(if grade.is_some() {"way-held"} else {"way-lapsed"},&[("{who}",self.mention(Ref::Player(who))),("{way}",super::super::escape(&word.to_lowercase()))]);
        let tip=format!("{} · {}",grade.map_or_else(||"No longer held".to_owned(),|grade|format!("{word} {}",scales::numeral(grade))),super::super::works::plural(i64::try_from(history.len()).expect("events fit"),"line of its history","lines of its history"));
        let mut facts=Facts::default().add("What it is",self.mention_as(Term::Trait(kind),&content.traits[kind.index()].title))
            .add("Held",grade.map_or_else(||"no longer".to_owned(),|grade|format!("{} {} {}",super::super::escape(&word),scales::numeral(grade),self.moment.when(&self.saved.world.telling))));
        if !marks.is_empty() {facts=facts.add("Left by",marks.join(&crate::report::presentation::line_break(self.assets)));}
        let body=self.assets.render("way-sheet.html",context! {lede=>html(lede),facts_rows=>facts.rows(),history});
        // The title names whose way it is, so a search for the way does not list one hit per holder.
        Entry {kind:"record",eyebrow:"Way of life".into(),title:self.way_label(who,kind),tip,body,attrs:String::new()}
    }
}
