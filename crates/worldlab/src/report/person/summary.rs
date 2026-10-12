//! What a person's sheet says before it says anything at length: the lede, the figures under it and
//! the sentence that heads each section. Every one is read from the person's own record at the moment
//! the tab stands at; none is a new fact.
use a2_analysis::{character,ties::RaidOutcome};
use a2_base::ids::{BossId,PlayerId};
use a2_content::runtime::ScaleName;
use a2_sim::state::Life;
use super::super::{codex::Term,escape,grouped,livelihood::ordinal,sheets::{Ctx,Ref}};

impl Ctx<'_> {
    /// How they died, in plain words: when, and what killed them where the record says.
    fn death_clause(&self,id:PlayerId)->String {
        let world=&self.saved.world;
        let Life::Dead {at,..}=world.players[id.index()].life else {unreachable!("only the dead died")};
        let killer=a2_analysis::why::death_story(world,&self.saved.content,&self.decisions,id).and_then(|story|match (story.monster,story.boss) {
            (Some(monster),_)=>Some(self.say_plain("sheet-killer-monster",&[("{monster}",self.label(Ref::Monster(monster)))])),
            (None,Some(boss))=>Some(self.label(Ref::Boss(boss))),
            (None,None)=>None,
        });
        let day=at.day().to_string();
        match killer {Some(killer)=>self.say_plain("sheet-died-by",&[("{day}",day),("{killer}",killer)]),None=>self.say_plain("sheet-died",&[("{day}",day)])}
    }

    /// The one thing this person did that the sheet leads with, where they did one: leading the raid that killed a boss, the last blow
    /// on one, leading a raid at all, or a marriage and what became of it.
    fn person_deed(&self,id:PlayerId)->Option<String> {
        let world=&self.saved.world;
        let boss=|boss:BossId|self.label(Ref::Boss(boss));
        let raids=||self.groups().raids.iter().filter(|raid|raid.leader==id);
        if let Some(raid)=raids().find(|raid|matches!(raid.outcome,RaidOutcome::Cleared(_))) {return Some(self.say_plain("sheet-deed-led-cleared-raid",&[("{boss}",boss(raid.boss))]));}
        if let Some(index)=world.bosses.iter().position(|state|state.fallen.is_some_and(|(_,by)|by==id)) {
            return Some(self.say_plain("sheet-deed-last-blow",&[("{boss}",boss(BossId(u16::try_from(index).expect("a boss index fits"))))]));
        }
        if let Some(raid)=raids().next() {return Some(self.say_plain("sheet-deed-led-raid",&[("{boss}",boss(raid.boss))]));}
        let bond=world.marriages.iter().rev().find(|bond|bond.other(id).is_some())?;
        let spouse=self.label(Ref::Player(bond.other(id).expect("their own marriage names them")));
        Some(match bond.ended {
            None=>self.say_plain("sheet-deed-married",&[("{spouse}",spouse),("{day}",bond.began.day().to_string())]),
            Some((at,a2_protocol::MarriageEnd::Death))=>self.say_plain("sheet-deed-widowed",&[("{day}",at.day().to_string())]),
            Some((at,a2_protocol::MarriageEnd::Separation))=>self.say_plain("sheet-deed-separated",&[("{spouse}",spouse),("{day}",at.day().to_string())]),
        })
    }

    /// "Kibaou: #1 frontliner, level 4, alive when floor 1 fell, led the raid that killed Illfang": who this is and the one
    /// fact worth keeping.
    pub(in crate::report) fn person_lede(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let rank=self.standings.players[id.index()].rank;
        let career=player.mind.career.map(|held|self.term_label(Term::Career(held)).to_lowercase());
        // Each part is markup: the clause of a death opens the death's own sheet.
        let rank=rank.to_string();
        let mut parts=vec![escape(&match career {Some(career)=>self.say_plain("sheet-person-ranked",&[("{rank}",rank),("{career}",career)]),None=>self.say_plain("sheet-person-ranked-bare",&[("{rank}",rank)])}),escape(&self.say_plain("sheet-person-level",&[("{level}",player.body.level.to_string())]))];
        parts.push(match player.life {Life::Alive=>escape(&self.say_plain("sheet-person-alive",&[("{when}",self.moment.when(&self.saved.world.telling).to_string())])),Life::Dead {..}=>self.mention_as(Ref::Death(id),&self.death_clause(id))});
        parts.extend(self.person_deed(id).map(|deed|escape(&deed)));
        self.say_html("sheet-person-lede",&[("{who}",escape(&self.label(Ref::Player(id)))),("{parts}",parts.join(", "))])
    }

    /// The few figures a reader looks for first: how far they came, what they hold, what the world makes of them, where they are and with whom.
    pub(in crate::report) fn person_highlights(&self,id:PlayerId)->Vec<(&'static str,String)> {
        let player=&self.saved.world.players[id.index()];
        let mut figures=Vec::new();
        // From the first day's mark to the level held now: the last mark is only the morning of the last day.
        let level=match player.days.first() {
            Some(first) if first.level!=player.body.level=>format!("{} → {}",first.level,player.body.level),
            _=>player.body.level.to_string(),
        };
        figures.push(("Level",level));
        figures.push(("Purse",format!("{} {}",grouped(u64::from(player.wallet)),self.mention(super::super::codex::Word::Col))));
        if let Some(fame)=self.fame_figure(id) {figures.push(("Fame",fame));}
        match player.life {
            Life::Alive=>figures.push(("Now at",self.mention(Ref::Location(player.body.location)))),
            Life::Dead {event,..}=>figures.push(("Died at",self.mention(Ref::Location(self.saved.world.chronicle[event.index()].location)))),
        }
        // The band they are in, and beside it the way into every band they have been of; a brief sheet leaves the history to the band's own sheet.
        let bands=if self.is_brief(id)||self.band_memberships(id).is_empty() {String::new()} else {format!(" ({})",self.mention_as(Ref::Bands(id),&self.say_plain("sheet-band-history",&[])))};
        match player.group {
            Some(member)=>figures.push(("Band",format!("{}{bands}",self.mention(Ref::Group(member.group))))),
            None if !bands.is_empty()=>figures.push(("Band",format!("{}{bands}",escape(&self.say_plain("sheet-band-none",&[]))))),
            None=>{},
        }
        figures
    }

    /// The claim over the drawing of their life: how far it went over how many days.
    pub(super) fn lifeline_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        // The days it spans, from the first day sampled to the last: a run of thirty days has thirty, not thirty-one.
        let days=player.days.last().zip(player.days.first()).map_or(1,|(last,first)|u32::from(last.day-first.day).max(1));
        escape(&match (player.days.first(),player.days.last()) {
            (Some(first),Some(last)) if first.level!=last.level=>self.say_counted("sheet-lifeline-rose",days,&[("{from}",first.level.to_string()),("{to}",last.level.to_string())]),
            _=>self.say_counted("sheet-lifeline-held",days,&[("{level}",player.body.level.to_string())]),
        })
    }

    /// What they carry, in a sentence.
    pub(super) fn kit_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let armor=a2_base::ArmorSlot::ALL.iter().filter(|slot|player.armor.get(**slot).is_some()).count();
        let weapon=match player.weapon {
            None=>self.say_plain("sheet-kit-no-weapon",&[]),
            Some(item)=>{let name=super::super::gear_name(self.saved,item);self.say_plain(if a2_base::prose::takes_an(&name) {"sheet-kit-weapon-an"} else {"sheet-kit-weapon-a"},&[("{weapon}",name)])},
        };
        let armor=if armor==0 {self.say_plain("sheet-kit-no-armor",&[])} else {self.say_counted("sheet-kit-armor",armor,&[])};
        let kinds=player.inventory.len()+player.apothecary.belt.len();
        escape(&if kinds==0 {self.say_plain("sheet-kit-carries-only",&[("{weapon}",weapon),("{armor}",armor)])} else {self.say_plain("sheet-kit-carries",&[("{weapon}",weapon),("{armor}",armor),("{kinds}",self.say_counted("sheet-kit-kinds",kinds,&[]))])})
    }

    /// Who they are, in a sentence: the life they came from and where their temperament leans.
    pub(super) fn identity_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];let content=&self.saved.content;let sheet=&player.sheet;
        let background=self.term_label(Term::Background(sheet.background));
        let leanings:Vec<String>=player.traits.iter().filter_map(|(axis,value)|character::temperament_word(content,*axis,*value).map(|(word,_)|word.to_lowercase())).take(3).collect();
        let values=[("{background}",background),("{age}",sheet.age.to_string())];
        escape(&if leanings.is_empty() {self.say_plain("sheet-identity",&values)} else {self.say_plain("sheet-identity-leans",&[values[0].clone(),values[1].clone(),("{leanings}",super::super::list_and(&self.saved.world.telling,&leanings))])})
    }

    /// How they stand, in a sentence: body and nerve in words for the living, and how many people they know.
    pub(super) fn standing_lead(&self,id:PlayerId)->String {
        let saved=self.saved;let player=&saved.world.players[id.index()];
        let known=a2_analysis::ties::acquaintances(&saved.world,id);
        escape(&if player.is_alive() {
            let health=i32::try_from(a2_base::fixed::mul_div(i64::from(player.body.hp),1000,i64::from(player.body.hp_max.max(1)))).expect("a share fits");
            self.say_counted("sheet-standing-alive",known,&[("{health}",self.scale(ScaleName::HealthBetweenFights).read(health).word().to_lowercase()),("{nerve}",self.scale(ScaleName::Stress).read(i32::from(player.nerve.stress)).word().to_lowercase())])
        } else {self.say_counted("sheet-standing-dead",known,&[])})
    }

    /// Their working life, in a sentence: the trade and where they stood in the craft they did best.
    pub(super) fn work_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let mut parts=Vec::new();
        if let Some(career)=player.mind.career {parts.push(self.say_plain("sheet-work-career",&[("{career}",super::super::works::capital(&self.term_label(Term::Career(career)))),("{day}",player.mind.career_since.day().to_string())]));}
        let fought=self.saved.content.runtime.skill(a2_content::runtime::SkillName::Combat);
        let best=self.fields().iter().filter(|field|field.skill!=fought).filter_map(|field|field.place(id).map(|(place,_)|(place,field))).min_by_key(|(place,field)|(*place,field.title.clone()));
        if let Some((place,field))=best {parts.push(self.say_plain("sheet-work-placing",&[("{place}",ordinal(&self.saved.world.telling,place)),("{of}",field.placings.len().to_string()),("{field}",field.title.to_lowercase())]));}
        escape(&parts.join("; "))
    }

    /// Their table and their beds, in a sentence.
    pub(super) fn living_lead(&self,id:PlayerId)->String {
        let player=&self.saved.world.players[id.index()];
        let tally=&player.larder.tally;
        let mut parts=Vec::new();
        if tally.meals>0 {parts.push(self.say_counted("sheet-living-meals",tally.meals,&[]));}
        if player.home.nights[3]>0 {parts.push(self.say_counted("sheet-living-nights",player.home.nights[3],&[]));}
        if parts.is_empty() {parts.push(self.say_plain("sheet-living-rough",&[]));}
        escape(&super::super::works::capital(&parts.join(", ")))
    }
}
