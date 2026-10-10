//! What a person's sheet says before it says anything at length: the lede, the figures under it and
//! the sentence that heads each section. Every one is read from the person's own record at the moment
//! the tab stands at; none is a new fact.
use a2_analysis::{character,ties::RaidOutcome};
use a2_base::ids::{BossId,PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::state::Life;
use super::super::{codex::Term,escape,grouped,livelihood::ordinal,sheets::{Ctx,Ref},works::plural};

impl Ctx<'_> {
    /// How they died, in plain words: when, and what killed them where the record says.
    fn death_clause(&self,id:PlayerId)->String {
        let world=&self.saved.world;
        let Life::Dead {at,..}=world.players[id.index()].life else {unreachable!("only the dead died")};
        let killer=a2_analysis::why::death_story(world,&self.saved.content,&self.decisions,id).and_then(|story|match (story.monster,story.boss) {
            (Some(monster),_)=>Some(format!("a {}",self.label(Ref::Monster(monster)))),
            (None,Some(boss))=>Some(self.label(Ref::Boss(boss))),
            (None,None)=>None,
        });
        match killer {Some(killer)=>format!("died on day {}, killed by {killer}",at.day()),None=>format!("died on day {}",at.day())}
    }

    /// The one thing this person did that the sheet leads with, where they did one: leading the raid that killed a boss, the last blow
    /// on one, leading a raid at all, or a marriage and what became of it.
    fn person_deed(&self,id:PlayerId)->Option<String> {
        let world=&self.saved.world;
        let boss=|boss:BossId|self.label(Ref::Boss(boss));
        let raids=||self.groups().raids.iter().filter(|raid|raid.leader==id);
        if let Some(raid)=raids().find(|raid|matches!(raid.outcome,RaidOutcome::Cleared(_))) {return Some(format!("led the raid that killed {}",boss(raid.boss)));}
        if let Some(index)=world.bosses.iter().position(|state|state.fallen.is_some_and(|(_,by)|by==id)) {
            return Some(format!("struck the last blow on {}",boss(BossId(u16::try_from(index).expect("a boss index fits")))));
        }
        if let Some(raid)=raids().next() {return Some(format!("led a raid on {}",boss(raid.boss)));}
        let bond=world.marriages.iter().rev().find(|bond|bond.other(id).is_some())?;
        let spouse=self.label(Ref::Player(bond.other(id).expect("their own marriage names them")));
        Some(match bond.ended {
            None=>format!("married {spouse} on day {}",bond.began.day()),
            Some((at,a2_protocol::MarriageEnd::Death))=>format!("widowed on day {}",at.day()),
            Some((at,a2_protocol::MarriageEnd::Separation))=>format!("separated from {spouse} on day {}",at.day()),
        })
    }

    /// "Kibaou: #1 frontliner, level 4, alive when floor 1 fell, led the raid that killed Illfang": who this is and the one
    /// fact worth keeping.
    pub(in crate::report) fn person_lede(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let rank=self.standings.players[id.index()].rank;
        let career=player.mind.career.map(|held|self.term_label(Term::Career(held)).to_lowercase());
        // Each part is markup: the clause of a death opens the death's own sheet.
        let mut parts=vec![escape(&match career {Some(career)=>format!("#{rank} {career}"),None=>format!("#{rank}")}),escape(&format!("level {}",player.body.level))];
        parts.push(match player.life {Life::Alive=>escape(&format!("alive {}",self.moment.when())),Life::Dead {..}=>self.mention_as(Ref::Death(id),&self.death_clause(id))});
        parts.extend(self.person_deed(id).map(|deed|escape(&deed)));
        format!("{}: {}.",escape(&self.label(Ref::Player(id))),parts.join(", "))
    }

    /// The few figures a reader looks for first: how far they came, what they hold, what the world makes of them, where they are and with whom.
    pub(in crate::report) fn person_highlights(&self,id:PlayerId)->Vec<(&'static str,String)> {
        let player=&self.saved.world.players[id.index()];
        let mut figures=Vec::new();
        let level=match (player.days.first(),player.days.last()) {
            (Some(first),Some(last)) if first.level!=last.level=>format!("{} → {}",first.level,last.level),
            _=>player.body.level.to_string(),
        };
        figures.push(("Level",level));
        figures.push(("Purse",format!("{} {}",grouped(u64::from(player.wallet)),self.mention(super::super::codex::Word::Col))));
        if let Some((fame,_))=self.renown_figures(id) {figures.push(("Fame",fame.to_owned()));}
        match player.life {
            Life::Alive=>figures.push(("Now at",self.mention(Ref::Location(player.body.location)))),
            Life::Dead {event,..}=>figures.push(("Died at",self.mention(Ref::Location(self.saved.world.chronicle[event.index()].location)))),
        }
        // The band they are in, and beside it the way into every band they have been of; a brief sheet leaves the history to the band's own sheet.
        let bands=if self.is_brief(id)||self.band_memberships(id).is_empty() {String::new()} else {format!(" ({})",self.mention_as(Ref::Bands(id),"history"))};
        match player.group {
            Some(member)=>figures.push(("Band",format!("{}{bands}",self.mention(Ref::Group(member.group))))),
            None if !bands.is_empty()=>figures.push(("Band",format!("none now{bands}"))),
            None=>{},
        }
        figures
    }

    /// The claim over the drawing of their life: how far it went over how many days.
    pub(super) fn lifeline_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let days=player.days.last().map_or(0,|last|u32::from(last.day))+1;
        let level=match (player.days.first(),player.days.last()) {
            (Some(first),Some(last)) if first.level!=last.level=>format!("Rose from level {} to {} ",first.level,last.level),
            _=>format!("Held level {} ",player.body.level),
        };
        escape(&format!("{level}over {}",plural(i64::from(days),"day","days")))
    }

    /// What they carry, in a sentence.
    pub(super) fn kit_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let armor=a2_base::ArmorSlot::ALL.iter().filter(|slot|player.armor.get(**slot).is_some()).count();
        let weapon=player.weapon.map_or_else(||"no weapon".to_owned(),|item|super::super::gear_name(self.saved,item));
        let armor=if armor==0 {"no armor".to_owned()} else {plural(i64::try_from(armor).expect("slots fit"),"piece of armor","pieces of armor")};
        let kinds=player.inventory.len()+player.apothecary.belt.len();
        let weapon=if player.weapon.is_some() {format!("{} {weapon}",if a2_base::prose::takes_an(&weapon) {"an"} else {"a"})} else {weapon};
        escape(&if kinds==0 {format!("Carries {weapon} and {armor}, and nothing else")} else {format!("Carries {weapon} and {armor}, with {} on the belt and in the pack",plural(i64::try_from(kinds).expect("kinds fit"),"kind of thing","kinds of thing"))})
    }

    /// Who they are, in a sentence: the life they came from and where their temperament leans.
    pub(super) fn identity_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;let sheet=&player.sheet;
        let background=self.term_label(Term::Background(sheet.background));
        let leanings:Vec<String>=player.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|word.to_lowercase())).take(3).collect();
        escape(&if leanings.is_empty() {format!("{background}, aged {}",sheet.age)} else {format!("{background}, aged {}; leans {}",sheet.age,match leanings.as_slice() {[first,second,third]=>format!("{first}, {second} and {third}"),[first,second]=>format!("{first} and {second}"),_=>leanings.join("")})})
    }

    /// How they stand, in a sentence: body and nerve in words for the living, and how many people they know.
    pub(super) fn standing_lead(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        let knows=plural(i64::try_from(known).expect("acquaintances fit"),"person","people");
        escape(&if player.is_alive() {
            let health=i32::try_from(a2_base::fixed::mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits");
            format!("In {} health and {} nerve; knows {knows}",self.scale(ScaleName::HealthBetweenFights).read(health).word().to_lowercase(),self.scale(ScaleName::Stress).read(i32::from(player.nerve.stress)).word().to_lowercase())
        } else {format!("Knew {knows}")})
    }

    /// Their working life, in a sentence: the trade and where they stood in the craft they did best.
    pub(super) fn work_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let mut parts=Vec::new();
        if let Some(career)=player.mind.career {parts.push(format!("{} since day {}",super::super::works::capital(&self.term_label(Term::Career(career))),player.mind.career_since.day()));}
        let fought=self.saved.content.runtime.skill(a2_content::runtime::SkillName::Combat);
        let best=self.fields().iter().filter(|field|field.skill!=fought).filter_map(|field|field.place(id).map(|(place,_)|(place,field))).min_by_key(|(place,field)|(*place,field.title.clone()));
        if let Some((place,field))=best {parts.push(format!("{} of {} at {}",ordinal(place),field.placings.len(),field.title.to_lowercase()));}
        escape(&parts.join("; "))
    }

    /// Their table and their beds, in a sentence.
    pub(super) fn living_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let tally=&player.larder.tally;
        let mut parts=Vec::new();
        if tally.meals>0 {parts.push(format!("ate {}",plural(i64::from(tally.meals),"meal","meals")));}
        if player.home.nights[3]>0 {parts.push(format!("slept at home {}",plural(i64::from(player.home.nights[3]),"night","nights")));}
        if parts.is_empty() {parts.push("lived rough".to_owned());}
        escape(&super::super::works::capital(&parts.join(", ")))
    }
}
