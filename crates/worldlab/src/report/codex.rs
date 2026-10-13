//! The codex: what every term of the game means, said from the packs the run was played
//! under. It is the one place that knows how to name and explain a status, a wound, a
//! gauge, a technique, a kind of place or a word of the report's own, so every mention
//! of a term anywhere on the page reads the same and opens the same explanation.
//!
//! An explanation is derived from the compiled content, never written per entry, so a
//! pack with more of anything is explained without a change here. Only what no pack
//! defines is worded by hand, and all of it lives in the tables at the end of this
//! file: how a change to a person's stat is said, the engine's own notions, the roles
//! the engine gives named gauges and stats, and the report's own vocabulary. What the
//! code itself does with a person's stats, a temperament axis or a family of traits is
//! no pack's to say either: those rules are worded by hand in `stat_rules`, `axis_rules`
//! and `family`, each with the numbers the packs give it, and what nothing reads says so.
use a2_analysis::character;
use a2_analysis::scales::{self,percent,signed_percent,times};
use a2_analysis::told::Rule;
use a2_base::fixed::{mul_div,Curve};
use a2_base::ids::{BackgroundId,CareerId,ConditionId,FactKindId,HabitId,PatternId,ScaleId,SkillId,TraitId,WeaponTypeId};
use a2_battle::expr::{Op,Predicate,Quantity};
use a2_battle::pack::{AbilityDef,Bias,Effect,EquipKind,GuardKind,Leave,ModKind,Modifier,MoveDir,Power,Stacking,StatSource,Tune,Tuned,Visibility,Who};
use a2_battle::{AbilityId,BattlePack,BodyPlanId,DoctrineId,GaugeId,ItemRef,PartId,StatId,StatusId,TagId};
use a2_battle_text::Concept;
use a2_battle_text::pack::{Standing,TermKind};
use a2_content::runtime::{CurveName,Input,Predicate as Requirement,ScaleName,SkillName,TraitName};
use a2_content::stats::{FightAttribute,ModifierDef,ModifierKind,Stat};
use a2_content::{ConsiderationArgument,ConsiderationDef,FearedDef,ItemKind,LocationKind,Purchase,TraitAbout,TraitDef,TraitFamily,LEVEL_COST};
use a2_sim::state::MAX_BELIEFS;
use super::sheets::{Ctx,Entry,Facts,Prose,Ref};
use super::{escape,proper_name,readable};

mod bestiary;

/// A term of the game: something a pack defines, or a word for a notion no pack defines.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Term {
    /// A term of the fight rules, as a fight's telling names it.
    Rule(Rule),
    /// Something carried into a fight to be used up.
    Consumable(ItemRef),
    Doctrine(DoctrineId),
    Body(BodyPlanId),
    Skill(SkillId),
    /// A kind of fact a player can hold a belief about.
    Fact(FactKindId),
    Career(CareerId),
    /// Something a person is: a temperament axis everyone stands somewhere on, or a gift,
    /// flaw, fear, aptitude or knack a character sheet holds at a level.
    Trait(TraitId),
    /// A life someone had outside.
    Background(BackgroundId),
    /// A kind of weapon the world knows.
    WeaponType(WeaponTypeId),
    /// A named way a boss fights through one of its phases.
    Pattern(PatternId),
    /// A named, timed state a person carries between fights.
    Condition(ConditionId),
    /// A kind of trap, with what notices it, what makes it safe and what it does.
    Trap(a2_content::TrapKind),
    /// Something a person can come to depend on.
    Habit(HabitId),
    /// The ladder of words a quantity is read on.
    Scale(ScaleId),
    /// A quantity the world's rules read about one person, which traits and conditions change.
    PersonStat(Stat),
    Word(Word),
}

/// The report's own vocabulary and the world's bookkeeping words: what a reader meets on
/// the page that no pack entry is named for.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Word {
    Level,Xp,Rank,Col,Health,Attack,Defense,SkillSlot,Proficiency,Belief,
    Durability,Upgrade,Vendor,Drops,SafeHaven,DangerousGround,LevelBand,Phase,AdvisedPower,
    LastBlow,DamageDealt,DamageTaken,Outcome,Kills,Side,
    Draughts,OldWounds,Commission,FloorBoss,Party,
    Temperament,Gift,Flaw,Fear,Aptitude,Knack,Appetite,Keeping,Lifestyle,Innate,
    Dressing,Infection,BleedingOut,PaidCare,Foraging,Karma,
}
impl Word {
    pub(super) const ALL:[Word;46]=[Word::Level,Word::Xp,Word::Rank,Word::Col,Word::Health,Word::Attack,Word::Defense,Word::SkillSlot,Word::Proficiency,Word::Belief,
        Word::Durability,Word::Upgrade,Word::Vendor,Word::Drops,Word::SafeHaven,Word::DangerousGround,Word::LevelBand,Word::Phase,Word::AdvisedPower,
        Word::LastBlow,Word::DamageDealt,Word::DamageTaken,Word::Outcome,Word::Kills,Word::Side,
        Word::Draughts,Word::OldWounds,Word::Commission,Word::FloorBoss,Word::Party,
        Word::Temperament,Word::Gift,Word::Flaw,Word::Fear,Word::Aptitude,Word::Knack,Word::Appetite,Word::Keeping,Word::Lifestyle,Word::Innate,
        Word::Dressing,Word::Infection,Word::BleedingOut,Word::PaidCare,Word::Foraging,Word::Karma];
    /// The word for a family of trait: what is true of every trait of the family is said there, once.
    pub(super) fn of_family(family:TraitFamily)->Word {
        match family {
            TraitFamily::Temperament=>Word::Temperament,TraitFamily::Gift=>Word::Gift,TraitFamily::Flaw=>Word::Flaw,TraitFamily::Fear=>Word::Fear,TraitFamily::Aptitude=>Word::Aptitude,
            TraitFamily::Knack=>Word::Knack,TraitFamily::Appetite=>Word::Appetite,TraitFamily::Keeping=>Word::Keeping,TraitFamily::Lifestyle=>Word::Lifestyle,TraitFamily::Innate=>Word::Innate,
        }
    }
    /// The family of trait a word is the word for, if it is one.
    fn family(self)->Option<TraitFamily> {TraitFamily::ALL.iter().copied().find(|family|Word::of_family(*family)==self)}
}

/// A person stat's place among the library's keys: its authored spelling, with the id of
/// whatever it is one per. A stat of the fight rules is keyed by a number, so the two never meet.
fn stat_key(stat:Stat)->String {
    match stat {
        Stat::FatigueRate=>"fatigue-rate".into(),Stat::RestRate=>"rest-rate".into(),Stat::MendingRate=>"mending-rate".into(),Stat::HpRecovery=>"hp-recovery".into(),
        Stat::StressGain=>"stress-gain".into(),Stat::StressGainFrom(cause)=>format!("stress-gain-{}",cause.0),Stat::StressFade=>"stress-fade".into(),Stat::Steadiness=>"steadiness".into(),Stat::ShakenAt=>"shaken-at".into(),
        Stat::LeisureNeed=>"leisure-need".into(),Stat::TrustGain=>"trust-gain".into(),Stat::ProposalValue=>"proposal-value".into(),Stat::DutyWeight=>"duty-weight".into(),Stat::PlainFood=>"plain-food".into(),Stat::WarmthGain=>"warmth-gain".into(),Stat::Persuasion=>"persuasion".into(),Stat::ComfortNeed=>"comfort-need".into(),
        Stat::Speed(skill)=>format!("speed-{}",skill.0),Stat::HabitGain(habit)=>format!("habit-gain-{}",habit.0),Stat::Fight(attribute)=>format!("fight-{}",attribute.name()),
        Stat::XpGain=>"xp-gain".into(),Stat::ProficiencyGain(skill)=>format!("proficiency-gain-{}",skill.0),Stat::FamilyGain(kind)=>format!("family-gain-{}",kind.0),
        Stat::Carry=>"carry".into(),Stat::BeliefCapacity=>"belief-capacity".into(),Stat::Haggle=>"haggle".into(),
        Stat::Reach(skill)=>format!("reach-{}",skill.0),Stat::Yield(skill)=>format!("yield-{}",skill.0),
        Stat::Enjoys(pastime)=>format!("enjoys-{}",pastime.0),Stat::EnjoysFood(group)=>format!("enjoys-food-{}",group.name()),Stat::AlcoholTolerance=>"alcohol-tolerance".into(),Stat::Notice=>"notice".into(),
    }
}

/// `HitTaken` as "hit taken": the engine's closed vocabularies are named in code.
fn spaced(name:impl std::fmt::Debug)->String {
    let name=format!("{name:?}");let mut out=String::new();
    for (index,letter) in name.chars().enumerate() {
        if letter.is_uppercase()&&index>0 {out.push(' ');}
        out.extend(letter.to_lowercase());
    }
    out
}

impl Term {
    /// The term's name in the library and in the page's address. Every key holds a hyphen,
    /// which no entity's key does, and begins with the word the stylesheet tints its
    /// mentions by.
    pub(super) fn key(self)->String {
        match self {
            Term::Rule(rule)=>match rule {
                Rule::Status(id)=>format!("status-{}",id.0),Rule::Wound(id)=>format!("wound-{}",id.0),Rule::Part {body,part}=>format!("part-{}-{}",body.0,part.0),
                Rule::Ability(id)=>format!("move-{}",id.0),Rule::Gauge(id)=>format!("gauge-{}",id.0),Rule::Stat(id)=>format!("stat-{}",id.0),
                Rule::Channel(id)=>format!("channel-{}",id.0),Rule::Family(id)=>format!("family-{}",id.0),Rule::Cue(id)=>format!("cue-{}",id.0),
                Rule::Attribute(id)=>format!("attribute-{}",id.0),Rule::Capacity(id)=>format!("capacity-{}",id.0),Rule::Stance(id)=>format!("stance-{}",id.0),
                Rule::Prosthetic(id)=>format!("made-{}",id.0),Rule::Fact(id)=>format!("lore-{}",id.0),Rule::Equipment(id)=>format!("arm-{}",id.0),
                Rule::Species(id)=>format!("kind-{}",id.0),Rule::Concept(concept)=>format!("rule-{}",spaced(concept).replace(' ',"-")),
            },
            Term::Consumable(id)=>format!("draught-{}",id.0),Term::Doctrine(id)=>format!("doctrine-{}",id.0),Term::Body(id)=>format!("body-{}",id.0),
            Term::Skill(id)=>format!("skill-{}",id.0),Term::Fact(id)=>format!("fact-{}",id.0),Term::Career(id)=>format!("career-{}",id.0),Term::Trait(id)=>format!("trait-{}",id.0),Term::Pattern(id)=>format!("pattern-{}",id.0),
            Term::Background(id)=>format!("background-{}",id.0),Term::WeaponType(id)=>format!("weapon-{}",id.0),
            Term::Condition(id)=>format!("condition-{}",id.0),Term::Habit(id)=>format!("habit-{}",id.0),Term::Scale(id)=>format!("scale-{}",id.0),
            Term::Trap(kind)=>format!("trap-{}",kind.name()),
            Term::PersonStat(stat)=>format!("stat-{}",stat_key(stat)),
            Term::Word(word)=>format!("word-{}",spaced(word).replace(' ',"-")),
        }
    }
    /// The family of terms it belongs to, which is what a mention of it is styled by.
    pub(super) fn kind(self)->&'static str {
        match self {
            Term::Rule(rule)=>match rule {
                Rule::Status(_)=>"status",Rule::Wound(_)=>"wound",Rule::Part {..}|Rule::Prosthetic(_)=>"part",Rule::Gauge(_)=>"gauge",
                Rule::Stat(_)|Rule::Attribute(_)|Rule::Capacity(_)|Rule::Stance(_)=>"stat",Rule::Channel(_)=>"channel",Rule::Ability(_)|Rule::Cue(_)=>"technique",
                Rule::Family(_)|Rule::Equipment(_)=>"gear",Rule::Species(_)=>"creature",Rule::Fact(_)=>"lore",Rule::Concept(_)=>"rule",
            },
            Term::Consumable(_)|Term::WeaponType(_)=>"gear",Term::Doctrine(_)=>"creature",Term::Body(_)=>"part",
            Term::Skill(_)|Term::Fact(_)|Term::Career(_)|Term::Trait(_)|Term::Background(_)|Term::Pattern(_)|Term::Habit(_)|Term::Scale(_)|Term::Trap(_)=>"lore",
            Term::Condition(_)=>"status",Term::PersonStat(_)=>"stat",
            Term::Word(_)=>"word",
        }
    }
}

/// Words that name a stat or a gauge and are just as often plain words of an explanation: a
/// weapon's power is not the stat of that name, and a technique "for damage and control"
/// does not draw on the gauge.
const PLAIN_WORDS:[&str;2]=["power","control"];

/// The terms of the rules that explanations may name in their own words, by the words they
/// name them with: every status, wound, gauge and stat of the battle pack. Techniques,
/// weapon families and parts are named by ordinary words too ("charge", "tail", "order"), so
/// those are linked only where an explanation says which it means. A name two terms share
/// names neither, and a name in PLAIN_WORDS names nothing.
pub(super) struct NamedTerms {
    /// By the first word of the name, then the whole name, longest first.
    by_first:Vec<(String,Vec<(String,Rule)>)>,
}

/// What a term is: the kind of thing it is, its name, an explanation short enough for a
/// tooltip, and the rows of its sheet.
struct Explained {eyebrow:String,title:String,summary:Prose,facts:Vec<(&'static str,Prose)>}
impl Explained {
    fn new(eyebrow:impl Into<String>,title:impl Into<String>,summary:Prose)->Self {Self {eyebrow:eyebrow.into(),title:title.into(),summary,facts:Vec::new()}}
    /// A row of the sheet; one with nothing to say is left out.
    fn fact(mut self,label:&'static str,value:Prose)->Self {if !value.is_empty() {self.facts.push((label,value));}self}
}

/// A list as one row. One long enough to bury its sheet is cut, and says how much it left out.
fn cut(ctx:&Ctx,parts:impl IntoIterator<Item=Prose>)->Prose {
    const SHOWN:usize=14;
    let mut parts=parts.into_iter();
    let listed=Prose::join(parts.by_ref().take(SHOWN)," · ");
    match parts.count() {0=>listed,more=>listed.say(ctx.say_counted("codex-and-more",more,&[]))}
}

/// Prose as a sentence of its own: a capital first letter and a full stop.
fn sentence(mut prose:Prose)->Prose {
    if let Some(first)=prose.text.get(..1) {let upper=first.to_ascii_uppercase();prose.text.replace_range(..1,&upper);}
    if prose.text.is_empty()||prose.text.ends_with('.') {prose} else {prose.say(".")}
}

/// The effects reachable from a list, through whatever they nest.
pub(super) fn each_effect<'e>(effects:&'e [Effect],visit:&mut dyn FnMut(&'e Effect)) {
    for effect in effects {
        visit(effect);
        match effect {
            Effect::Damage(spec)=>each_effect(&spec.on_hit,visit),
            Effect::If {then,otherwise,..}=>{each_effect(then,visit);each_effect(otherwise,visit);},
            Effect::Repeat {effects,..}=>each_effect(effects,visit),
            _=>{},
        }
    }
}
fn any_effect(effects:&[Effect],test:impl Fn(&Effect)->bool)->bool {let mut found=false;each_effect(effects,&mut |effect|found|=test(effect));found}

impl<'a> Ctx<'a> {
    pub(super) fn pack(&self)->&'a BattlePack {&self.saved.battle}
    /// One of the pack's scales with what its figures count. Carried stress is counted
    /// against the most the fight rules' stress gauge holds.
    pub(super) fn scale(&self,name:ScaleName)->scales::Scale<'a> {
        let scale=scales::scale(&self.saved.content,name);
        match (name,self.pack().core.stress) {(ScaleName::Stress,Some(gauge))=>scale.of(self.pack().gauges[gauge.index()].max_base),_=>scale}
    }
    /// What a piece of equipment is called: its key as words. A key that only numbers a
    /// creature's weapons ("canal-leech-weapon-2") says nothing of the weapon, so it is told by
    /// what the weapon is, the family its blows belong to: "canal leech tail".
    fn equipment_name(&self,id:a2_battle::EquipmentId)->String {
        let pack=self.pack();let def=&pack.equipment[id.index()];
        let numbered=def.name.rsplit_once("-weapon-").filter(|(_,number)|!number.is_empty()&&number.bytes().all(|digit|digit.is_ascii_digit()));
        match (&def.kind,numbered) {
            (EquipKind::Weapon(weapon),Some((owner,_)))=>format!("{} {}",readable(owner),readable(&pack.families[weapon.family.index()].name)),
            // A key spells a possessive with a hyphen: "weaver-s-beech-staff" is the weaver's beech staff.
            _=>readable(&def.name).replace(" s ","'s "),
        }
    }
    /// The term's name as a word in a sentence: its key in the pack said as words, since
    /// that is the name the rules know it by. A technique with a proper name goes by it.
    pub(super) fn term_label(&self,term:Term)->String {
        let (pack,content)=(self.pack(),&self.saved.content);
        match term {
            Term::Rule(rule)=>match rule {
                Rule::Status(id)=>readable(&pack.statuses[id.index()].name),Rule::Wound(id)=>readable(&pack.wounds[id.index()].name),
                Rule::Part {body,part}=>readable(&pack.bodies[body.index()].parts[part.index()].name),
                Rule::Ability(id)=>self.saved.text.term(TermKind::Ability,id.0).and_then(|term|term.known.clone()).unwrap_or_else(||readable(&pack.abilities[id.index()].name)),
                Rule::Gauge(id)=>readable(&pack.gauges[id.index()].name),Rule::Stat(id)=>readable(&pack.stats[id.index()].name),
                Rule::Channel(id)=>readable(&pack.channels[id.index()].name),Rule::Family(id)=>readable(&pack.families[id.index()].name),
                Rule::Cue(id)=>readable(&pack.cues[id.index()].name),Rule::Attribute(id)=>readable(&pack.attributes[id.index()]),
                Rule::Capacity(id)=>readable(&pack.capacities[id.index()]),Rule::Stance(id)=>readable(&pack.stances[id.index()].name),
                Rule::Prosthetic(id)=>readable(&pack.prosthetics[id.index()].name),Rule::Fact(id)=>readable(&pack.facts[id.index()].name),
                Rule::Equipment(id)=>self.equipment_name(id),Rule::Species(id)=>readable(&pack.species[id.index()].name),
                Rule::Concept(concept)=>concept_name(concept).to_owned(),
            },
            Term::Consumable(id)=>readable(&pack.items[id.index()].name),Term::Doctrine(id)=>readable(&pack.doctrines[id.index()].name),Term::Body(id)=>readable(&pack.bodies[id.index()].name),
            Term::Skill(id)=>readable(&content.skills[id.index()].name),Term::Fact(id)=>readable(&content.facts[id.index()].name),Term::Career(id)=>readable(&content.careers[id.index()].name),
            Term::Pattern(id)=>readable(&content.patterns[id.index()].name),
            // What an author gave a title goes by it, and a scale by the quantity it reads.
            Term::Trait(id)=>content.traits[id.index()].title.clone(),Term::Background(id)=>content.backgrounds[id.index()].title.clone(),Term::WeaponType(id)=>content.weapon_types[id.index()].title.clone(),
            Term::Condition(id)=>content.conditions[id.index()].title.clone(),Term::Habit(id)=>content.habits[id.index()].title.clone(),Term::Scale(id)=>content.scales[id.index()].quantity.clone(),
            Term::Trap(kind)=>content.trap_kind(kind).map_or_else(||kind.name().to_owned(),|def|def.title.clone()),
            Term::PersonStat(stat)=>self.stat_name(stat),
            Term::Word(word)=>word_name(word).to_owned(),
        }
    }
    /// What the fight's telling calls something, when its words differ from the rules' name.
    fn told_as(&self,kind:TermKind,id:u16,name:&str)->Prose {
        match self.saved.text.term(kind,id) {Some(term) if term.text!=readable(name)=>Prose::new(format!("“{}”",term.text)),_=>Prose::default()}
    }
    pub(super) fn term_entry(&self,term:Term)->Entry {
        if let Term::Rule(Rule::Family(family))=term {return self.family_sheet(family);}
        if let Some(entry)=self.bestiary_entry(term) {return entry;}
        let told=self.explain(term);
        let mut facts=Facts::default();
        // Under the sheet it is folded into a term does not say what that sheet says: not what it comes with, the words the
        // fight tells it in, nor the thresholds every part of one body shares.
        let folded=self.fold_parent(term);
        let folded_under=folded.filter(|parent|!matches!(parent,Ref::Index(_)|Ref::Listing(_)));
        // What a folded term leaves unsaid is what every other says too: a basic action, a reach that is the weapon's, a stop by a stagger.
        let left_out=|label:&str,value:&Prose|match label {
            "Comes with"|"Told as"|"Wounded at"|"Crippled at"|"In the world"=>folded_under.is_some(),
            // A kind of combatant with a creature's sheet to link from is described there.
            "Described as"=>folded.is_none()&&matches!(term,Term::Rule(Rule::Species(_))),
            "Standing"=>folded.is_some()&&value.text=="Basic",
            "Reach"=>folded.is_some()&&matches!(value.text.as_str(),"the weapon's, own target"|"the weapon's, enemy target"),
            // Any action is stopped by a stagger in its startup unless it says otherwise.
            "Stopped by"=>folded.is_some()&&value.text=="being staggered during startup",
            _=>false,
        };
        for (label,value) in told.facts.iter().filter(|(label,value)|!left_out(label,value)) {facts=if *label=="Described as" {facts.described_as(self.prose(value))} else {facts.add(label,self.prose(value))};}
        if term==Term::Word(Word::Karma) {
            for row in &self.saved.content.chance_rules {facts=facts.add(readable(row.kind.name()),self.say_plain("codex-rule-per-thousand",&[("{lean}",(row.lean).to_string())]));}
        }
        let has_facts=told.facts.iter().any(|(label,value)|!left_out(label,value))||(term==Term::Word(Word::Karma)&&!self.saved.content.chance_rules.is_empty());
        let body=if has_facts {super::sheets::Blocks::default().lede(self.prose(&told.summary)).facts(facts,"wide")} else {super::sheets::Blocks::default().lede(self.prose(&told.summary))}.html(self.assets);
        // A term's tooltip is its lede, which the page's script reads from the sheet.
        let tip=if term==Term::Word(Word::Karma) {let mut lines=vec!["Good karma leans a draw toward the kinder outcome and bad karma against it; blows in a fight are never leaned.".to_owned()];lines.extend(self.saved.content.chance_rules.iter().map(|row|self.say_plain("codex-rule-at-most-per-thousand",&[("{name}",(readable(row.kind.name())).to_string()),("{lean}",(row.lean).to_string())])));lines.join(" ")} else {String::new()};
        Entry {kind:term.kind(),eyebrow:told.eyebrow,title:told.title,tip,body,attrs:format!("{}{}{}{}{}",self.data("size","narrow"),self.standing_attr(term),self.reference_status_attr(term),self.valence_attr(term),self.icon_attr(self.term_icon(term)))}
    }
    /// The picture of the world item a battle piece or draught is in a fight. A piece with no
    /// world counterpart, such as a creature's natural weapon, has none.
    fn term_icon(&self,term:Term)->Option<u16> {
        let links=&self.saved.world.links;
        let kind=match term {
            Term::Rule(Rule::Equipment(id))=>links.equipment.iter().position(|mirrored|*mirrored==Some(id)),
            Term::Consumable(id)=>links.consumables.iter().position(|mirrored|*mirrored==Some(id)),
            _=>None,
        };
        kind.and_then(|kind|self.saved.codex.item_icon(a2_base::ids::ItemKindId(kind as u16)))
    }

    /// A term of the rules as one line of a glossary's first screen: a few words on what it is, and its figures. A body part is the
    /// body it belongs to and what it does; a technique is its effect with its timing and cost; a trait is what it does and how
    /// many hold it. `tip` is the term's opening line as plain text and `lede` the same as markup, which is the note of any other:
    /// the markup keeps the links the line has. The note and the figures are markup.
    pub(super) fn glossary_row(&self,term:Term,tip:&str,lede:Option<&str>)->(String,String) {
        let (pack,content,saved)=(self.pack(),&self.saved.content,self.saved);
        // The first sentence of the opening line, or the second where the first only says what a trait is for.
        let opening=lede.map_or_else(||escape(tip),str::to_owned);
        let note=|text:&str|{
            let mut sentences=text.split(". ");
            let first=sentences.next().unwrap_or(text);
            let said=if first.starts_with("For ") {sentences.next().unwrap_or(first)} else {first};
            said.trim_end_matches('.').to_owned()
        };
        match term {
            Term::Rule(Rule::Part {body,part})=>{
                let (plan,def)=(&pack.bodies[body.index()],&pack.bodies[body.index()].parts[part.index()]);
                let weight:u32=plan.parts.iter().map(|other|u32::from(other.weight)).sum();
                let struck=u32::from(def.weight)*1000/weight.max(1);
                let mut said=vec![self.term_label(Term::Body(body))];
                if def.severable {said.push("severable".to_owned());}
                if let Some(parent)=def.parent {said.push(format!("attached to the {}",self.term_label(Term::Rule(Rule::Part {body,part:parent})).to_lowercase()));}
                // A part that gives the whole of a function is the usual part; one that gives a share of it is told by the share.
                let gives:Vec<String>=def.capacities.iter().filter(|(_,amount)|*amount<1000).map(|(capacity,amount)|format!("{} {}",self.term_label(Term::Rule(Rule::Capacity(*capacity))),percent(i64::from(*amount)))).collect();
                if !gives.is_empty() {said.push(format!("gives {}",gives.join(", ")));}
                (escape(&said.join(", ")),format!("integrity {} · {} of blows · vital {}",def.integrity,percent(i64::from(struck)),percent(i64::from(def.vital_share))))
            },
            Term::Rule(Rule::Ability(id))=>{
                let def=&pack.abilities[id.index()];
                let mut figures=vec![def.startup.to_string(),def.recovery.to_string()];
                if def.cooldown>0 {figures.push(def.cooldown.to_string());}
                let mut said=format!("{} ticks",figures.join(" · "));
                for (gauge,amount) in &def.costs {said.push_str(&format!(" · {amount} {}",self.mention(Rule::Gauge(*gauge))));}
                // A technique's effect as the rules word it runs long: its damage and what it does on a hit are said in the few words
                // a first screen has room for ("170% slash; bleeding 42 ticks").
                let mut effect=note(&opening);
                if let Some(first)=effect.get(..1).map(str::to_lowercase) {effect.replace_range(..1,&first);}
                for (long,short) in [(" weapon "," "),(" damage;",";"),("; on hit: applies ","; "),("; on hit: ","; "),("on hit: ",""),("the target ",""),(" for "," ")] {effect=effect.replace(long,short);}
                if let Some(trimmed)=effect.strip_suffix(" damage") {effect=trimmed.to_owned();}
                (effect,said)
            },
            Term::Trait(id) if content.traits[id.index()].family!=TraitFamily::Temperament=>{
                let def=&content.traits[id.index()];
                let holders=saved.world.players.iter().filter(|player|player.sheet.level(id)>0).count();
                let mut line=note(&opening);
                if let Some(first)=line.get(..1).map(str::to_lowercase) {line.replace_range(..1,&first);}
                if let Some(opposite)=def.opposite {line.push_str(&format!("; opposite of {}",escape(&content.traits[opposite.index()].title)));}
                (line,format!("{holders} of {}",saved.world.players.len()))
            },
            _=>(note(&opening),String::new()),
        }
    }

    fn rule(&self,rule:Rule)->Prose {self.the(rule)}
    /// The narration pack's own one-line account of a term, where its author wrote one.
    fn authored(&self,kind:TermKind,id:u16)->Option<Prose> {self.saved.text.term(kind,id).and_then(|term|term.note.as_deref()).map(Prose::new)}
    fn named_terms(&self)->&NamedTerms {
        self.names.get_or_init(||{
            let pack=self.pack();
            let mut all:Vec<Rule>=Vec::new();
            all.extend((0..pack.statuses.len()).map(|index|Rule::Status(StatusId(index as u16))));
            all.extend((0..pack.wounds.len()).map(|index|Rule::Wound(a2_battle::WoundId(index as u8))));
            all.extend((0..pack.gauges.len()).map(|index|Rule::Gauge(GaugeId(index as u8))));
            all.extend((0..pack.stats.len()).map(|index|Rule::Stat(StatId(index as u8))));
            let mut named:Vec<(String,Rule)>=all.into_iter().map(|rule|(self.term_label(Term::Rule(rule)).to_lowercase(),rule)).collect();
            named.sort();
            let shared:Vec<String>=named.windows(2).filter(|pair|pair[0].0==pair[1].0).map(|pair|pair[0].0.clone()).collect();
            named.retain(|(name,_)|!shared.contains(name)&&!PLAIN_WORDS.contains(&name.as_str()));
            let mut by_first:Vec<(String,Vec<(String,Rule)>)>=Vec::new();
            for (name,rule) in named {
                let first=name.split(' ').next().unwrap_or_default();
                if let Some((_,names))=by_first.last_mut().filter(|(word,_)|word==first) {names.push((name,rule));} else {by_first.push((first.to_owned(),vec![(name,rule)]));}
            }
            for (_,names) in &mut by_first {names.sort_by_key(|(name,_)|std::cmp::Reverse(name.len()));}
            NamedTerms {by_first}
        })
    }
    /// Text as markup with every name of a term in it a link, and the rest escaped. The entry
    /// being written does not link to itself.
    pub(super) fn naming(&self,text:&str)->String {
        let (names,writing)=(self.named_terms(),self.writing.get().and_then(|target|match target {Ref::Term(Term::Rule(rule))=>Some(rule),_=>None}));
        let lower=text.to_ascii_lowercase();
        let (mut out,mut at,mut from)=(String::new(),0,0);
        while from<text.len() {
            // What a telling calls something is quoted, and quoted words are its own.
            if text[from..].starts_with('“') {from=text[from..].find('”').map_or(text.len(),|end|from+end+'”'.len_utf8());continue;}
            let word_end=lower[from..].find(|letter:char|!letter.is_ascii_alphabetic()).map_or(text.len(),|end|from+end);
            let word=&lower[from..word_end];
            let found=if word.is_empty() {None} else {names.by_first.binary_search_by(|(first,_)|first.as_str().cmp(word)).ok().and_then(|at|names.by_first[at].1.iter().find(|(name,_)|{
                lower[from..].starts_with(name.as_str())&&!lower[from+name.len()..].starts_with(|letter:char|letter.is_ascii_alphabetic())
            }))};
            match found {
                Some((name,rule)) if Some(*rule)!=writing=>{
                    out.push_str(&escape(&text[at..from]));
                    out.push_str(&self.mention_as(*rule,&text[from..from+name.len()]));
                    at=from+name.len();from=at;
                },
                _=>{from=word_end.max(from+1);while from<text.len()&&!text.is_char_boundary(from) {from+=1;}},
            }
        }
        out.push_str(&escape(&text[at..]));out
    }
    fn list(&self,terms:impl IntoIterator<Item=Term>)->Prose {cut(self,terms.into_iter().map(|term|self.the(term)))}
    /// A template of the pack with each `{token}` filled by the prose that stands for it, so that what a token holds keeps its links.
    fn prose_of(&self,name:&str,mut parts:Vec<(&str,Prose)>)->Prose {
        let text=&self.saved.world.telling.template(name).unwrap_or_else(||panic!("missing template {name}")).text;
        let (mut out,mut rest)=(Prose::default(),text.as_str());
        while let Some(open)=rest.find('{') {
            let close=open+rest[open..].find('}').expect("a token closes");
            let token=&rest[open..=close];
            let at=parts.iter().position(|(known,_)|*known==token).unwrap_or_else(||panic!("unresolved token {token} in template {name}"));
            let filled=parts.swap_remove(at).1;
            // A template cannot know the sound of the word that is filled in after its "a".
            out=out.say(&a2_base::prose::agree_trailing(&rest[..open],&filled.text)).then(filled);
            rest=&rest[close+1..];
        }
        out.say(rest)
    }
    /// A number with its noun, in the pack's counted form for that noun: "1 tick", "3 ticks".
    fn count(&self,n:impl Into<i64>,noun:&str)->String {
        let n=n.into();
        format!("{}{}",if n<0 {"-"} else {""},self.say_counted(&format!("count-{}",noun.replace(' ',"-")),n.unsigned_abs(),&[]))
    }
    fn ticks(&self,n:u32)->String {self.count(n,"tick")}
    /// Reverse indexes describe other definitions without expanding the linked codex
    /// to every weapon and technique that shares a stat, gauge or tell.
    fn related(&self,terms:impl IntoIterator<Item=Term>)->Prose {cut(self,terms.into_iter().map(|term|Prose::new(self.term_label(term))))}
    /// A tag as a word. A namespaced tag (`treat:bleed`) is called by what follows the namespace.
    pub(super) fn tag(&self,tag:TagId)->String {let name=&self.pack().tags[tag.index()];readable(name.rsplit(':').next().unwrap_or(name))}
    fn tags(&self,tags:&[TagId])->String {tags.iter().map(|tag|self.tag(*tag)).collect::<Vec<_>>().join(", ")}
    fn modifier(&self,modifier:&Modifier)->Prose {
        let amount=match modifier.kind {ModKind::Flat=>format!(" {:+}",modifier.amount),ModKind::Stage=>format!(" {}{}",if modifier.amount<0 {"-"} else {"+"},self.count(modifier.amount.abs(),"stage")),ModKind::Permille=>format!(" {}",signed_percent(i64::from(modifier.amount)))};
        self.prose_of("codex-m",vec![("{stat}",self.rule(Rule::Stat(modifier.stat))),("{amount}",Prose::new(amount.trim_start())),("{stack}",Prose::new(if modifier.per_stack {self.say_plain("codex-m-per-stack",&[])} else {String::new()}))])
    }
    /// One change a condition or a trait makes to whoever carries it, in words: "tires
    /// 1.5% slower per grade". `step` is what the carrier counts it in, a condition's
    /// grade or a trait's level. A rate is kept in thousandths of the ordinary rate, so a
    /// flat amount on one and a scaling of one are the same share of it; a flat amount on
    /// a stat counted in points is that many points. The words that say which stat
    /// changed open that stat's own entry, where the rule that reads it is told.
    fn person_modifier(&self,modifier:&ModifierDef,step:&str)->Prose {
        let amount=i64::from(modifier.amount);
        let per=if modifier.per_level {self.say_plain("codex-pm-per",&[("{step}",step.to_owned())])} else {String::new()};
        let own=Term::PersonStat(modifier.stat);
        let said=match (modifier.stat,modifier.kind) {
            (Stat::Fight(attribute),kind)=>{
                self.prose_of("codex-pm-fight",vec![("{amount}",Prose::new(match kind {ModifierKind::Flat=>format!("{amount:+}"),ModifierKind::Scale=>signed_percent(amount)})),
                    ("{attribute}",self.fight_attribute(attribute).map_or_else(||Prose::new(attribute.name()),|rule|self.rule(rule))),("{fight}",Prose::default().name(own,self.say_plain("codex-pm-in-a-fight",&[])))])
            },
            (Stat::ShakenAt,ModifierKind::Flat)=>self.prose_of(if amount>0 {"codex-pm-shaken-later"} else {"codex-pm-shaken-sooner"},vec![("{nerve}",Prose::default().name(own,self.say_plain("codex-pm-nerve-shaken",&[]))),("{points}",Prose::new(self.count(amount.abs(),"point")))]),
            (stat,kind)=>{
                let (lead,more,less)=stat_words(stat);
                let lead=match stat {
                    Stat::HabitGain(habit)=>self.prose_of("codex-pm-lead-habit",vec![("{habit}",self.the(Term::Habit(habit))),("{lead}",Prose::default().name(own,lead))]),
                    Stat::ProficiencyGain(skill)=>self.prose_of("codex-pm-lead-skill",vec![("{lead}",Prose::default().name(own,lead)),("{skill}",self.the(Term::Skill(skill)))]),
                    Stat::FamilyGain(kind)=>self.prose_of("codex-pm-lead-family",vec![("{lead}",Prose::default().name(own,lead)),("{family}",Prose::default().name(Term::WeaponType(kind),self.term_label(Term::WeaponType(kind)).to_lowercase()))]),
                    _=>Prose::default().name(own,lead),
                };
                let by=if kind==ModifierKind::Flat&&counted_in_points(stat) {self.count(amount.abs(),"point")} else {percent(amount.abs())};
                let said=self.prose_of("codex-pm-change",vec![("{lead}",lead),("{by}",Prose::new(by)),("{direction}",Prose::new(if amount>0 {more} else {less}))]);
                match stat {
                    Stat::StressGainFrom(cause)=>said.then(self.prose_of("codex-pm-from",vec![("{cause}",Prose::new(stress_cause_name(&self.saved.content,cause)))])),
                    Stat::Speed(skill)=>said.then(self.prose_of("codex-pm-at",vec![("{skill}",self.the(Term::Skill(skill)))])),
                    _=>said,
                }
            },
        };
        said.say(per)
    }
    fn modifiers(&self,modifiers:&[Modifier])->Prose {Prose::join(modifiers.iter().map(|modifier|self.modifier(modifier)),", ")}
    fn quantity(&self,quantity:&Quantity)->Prose {
        match quantity {
            Quantity::Const(value)=>Prose::new(value.to_string()),
            Quantity::Stat(stat)=>self.rule(Rule::Stat(*stat)),
            Quantity::Gauge(gauge)=>self.rule(Rule::Gauge(*gauge)),
            Quantity::GaugeShare(gauge)=>self.rule(Rule::Gauge(*gauge)),
            Quantity::StatusStacks(status)=>self.prose_of("codex-q-stacks",vec![("{status}",self.rule(Rule::Status(*status)))]),
            Quantity::PartCondition(tag)=>self.prose_of("codex-q-part-condition",vec![("{tag}",Prose::new(self.tag(*tag)))]),
            Quantity::PartIntegrityShare(tag)=>self.prose_of("codex-q-part-integrity",vec![("{tag}",Prose::new(self.tag(*tag)))]),
            Quantity::Capacity(capacity)=>self.rule(Rule::Capacity(*capacity)),
            Quantity::Count(_)=>self.prose_of("codex-q-count",Vec::new()),
            Quantity::TicksSince(moment)=>self.prose_of("codex-q-ticks-since",vec![("{moment}",Prose::new(spaced(moment)))]),
            Quantity::KnownConfidence(fact)=>self.prose_of("codex-q-confidence",vec![("{fact}",self.rule(Rule::Fact(*fact)))]),
            Quantity::ThreatEta=>self.prose_of("codex-q-threat-eta",Vec::new()),
            Quantity::OfActor(inner)=>self.prose_of("codex-q-of-actor",vec![("{quantity}",self.quantity(inner))]),
            Quantity::Proficiency=>self.prose_of("codex-q-proficiency",vec![("{proficiency}",self.the(Word::Proficiency))]),
            Quantity::RetreatThreshold=>self.prose_of("codex-q-retreat",Vec::new()),
            Quantity::PotionThreshold=>self.prose_of("codex-q-potion",Vec::new()),
            Quantity::Threat=>self.prose_of("codex-q-threat",Vec::new()),
            Quantity::Distance=>self.prose_of("codex-q-distance",Vec::new()),
            Quantity::ThreatRead=>self.prose_of("codex-q-threat-read",Vec::new()),
            Quantity::Tide=>self.prose_of("codex-q-tide",Vec::new()),
            Quantity::WatchedRead=>self.prose_of("codex-q-watched-read",Vec::new()),
        }
    }
    /// One side of a comparison. A bare figure set against a share is thousandths of the
    /// whole, and set against proficiency it is a place on that scale.
    fn side(&self,quantity:&Quantity,against:&Quantity)->Prose {
        fn own(quantity:&Quantity)->&Quantity {match quantity {Quantity::OfActor(inner)=>own(inner),other=>other}}
        match (quantity,own(against)) {
            (Quantity::Const(value),Quantity::GaugeShare(_)|Quantity::PartIntegrityShare(_)|Quantity::Capacity(_)|Quantity::RetreatThreshold|Quantity::PotionThreshold)=>Prose::new(percent(i64::from(*value))),
            (Quantity::Const(value),Quantity::Proficiency)=>self.scaled(ScaleName::SkillProficiency,*value),
            _=>self.quantity(quantity),
        }
    }
    /// A line a rule draws on a scaled quantity: the scale's word for it, which opens the
    /// scale, with the figure beside it.
    fn scaled(&self,name:ScaleName,value:i32)->Prose {
        let reading=self.scale(name).read(value);let said=reading.threshold();
        Prose::default().name(Term::Scale(reading.scale().def.id),reading.word()).say(&said[reading.word().len()..])
    }
    fn predicate(&self,predicate:&Predicate)->Prose {
        let within=|bands:&u8|self.say_plain("codex-p-within",&[("{bands}",self.count(*bands,"band"))]);
        match predicate {
            Predicate::True=>Prose::default(),
            Predicate::Cmp(left,op,right)=>self.prose_of(match op {Op::Lt=>"codex-p-below",Op::Le=>"codex-p-at-most",Op::Eq=>"codex-p-exactly",Op::Ge=>"codex-p-at-least",Op::Gt=>"codex-p-above"},vec![("{left}",self.side(left,right)),("{right}",self.side(right,left))]),
            Predicate::HasTag(tag)=>Prose::new(self.tag(*tag)),
            Predicate::Not(inner)=>self.prose_of("codex-p-not",vec![("{predicate}",self.predicate(inner))]),
            Predicate::And(all)=>Prose::join(all.iter().map(|each|self.predicate(each)),&self.say_plain("codex-p-and",&[])),
            Predicate::Or(any)=>self.prose_of("codex-p-or",vec![("{predicates}",Prose::join(any.iter().map(|each|self.predicate(each)),&self.say_plain("codex-p-or-between",&[])))]),
            Predicate::Known(fact)=>self.prose_of("codex-p-knows",vec![("{fact}",self.rule(Rule::Fact(*fact)))]),
            Predicate::Exposed(tag)=>self.prose_of("codex-p-exposed",vec![("{tag}",Prose::new(tag.map_or(String::new(),|tag|self.say_plain("codex-p-exposed-tag",&[("{tag}",self.tag(tag))]))))]),
            Predicate::InRange(bands)=>self.prose_of("codex-p-in-range",vec![("{within}",Prose::new(within(bands)))]),
            Predicate::AbilityReady(ability)=>self.prose_of("codex-p-ready",vec![("{ability}",self.rule(Rule::Ability(*ability)))]),
            Predicate::Opening(bands)=>self.prose_of("codex-p-opening",vec![("{within}",Prose::new(within(bands)))]),
            Predicate::Believes(fact,value)=>self.prose_of("codex-p-believes",vec![("{fact}",self.rule(Rule::Fact(*fact))),("{value}",Prose::new(value.to_string()))]),
            Predicate::Expects(tag)=>self.prose_of("codex-p-expects",vec![("{tag}",Prose::new(self.tag(*tag)))]),
            Predicate::Leads=>self.prose_of("codex-p-leads",Vec::new()),
            Predicate::AllyShaken=>self.prose_of("codex-p-ally-shaken",Vec::new()),
            Predicate::AwaitingSwitch=>self.prose_of("codex-p-awaiting-switch",Vec::new()),
            Predicate::SwitchOpening=>self.prose_of("codex-p-switch-opening",Vec::new()),
        }
    }
    pub(super) fn effect(&self,effect:&Effect)->Prose {
        let pack=self.pack();
        let on=|who:&Who|Prose::new(if *who==Who::Actor {self.say_plain("codex-e-self",&[])} else {String::new()});
        let bands=|bands:&u8|Prose::new(self.count(*bands,"band"));
        let plain=|text:String|Prose::new(text);
        match effect {
            Effect::Damage(spec)=>{
                let power=plain(match spec.power {Power::Weapon=>self.say_plain("codex-e-power-weapon",&[("{share}",percent(i64::from(spec.scale)))]),Power::Fixed(power) if spec.scale==1000=>power.to_string(),Power::Fixed(power)=>self.say_plain("codex-e-power-share",&[("{share}",percent(i64::from(spec.scale))),("{power}",power.to_string())])});
                let mut said=match spec.channel {Some(channel)=>self.prose_of("codex-e-damage-channel",vec![("{power}",power),("{channel}",self.rule(Rule::Channel(channel)))]),None=>self.prose_of("codex-e-damage",vec![("{power}",power)])};
                if spec.accuracy!=0 {said=said.say(self.say_plain("codex-e-accuracy",&[("{accuracy}",format!("{:+}",spec.accuracy))]));}
                if spec.penetration!=0 {said=said.say(self.say_plain("codex-e-penetration",&[("{share}",percent(i64::from(spec.penetration)))]));}
                if spec.unavoidable {said=said.say(self.say_plain("codex-e-unavoidable",&[]));}
                if !spec.on_hit.is_empty() {said=said.then(self.prose_of("codex-e-on-hit",vec![("{effects}",self.effects(&spec.on_hit))]));}
                said
            },
            Effect::Gauge {gauge,amount,share,who}=>{
                // An amount given as a share is thousandths of the gauge's maximum.
                match amount {
                    Quantity::Const(value) if *share=>self.prose_of("codex-e-gauge-share",vec![("{share}",plain(signed_percent(i64::from(*value)))),("{gauge}",self.rule(Rule::Gauge(*gauge))),("{on}",on(who))]),
                    Quantity::Const(value)=>self.prose_of("codex-e-gauge-const",vec![("{value}",plain(format!("{value:+}"))),("{gauge}",self.rule(Rule::Gauge(*gauge))),("{on}",on(who))]),
                    other=>self.prose_of("codex-e-gauge-by",vec![("{gauge}",self.rule(Rule::Gauge(*gauge))),("{amount}",self.quantity(other)),("{thousandths}",plain(if *share {self.say_plain("codex-e-thousandths",&[])} else {String::new()})),("{on}",on(who))]),
                }
            },
            Effect::Strain {amount,who}=>self.prose_of("codex-e-strain",vec![("{amount}",plain(amount.to_string())),("{on}",on(who))]),
            Effect::Ease {amount,who}=>self.prose_of("codex-e-ease",vec![("{amount}",plain(amount.to_string())),("{on}",on(who))]),
            Effect::Switch=>self.prose_of("codex-e-switch",Vec::new()),
            Effect::Cover {ticks:lasting}=>self.prose_of("codex-e-cover",vec![("{ticks}",plain(self.ticks(*lasting)))]),
            Effect::Treat {class,who}=>self.prose_of("codex-e-treat",vec![("{class}",plain(self.tag(*class))),("{on}",on(who))]),
            Effect::ApplyStatus {status,ticks:lasting,stacks,who,..}=>self.prose_of("codex-e-apply",vec![("{status}",self.rule(Rule::Status(*status))),
                ("{stacks}",plain(if *stacks>1 {self.say_plain("codex-e-stacks",&[("{stacks}",stacks.to_string())])} else {String::new()})),
                ("{lasting}",plain(if *lasting>0 {self.say_plain("codex-e-for-ticks",&[("{ticks}",self.ticks(*lasting))])} else {String::new()})),("{on}",on(who))]),
            Effect::RemoveStatus {tag,who}=>self.prose_of("codex-e-remove",vec![("{tag}",plain(self.tag(*tag))),("{on}",on(who))]),
            Effect::Wound {wound,part}=>self.prose_of("codex-e-wound",vec![("{wound}",self.rule(Rule::Wound(*wound))),("{part}",plain(self.tag(*part)))]),
            Effect::Sever {part}=>self.prose_of("codex-e-sever",vec![("{part}",plain(self.tag(*part)))]),
            Effect::ShiftTime {ticks:shift,who}=>self.prose_of(if *shift>0 {"codex-e-delay"} else {"codex-e-hasten"},vec![("{ticks}",plain(self.ticks(shift.unsigned_abs()))),("{on}",on(who))]),
            Effect::Move {dir,bands:far,careful}=>self.prose_of(if *dir==MoveDir::Toward {"codex-e-move-closer"} else {"codex-e-move-away"},vec![("{bands}",bands(far)),("{careful}",plain(if *careful {self.say_plain("codex-e-carefully",&[])} else {String::new()}))]),
            Effect::Push {bands:far}=>self.prose_of("codex-e-push",vec![("{bands}",bands(far))]),
            Effect::Pull {bands:far}=>self.prose_of("codex-e-pull",vec![("{bands}",bands(far))]),
            Effect::Summon {species,count:many}=>self.prose_of("codex-e-summon",vec![("{count}",plain(many.to_string())),("{species}",self.rule(Rule::Species(*species)))]),
            Effect::Reveal {fact,..}=>self.prose_of("codex-e-reveal",vec![("{fact}",self.rule(Rule::Fact(*fact)))]),
            Effect::Trigger {ability}=>self.prose_of("codex-e-trigger",vec![("{ability}",self.rule(Rule::Ability(*ability)))]),
            Effect::If {when,then,otherwise}=>{
                let said=self.prose_of("codex-e-if",vec![("{when}",self.predicate(when)),("{then}",self.effects(then))]);
                if otherwise.is_empty() {said} else {said.then(self.prose_of("codex-e-otherwise",vec![("{effects}",self.effects(otherwise))]))}
            },
            Effect::Repeat {times,effects}=>self.prose_of("codex-e-repeat",vec![("{times}",plain(times.to_string())),("{effects}",self.effects(effects))]),
            Effect::Leave(how)=>self.prose_of(match how {Leave::Flee=>"codex-e-flee",Leave::Surrender=>"codex-e-surrender"},Vec::new()),
            Effect::Stabilize=>self.prose_of("codex-e-stabilize",Vec::new()),
            Effect::Protect {status,ticks:lasting}=>self.prose_of("codex-e-protect",vec![("{status}",self.rule(Rule::Status(*status))),("{ticks}",plain(self.ticks(*lasting)))]),
            Effect::Tempo=>self.prose_of("codex-e-tempo",Vec::new()),
            Effect::Rearm=>self.prose_of("codex-e-rearm",Vec::new()),
            Effect::Rouse {vitality}=>self.prose_of("codex-e-rouse",vec![("{vitality}",plain(vitality.to_string())),("{gauge}",self.rule(Rule::Gauge(pack.core.vitality)))]),
            Effect::Zone {state,present}=>self.prose_of(if *present {"codex-e-zone-leaves"} else {"codex-e-zone-clears"},vec![("{zone}",plain(pack.zone_tags.get(usize::from(*state)).map_or_else(||self.say_plain("codex-e-ground-state",&[]),|zone|readable(&zone.name))))]),
            Effect::Swap=>self.prose_of("codex-e-swap",Vec::new()),
            Effect::Warn=>self.prose_of("codex-e-warn",Vec::new()),
            Effect::Tell {share}=>self.prose_of("codex-e-tell",vec![("{share}",plain(percent(i64::from(*share))))]),
            Effect::ReportDefeat {share}=>self.prose_of("codex-e-report-defeat",vec![("{share}",plain(percent(i64::from(*share))))]),
            Effect::Visor {open}=>self.prose_of(if *open {"codex-e-visor-up"} else {"codex-e-visor-down"},Vec::new()),
            Effect::Draw {equipment}=>self.prose_of("codex-e-draw",vec![("{equipment}",plain(pack.equipment[equipment.index()].name.clone()))]),
            Effect::Order {part}=>self.prose_of("codex-e-order",vec![("{part}",plain(part.map_or(String::new(),|part|self.say_plain("codex-e-order-part",&[("{part}",self.tag(part))]))))]),
        }
    }
    pub(super) fn effects(&self,effects:&[Effect])->Prose {Prose::join(effects.iter().map(|effect|self.effect(effect)),"; ")}

    /// Everything in the pack that can put a status on someone, as terms, and the gauges
    /// and phases that hold it.
    fn causes(&self,status:StatusId)->Prose {
        let pack=self.pack();
        let applies=|effects:&[Effect]|any_effect(effects,|effect|matches!(effect,Effect::ApplyStatus {status:applied,..}|Effect::Protect {status:applied,..} if *applied==status));
        let mut causes:Vec<Prose>=Vec::new();
        let abilities:Vec<Term>=pack.abilities.iter().enumerate().filter(|(_,ability)|applies(&ability.effects)).map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect();
        if !abilities.is_empty() {causes.push(self.related(abilities));}
        for (index,gauge) in pack.gauges.iter().enumerate() {
            for threshold in gauge.thresholds.iter().filter(|threshold|threshold.status==status) {
                causes.push(Prose::new(self.term_label(Term::Rule(Rule::Gauge(GaugeId(index as u8))))).say(format!(" {} {}",if threshold.below {"below"} else {"at or above"},percent(i64::from(threshold.share)))));
            }
        }
        for (index,other) in pack.statuses.iter().enumerate() {
            if applies(&other.periodic)||other.triggers.iter().any(|(_,effects)|applies(effects)) {causes.push(Prose::new(self.term_label(Term::Rule(Rule::Status(StatusId(index as u16))))));}
        }
        for zone in pack.zone_tags.iter().filter(|zone|zone.status==Some(status)) {causes.push(Prose::new(format!("{} ground",readable(&zone.name))));}
        for boss in pack.bridge.iter().flat_map(|bridge|&bridge.bosses) {
            for phase in boss.phases.iter().filter(|phase|phase.status==Some(status)) {causes.push(Prose::new(self.term_label(Term::Rule(Rule::Species(boss.species)))).say(self.say_plain("codex-rule-below-vitality",&[("{below}",(percent(i64::from(phase.below))).to_string())])));}
        }
        if let Some(role)=status_role(pack,status) {causes.push(Prose::new(role));}
        Prose::join(causes," · ")
    }
    /// The techniques and actions that carry a tag, as terms.
    fn tagged(&self,tag:TagId)->Vec<Term> {
        self.pack().abilities.iter().enumerate().filter(|(_,ability)|ability.tags.contains(&tag)).map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect()
    }
    /// What grants an ability: the weapon families, pieces, kinds of creature and draughts it comes with.
    fn granted_by(&self,id:AbilityId)->Prose {
        let pack=self.pack();
        let mut from:Vec<Term>=pack.families.iter().enumerate().filter(|(_,family)|family.abilities.contains(&id)).map(|(index,_)|Term::Rule(Rule::Family(a2_battle::FamilyId(index as u8)))).collect();
        from.extend(pack.equipment.iter().enumerate().filter(|(_,piece)|piece.abilities.contains(&id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16)))));
        from.extend(pack.species.iter().enumerate().filter(|(_,species)|species.abilities.contains(&id)).map(|(index,_)|Term::Rule(Rule::Species(a2_battle::SpeciesId(index as u16)))));
        from.extend(pack.items.iter().enumerate().filter(|(_,item)|item.ability==id).map(|(index,_)|Term::Consumable(ItemRef(index as u16))));
        self.related(from)
    }
    fn ability_timing(&self,ability:&AbilityDef)->String {
        let mut timing=format!("{} startup",self.ticks(ability.startup));
        if ability.active>0 {timing.push_str(&format!(", {} active",ability.active));}
        timing.push_str(&format!(", {} recovery",ability.recovery));
        if ability.cooldown>0 {timing.push_str(&format!(", {} cooldown",ability.cooldown));}
        timing
    }

    fn explain(&self,term:Term)->Explained {
        let (pack,content,saved)=(self.pack(),&self.saved.content,self.saved);
        let title=proper_name(&self.term_label(term));
        match term {
            Term::Rule(Rule::Status(id))=>{
                let def=&pack.statuses[id.index()];
                let mut changes:Vec<Prose>=Vec::new();
                if !def.modifiers.is_empty() {changes.push(self.modifiers(&def.modifiers));}
                if def.helpless {changes.push(Prose::new("cannot defend"));}
                if def.no_act {changes.push(Prose::new("cannot act"));}
                if def.no_move {changes.push(Prose::new("cannot move"));}
                if def.open {changes.push(Prose::new(self.say_plain("codex-rule-precise-hits-land-easier-against",&[("{open_crit_shift}",(pack.rules.open_crit_shift).to_string())])));}
                if !def.seals.is_empty() {changes.push(Prose::new(format!("no {} actions",self.tags(&def.seals))));}
                if let Some(guard)=def.defend {
                    let (concept,verb)=if guard.kind==GuardKind::Block {(Concept::Block,"blocks")} else {(Concept::Parry,"parries")};
                    changes.push(Prose::default().name(Rule::Concept(concept),verb).say(self.say_plain("codex-rule-incoming-blows-at-guard",&[("{bonus}",format!("{:+}",guard.bonus))])));
                }
                for bias in &def.bias {changes.push(Prose::new(match bias {Bias::Compel(intent)=>self.say_plain("codex-rule-only-actions",&[("{intent}",(spaced(intent)).to_string())]),Bias::Forbid(intent)=>format!("no {} actions",spaced(intent)),Bias::Fixate=>"must attack whoever caused it".to_owned(),Bias::Confuse=>"may target either side".to_owned()}));}
                let effect=Prose::join(changes,"; ");
                let periodic=if def.periodic.is_empty() {Prose::default()} else {Prose::new(format!("every {}: ",self.ticks(def.interval))).then(self.effects(&def.periodic))};
                let triggers=Prose::join(def.triggers.iter().map(|(on,effects)|Prose::new(format!("on {}: ",spaced(on))).then(self.effects(effects))),"; ");
                // An authored line is the lede and the derived effects are rows under it; with
                // none, the effects are the lede, since the lede is also the tooltip.
                let authored=self.authored(TermKind::Status,id.0);
                let (summary,effect,periodic,triggers)=match authored {
                    Some(note)=>(note,effect,periodic,triggers),
                    None=>{
                        let said=Prose::join([effect,periodic,triggers].into_iter().filter(|part|!part.is_empty()).map(sentence)," ");
                        (if said.is_empty() {Prose::new("No effect of its own.")} else {said},Prose::default(),Prose::default(),Prose::default())
                    },
                };
                let causes=self.causes(id);
                let mut ends:Vec<Prose>=Vec::new();
                if !def.treat_tags.is_empty() {ends.push(Prose::new(format!("treating {}",self.tags(&def.treat_tags))));}
                let removers:Vec<Term>=pack.abilities.iter().enumerate().filter(|(_,ability)|any_effect(&ability.effects,|effect|matches!(effect,Effect::RemoveStatus {tag,..} if def.tags.contains(tag))||matches!(effect,Effect::Treat {class,..} if def.treat_tags.contains(class))))
                    .map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect();
                if !removers.is_empty() {ends.push(self.related(removers));}
                if pack.gauges.iter().any(|gauge|gauge.thresholds.iter().any(|threshold|threshold.status==id)) {ends.push(Prose::new(self.say_plain("codex-rule-its-gauge-recovering-past-the",&[("{threshold_slack}",(percent(i64::from(pack.rules.threshold_slack))).to_string())])));}
                Explained::new("Status effect",title,summary).fact("Told as",self.told_as(TermKind::Status,id.0,&def.name))
                    .fact("Effect",effect).fact("Periodic",periodic)
                    .fact("Duration",Prose::new(if def.duration>0 {self.ticks(def.duration)} else {"until removed".to_owned()}))
                    .fact("Reapplied",Prose::new(match def.stacking {Stacking::Refresh if def.duration==0=>String::new(),Stacking::Refresh=>"duration resets".to_owned(),Stacking::Add=>format!("stacks, up to {}",def.max_stacks.max(1)),Stacking::Replace=>"keeps the longer duration".to_owned()}))
                    .fact("Triggers",triggers)
                    .fact("Caused by",causes).fact("Removed by",Prose::join(ends," · "))
                    .fact("Immunity",Prose::new(if def.immunity>0 {self.say_plain("codex-rule-after-it-ends-against-control",&[("{immunity}",(self.ticks(def.immunity)).to_string())])} else {String::new()}))
                    .fact("After the fight",Prose::new(if def.lasting {"carried out of the fight"} else {""}))
            },
            Term::Rule(Rule::Wound(id))=>{
                let def=&pack.wounds[id.index()];
                let channels=Prose::join(def.channels.iter().map(|channel|self.rule(Rule::Channel(*channel)))," or ");
                let derived=Prose::new(self.say_plain("codex-rule-severity-wound",&[("{severity}",(def.severity).to_string())])).say(if channels.is_empty() {""} else {" from "}).then(channels).say(".");
                let part=if def.part_tags.is_empty() {"a part".to_owned()} else {let tags=self.tags(&def.part_tags);format!("{}{tags} part",a2_base::prose::agree_trailing("a ",&super::works::spoken(&tags)))};
                let bleeding=if def.bleed==0 {String::new()} else if def.clots==0 {self.say_plain("codex-rule-blood-per-upkeep-until-treated",&[("{bleed}",(def.bleed).to_string())])} else {self.say_plain("codex-rule-blood-per-upkeep-for",&[("{bleed}",(def.bleed).to_string()),("{upkeep}",(self.count(def.clots,"upkeep")).to_string())])};
                let healing=if def.permanent {"never".to_owned()} else {format!("{}{}",self.count(def.heal_days,"day"),if def.needs_treatment {format!(" once treated; {} as long untreated",times(i64::from(pack.bridge.as_ref().map_or(1000,|bridge|bridge.untreated_heal))))} else {String::new()})};
                Explained::new("Wound",title,self.authored(TermKind::Wound,u16::from(id.0)).unwrap_or(derived)).fact("Told as",self.told_as(TermKind::Wound,u16::from(id.0),&def.name))
                    .fact("Left by",Prose::new(self.say_plain("codex-rule-a-blow-deep-into",&[("{depth_max}",(percent_span(i64::from(def.depth_min),i64::from(def.depth_max))).to_string()),("{part}",(part).to_string())])))
                    .fact("Part penalty",Prose::new(if def.penalty>0 {self.say_plain("codex-rule-the-part-gives-less",&[("{penalty}",(percent(i64::from(def.penalty))).to_string())])} else {String::new()}))
                    .fact("Crippling",Prose::new(if def.cripples {"the part is crippled at best"} else {""}))
                    .fact("Bleeds",Prose::new(bleeding))
                    .fact("Pain",match pack.core.shock {Some(shock) if def.shock!=0=>Prose::new(format!("{:+} ",def.shock)).then(self.rule(Rule::Gauge(shock))),_=>Prose::default()})
                    .fact("Heals in",Prose::new(healing))
            },
            Term::Rule(Rule::Part {body,part})=>{
                let (plan,def)=(&pack.bodies[body.index()],&pack.bodies[body.index()].parts[part.index()]);
                let weight:u32=plan.parts.iter().map(|other|u32::from(other.weight)).sum();
                let struck=u32::from(def.weight)*1000/weight.max(1);
                let body_name=self.the(Term::Body(body));
                let summary=Prose::new(a2_base::prose::agree_trailing("Part of a ",&body_name.text)).then(body_name).say(" body.");
                Explained::new("Body part",title,summary).fact("Told as",self.told_as(TermKind::Part,def.name_tag.0,&def.name))
                    .fact("Integrity",Prose::default().name(Rule::Concept(Concept::Integrity),def.integrity.to_string()))
                    .fact("Hit chance",Prose::new(self.say_plain("codex-rule-of-blows-that-land",&[("{struck}",(percent(i64::from(struck))).to_string())])))
                    .fact("Vital",Prose::new(format!("{} to ",percent(i64::from(def.vital_share)))).then(self.rule(Rule::Gauge(pack.core.vitality))))
                    .fact("Wounded at",Prose::new(self.say_plain("codex-rule-integrity-lost",&[("{wounded_at}",(percent(i64::from(plan.wounded_at))).to_string())])))
                    .fact("Crippled at",Prose::new(self.say_plain("codex-rule-integrity-lost-2",&[("{crippled_at}",(percent(i64::from(plan.crippled_at))).to_string())])))
                    .fact("Severable",Prose::new(if def.severable {"yes"} else {""}))
                    .fact("Attached to",def.parent.map_or_else(Prose::default,|parent|self.rule(Rule::Part {body,part:parent})))
                    .fact("Gives",Prose::join(def.capacities.iter().map(|(capacity,amount)|self.rule(Rule::Capacity(*capacity)).say(format!(" {}",percent(i64::from(*amount)))))," · "))
                    .fact("Holds",Prose::new(def.slots.iter().map(|slot|readable(&pack.slots[slot.index()])).collect::<Vec<_>>().join(", ")))
            },
            Term::Rule(Rule::Ability(id))=>{
                let def=&pack.abilities[id.index()];let named=saved.text.term(TermKind::Ability,id.0);
                let technique=pack.families.iter().any(|family|family.abilities.contains(&id));
                let intents=def.intents.iter().map(spaced).collect::<Vec<_>>().join(" and ");
                let mut costs=Prose::join(def.costs.iter().map(|(gauge,amount)|Prose::new(format!("{amount} ")).then(self.rule(Rule::Gauge(*gauge)))),", ");
                if !costs.is_empty()&&def.overdraw {costs=costs.say("; what cannot be paid is added to recovery");}
                let effects=self.effects(&def.effects);
                // An authored line is the lede and what the technique does is a row under it;
                // with none, what it does is the lede, since the lede is also the tooltip.
                let (summary,effects)=match self.authored(TermKind::Ability,id.0) {
                    Some(note)=>(note,effects),
                    None if effects.is_empty()=>(Prose::new(if intents.is_empty() {"No effect of its own.".to_owned()} else {format!("Purpose: {intents}.")}),Prose::default()),
                    None=>(sentence(effects),Prose::default()),
                };
                let tells=Prose::join(def.telegraph.iter().map(|tell|Prose::new(format!("tick {}: ",tell.at)).then(self.rule(Rule::Cue(tell.cue))).say(" (").name(Rule::Concept(Concept::Specificity),"specificity").say(format!(" {})",tell.specificity)))," · ");
                let mut needs:Vec<Prose>=Vec::new();
                if def.hands>0 {needs.push(Prose::new(self.count(def.hands,"hand")));}
                if def.proficiency>0 {needs.push(self.scaled(ScaleName::SkillProficiency,def.proficiency).say(" ").then(self.the(Word::Proficiency)));}
                if def.requires!=Predicate::True {needs.push(self.predicate(&def.requires));}
                if def.target_requires!=Predicate::True {needs.push(Prose::new("target: ").then(self.predicate(&def.target_requires)));}
                let mut stopped:Vec<Prose>=Vec::new();
                if def.interrupt.by_stagger {stopped.push(match pack.core.staggered {Some(status)=>Prose::new("being ").then(self.rule(Rule::Status(status))).say(" during startup"),None=>Prose::new("a stagger during startup")});}
                if def.interrupt.by_damage {stopped.push(Prose::new("any damage during startup"));}
                // Where it stands is what its mentions are marked by, said here with the reason.
                let standing=saved.text.standing(pack,id);
                let tagged=|tag:Option<a2_battle::TagId>|tag.is_some_and(|tag|def.tags.contains(&tag));
                let ranks=saved.text.ranks;
                let why=match standing {
                    Standing::Ultimate=>"Ultimate",
                    Standing::Signature if tagged(ranks.heavy)=>"Signature (heavy blow)",
                    Standing::Signature if def.charges>0=>"Signature (limited uses)",
                    Standing::Signature=>"Signature (costs momentum)",
                    Standing::Skill if tagged(ranks.skill)=>"Skill (named technique)",
                    Standing::Skill if def.proficiency>0=>"Skill (needs proficiency)",
                    Standing::Skill=>"Skill (has a cooldown)",
                    Standing::Basic=>"Basic",
                };
                let eyebrow=match (technique,standing) {(false,_)=>"Action",(true,Standing::Basic)=>"Technique",(true,Standing::Skill)=>"Skill technique",(true,Standing::Signature)=>"Signature technique",(true,Standing::Ultimate)=>"Ultimate technique"};
                Explained::new(eyebrow,title,summary)
                    .fact("Effect",effects)
                    .fact("Timing",Prose::new(self.ability_timing(def))).fact("Cost",costs)
                    .fact("Standing",Prose::new(why))
                    .fact("Told as",match named {Some(named) if named.known.is_some()=>Prose::new(self.say_plain("codex-rule-when-not-recognized",&[("{text}",(named.text).to_string())])),Some(named)=>Prose::new(format!("“{}”",named.text)),None=>Prose::default()})
                    .fact("Reach",Prose::new(match def.reach {Some(reach)=>format!("{}, {} target",self.count(reach,"band"),spaced(def.target)),None=>self.say_plain("codex-rule-the-weapon-s-target",&[("{target}",(spaced(def.target)).to_string())])}))
                    .fact("Needs",Prose::join(needs,"; ")).fact("Tells",tells)
                    .fact("Stopped by",if stopped.is_empty() {Prose::default()} else {Prose::join(stopped," or ").say(if def.interrupt.refund {"; cost refunded"} else {""})})
                    .fact("Fires when",def.reaction.map_or_else(Prose::default,|reaction|Prose::new(format!("{}{}",spaced(reaction.on),reaction.tag.map_or(String::new(),|tag|format!(" by a {} action",self.tag(tag)))))))
                    .fact("Uses",Prose::new(if def.charges>0 {self.say_plain("codex-rule-per-fight",&[("{charges}",(def.charges).to_string())])} else {String::new()}))
                    .fact("Comes with",self.granted_by(id))
            },
            Term::Rule(Rule::Gauge(id))=>{
                let def=&pack.gauges[id.index()];
                let mut maximum=Prose::new(if def.max_base!=0||def.max_stat.is_none() {def.max_base.to_string()} else {String::new()});
                if let Some(stat)=def.max_stat {let joiner=if maximum.is_empty() {""} else {" + "};maximum=maximum.say(joiner).then(self.rule(Rule::Stat(stat)));}
                let mut drift=Prose::default();
                if def.regen!=0||def.regen_stat.is_some() {
                    drift=Prose::new(def.regen.abs().to_string());
                    if let Some(stat)=def.regen_stat {drift=drift.say(" + ").then(self.rule(Rule::Stat(stat)));}
                    drift=drift.say(self.say_plain("codex-rule-every-toward-of-maximum",&[("{upkeep_ticks}",(self.ticks(pack.rules.upkeep_ticks)).to_string()),("{rest}",(percent(i64::from(def.rest))).to_string())]));
                }
                let lines=Prose::join(def.thresholds.iter().map(|threshold|Prose::new(format!("{} {}: ",if threshold.below {"below"} else {"at or above"},percent(i64::from(threshold.share)))).then(self.rule(Rule::Status(threshold.status))))," · ");
                let summary=self.authored(TermKind::Gauge,u16::from(id.0)).unwrap_or_else(||Prose::new(gauge_role(pack,id).unwrap_or("A pool every combatant has in a fight.")));
                let spent:Vec<Term>=pack.abilities.iter().enumerate().filter(|(_,ability)|ability.costs.iter().any(|(gauge,_)|*gauge==id)).map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect();
                Explained::new("Gauge",title,summary).fact("Told as",self.told_as(TermKind::Gauge,u16::from(id.0),&def.name))
                    .fact("Maximum",maximum)
                    .fact("Starts",Prose::new(match def.start {1000=>"full".to_owned(),0=>"empty".to_owned(),share=>format!("at {}",percent(i64::from(share)))}))
                    .fact("Drifts",drift)
                    .fact("Thresholds",lines)
                    .fact("Seen by others",Prose::new(match def.visibility {Visibility::Banded=>self.say_plain("codex-rule-in-coarse-bands",&[("{health_bands}",(pack.rules.health_bands).to_string())]),Visibility::Hidden=>"hidden".to_owned()}))
                    .fact("After the fight",Prose::new(if def.persistent {"carried out of the fight"} else {""})).fact("Spent by",self.related(spent))
            },
            Term::Rule(Rule::Stat(id))=>{
                let def=&pack.stats[id.index()];
                let terms=Prose::join(def.terms.iter().map(|term|match term.source {StatSource::Attribute(attribute)=>self.rule(Rule::Attribute(attribute)),StatSource::Stat(stat)=>self.rule(Rule::Stat(stat))}.say(format!(" × {}",scales::factor(i64::from(term.permille)))))," + ");
                let mut formula=if def.base!=0||terms.is_empty() {Prose::new(def.base.to_string())} else {Prose::default()};
                if !terms.is_empty() {let joiner=if formula.is_empty() {""} else {" + "};formula=formula.say(joiner).then(terms);}
                if !def.scale_by.is_empty() {formula=formula.say(", × ").then(self.list(def.scale_by.iter().map(|capacity|Term::Rule(Rule::Capacity(*capacity)))));}
                // A bound at the edge of what a stat can hold is no bound an author set.
                let unbounded=|bound:i32|bound.unsigned_abs()>=1<<28;
                let range=match (unbounded(def.min),unbounded(def.max)) {(true,true)=>String::new(),(false,true)=>format!("{} or more",def.min),(true,false)=>format!("{} or less",def.max),(false,false)=>format!("{} to {}",def.min,def.max)};
                let mut changed:Vec<Term>=pack.statuses.iter().enumerate().filter(|(_,status)|status.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Status(StatusId(index as u16)))).collect();
                changed.extend(pack.equipment.iter().enumerate().filter(|(_,piece)|piece.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16)))));
                changed.extend(pack.stances.iter().enumerate().filter(|(_,stance)|stance.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Stance(a2_battle::StanceId(index as u8)))));
                let mut feeds:Vec<Term>=pack.stats.iter().enumerate().filter(|(_,stat)|stat.terms.iter().any(|term|term.source==StatSource::Stat(id))).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8)))).collect();
                feeds.extend(pack.gauges.iter().enumerate().filter(|(_,gauge)|gauge.max_stat==Some(id)||gauge.regen_stat==Some(id)).map(|(index,_)|Term::Rule(Rule::Gauge(GaugeId(index as u8)))));
                let summary=Prose::new(stat_role(pack,id).unwrap_or("A derived combat stat."));
                Explained::new("Stat",title,summary)
                    .fact("Formula",formula).fact("Range",Prose::new(range))
                    .fact("Stages",if def.stage_cap>0 {Prose::new(format!("±{} per ",percent(i64::from(def.stage_step)))).name(Rule::Concept(Concept::Stage),"stage").say(format!(", up to ±{}",def.stage_cap))} else {Prose::default()})
                    .fact("Changed by",self.related(changed)).fact("Feeds",self.related(feeds))
            },
            Term::Rule(Rule::Channel(id))=>{
                let def=&pack.channels[id.index()];
                let summary=self.authored(TermKind::Channel,u16::from(id.0)).unwrap_or_else(||Prose::new(if def.elemental {"An elemental damage type."} else {"A damage type."}));
                let wounds=pack.wounds.iter().enumerate().filter(|(_,wound)|wound.channels.contains(&id)).map(|(index,_)|Term::Rule(Rule::Wound(a2_battle::WoundId(index as u8))));
                let weapons=pack.equipment.iter().enumerate().filter(|(_,piece)|matches!(&piece.kind,EquipKind::Weapon(weapon) if weapon.channel==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16))));
                let poise=match pack.core.poise {Some(poise)=>self.rule(Rule::Gauge(poise)),None=>Prose::new("poise")};
                Explained::new("Damage channel",title,summary).fact("Told as",self.told_as(TermKind::Channel,u16::from(id.0),&def.name))
                    .fact("Armor wear",Prose::new(self.say_plain("codex-rule-of-what-armor-absorbs",&[("{ablation}",(percent(i64::from(def.ablation))).to_string())])))
                    .fact("Through armor",Prose::new(self.say_plain("codex-rule-of-what-armor-absorbs-as",&[("{transfer}",(percent(i64::from(def.transfer))).to_string())])))
                    .fact("Stagger",Prose::new(self.say_plain("codex-rule-of-landed-force-comes-off",&[("{poise}",(percent(i64::from(def.poise))).to_string())])).then(poise))
                    .fact("Severs at",Prose::new(self.say_plain("codex-rule-of-a-part-s-integrity",&[("{sever_at}",(percent(i64::from(def.sever_at))).to_string())])))
                    .fact("Pain",match pack.core.shock {Some(shock)=>Prose::new(self.say_plain("codex-rule-of-damage-to-the-body",&[("{shock}",(percent(i64::from(def.shock))).to_string())])).then(self.rule(Rule::Gauge(shock))),None=>Prose::default()})
                    .fact("Wounds",self.list(wounds)).fact("Dealt by",self.related(weapons))
            },
            Term::Rule(Rule::Family(id))=>{
                let def=&pack.families[id.index()];
                let weapons:Vec<Term>=pack.equipment.iter().enumerate().filter(|(_,piece)|matches!(&piece.kind,EquipKind::Weapon(weapon) if weapon.family==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16)))).collect();
                let summary=Prose::new("Weapons that share techniques and ").then(self.the(Word::Proficiency)).say(".");
                Explained::new("Weapon family",title,summary).fact("Told as",self.told_as(TermKind::Family,u16::from(id.0),&def.name))
                    .fact("Learning",Prose::new(pack.bridge.as_ref().map_or(String::new(),|bridge|self.say_plain("codex-rule-each-action-teaches-of-the",&[("{use_gain}",(percent(i64::from(bridge.use_gain))).to_string())]))))
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability))))).fact("Weapons",self.related(weapons))
            },
            Term::Rule(Rule::Cue(id))=>{
                let shown:Vec<Prose>=pack.abilities.iter().enumerate().flat_map(|(index,ability)|ability.telegraph.iter().filter(|tell|tell.cue==id).map(move |tell|(index,tell)))
                    .map(|(index,tell)|Prose::new(self.term_label(Term::Rule(Rule::Ability(AbilityId(index as u16))))).say(self.say_plain("codex-rule-tick-specificity",&[("{at}",(tell.at).to_string()),("{specificity}",(tell.specificity).to_string())]))).collect();
                // What the telling says a watcher sees, and by which techniques it is shown: all a tell has to say, so its tooltip is its sheet.
                let quote=self.told_as(TermKind::Cue,id.0,&pack.cues[id.index()].name);
                let summary=if quote.is_empty() {Prose::new("What a watcher sees as a technique begins.")} else {quote}.say(" Shown by ").then(Prose::join(shown," · ")).say(".");
                Explained::new("Tell",title,summary)
            },
            Term::Rule(Rule::Attribute(id))=>{
                let feeds=pack.stats.iter().enumerate().filter(|(_,stat)|stat.terms.iter().any(|term|term.source==StatSource::Attribute(id))).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8))));
                let grows=pack.bridge.as_ref().and_then(|bridge|bridge.attributes.iter().find(|(attribute,_,_)|*attribute==id)).map_or(String::new(),|(_,base,per_level)|self.say_plain("codex-rule-per-level-past-the-first",&[("{base}",(base).to_string()),("{per_level}",(signed_percent(i64::from(*per_level))).to_string())]));
                let summary=Prose::new("A base attribute that stats are worked out from.");
                Explained::new("Attribute",title,summary).fact("Players",Prose::new(grows)).fact("Feeds",self.related(feeds))
            },
            Term::Rule(Rule::Capacity(id))=>{
                let scales=pack.stats.iter().enumerate().filter(|(_,stat)|stat.scale_by.contains(&id)).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8))));
                let summary=Prose::new(if pack.core.grip==Some(id) {"What holds a weapon. Supplied by body parts."} else if pack.core.mobility==Some(id) {"What moves a body. Supplied by body parts."} else {"A bodily function supplied by body parts."});
                Explained::new("Capacity",title,summary)
                    .fact("Wounded part",Prose::new(self.say_plain("codex-rule-gives-of-its-share",&[("{capacity_wounded}",(percent(i64::from(pack.rules.capacity_wounded))).to_string())])))
                    .fact("Crippled part",Prose::new(self.say_plain("codex-rule-gives-of-its-share-2",&[("{capacity_crippled}",(percent(i64::from(pack.rules.capacity_crippled))).to_string())])))
                    .fact("Scales",self.related(scales))
            },
            Term::Rule(Rule::Stance(id))=>{
                let def=&pack.stances[id.index()];
                Explained::new("Stance",title,if def.modifiers.is_empty() {Prose::new("No effect of its own.")} else {sentence(self.modifiers(&def.modifiers))})
            },
            Term::Rule(Rule::Prosthetic(id))=>{
                let def=&pack.prosthetics[id.index()];
                let gives=Prose::join(def.capacities.iter().map(|(capacity,share)|Prose::new(self.say_plain("codex-rule-of-the-part-s",&[("{share}",(percent(i64::from(*share))).to_string())])).then(self.rule(Rule::Capacity(*capacity)))),", ");
                Explained::new("Made part",title,Prose::new(self.say_plain("codex-rule-replaces-a-lost-part",&[("{part_tags}",(self.tags(&def.part_tags)).to_string())])))
                    .fact("Restores",gives)
                    .fact("Knocked off",Prose::new(self.say_plain("codex-rule-after-damage-equal-to-of",&[("{integrity}",(percent(i64::from(def.integrity))).to_string())])))
            },
            Term::Rule(Rule::Fact(id))=>{
                let def=&pack.facts[id.index()];
                let summary=Prose::new(if pack.core.signature==Some(id) {"Knowing a technique's look, so its tells read true."} else if pack.core.resists==Some(id) {"Knowing that a creature resists a damage type."} else {"Something known about an opponent."});
                Explained::new("Battle knowledge",title,summary).fact("Told as",self.told_as(TermKind::Fact,id.0,&def.name))
                    .fact("Learned",Prose::new("by watching, or from a briefing"))
                    .fact("Acted on",Prose::new(format!("at confidence {} of 255",pack.rules.known_confidence)))
                    .fact("Overrides",def.contradicts.map_or_else(Prose::default,|other|self.rule(Rule::Fact(other)).say(" held on hearsay, once seen firsthand")))
            },
            Term::Rule(Rule::Equipment(id))=>{
                let def=&pack.equipment[id.index()];
                let world=saved.world.links.equipment.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|kind|self.the(Ref::Kind(a2_base::ids::ItemKindId(kind as u16))));
                let told=match &def.kind {
                    EquipKind::Weapon(weapon)=>Explained::new(if def.natural {"Natural weapon"} else {"Weapon in a fight"},title,Prose::new(if def.natural {"A natural "} else {"A "}).then(self.rule(Rule::Family(weapon.family))).say(" weapon."))
                        .fact("Damage",Prose::new(format!("{} ",weapon.power)).then(self.rule(Rule::Channel(weapon.channel))))
                        .fact("Reach",Prose::new(self.count(weapon.reach,"band")))
                        .fact("Hands",Prose::new(if weapon.hands>0 {weapon.hands.to_string()} else {String::new()}))
                        .fact("Armor ignored",Prose::new(if weapon.penetration!=0 {percent(i64::from(weapon.penetration))} else {String::new()}))
                        .fact("Blocks",Prose::new(if weapon.block!=0 {weapon.block.to_string()} else {String::new()})),
                    EquipKind::Armor(armor)=>Explained::new("Armor in a fight",title,Prose::new("Armor worn over the body."))
                        .fact("Covers",Prose::new(armor.covers.iter().map(|(tag,share)|format!("{} parts {}",self.tag(*tag),percent(i64::from(*share)))).collect::<Vec<_>>().join(" · ")))
                        .fact("Stops",Prose::join(armor.protection.iter().map(|(channel,amount)|Prose::new(format!("{amount} ")).then(self.rule(Rule::Channel(*channel))))," · ")),
                };
                told.fact("Integrity",Prose::default().name(Rule::Concept(Concept::Integrity),def.integrity.to_string()))
                    .fact("Encumbrance",Prose::new(if def.encumbrance!=0 {self.say_plain("codex-rule-slows-its-bearer",&[("{encumbrance}",(percent(i64::from(def.encumbrance))).to_string())])} else {String::new()}))
                    .fact("Told as",self.told_as(TermKind::Equipment,id.0,&def.name)).fact("In the world",world)
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability))))).fact("While carried",self.modifiers(&def.modifiers))
            },
            Term::Rule(Rule::Species(id))=>{
                let def=&pack.species[id.index()];
                let summary=sentence(self.the(Term::Body(def.body)).say(" body, ").then(self.the(Term::Doctrine(def.doctrine))).say(" doctrine"));
                let world=saved.world.links.monsters.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|monster|self.the(Ref::Monster(a2_base::ids::MonsterId(monster as u16))));
                Explained::new("Kind of combatant",title,summary).fact("Told as",self.told_as(TermKind::Species,id.0,&def.name)).fact("In the world",world)
                    .fact("Attributes",Prose::join(def.attributes.iter().enumerate().map(|(index,value)|self.rule(Rule::Attribute(a2_battle::AttributeId(index as u8))).say(format!(" {value}")))," · "))
                    .fact("Part integrity",Prose::new(self.say_plain("codex-rule-of-the-body-plan-s",&[("{bulk}",(percent(i64::from(def.bulk))).to_string())])))
                    .fact("On defeat",Prose::new(if def.downed {"falls unconscious"} else {"dies"}))
                    .fact("Gauges",self.list(def.gauges.iter().map(|gauge|Term::Rule(Rule::Gauge(*gauge)))))
                    .fact("Gauge sizes",Prose::join(def.scales.iter().map(|(gauge,scale)|self.rule(Rule::Gauge(*gauge)).say(format!(" {}",percent(i64::from(*scale)))))," · "))
                    .fact("Natural weapons",self.list(def.equipment.iter().map(|piece|Term::Rule(Rule::Equipment(*piece))))).fact("Carries",self.list(def.loadout.iter().map(|piece|Term::Rule(Rule::Equipment(*piece)))))
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability)))))
            },
            Term::Rule(Rule::Concept(concept))=>Explained::new("Rule of the fight",title,self.concept(concept)),
            Term::Consumable(id)=>{
                let def=&pack.items[id.index()];let used=&pack.abilities[def.ability.index()];
                let summary=if used.effects.is_empty() {Prose::new("Used up in a fight.")} else {sentence(self.effects(&used.effects))};
                let world=saved.world.links.consumables.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|kind|self.the(Ref::Kind(a2_base::ids::ItemKindId(kind as u16))));
                Explained::new("Carried into a fight",title,summary).fact("Used by",self.rule(Rule::Ability(def.ability))).fact("Timing",Prose::new(self.ability_timing(used)))
                    .fact("Told as",self.told_as(TermKind::Item,id.0,&def.name)).fact("In the world",world)
            },
            Term::Doctrine(id)=>{
                let def=&pack.doctrines[id.index()];
                let weights=def.utility.iter().map(|(intent,weight)|format!("{} {}",spaced(intent),percent(i64::from(*weight)))).collect::<Vec<_>>().join(" · ");
                // A threshold of zero is never crossed; a combatant's own threshold comes first.
                let below=|share:i32|if share==0 {"never".to_owned()} else {self.say_plain("codex-rule-below-vitality-2",&[("{share}",(percent(i64::from(share))).to_string())])};
                let mut users:Vec<Term>=pack.species.iter().enumerate().filter(|(_,species)|species.doctrine==id).map(|(index,_)|Term::Rule(Rule::Species(a2_battle::SpeciesId(index as u16)))).collect();
                users.extend(pack.bridge.iter().flat_map(|bridge|&bridge.bosses).filter(|boss|boss.phases.iter().any(|phase|phase.doctrine==id)).map(|boss|Term::Rule(Rule::Species(boss.species))));
                let mut users_listed:Vec<Term>=Vec::new();
                for user in users {if !users_listed.contains(&user) {users_listed.push(user);}}
                Explained::new("Doctrine",title,Prose::new("How a combatant chooses its actions: its rules in order, then its heaviest intent.")).fact("Fought by",self.related(users_listed))
                    .fact("Rules",Prose::join(def.rules.iter().take(6).map(|rule|{
                        let when=self.predicate(&rule.when);
                        let does=match rule.ability {a2_battle::pack::AbilityRef::Id(ability)=>self.rule(Rule::Ability(ability)),a2_battle::pack::AbilityRef::Tag(tag)=>Prose::new(self.say_plain("codex-rule-any-action",&[("{value}",(self.tag(tag)).to_string())]))};
                        if when.is_empty() {does} else {when.say(": ").then(does)}
                    })," · ").say(if def.rules.len()>6 {self.say_plain("codex-rule-and-more",&[("{value}",(def.rules.len()-6).to_string())])} else {String::new()}))
                    .fact("Intents",Prose::new(weights))
                    .fact("Retreats",Prose::new(below(def.retreat_below))).fact("Drinks",Prose::new(below(def.potion_below)))
                    .fact("Boldness",Prose::new(if def.boldness>0 {self.say_plain("codex-rule-ignores-of-danger-to-itself",&[("{boldness}",(percent(i64::from(def.boldness))).to_string())])} else {String::new()}))
                    .fact("Mercy",Prose::new(if def.mercy {"accepts a surrender"} else {""}))
                    .fact("Targeting",Prose::new(if def.focus {"joins its allies' target"} else {""}))
            },
            Term::Body(id)=>{
                let def=&pack.bodies[id.index()];
                Explained::new("Body plan",title,Prose::new(format!("A body of {}.",self.count(def.parts.len() as i64,"part"))))
                    .fact("Wounded at",Prose::new(self.say_plain("codex-rule-of-a-part-s-integrity-2",&[("{wounded_at}",(percent(i64::from(def.wounded_at))).to_string())])))
                    .fact("Crippled at",Prose::new(self.say_plain("codex-rule-of-a-part-s-integrity-3",&[("{crippled_at}",(percent(i64::from(def.crippled_at))).to_string())])))
                    .fact("Engages",Prose::new(format!("{} at once",self.count(def.engage,"enemy"))))
                    .fact("Vital",// Said once here for every part of the body, so that each part need give only its share.
                        Prose::new("Each part's Vital share of the damage it takes also comes off ").then(self.rule(Rule::Gauge(pack.core.vitality))))
                    .fact("Parts",self.list((0..def.parts.len()).map(|part|Term::Rule(Rule::Part {body:id,part:PartId(part as u8)}))))
            },
            Term::Skill(id)=>{
                let careers=content.careers.iter().filter(|career|career.slot==Some(id)).map(|career|Term::Career(career.id));
                let holders=saved.world.players.iter().filter(|player|player.slots.contains(&Some(id))).count();
                let ladder=self.scale(ScaleName::SkillProficiency);
                let (least,most)=(ladder.read(i32::MIN),ladder.read(i32::MAX));
                let summary=Prose::new("Held in a ").then(self.the(Word::SkillSlot)).say(". ").name(Word::Proficiency,"Proficiency").say(" grows with use and is lost if the skill leaves its slot.");
                Explained::new("Skill",title,summary)
                    .fact("Proficiency",Prose::default().name(Term::Scale(ladder.def.id),least.short()).say(" to ").name(Term::Scale(ladder.def.id),most.short()))
                    .fact("Players",Prose::new(self.moment.count(&self.saved.world.telling,holders,saved.world.players.len(),"ended the run with it slotted","had it slotted")))
                    .fact("Slotted by",self.list(careers))
            },
            Term::Fact(id)=>{
                let def=&content.facts[id.index()];
                let about=def.args.iter().map(spaced).collect::<Vec<_>>().join(" and ");
                let about=if about.is_empty() {"the world at large".to_owned()} else {article(&about)};
                let summary=Prose::new("A ").then(self.the(Word::Belief)).say(match def.value {a2_content::FactType::Bool=>self.say_plain("codex-rule-true-or-false-about",&[("{about}",(about).to_string())]),other=>self.say_plain("codex-rule-about-the-of",&[("{other}",(spaced(other)).to_string()),("{about}",(about).to_string())])});
                let holders=saved.world.players.iter().filter(|player|player.beliefs.iter().any(|belief|belief.key.kind==id)).count();
                Explained::new("Kind of fact",title,summary)
                    .fact("Certainty",Prose::new(if def.decay_per_day>0 {self.say_plain("codex-rule-fades-a-day-unless-confirmed",&[("{decay_per_day}",(percent(i64::from(def.decay_per_day))).to_string())])} else {"does not fade".to_owned()}))
                    .fact("Secrecy",Prose::new(percent(i64::from(def.secrecy.get()))))
                    .fact("Spreads as news",Prose::new(percent(i64::from(def.news.get()))))
                    .fact("Price",Prose::new(if def.price>0 {format!("about {}",super::works::col(def.price))} else {String::new()}))
                    .fact("Held by",Prose::new(format!("{holders} of {} players {}",saved.world.players.len(),self.moment.when(&self.saved.world.telling))))
                    .fact("Lies",Prose::new(if def.lie_allowed {"can be told falsely"} else {"cannot be told falsely"}))
            },
            Term::Career(id)=>{
                let def=&content.careers[id.index()];
                let holders=saved.world.players.iter().filter(|player|player.mind.career.as_ref().is_some_and(|held|*held==id)).count();
                let goals=def.goals.iter().map(|(goal,weight)|format!("{} {}",readable(&content.goals[goal.index()].name),percent(i64::from(*weight)))).collect::<Vec<_>>().join(" · ");
                Explained::new("Career",title,Prose::new("A chosen way of getting by, which weights a player's goals."))
                    .fact("Goals",Prose::new(goals))
                    .fact("Skill slotted",def.slot.map_or_else(Prose::default,|skill|self.the(Term::Skill(skill))))
                    .fact("Players",Prose::new(self.moment.count(&self.saved.world.telling,holders,saved.world.players.len(),"ended the run in it","were in it")))
                    .fact("Left for",Prose::new(self.say_plain("codex-rule-a-career-scoring-better-on",&[("{career_margin}",(percent(i64::from(content.tuning.career_margin))).to_string()),("{career_reviews}",(content.tuning.career_reviews).to_string())])))
            },
            Term::Trait(id)=>{
                let def=&content.traits[id.index()];
                // What is true of every axis alike is said once, under the word for them all.
                if def.family==TraitFamily::Temperament {return self.axis(def);}
                let prices=(1..=5u8).map(|level|format!("{} {}",scales::numeral(level),def.cost(level).abs())).collect::<Vec<_>>().join(" · ");
                let (costs,refunds)=match def.weight.signum() {1=>(prices,String::new()),-1=>(String::new(),prices),_=>(String::new(),String::new())};
                let holders=saved.world.players.iter().filter(|player|player.sheet.level(id)>0).count();
                Explained::new(character::family_words(def.family).0,def.title.clone(),self.trait_summary(def)).fact("Levels",level_words(&def.levels))
                    .fact("Opposite",def.opposite.map_or_else(Prose::default,|opposite|self.the(Term::Trait(opposite)).say(" (nobody holds both)")))
                    .fact("Points cost",Prose::new(costs)).fact("Points back",Prose::new(refunds))
                    .fact("Comes with",self.list(content.backgrounds.iter().filter(|background|background.grants.iter().any(|(granted,_)|*granted==id)).map(|background|Term::Background(background.id))))
                    .fact("Held by",Prose::new(format!("{holders} of {} players",saved.world.players.len())))
                    .fact("Described as",Prose::new(&def.describe))
            },
            Term::Background(id)=>{
                let def=&content.backgrounds[id.index()];
                let lived=saved.world.players.iter().filter(|player|player.sheet.background==id).count();
                Explained::new("Background",def.title.clone(),sentence(Prose::new(character::first_line_of_all(def))))
                    .fact("Ages",Prose::new(if def.age_min==def.age_max {def.age_min.to_string()} else {format!("{} to {}",def.age_min,def.age_max)}))
                    .fact("Points cost",Prose::new(self.say_counted("codex-sheet-points",content.population.sheet_budget,&[("{cost}",def.cost.to_string())])))
                    .fact("Comes with",Prose::join(def.grants.iter().map(|(kind,level)|self.the(Term::Trait(*kind)).say(format!(" {}",scales::numeral(*level))))," · "))
                    .fact("Comfort foods",Prose::new(def.comfort_foods.iter().map(|dish|content.comfort_foods[dish.index()].as_str()).collect::<Vec<_>>().join(" · ")))
                    .fact("Players",Prose::new(format!("{lived} of {}",saved.world.players.len())))
            },
            Term::WeaponType(id)=>{
                let def=&content.weapon_types[id.index()];
                let aptitudes:Vec<&a2_content::TraitDef>=content.traits.iter().filter(|held|held.about==TraitAbout::Weapon(id)).collect();
                let apt=saved.world.players.iter().filter(|player|aptitudes.iter().any(|held|player.sheet.level(held.id)>0)).count();
                let family=saved.world.links.family_types.iter().position(|kind|*kind==Some(id)).map(|index|Rule::Family(a2_battle::FamilyId(index as u8)));
                Explained::new("Weapon type",def.title.clone(),Prose::new("A type of weapon. Each weapon is of one type, and an aptitude is for one."))
                    .fact("Aptitude",self.list(aptitudes.iter().map(|held|Term::Trait(held.id))))
                    .fact("Aptitude held by",Prose::new(format!("{apt} of {} players",saved.world.players.len())))
                    .fact("Weapons",Prose::join(content.items.iter().filter(|item|item.weapon_type==Some(id)).map(|item|self.the(Ref::Kind(item.id)))," · "))
                    .fact("Family in a fight",family.map_or_else(Prose::default,|family|self.rule(family)))
            },
            Term::Pattern(id)=>{
                let phases:Vec<Prose>=content.bosses.iter().filter(|boss|self.reached_boss(boss.id)).flat_map(|boss|boss.phases.iter().enumerate().filter(|(_,phase)|phase.pattern==id).map(move |(index,phase)|(boss,index,phase)))
                    .map(|(boss,index,phase)|self.the(Ref::Boss(boss.id)).say(if index==0 {" from the start".to_owned()} else {self.say_plain("codex-rule-below-health",&[("{get}",(percent(i64::from(phase.below_hp.get()))).to_string())])})).collect();
                let name=&content.patterns[id.index()].name;
                let looks=pack.bridge.iter().flat_map(|bridge|&bridge.bosses).flat_map(|boss|&boss.patterns).find(|(pattern,_)|pattern==name).map(|(_,tag)|self.tagged(*tag)).unwrap_or_default();
                let summary=Prose::new("How a ").then(self.the(Word::FloorBoss)).say(" fights in one ").name(Word::Phase,"phase").say(". A player who believes it recognizes its techniques on sight.");
                Explained::new("Boss pattern",title,summary).fact("Fought by",Prose::join(phases," · ")).fact("Techniques",self.list(looks))
            },
            Term::Condition(id)=>{
                let def=&content.conditions[id.index()];
                let mut fight=Prose::new(def.in_a_fight.as_deref().unwrap_or_default());
                if let Some(status)=saved.world.links.conditions.get(id.index()).copied().flatten() {
                    let lead=if fight.is_empty() {"Enters fights "} else {" Enters fights "};
                    fight=fight.say(lead).then(self.rule(Rule::Status(status))).say(if def.graded {", one stack per grade."} else {"."});
                }
                let craved=Prose::join(content.habits.iter().filter(|habit|habit.without==id).map(|habit|Prose::new("a day without ").then(self.the(Term::Habit(habit.id))).say(", once dependent"))," · ");
                Explained::new("Condition",def.title.clone(),Prose::new(&def.describe))
                    .fact("Duration",Prose::new(scales::duration(u32::from(def.lasts_minutes))))
                    .fact("Grades",Prose::new(if def.graded {format!("{} to {}",scales::numeral(1),scales::numeral(5))} else {String::new()}))
                    .fact("Slot",def.slot.map_or_else(Prose::default,|slot|Prose::new(self.say_plain("codex-rule-one-at-a-time",&[("{name}",(slot.name()).to_string())]))))
                    .fact("Effect",Prose::join(def.modifiers.iter().map(|modifier|self.person_modifier(modifier,"grade")),"; "))
                    .fact("In a fight",fight)
                    .fact("Becomes",def.then.map_or_else(Prose::default,|next|self.the(Term::Condition(next)).say(" when it ends")))
                    .fact("Follows",self.list(content.conditions.iter().filter(|other|other.then==Some(id)).map(|other|Term::Condition(other.id))))
                    .fact("Brought on by",craved)
            },
            Term::Trap(kind)=>{
                let rules=content.dungeon;
                let Some(def)=content.trap_kind(kind) else {return Explained::new("Trap",kind.name().to_owned(),Prose::new("Not set anywhere in this world."));};
                let set:Vec<&a2_content::TrapDef>=content.traps.iter().filter(|trap|trap.kind==kind&&self.reached_location(trap.location)).collect();
                let (sprung,spotted,disarmed)=set.iter().fold((0u32,0u32,0u32),|(sprung,spotted,disarmed),trap|{let state=saved.world.traps[trap.id.index()];(sprung+u32::from(state.sprung),spotted+u32::from(state.spotted),disarmed+u32::from(state.disarmed))});
                let searching=content.runtime.skill(a2_content::runtime::SkillName::Searching).map(Term::Skill);
                let reach=|said:&str|match searching {Some(skill)=>Prose::default().name(skill,said),None=>Prose::new(said)};
                let mut does=Vec::new();
                if def.harm>0 {does.push(Prose::new(self.say_plain("codex-rule-of-maximum-health",&[("{harm}",(percent(i64::from(def.harm))).to_string())])));}
                if def.fatigue>0 {does.push(Prose::new(format!("+{} fatigue",percent(i64::from(def.fatigue)))));}
                if let Some((part,wound))=&def.wound {does.push(Prose::new(self.say_plain("codex-rule-in-the-open-until-dressed",&[("{replace}",(wound.replace('-'," ")).to_string()),("{replace2}",(part.replace('-'," ")).to_string())])));}
                if let Some(condition)=def.condition {does.push(self.the(Term::Condition(condition)).say(format!(" for {}",scales::duration(u32::from(content.conditions[condition.index()].lasts_minutes)))));}
                if def.brings>0 {does.push(Prose::new(self.say_plain("codex-rule-of-the-place-s-creatures",&[("{group}",(self.count(u32::from(def.brings),"more group")).to_string())])));}
                Explained::new("Trap",def.title.clone(),Prose::new(&def.describe))
                    .fact("Sprung",if does.is_empty() {Prose::new("no effect")} else {Prose::join(does,"; ")})
                    .fact("Notice chance",Prose::new("the group's best ").then(reach("searching reach")).say(self.say_plain("codex-rule-walking-or-searching-less-the",&[("{notice_walking}",(rules.notice_walking).to_string()),("{notice_searching}",(rules.notice_searching).to_string())])))
                    .fact("Disarmed",if def.disarm==0 {Prose::new("never; once noticed it is walked round")} else {Prose::new("while searching, with ").then(reach("searching reach")).say(self.say_plain("codex-rule-for-noticed-while-walking-it",&[("{disarm}",(def.disarm).to_string()),("{rearm_minutes}",(scales::duration(rules.rearm_minutes)).to_string())]))})
                    .fact("Set in",if set.is_empty() {Prose::new("nowhere reached yet")} else {Prose::join(set.iter().map(|trap|self.the(Ref::Location(trap.location)).say(format!(" (difficulty {})",trap.difficulty))),", ")})
                    .fact("So far",Prose::new(self.say_plain("codex-rule-sprung-spotted-disarmed",&[("{sprung}",(sprung).to_string()),("{spotted}",(spotted).to_string()),("{disarmed}",(disarmed).to_string()),("{when}",(self.moment.when(&self.saved.world.telling)).to_string())])))
            },
            Term::Habit(id)=>{
                let def=&content.habits[id.index()];
                let holders=saved.world.players.iter().filter(|player|player.habits.iter().any(|known|known.kind==id)).count();
                Explained::new("Habit",def.title.clone(),Prose::new(&def.describe))
                    .fact("Each use",Prose::new(signed_percent(i64::from(def.gain_per_use))))
                    .fact("Each day",Prose::new(format!("-{}",percent(i64::from(def.fade_per_day)))))
                    .fact("Gone after",Prose::new(format!("{} without",self.count(def.dry_days_to_clear,"day"))))
                    .fact("Read on",self.the(Term::Scale(self.scale(ScaleName::Habit).def.id)))
                    .fact("Tolerance",Prose::new("from ").then(self.scaled(ScaleName::Habit,i32::from(def.tolerance_at))))
                    .fact("Dependence",Prose::new("from ").then(self.scaled(ScaleName::Habit,i32::from(def.dependence_at))).say("; a day without then causes ").then(self.the(Term::Condition(def.without))))
                    .fact("Held by",Prose::new(format!("{holders} of {} players {}",saved.world.players.len(),self.moment.when(&self.saved.world.telling))))
            },
            Term::Scale(id)=>{
                let def=&content.scales[id.index()];
                // A scale the rules ask for by name says what its figures count; any other is its rungs alone.
                let scale=ScaleName::ALL.iter().find(|name|content.runtime.scale(**name)==Some(id)).map_or(scales::Scale {def,measure:scales::Measure::Plain},|name|self.scale(*name));
                let mut explanation=Explained::new("Scale",title,Prose::new(&def.describe)).fact("Rungs",Prose::new(scale.ladder()));
                if content.runtime.scale(ScaleName::Stress)==Some(id) {
                    explanation=explanation.fact("Levels",Prose::new(content.nerve.levels.iter().enumerate().map(|(at,level)|format!("{}: {} from {}",scales::numeral((at+1) as u8),level.title,level.at)).collect::<Vec<_>>().join(" · ")))
                        .fact("Standing effects",Prose::join(content.nerve.levels.iter().enumerate().map(|(at,level)|Prose::new(format!("{}: ",scales::numeral((at+1) as u8))).then(Prose::join(level.modifiers.iter().map(|modifier|self.person_modifier(modifier,"level")),"; ")))," · "))
                        .fact("Crossings",Prose::new(self.say_plain("codex-rule-each-armed-crossing-draws-a",&[("{reprieve_minutes}",(content.nerve.reprieve_minutes).to_string())])))
                        .fact("Relief",Prose::new(self.say_plain("codex-rule-a-night-s-comfort-eases",&[("{comfort_eases}",(content.nerve.comfort_eases).to_string()),("{confide_eases}",(content.nerve.confide_eases).to_string()),("{camp_eases}",(content.nerve.camp_eases).to_string()),("{quiet_eases}",(content.nerve.quiet_eases).to_string())])));
                }
                explanation
            },
            Term::PersonStat(stat)=>{
                let (what,readers)=self.stat_rules(stat);
                let mut name=self.stat_name(stat);
                if let Some(first)=name.get(..1) {name=format!("{}{}",first.to_uppercase(),&name[1..]);}
                // How a stat is counted is its reader's to say, so one nothing reads is not counted at all.
                let unread=readers.is_empty();
                let base=if unread||matches!(stat,Stat::ShakenAt) {""} else if counted_in_points(stat) {"0 points"} else {"100%, never below 0%"};
                let adds=if unread {String::new()} else if matches!(stat,Stat::Fight(_)) {self.say_plain("codex-rule-changes-add-up-any-one",&[("{fight_attribute_step}",(content.world_physics.fight_attribute_step).to_string())])}
                    else if counted_in_points(stat) {String::new()} else {"percentages add: +10% and +10% make +20%".to_owned()};
                Explained::new("Person stat",name,Prose::new(what))
                    .fact("Base",Prose::new(base)).fact("Used for",Prose::join(readers," · ")).fact("Stacking",Prose::new(adds)).fact("Changed by",self.stat_changers(stat))
            },
            Term::Word(word)=>match word.family() {
                Some(TraitFamily::Temperament)=>self.temperament(),
                Some(family)=>self.family(family),
                None=>self.word(word,title),
            },
        }
    }

    /// The engine's own notions, with the numbers this pack gives them.
    fn concept(&self,concept:Concept)->Prose {
        let pack=self.pack();let rules=&pack.rules;
        let gauge=|gauge:Option<GaugeId>,word:&str|match gauge {Some(gauge)=>Prose::default().name(Rule::Gauge(gauge),word),None=>Prose::new(word)};
        match concept {
            Concept::Miss=>Prose::default().name(Rule::Concept(Concept::Margin),"Margin").say(self.say_plain("codex-rule-below-no-effect",&[("{graze_band}",(rules.graze_band).to_string())])),
            Concept::Graze=>Prose::default().name(Rule::Concept(Concept::Margin),"Margin").say(self.say_plain("codex-rule-from-to-below-lands-at",&[("{graze_band}",(rules.graze_band).to_string()),("{graze_damage}",(percent(i64::from(rules.graze_damage))).to_string())])),
            Concept::Hit=>Prose::default().name(Rule::Concept(Concept::Margin),"Margin").say(self.say_plain("codex-rule-from-to-below-lands-in",&[("{crit_margin}",(rules.crit_margin).to_string())])),
            Concept::Precise=>Prose::default().name(Rule::Concept(Concept::Margin),"Margin").say(self.say_plain("codex-rule-or-more-less-against-an",&[("{crit_margin}",(rules.crit_margin).to_string()),("{open_crit_shift}",(rules.open_crit_shift).to_string()),("{crit_coverage}",(percent(i64::from(rules.crit_coverage))).to_string()),("{precise_depth}",(times(i64::from(rules.precise_depth))).to_string())])),
            Concept::Block=>Prose::new("Stops a blow with a weapon or shield. Absorbs what the piece can stop, for ").then(gauge(pack.core.stamina,"stamina")).say(" and ").then(gauge(pack.core.poise,"poise")).say("."),
            Concept::Parry=>Prose::new("Turns a blow aside. On success the blow is spent and the parrier may answer; on failure it lands unguarded."),
            Concept::Sound=>Prose::new("An undamaged part: gives its full share."),
            Concept::Wounded=>Prose::new(self.say_plain("codex-rule-a-damaged-part-gives-of",&[("{capacity_wounded}",(percent(i64::from(rules.capacity_wounded))).to_string())])),
            Concept::Crippled=>Prose::new(self.say_plain("codex-rule-a-part-past-use-gives",&[("{capacity_crippled}",(percent(i64::from(rules.capacity_crippled))).to_string())])),
            Concept::Gone=>Prose::new("A part severed or destroyed, along with everything attached below it."),
            Concept::Severed=>Prose::new("A part cut off by a blow that reached its channel's severing share of the part's integrity. Permanent."),
            Concept::Death=>Prose::new(self.say_plain("codex-rule-out-of-the-fight-for",&[("{upkeep}",(self.count(rules.downed_upkeeps,"upkeep")).to_string())])),
            Concept::Timing=>Prose::new("How long an action took: its ticks scaled by rate, plus recovery for unpaid stamina."),
            Concept::Choice=>Prose::new("Why this action: the doctrine rule that fired, or the heaviest intent."),
            Concept::Stat=>Prose::new("A number behind the blow, with what went into it."),
            Concept::Reading=>Prose::new(self.say_plain("codex-rule-seeing-a-blow-coming-evasion",&[("{read_evasion}",format!("{:+}",rules.read_evasion)),("{read_slack}",(self.ticks(rules.read_slack)).to_string()),("{misread_evasion}",format!("{:+}",rules.misread_evasion))])),
            Concept::Margin=>Prose::new(self.say_plain("codex-rule-attack-defense-up-to-at",&[("{margin_spread}",(rules.margin_spread).to_string()),("{graze_band}",(rules.graze_band).to_string()),("{crit_margin}",(rules.crit_margin).to_string())])),
            Concept::Location=>Prose::new("Which part a blow lands on: drawn by part weights, tilted toward an aimed part."),
            Concept::Guard=>Prose::new("What a block or parry did to the blow before armor."),
            Concept::Armor=>Prose::new("What each armor piece over the spot stopped, outermost first, and the wear it took."),
            Concept::Barrier=>Prose::new("What a barrier absorbed before the body."),
            Concept::Damage=>Prose::new("Force that reached the body: damage to the part and to ").then(gauge(Some(pack.core.vitality),"vitality")).say("."),
            Concept::Wound=>Prose::new("Which wound a blow leaves: chosen by depth, among those its channel and the part allow."),
            Concept::Threshold=>Prose::new("A part crossing to a worse condition."),
            Concept::Capacity=>Prose::new("What the body can still do after the blow."),
            Concept::Tick=>Prose::new(self.say_plain("codex-rule-the-fight-s-unit-of",&[("{upkeep_ticks}",(self.ticks(rules.upkeep_ticks)).to_string())])),
            Concept::Integrity=>Prose::new("How much damage a part or piece of gear takes before it fails."),
            Concept::Severity=>Prose::new("How grave a wound is: 1 light, 2 serious, 3 grave."),
            Concept::Depth=>Prose::new(self.say_plain("codex-rule-a-blow-s-damage-as",&[("{precise_depth}",(times(i64::from(rules.precise_depth))).to_string())])),
            Concept::Specificity=>Prose::new(self.say_plain("codex-rule-how-much-a-tell-gives",&[("{join}",(self.pack().rules.read_thresholds.iter().map(i32::to_string).collect::<Vec<_>>().join(" / ")).to_string())])),
            Concept::Perturbation=>Prose::new(self.say_plain("codex-rule-the-random-part-of-a",&[("{margin_spread}",(rules.margin_spread).to_string())])),
            Concept::Posture=>Prose::new(self.say_plain("codex-rule-share-of-evasion-kept-when",&[("{evasion_startup}",(percent(i64::from(rules.evasion_startup))).to_string()),("{evasion_recovery}",(percent(i64::from(rules.evasion_recovery))).to_string())])),
            Concept::CalledShot=>Prose::new(self.say_plain("codex-rule-a-blow-aimed-at-a",&[("{aim_focus}",(percent(i64::from(rules.aim_focus))).to_string()),("{aim_penalty}",(rules.aim_penalty).to_string())])),
            Concept::Helpless=>Prose::new("Cannot avoid, guard or react. Blows meet no defense."),
            Concept::Coverage=>Prose::new(self.say_plain("codex-rule-chance-a-piece-of-armor",&[("{crit_coverage}",(percent(i64::from(rules.crit_coverage))).to_string())])),
            Concept::Protection=>Prose::new("How much force of a channel a piece of armor stops."),
            Concept::Stage=>Prose::new("A step up or down on a stat. Stages from all sources add, up to the stat's cap."),
            Concept::Exchange=>Prose::new("A run of the fight between two pauses."),
        }
    }

    /// Medicine's mechanics as rows, each with the pack's own numbers.
    fn medicine_word(&self,word:Word,title:String)->Explained {
        let (content,pack)=(&self.saved.content,self.pack());
        let rules=&content.medicine;
        if !rules.on() {return Explained::new("",title,Prose::new("Unused: this pack has no rules of medicine."));}
        let percent=|permille:u16|scales::percent(i64::from(permille));
        let list=|values:&[u16],of:&dyn Fn(u16)->String|values.iter().map(|value|of(*value)).collect::<Vec<_>>().join(" / ");
        let named=|condition:a2_base::ids::ConditionId|content.conditions[condition.index()].title.to_lowercase();
        let minutes=|condition:a2_base::ids::ConditionId|scales::duration(u32::from(content.conditions[condition.index()].lasts_minutes));
        let places=a2_content::CarePlace::ALL.iter().map(|place|format!("{} {:+}",match place {a2_content::CarePlace::Fight=>"in a fight",a2_content::CarePlace::Road=>"on the road",a2_content::CarePlace::Town=>"in a town",a2_content::CarePlace::Practice=>"at a medic's practice"},rules.place_points[*place as usize])).collect::<Vec<_>>().join(" · ");
        match word {
            Word::Dressing=>{
                let kits=rules.dressings.iter().map(|kit|format!("{} {}{}",content.items[kit.item.index()].name,kit.points,if kit.uses>1 {format!(" ({} uses)",kit.uses)} else {String::new()})).collect::<Vec<_>>().join(" · ");
                Explained::new("",title,Prose::new("A wound that broke the skin stays open until dressed. The dressing's quality, 1 to 5, sets how fast it heals and how likely it is to go bad."))
                    .fact("Quality",Prose::new(self.say_plain("codex-rule-per-points",&[("{quality_step}",(rules.quality_step).to_string())])))
                    .fact("Points: hand",Prose::new(self.say_plain("codex-rule-per-level-of-first-aid",&[("{hand_points}",(rules.hand_points).to_string())])))
                    .fact("Points: kit",Prose::new(self.say_plain("codex-rule-per-grade-above-plain-bare",&[("{kits}",(kits).to_string()),("{kit_per_grade}",format!("{:+}",rules.kit_per_grade))])))
                    .fact("Points: place",Prose::new(places))
                    .fact("Done by",Prose::new("a party's most practised hand, with its best kit"))
                    .fact("Healing time",Prose::new(self.say_plain("codex-rule-of-the-wound-s-days",&[("{mend_share}",(percent(rules.mend_share[0])).to_string()),("{share}",(list(&rules.mend_share[1..],&|share|percent(share))).to_string())])))
                    .fact("Redressing",Prose::new("can raise the quality, never lower it"))
                    .fact("See also",self.the(Word::Infection))
            }
            Word::Infection=>{
                let karma=content.chance_rule(a2_content::DrawKind::Infection).lean;
                let fouls=rules.fouls.iter().map(|foul|format!("{} ×{}",foul.word,scales::factor(i64::from(foul.share)))).collect::<Vec<_>>().join(" · ");
                let stages=rules.stages.iter().enumerate().map(|(at,stage)|self.say_plain("codex-rule-cured-by-a-dressing-of",&[("{stage}",(named(*stage)).to_string()),("{stage2}",(minutes(*stage)).to_string()),("{at}",(rules.cures_at[at]).to_string()),("{at2}",(percent(rules.throws_off[at])).to_string())])).collect::<Vec<_>>().join(", then ");
                Explained::new("",title,Prose::new("Each morning an open wound may go bad, by how well it is ").name(Word::Dressing,"dressed").say(". An infected wound does not close."))
                    .fact("Chance, undressed",Prose::new(self.say_plain("codex-rule-a-day-per-day-open",&[("{chance}",(scales::percent(i64::from(rules.chance[0]))).to_string()),("{rise}",(scales::percent(i64::from(rules.rise[0]))).to_string())])))
                    .fact("Chance, dressed",Prose::new(self.say_plain("codex-rule-a-day-per-day-at",&[("{chance}",(list(&rules.chance[1..],&|chance|scales::percent(i64::from(chance)))).to_string()),("{rise}",(list(&rules.rise[1..],&|rise|scales::percent(i64::from(rise)))).to_string())])))
                    .fact("By severity",Prose::new(self.say_plain("codex-rule-light-serious-grave-of-that",&[("{severity_share}",(percent(rules.severity_share[0])).to_string()),("{severity_share2}",(percent(rules.severity_share[1])).to_string()),("{severity_share3}",(percent(rules.severity_share[2])).to_string())])))
                    .fact("By cause",Prose::new(fouls))
                    .fact("Stages",Prose::new(stages))
                    .fact("Cures",Prose::new(self.say_plain("codex-rule-a-poultice-ends-a-town",&[("{stages}",(match rules.poultice_cures {1=>"the first stage".to_owned(),stages=>format!("the first {stages} stages")}).to_string())])))
                    .fact("Left to the end",Prose::new(self.say_plain("codex-rule-a-limb-wound-takes-the",&[("{rot_limb}",(percent(rules.rot_limb)).to_string())])))
                    .fact("Karma",Prose::new(self.say_plain("codex-rule-shifts-these-odds-by-up",&[("{karma}",(karma).to_string())])))
            }
            Word::BleedingOut=>{
                let human=pack.bridge.as_ref().map(|bridge|&pack.bodies[pack.species[bridge.player_species.index()].body.index()]);
                let blood=pack.core.blood.map_or(0,|blood|pack.gauges[blood.index()].max_base);
                Explained::new("",title,Prose::new("A severed part or a heavy wound that will not clot. Unbound after the fight, it kills when its time runs out."))
                    .fact("In a fight",Prose::new(self.say_plain("codex-rule-a-stump-loses-blood-per",&[("{stump_bleed}",(human.map_or(0,|body|body.stump_bleed)).to_string()),("{blood}",(blood).to_string())])))
                    .fact("After a fight",Prose::new(self.say_plain("codex-rule-bleeding-out-with-an-unbound",&[("{heavy_bleed}",(rules.heavy_bleed).to_string())])))
                    .fact("Time left",Prose::new(self.say_plain("codex-rule-at-full-blood-less-the",&[("{bleed_minutes}",(scales::duration(u32::from(rules.bleed_minutes))).to_string()),("{bleed_floor}",(scales::duration(u32::from(rules.bleed_floor))).to_string())])))
                    .fact("Stopped by",Prose::new("any ").name(Word::Dressing,"dressing").say(" begun in time: their own, a companion's, a medic's or a town healer's"))
                    .fact("A stump",Prose::new(self.say_counted("codex-stump-open",rules.close_days,&[])))
            }
            Word::PaidCare=>Explained::new("",title,Prose::new("Treatment bought from a town healer or a player medic."))
                .fact("Town healer",Prose::new(self.say_plain("codex-rule-in-every-town-and-village",&[("{town_quality}",(rules.town_quality).to_string())])))
                .fact("Healer's fees",Prose::new(self.say_plain("codex-rule-a-visit-to-stop-a",&[("{visit_fee}",(super::works::col(rules.visit_fee)).to_string()),("{staunch_fee}",(rules.staunch_fee).to_string()),("{fee}",(list(&rules.cure_fees,&|fee|fee.to_string())).to_string())])))
                .fact("Player medic",Prose::new(self.say_plain("codex-rule-needs-first-aid-slotted-at",&[("{max}",(rules.practice_level.max(1)).to_string()),("{practice_share}",(percent(rules.practice_share)).to_string())])))
                .fact("Medic's quality",Prose::new("their own hand and kit, plus the practice's place points. Unknown until someone is treated, then passed on by word")),
            Word::Foraging=>Explained::new("",title,Prose::new("Gathering herbs, mushrooms and honey off the path in a field, for remedies and medkits."))
                .fact("Yield",Prose::new(self.say_plain("codex-rule-per-hour-at-full-foraging",&[("{forage_per_hour}",(scales::factor(i64::from(rules.forage_per_hour))).to_string()),("{forage_skill}",(percent(rules.forage_skill)).to_string()),("{forage_aid}",(percent(rules.forage_aid)).to_string())])))
                .fact("Quality",Prose::new("set by the forager's skill"))
                .fact("Encounters",Prose::new(self.say_plain("codex-rule-of-a-hunter-s-in",&[("{forage_encounters}",(percent(rules.forage_encounters)).to_string())])))
                .fact("Hidden ways",Prose::new(self.say_plain("codex-rule-every-off-the-path-of",&[("{explore_minutes}",(scales::duration(u32::from(content.tuning.explore_minutes))).to_string()),("{forage_discovery}",(percent(rules.forage_discovery)).to_string())]))),
            _=>unreachable!("only medicine's words are told here"),
        }
    }
    /// The report's own vocabulary, with the numbers this run was played under.
    fn word(&self,word:Word,title:String)->Explained {
        let (saved,tuning,pack)=(self.saved,&self.saved.content.tuning,self.pack());
        let bridge=pack.bridge.as_ref();
        let summary=match word {
            Word::Level=>Prose::new(self.say_plain("codex-rule-the-first-level-costs",&[("{xp_first_level}",(tuning.xp_first_level).to_string())])).then(self.the(Word::Xp)).say(self.say_plain("codex-rule-each-following-cost-is-more",&[("{xp_growth}",(a2_analysis::scales::percent(i64::from(tuning.xp_growth)-1000)).to_string()),("{hp_per_level}",(tuning.hp_per_level).to_string())])),
            Word::Xp=>Prose::new(self.say_plain("codex-rule-experience-earned-by-winning-challenging",&[("{discovery_xp}",(tuning.discovery_xp).to_string()),("{xp_first_level}",(tuning.xp_first_level).to_string())])),
            Word::Rank=>Prose::new("Place among all players, living and dead, by total experience. Ties go to the lower player id."),
            Word::Col=>Prose::new(self.say_plain("codex-rule-money-everyone-starts-with",&[("{wallet}",(saved.content.population.wallet).to_string())])),
            Word::Karma=>Prose::new("The game's hidden judgment of a person's deeds; good and bad karma can lean eligible draws."),
            Word::Health=>Prose::new(self.say_plain("codex-rule-hit-points-outside-a-fight",&[("{hp_base}",(tuning.hp_base).to_string()),("{hp_per_level}",(tuning.hp_per_level).to_string())])),
            Word::Attack=>Prose::new("A weapon's strength outside a fight. With upgrades, it sets how good the weapon is in a fight."),
            Word::Defense=>Prose::new("Armor's strength outside a fight. In a fight, armor has coverage and protection instead."),
            Word::SkillSlot=>Prose::new("One of a player's two places for a skill. A skill taken out loses all its proficiency."),
            Word::Proficiency=>{
                let ladder=self.scale(ScaleName::SkillProficiency);
                Prose::new("Practice, on the ").then(self.the(Term::Scale(ladder.def.id))).say(self.say_plain("codex-rule-scale-grows-with-use-in",&[("{join}",(std::iter::once(ladder.def.below.as_str()).chain(ladder.def.rungs.iter().map(|rung|rung.word.as_str())).collect::<Vec<_>>().join(", ")).to_string()),("{proficiency}",(percent(i64::from(bridge.map_or(0,|bridge|bridge.proficiency)))).to_string())]))
            },
            Word::Belief=>Prose::new(self.say_plain("codex-rule-what-a-player-holds-true",&[("{belief_limit}",(tuning.belief_limit).to_string())])),
            Word::Durability=>Prose::new(self.say_plain("codex-rule-use-left-in-a-piece",&[("{wear}",(percent(i64::from(bridge.map_or(0,|bridge|bridge.wear)))).to_string())])),
            Word::Upgrade=>Prose::new(match saved.content.tempering(1) {Some(recipe)=>self.say_plain("codex-rule-forge-work-that-raises-a",&[("{minutes}",(recipe.minutes).to_string())]),None=>"Work that raises a weapon's plus; each plus adds attack. A try can fail.".to_owned()}),
            Word::Vendor=>Prose::new("A shop with a fixed stock. Buys anything at its lower price."),
            Word::Drops=>Prose::new(self.say_plain("codex-rule-what-a-creature-may-leave",&[("{lean}",(saved.content.chance_rule(a2_content::DrawKind::DropItem).lean).to_string())])),
            Word::SafeHaven=>Prose::new("A place with no attacks, where players rest, trade and meet."),
            Word::DangerousGround=>Prose::new("A place where creatures are met, by its encounter table."),
            Word::LevelBand=>Prose::new("The levels a place is meant for. Above it, little experience; below it, deaths."),
            Word::Phase=>Prose::new("A stretch of a boss fight, begun when the boss's health falls below a set share. It can change how the boss fights, call its guard or enrage it."),
            Word::AdvisedPower=>Prose::new("The combined strength lore advises against a boss. A belief, not a rule."),
            Word::LastBlow=>Prose::new("The blow credited with killing its target. A ").then(self.the(Word::FloorBoss)).say(" reward uses the boss's own killing blow, even if guards fall later."),
            Word::DamageDealt=>self.rule(Rule::Gauge(pack.core.vitality)).say(" a combatant took from others, by their blows and by the venom and bleeding those blows left on them, which the log tells as no blow of their own. Overkill is not counted."),
            Word::DamageTaken=>self.rule(Rule::Gauge(pack.core.vitality)).say(" blows took from a combatant."),
            Word::Outcome=>Prose::new("How a combatant left the fight: alive, down, dead, fled or yielded. Someone down lives only if tended."),
            Word::Kills=>Prose::new("Enemies felled by this combatant's blow."),
            Word::Side=>Prose::new("Who fought together: the party, or everything it met."),
            Word::Draughts=>Prose::new("Healing draughts carried into the fight."),
            Word::OldWounds=>Prose::new("Injuries from earlier fights persist until actual recovery. Permanent losses remain recorded."),
            Word::Commission=>Prose::new("A deal for an upgrade: the customer hands over the piece and materials, the smith tries the upgrade, returns it and is paid."),
            Word::FloorBoss=>{
                let asks=saved.content.floors.iter().filter_map(|floor|floor.boss).map(|boss|&saved.content.bosses[boss.index()]).map(|boss|self.say_plain("codex-rule-level-raid-of",&[("{name}",(boss.name).to_string()),("{raid_min_level}",(boss.raid_min_level).to_string()),("{raid_min_size}",(boss.raid_min_size).to_string())])).collect::<Vec<_>>().join(" · ");
                return Explained::new("",title,Prose::new("Its defeat clears the floor and opens the next. Beating the last one ends the run.")).fact("Requirements",Prose::new(asks));
            },
            Word::Party=>Prose::new("Players who travel and fight together and share what a fight earns."),
            Word::Dressing|Word::Infection|Word::BleedingOut|Word::PaidCare|Word::Foraging=>return self.medicine_word(word,title),
            Word::Temperament|Word::Gift|Word::Flaw|Word::Fear|Word::Aptitude|Word::Knack|Word::Appetite|Word::Keeping|Word::Lifestyle|Word::Innate=>unreachable!("a family of trait is told as a rule, with rows of its own"),
        };
        Explained::new("",title,summary)
    }

    // ── A person's stats, temperament and sheet, as rules ────────────────────
    // What the code does with each is worded by hand here, with the packs' numbers.

    fn fight_attribute(&self,attribute:FightAttribute)->Option<Rule> {
        self.pack().attributes.iter().position(|name|name==attribute.name()).map(|index|Rule::Attribute(a2_battle::AttributeId(index as u8)))
    }
    /// A person stat's name as a word in a sentence.
    fn stat_name(&self,stat:Stat)->String {
        let content=&self.saved.content;
        let skill=|id:SkillId|readable(&content.skills[id.index()].name);
        match stat {
            Stat::FatigueRate=>"fatigue rate".into(),Stat::RestRate=>"rest rate".into(),Stat::MendingRate=>"mending rate".into(),Stat::HpRecovery=>"health recovery".into(),
            Stat::StressGain=>"stress gain".into(),Stat::StressGainFrom(cause)=>self.say_plain("codex-rule-stress-from",&[("{cause}",(stress_cause_name(&self.saved.content,cause)).to_string())]),Stat::StressFade=>"stress fade".into(),Stat::Steadiness=>"steadiness".into(),Stat::ShakenAt=>"shaken threshold".into(),
            Stat::LeisureNeed=>"leisure need".into(),Stat::TrustGain=>"trust gain".into(),Stat::ProposalValue=>"proposal worth".into(),Stat::DutyWeight=>"promise weight".into(),Stat::PlainFood=>"plain food satisfaction".into(),Stat::WarmthGain=>"warmth gain".into(),Stat::Persuasion=>"persuasion".into(),Stat::ComfortNeed=>"comfort need".into(),
            Stat::Speed(id)=>format!("speed at {}",skill(id)),Stat::HabitGain(id)=>self.say_plain("codex-rule-habit-gain",&[("{to_lowercase}",(content.habits[id.index()].title.to_lowercase()).to_string())]),
            Stat::Fight(attribute)=>format!("{} in a fight",attribute.name()),Stat::XpGain=>"experience gain".into(),
            Stat::ProficiencyGain(id)=>format!("learning of {}",skill(id)),Stat::FamilyGain(id)=>self.say_plain("codex-rule-learning-of-the",&[("{to_lowercase}",(content.weapon_types[id.index()].title.to_lowercase()).to_string())]),
            Stat::Carry=>"carrying".into(),Stat::BeliefCapacity=>"belief capacity".into(),Stat::Haggle=>"haggling".into(),
            Stat::Reach(id)=>format!("reach of {}",skill(id)),Stat::Yield(id)=>format!("yield of {}",skill(id)),
            Stat::Enjoys(id)=>format!("enjoyment of {}",content.pastimes[id.index()].title.to_lowercase()),Stat::EnjoysFood(group)=>format!("enjoyment of {}",readable(group.name())),
            Stat::AlcoholTolerance=>"alcohol tolerance".into(),Stat::Notice=>"notice".into(),
        }
    }
    /// What one of a person's stats is, and every rule that reads it, each named and
    /// given the numbers this run's packs set for it. The stats are a closed set and
    /// their readers are code, so this table is kept by hand: whoever gives a stat a
    /// reader says so here, and until then its entry says that nothing reads it.
    fn stat_rules(&self,stat:Stat)->(String,Vec<Prose>) {
        let (content,tuning,pack)=(&self.saved.content,&self.saved.content.tuning,self.pack());
        let bridge=pack.bridge.as_ref();
        let named=|id:SkillId|readable(&content.skills[id.index()].name);
        let is=|id:SkillId,name:SkillName|content.runtime.skill(name)==Some(id);
        let share=|thousandths:u16|percent(i64::from(thousandths));
        let (what,readers):(String,Vec<String>)=match stat {
            Stat::FatigueRate=>("How fast activity tires a person.".into(),vec![self.say_plain("codex-rule-fatigue-per-hour-this-stat",&[("{hunt_fatigue}",(tuning.hunt_fatigue).to_string()),("{explore_fatigue}",(tuning.explore_fatigue).to_string()),("{travel_fatigue}",(tuning.travel_fatigue).to_string()),("{fatigue_penalty_at}",(tuning.emergency_fatigue.min(tuning.fatigue_penalty_at)).to_string()),("{fatigue_stamina}",(bridge.map_or(String::new(),|bridge|format!("; full fatigue costs {} of stamina in a fight",percent(i64::from(bridge.fatigue_stamina))))).to_string())])]),
            Stat::RestRate=>("How fast rest clears fatigue.".into(),vec![self.say_plain("codex-rule-an-hour-of-rest-clears",&[("{rest_fatigue_per_hour}",(tuning.rest_fatigue_per_hour).to_string())])]),
            Stat::HpRecovery=>("How fast rest restores health.".into(),vec![self.say_plain("codex-rule-of-rest-restores-full-health",&[("{rest_full_hp_minutes}",(scales::duration(u32::from(tuning.rest_full_hp_minutes))).to_string())])]),
            Stat::MendingRate=>("How fast wounds mend.".into(),std::iter::once(self.say_plain("codex-rule-daily-each-tended-wound-closes",&[("{MINUTES_PER_DAY}",(scales::duration(a2_base::time::MINUTES_PER_DAY/10)).to_string())]))
                .chain(bridge.filter(|bridge|bridge.convalesce>0).map(|bridge|self.say_plain("codex-rule-bed-rest-each-hour-takes",&[("{positive}",(scales::duration(u32::try_from(bridge.convalesce).expect("checked positive"))).to_string())]))).collect()),
            Stat::StressFade=>("How fast carried stress eases.".into(),bridge.map_or_else(Vec::new,|bridge|vec![self.say_plain("codex-rule-daily-stress-this-stat",&[("{max}",(bridge.stress_fade.max(0)).to_string())]),self.say_plain("codex-rule-bed-rest-stress-per-hour",&[("{max}",(bridge.convalesce_stress.max(0)).to_string())])])),
            Stat::StressGain=>("How strongly combat strain lands on a person.".into(),pack.core.stress.map_or_else(Vec::new,|gauge|vec![self.say_plain("codex-rule-each-accepted-combat-strain-this",&[("{max_base}",(pack.gauges[gauge.index()].max_base).to_string())])])),
            Stat::StressGainFrom(cause)=>(self.say_plain("codex-rule-how-much-stress-puts-on",&[("{cause}",(stress_cause_name(&self.saved.content,cause)).to_string())]),vec![self.say_plain("codex-rule-strain-from-this-stat-a",&[("{cause}",(stress_cause_name(content,cause)).to_string())])]),
            Stat::Steadiness=>("Points added to all five nerve thresholds.".into(),vec![self.say_plain("codex-rule-nerve-thresholds-shift-by-this",&[("{join}",(content.nerve.levels.iter().map(|level|level.at.to_string()).collect::<Vec<_>>().join(", ")).to_string())])]),
            Stat::ShakenAt=>("The carried stress at which a person is shaken.".into(),bridge.map_or_else(Vec::new,|bridge|vec![self.say_plain("codex-rule-at-or-above-this-by",&[("{stress_shaken}",(bridge.stress_shaken).to_string()),("{shaken_retreat}",(percent(i64::from(bridge.shaken_retreat))).to_string())])])),
            Stat::LeisureNeed=>("How much leisure a person needs.".into(),Vec::new()),
            Stat::TrustGain=>("How readily trust grows.".into(),vec!["trust gained from relationship rules × this stat".into()]),Stat::ProposalValue=>("How much an offer is worth to its recipient.".into(),vec!["an offer's worth to its recipient × this stat".into()]),Stat::DutyWeight=>("How much a promise weighs while strained.".into(),vec!["the worth of keeping a promise × this stat, from level II".into()]),Stat::PlainFood=>("How long a plain meal feeds its eater.".into(),vec!["a plain meal's duration × this stat".into()]),
            Stat::WarmthGain=>{
                let warming:Vec<&a2_content::RelRuleDef>=content.rel_rules.iter().filter(|rule|rule.affinity>0).collect();
                ("How readily a person warms to others.".into(),warming.iter().max_by_key(|rule|(rule.affinity,std::cmp::Reverse(rule.id))).map_or_else(Vec::new,|most|vec![self.say_plain("codex-rule-warmth-gained-toward-someone-this",&[("{relationship}",(self.count(warming.len() as i64,"relationship rule")).to_string()),("{affinity}",(most.affinity).to_string()),("{name}",(readable(&most.name)).to_string())])]))
            },
            Stat::Persuasion=>("How well a person puts a proposal.".into(),vec![self.say_plain("codex-rule-each-point-adds-to-the",&[("{persuasion_weight}",(tuning.persuasion_weight).to_string()),("{proposal_threshold}",(tuning.proposal_threshold).to_string())])]),
            Stat::ComfortNeed=>("How much comfort a person needs around them.".into(),Vec::new()),
            Stat::Speed(id)=>(self.say_plain("codex-rule-how-fast-work-at-goes",&[("{id}",(named(id)).to_string())]),if is(id,SkillName::Searching) {vec![self.say_plain("codex-rule-searching-a-field-takes-a",&[("{explore_minutes}",(scales::duration(u32::from(tuning.explore_minutes))).to_string()),("{dungeon_explore_minutes}",(scales::duration(u32::from(tuning.dungeon_explore_minutes))).to_string())])]} else {Vec::new()}),
            Stat::HabitGain(id)=>(self.say_plain("codex-rule-how-fast-takes-hold-with",&[("{to_lowercase}",(content.habits[id.index()].title.to_lowercase()).to_string())]),Vec::new()),
            Stat::Fight(attribute)=>(self.say_plain("codex-rule-points-added-to-for-a",&[("{name}",(attribute.name()).to_string())]),if self.fight_attribute(attribute).is_some()&&bridge.is_some() {vec!["added for the whole fight to the fighter's ".to_owned()]} else {Vec::new()}),
            Stat::XpGain=>("How fast a person gains experience.".into(),vec!["every experience award × this stat".into()]),
            Stat::ProficiencyGain(id)=>(self.say_plain("codex-rule-how-fast-practice-at-becomes",&[("{id}",(named(id)).to_string())]),
                if is(id,SkillName::Combat) {vec![self.say_plain("codex-rule-a-won-encounter-teaches-up",&[("{combat_skill_gain}",(share(tuning.combat_skill_gain)).to_string())])]}
                else if is(id,SkillName::Searching) {vec![self.say_plain("codex-rule-an-hour-hunting-or-exploring",&[("{searching_skill_gain}",(share(tuning.searching_skill_gain)).to_string())])]}
                else if is(id,SkillName::Smithing) {vec![self.say_plain("codex-rule-a-repair-teaches-of-the",&[("{smithing_skill_gain}",(share(tuning.smithing_skill_gain)).to_string()),("{time}",(self.count(tuning.smithing_success_gain_multiplier,"time")).to_string())])]}
                else {Vec::new()}),
            Stat::FamilyGain(id)=>(self.say_plain("codex-rule-how-fast-fighting-with-the",&[("{to_lowercase}",(content.weapon_types[id.index()].title.to_lowercase()).to_string())]),
                match bridge {Some(bridge) if self.saved.world.links.family_types.contains(&Some(id))=>vec![self.say_plain("codex-rule-each-action-in-a-fight",&[("{use_gain}",(percent(i64::from(bridge.use_gain))).to_string())])],_=>Vec::new()}),
            Stat::Carry=>("How much a person can carry.".into(),{
                let (rules,places)=(&content.apothecary,&content.household.places);
                if rules.pack_places==0 {Vec::new()} else {vec![self.say_plain("codex-rule-each-point-is-to-the",&[("{pack_per_carry}",(rules.pack_per_carry).to_string()),("{pack_places}",(rules.pack_places).to_string()),("{stack}",(places.stack).to_string()),("{remedy}",(places.remedy).to_string()),("{stock}",(places.stock).to_string()),("{parts}",(places.parts).to_string())])]}
            }),
            Stat::BeliefCapacity=>("How many beliefs a person can hold.".into(),vec![self.say_plain("codex-rule-each-point-is-beliefs-over",&[("{belief_capacity_step}",(tuning.belief_capacity_step).to_string()),("{belief_limit}",(tuning.belief_limit).to_string()),("{MAX_BELIEFS}",(MAX_BELIEFS).to_string())])]),
            Stat::Haggle=>("How well a person bargains with a vendor.".into(),vec![self.say_plain("codex-rule-each-point-takes-off-a",&[("{haggle_step}",(share(tuning.haggle_step)).to_string())])]),
            Stat::Reach(id)=>(self.say_plain("codex-rule-how-far-proficiency-at-reaches",&[("{id}",(named(id)).to_string())]),if is(id,SkillName::Searching) {vec!["proficiency (0 to 1000) × this stat, up to 1000. Chance to find a hidden way: 100% + 0.1% per point - 0.1% per point of its difficulty".to_owned()]} else {Vec::new()}),
            Stat::Yield(id)=>(self.say_plain("codex-rule-how-much-finds-or-makes",&[("{id}",(named(id)).to_string())]),Vec::new()),
            Stat::Enjoys(id)=>(self.say_plain("codex-rule-how-much-more-eases-a",&[("{to_lowercase}",(content.pastimes[id.index()].title.to_lowercase()).to_string())]),Vec::new()),
            Stat::EnjoysFood(group)=>(self.say_plain("codex-rule-how-much-more-a-dish",&[("{name}",(readable(group.name())).to_string())]),Vec::new()),
            Stat::AlcoholTolerance=>("How much drink it takes to get drunk.".into(),Vec::new()),
            Stat::Notice=>("Attention to quiet discoveries.".into(),vec!["an unhurried episode can reveal a moment once notice reaches its threshold".into()]),
        };
        let mut readers:Vec<Prose>=readers.into_iter().map(Prose::new).collect();
        // The attribute a fight stat moves is a term of the fight rules, and is linked as one.
        if let (Stat::Fight(attribute),Some(line))=(stat,readers.first_mut())&&let Some(rule)=self.fight_attribute(attribute) {*line=std::mem::take(line).then(self.rule(rule));}
        (what,readers)
    }
    /// Whether any rule reads a person stat under this run's packs.
    pub(super) fn stat_is_read(&self,stat:Stat)->bool {!self.stat_rules(stat).1.is_empty()}
    /// Everything in the pack that changes a person stat: each trait and condition with a
    /// modifier on it, and by how much.
    fn stat_changers(&self,stat:Stat)->Prose {
        let content=&self.saved.content;
        let by=|modifiers:&[ModifierDef],term:Term,step:&str|modifiers.iter().filter(|modifier|modifier.stat==stat).map(|modifier|self.the(term).say(format!(" {}{}",stat_amount(modifier),if modifier.per_level {format!(" per {step}")} else {String::new()}))).collect::<Vec<_>>();
        cut(self,content.traits.iter().flat_map(|def|by(&def.modifiers,Term::Trait(def.id),"level")).chain(content.conditions.iter().flat_map(|def|by(&def.modifiers,Term::Condition(def.id),"grade"))))
    }

    /// One of the pack's named curves, where the pack has it.
    fn curve(&self,name:CurveName)->Option<&'a Curve> {let content=&self.saved.content;content.runtime.curve(name).map(|id|&content.curves[id.index()].curve)}
    /// The rules of the code that read a temperament axis: each a labelled line with the
    /// numbers this run's packs give it. `low` and `high` are the words for the two ends,
    /// which stand at 0% and 100% along the axis. No pack says what the code does with an
    /// axis, so this table is kept by hand; what the pack itself weighs an axis by is
    /// derived beside it, in `axis_weights`.
    fn axis_rules(&self,axis:TraitName,low:&str,high:&str)->Vec<(&'static str,Prose)> {
        let (tuning,bridge)=(&self.saved.content.tuning,self.pack().bridge.as_ref());
        let ends=|at_low:String,at_high:String|self.say_plain("codex-rule-at-the-end-at-the",&[("{at_low}",(at_low).to_string()),("{low}",(low).to_string()),("{at_high}",(at_high).to_string()),("{high}",(high).to_string())]);
        let needed=self.say_plain("codex-rule-a-proposal-is-accepted-at",&[("{proposal_threshold}",(tuning.proposal_threshold).to_string())]);
        let worth=|points:i64|if points==0 {"nothing".to_owned()} else {points.to_string()};
        let mut rows:Vec<(&'static str,Prose)>=Vec::new();
        let mut row=|label:&'static str,text:String|rows.push((label,Prose::new(text)));
        match axis {
            TraitName::Boldness=>{
                if let Some(curve)=self.curve(CurveName::PolicyPotionByBoldness) {row("Draughts",self.say_plain("codex-rule-drinks-a-draught-in-a",&[("{eval}",(ends(percent(i64::from(curve.eval(0))),percent(i64::from(curve.eval(1000))))).to_string())]));}
                if let Some(curve)=self.curve(CurveName::PolicyRetreatByBoldness) {
                    row("Breaking off",self.say_plain("codex-rule-turns-back-after-an-encounter",&[("{eval}",(ends(percent(i64::from(curve.eval(0))),percent(i64::from(curve.eval(1000))))).to_string()),("{flee_share}",(bridge.map_or(String::new(),|bridge|if bridge.flee_share==1000 {"; leaves a fight at the same share".to_owned()} else {format!("; leaves a fight at {} of that",percent(i64::from(bridge.flee_share)))})).to_string())]));
                }
                if let Some(curve)=self.curve(CurveName::RiskLevelsByBoldness) {
                    let weighed=self.weighing_inputs(&[Input::BelievedFrontierDangerMinusRiskTolerance,Input::BelievedTrainingDangerMinusRiskTolerance]);
                    row("Danger accepted",self.say_plain("codex-rule-avoids-places-believed-more-than",&[("{level}",(stepped(curve,|levels|self.count(levels,"level"))).to_string()),("{weighed}",(if weighed.is_empty() {String::new()} else {format!(". Also weighed by: {weighed}")}).to_string())]));
                }
                let weighed=self.weighing_inputs(&[Input::BelievedZoneDangerMinusRiskTolerance]);
                if !weighed.is_empty() {row("Hunting grounds",self.say_plain("codex-rule-each-along-the-axis-cancels",&[("{weighed}",(weighed).to_string())]));}
                row("Raid sign-ups",self.say_plain("codex-rule-a-call-to-join-a",&[("{worth}",(ends(worth(1000),worth(0))).to_string()),("{needed}",(needed).to_string())]));
                rows.extend(self.offers_requiring(Requirement::Bold));
            },
            TraitName::Ambition=>{
                row("Raid sign-ups",self.say_plain("codex-rule-a-call-to-join-a-2",&[("{worth}",(ends(worth(0),worth(1000))).to_string()),("{needed}",(needed).to_string())]));
                if tuning.last_attack_envy_divisor>0 {row("Last blow",self.say_plain("codex-rule-warmth-toward-whoever-took-the",&[("{point}",(ends("nothing".into(),self.count(mul_div(1000,1,i64::from(tuning.last_attack_envy_divisor)),"point"))).to_string())]));}
            },
            TraitName::Curiosity=>{},
            TraitName::Greed=>{
                if let Some(curve)=self.curve(CurveName::ProposalCommercialByGreed) {row("Trades",self.say_plain("codex-rule-an-exchange-commission-or-escort",&[("{eval}",(ends(worth(i64::from(curve.eval(0))),worth(i64::from(curve.eval(1000))))).to_string()),("{needed}",(needed).to_string())]));}
                row("Parting with facts",self.say_plain("codex-rule-a-fact-given-away-in",&[("{ends}",(ends(percent(0),percent(1000))).to_string())]));
                if let Some(curve)=self.curve(CurveName::PolicyShareByGreed) {
                    let said=stepped(curve,|mode|match mode {0=>"anything".to_owned(),1=>"facts kept at secrecy under 30%".to_owned(),_=>"only reputations and deaths".to_owned()});
                    row("Tavern talk",self.say_plain("codex-rule-what-they-will-share",&[("{said}",(said).to_string())]));
                }
            },
            TraitName::Longing=>{},
            TraitName::Loyalty=>{
                let fades=|at:i64|match mul_div(i64::from(tuning.relationship_trust_decay),1000-at,1000) {0=>"nothing".to_owned(),points=>format!("{} a day",self.count(points,"point"))};
                let weight=i64::from(tuning.obligation_loyalty_weight);
                row("Promises",self.say_plain("codex-rule-keeping-a-commitment-is-worth",&[("{obligation_base}",(tuning.obligation_base).to_string()),("{weight}",(ends(worth(0),worth(weight))).to_string())]));
                row("Staying with a group",self.say_plain("codex-rule-staying-with-a-party-headed",&[("{weight}",(ends(worth(0),worth(weight))).to_string())]));
                row("Trust earned and lost",self.say_plain("codex-rule-trust-gained-from-what-someone",&[("{into}",(ends("the rule's amount".into(),"twice it".into())).to_string()),("{into2}",(ends("the rule's amount".into(),"nothing".into())).to_string())]));
                row("Trust fading",self.say_plain("codex-rule-trust-in-someone-not-met",&[("{fades}",(ends(fades(0),fades(1000))).to_string())]));
                rows.extend(self.offers_requiring(Requirement::Loyal));
            },
            TraitName::Sociability=>{
                if let Some(curve)=self.curve(CurveName::PolicyTalkBySociability) {row("Company",self.say_plain("codex-rule-how-many-people-they-talk",&[("{partners}",(stepped(curve,|partners|partners.to_string())).to_string())]));}
                row("Invitations",self.say_plain("codex-rule-an-offer-of-friendship-a",&[("{worth}",(ends(worth(0),worth(1000))).to_string()),("{needed}",(needed).to_string())]));
            },
            TraitName::Evil|TraitName::Selfless|TraitName::Vain|TraitName::LightFingered=>{},
        }
        rows
    }
    /// The offers a person makes only when far enough along an axis: those the pack requires it of.
    fn offers_requiring(&self,requirement:Requirement)->Option<(&'static str,Prose)> {
        let content=&self.saved.content;
        let names:Vec<Prose>=content.storylets.iter().filter(|def|{let known=content.runtime.storylet(def.id);known.requires.contains(&requirement)||known.roles.iter().any(|role|role.requires.contains(&requirement))}).map(|def|Prose::new(readable(&def.name))).collect();
        (!names.is_empty()).then(||("Offers made",Prose::new(self.say_plain("codex-rule-only-from-along-the-axis",&[("{offer_trait_threshold}",(percent(i64::from(content.tuning.offer_trait_threshold))).to_string())])).then(cut(self,names))))
    }
    /// The ways of working that weigh a consideration reading one of `inputs`, by name.
    fn weighing_inputs(&self,inputs:&[Input])->String {
        let content=&self.saved.content;
        let read=|id:a2_base::ids::ConsiderationId|inputs.contains(&content.runtime.input(id));
        cut(self,content.methods.iter().filter(|method|method.considerations.iter().any(|weighed|read(weighed.consideration))).map(|method|Prose::new(readable(&method.name)))).text
    }
    /// What the pack weighs a temperament axis by: every consideration whose input is the
    /// axis, with the careers, ways of working and offers that count it, for or against,
    /// and those it closes to anyone standing where its curve gives nothing.
    fn axis_weights(&self,axis:TraitId,low:&str,high:&str)->Vec<(&'static str,Prose)> {
        let (content,tuning)=(&self.saved.content,&self.saved.content.tuning);
        let about:Vec<&ConsiderationDef>=content.considerations.iter().filter(|consideration|content.runtime.input(consideration.id)==Input::Trait&&consideration.argument==Some(ConsiderationArgument::Trait(axis))).collect();
        // `users` gives who counts a consideration, or only who is gated by it.
        let row=|users:&dyn Fn(&ConsiderationDef,bool)->Vec<Prose>,margin:String|{
            let mut clauses:Vec<Prose>=Vec::new();
            for consideration in &about {
                let curve=&content.curves[consideration.curve.index()].curve;
                let (at_low,at_high)=(curve.eval(0),curve.eval(1000));
                let most=mul_div(i64::from(consideration.weight),i64::from(at_low.max(at_high)),1000);
                let counting=users(consideration,false);
                if !counting.is_empty()&&most!=0 {clauses.push(Prose::new(if at_high>=at_low {"toward "} else {"against "}).then(cut(self,counting)).say(self.say_plain("codex-rule-up-to-at-the-end",&[("{most}",format!("{:+}",most)),("{low}",(if at_high>=at_low {high} else {low}).to_string())])));}
                let gated=users(consideration,true);
                if !gated.is_empty() {clauses.push(Prose::new(self.say_plain("codex-rule-open-only",&[("{curve}",(open_where(curve)).to_string())])).then(cut(self,gated)));}
            }
            if clauses.is_empty() {Prose::default()} else {Prose::join(clauses,"; ").say(margin)}
        };
        let counts=|weighed:&[a2_content::WeightedConsideration],consideration:&ConsiderationDef,gated:bool|weighed.iter().any(|known|known.consideration==consideration.id&&(known.gate||!gated));
        [("Careers",row(&|consideration,gated|content.careers.iter().filter(|career|counts(&career.considerations,consideration,gated)).map(|career|self.the(Term::Career(career.id))).collect(),self.say_plain("codex-rule-a-career-is-left-for",&[("{career_margin}",(tuning.career_margin).to_string()),("{career_reviews}",(tuning.career_reviews).to_string())]))),
         ("Ways of working",row(&|consideration,gated|content.methods.iter().filter(|method|counts(&method.considerations,consideration,gated)).map(|method|Prose::new(readable(&method.name))).collect(),self.say_plain("codex-rule-work-in-hand-is-dropped",&[("{method_margin}",(tuning.method_margin).to_string())]))),
         ("Offers weighed",row(&|consideration,gated|content.storylets.iter().filter(|offer|counts(&offer.considerations,consideration,gated)).map(|offer|Prose::new(readable(&offer.name))).collect(),String::new()))]
            .into_iter().filter(|(_,value)|!value.is_empty()).collect()
    }
    /// Every line that tells what reads a temperament axis: the code's, then the pack's.
    fn axis_readers(&self,def:&TraitDef)->Vec<(&'static str,Prose)> {
        let content=&self.saved.content;
        let end=|names:&[String],plain:&str|names.last().cloned().unwrap_or_else(||plain.to_owned());
        let (low,high)=(end(&def.low,"low"),end(&def.levels,"high"));
        let mut rows=TraitName::ALL.iter().copied().find(|name|content.runtime.trait_kind(*name)==Some(def.id)).map_or_else(Vec::new,|name|self.axis_rules(name,&low,&high));
        rows.extend(self.axis_weights(def.id,&low,&high));
        rows
    }
    /// A temperament axis: where its ends stand, what reads it and what moves it.
    fn axis(&self,def:&TraitDef)->Explained {
        let content=&self.saved.content;
        let rows=self.axis_readers(def);
        let moved=content.drift.iter().flat_map(|rule|rule.changes.iter().filter(|(changed,_)|*changed==def.id).map(move |(_,amount)|format!("{} {}",readable(&rule.name),signed_percent(i64::from(*amount))))).collect::<Vec<_>>().join(" · ");
        let ends=match (def.low.last(),def.levels.last()) {(Some(low),Some(high))=>self.say_plain("codex-rule-runs-from-to",&[("{low}",(low).to_string()),("{high}",(high).to_string())]),_=>String::new()};
        // An axis no decision reads has nothing to say about readers.
        let read=if rows.is_empty() {String::new()} else {self.say_plain("codex-rule-read-by-a-person-s",&[("{join}",(rows.iter().map(|(label,_)|label.to_lowercase()).collect::<Vec<_>>().join(", ")).to_string())])};
        let mut told=Explained::new(character::family_words(def.family).0,def.title.clone(),Prose::new(format!("{ends}{read}").trim_end().to_owned()))
            .fact("Toward one end",level_words(&def.low)).fact("Toward the other",level_words(&def.levels))
            .fact("Levels",self.the(Term::Scale(self.scale(ScaleName::TemperamentLevel).def.id)));
        for (label,value) in rows {told=told.fact(label,value);}
        told.fact("Moved by",Prose::new(moved)).fact("Described as",Prose::new(&def.describe))
    }
    /// Temperament as a rule: how many axes, how a value is set, read and moved.
    fn temperament(&self)->Explained {
        let (content,tuning)=(&self.saved.content,&self.saved.content.tuning);
        let axes:Vec<&TraitDef>=content.traits.iter().filter(|def|def.family==TraitFamily::Temperament).collect();
        let named=self.scale(ScaleName::TemperamentLevel).def.rungs.first().map_or(String::new(),|rung|self.say_plain("codex-rule-an-axis-is-named-once",&[("{at}",(percent(i64::from(rung.at))).to_string()),("{value}",(scales::numeral(1)).to_string()),("{value2}",(scales::numeral(5)).to_string())]));
        let ranges:Vec<(u16,u16,u16)>=content.population.trait_ranges.iter().map(|&(_,least,usual,most)|(least,usual,most)).collect();
        let drawn=match ranges.first() {
            Some(&(least,usual,most)) if ranges.iter().all(|range|*range==(least,usual,most))=>self.say_plain("codex-rule-each-axis-is-drawn-on",&[("{least}",(percent(i64::from(least))).to_string()),("{most}",(percent(i64::from(most))).to_string()),("{usual}",(percent(i64::from(usual))).to_string())]),
            Some(_)=>"each axis is drawn on arrival from its own range in the pack".to_owned(),
            None=>String::new(),
        };
        let authored=if content.cast.iter().any(|member|!member.temperament.is_empty()) {"; authored people are set by hand"} else {""};
        let summary=Prose::new(self.say_plain("codex-rule-a-value-from-to-on",&[("{axes}",(match axes.len() {1=>"one axis".to_owned(),many=>format!("{many} axes")}).to_string()),("{named}",(named).to_string())]));
        Explained::new("",proper_name(word_name(Word::Temperament)),summary).fact("Axes",self.list(axes.iter().map(|def|Term::Trait(def.id))))
            .fact("Set",Prose::new(if drawn.is_empty() {String::new()} else {format!("{drawn}{authored}")}))
            .fact("Drift",Prose::new(self.say_plain("codex-rule-events-move-an-axis-by",&[("{trait_drift_limit}",(percent(i64::from(tuning.trait_drift_limit))).to_string()),("{trait_drift_significance}",(percent(i64::from(tuning.trait_drift_significance))).to_string())])))
    }

    /// What holding a sheet trait changes, as figures beside each stat's name, and which
    /// of those changes no rule reads. What the code leaves unread of a knack and of a
    /// fear is no stat's to say, and is worded here.
    fn trait_summary(&self,def:&TraitDef)->Prose {
        let mut parts:Vec<Prose>=Vec::new();
        match &def.about {
            TraitAbout::Nothing=>{},
            TraitAbout::Weapon(kind)=>parts.push(Prose::new("For the ").name(Term::WeaponType(*kind),self.term_label(Term::WeaponType(*kind)).to_lowercase()).say(".")),
            TraitAbout::Skill(skill)=>parts.push(Prose::new("For ").then(self.the(Term::Skill(*skill))).say(".")),
            TraitAbout::Knack(node)=>parts.push(Prose::new(self.say_plain("codex-rule-for-techniques",&[("{node}",(self.knack_techniques(node)).to_string())]))),
            TraitAbout::Feared(feared)=>{parts.push(Prose::new(format!("Fear of {}.",feared.what)));let in_play=self.fear_in_play(feared);if !in_play.is_empty() {parts.push(in_play);}},
        }
        for entry in self.saved.content.nerve_entries.iter().filter(|entry|entry.mark==def.id) {
            parts.push(Prose::new(self.say_plain("codex-rule-at-level-leaves-this-permanent",&[("{Breaking}",(if entry.held {"Holding"} else {"Breaking"}).to_string()),("{level}",(scales::numeral(entry.level)).to_string()),("{name}",(entry.fight.map_or(String::new(),|effect|format!(" During combat: {}.",effect.name()))).to_string())])));
        }
        let does=Prose::join(def.modifiers.iter().map(|modifier|self.person_modifier(modifier,"level")),"; ");
        if !does.is_empty() {parts.push(sentence(does));}
        else if !matches!(def.about,TraitAbout::Knack(_)|TraitAbout::Feared(_)) {parts.push(Prose::new("Changes no stat."));}
        if def.family==TraitFamily::Knack {parts.push(self.knack_in_a_fight(def));}
        Prose::join(parts," ")
    }
    /// The techniques a knack is for: the tags its build node changes the techniques of.
    fn knack_techniques(&self,node:&str)->String {
        self.pack().spec_nodes.iter().find(|spec|spec.name==node).map_or_else(||readable(node),|spec|{let mut tags:Vec<String>=spec.tunes.iter().map(|tune|self.tag(tune.tag)).collect();tags.dedup();tags.join(" and ")})
    }
    /// What a knack does in a fight: its holder fights with the build node of its name
    /// at the level the knack is held, and this is what that node changes.
    fn knack_in_a_fight(&self,def:&TraitDef)->Prose {
        let pack=self.pack();
        let TraitAbout::Knack(named)=&def.about else {return Prose::default();};
        let Some(node)=pack.spec_nodes.iter().find(|node|node.name==*named) else {return Prose::new("No effect: the fight rules define no such knack.");};
        // What a node changes of one tag's techniques under one condition is said together.
        let mut groups:Vec<(&Tune,Vec<String>)>=Vec::new();
        for tune in &node.tunes {
            let amount=match tune.what {
                Tuned::Accuracy=>format!("{:+} accuracy",tune.amount),Tuned::Guard=>format!("{:+} guard",tune.amount),Tuned::Evasion=>format!("{:+} evasion",tune.amount),
                Tuned::Power=>self.say_plain("codex-rule-weapon-power",&[("{amount}",(signed_percent(i64::from(tune.amount))).to_string())]),Tuned::Toll=>self.say_plain("codex-rule-guard-cost",&[("{amount}",(signed_percent(i64::from(tune.amount))).to_string())]),
                Tuned::Startup=>self.say_plain("codex-rule-startup-time",&[("{amount}",(signed_percent(i64::from(tune.amount))).to_string())]),
                Tuned::Care=>self.say_plain("codex-rule-to-what-it-restores-and",&[("{amount}",(signed_percent(i64::from(tune.amount))).to_string())]),
            };
            match groups.iter_mut().find(|(first,_)|first.tag==tune.tag&&first.when==tune.when&&first.per_level==tune.per_level) {Some((_,amounts))=>amounts.push(amount),None=>groups.push((tune,vec![amount]))}
        }
        let tunes=Prose::join(groups.into_iter().map(|(tune,amounts)|{
            let said=Prose::new(format!("{} techniques: {}{}",self.tag(tune.tag),amounts.join(", "),if tune.per_level {" per level"} else {""}));
            if tune.when==Predicate::True {said} else {said.say(", when ").then(self.predicate(&tune.when))}
        }),"; ");
        sentence(tunes).say(" Does nothing with a weapon that has no such technique.")
    }
    /// What holding a fear does: what sets it off, what a fight begun that way puts on
    /// its holder, and how much more dangerous the places it is of seem to them.
    fn fear_in_play(&self,feared:&FearedDef)->Prose {
        let (content,pack)=(&self.saved.content,self.pack());
        let kind=|kind:&LocationKind|match kind {LocationKind::Town=>"a town",LocationKind::Village=>"a village",LocationKind::Field=>"open country",LocationKind::Labyrinth=>"the labyrinth",LocationKind::Boss=>"a boss room"};
        let met:Vec<String>=feared.creatures.iter().map(|tag|self.say_plain("codex-rule-against-any",&[("{value}",(readable(tag)).to_string())])).chain(feared.places.iter().map(|place|format!("in {}",kind(place)))).collect();
        if met.is_empty() {return Prose::default();}
        let mut said=match content.fighting.afraid {
            Some(afraid)=>{
                let mut said=Prose::new(self.say_plain("codex-rule-starts-a-fight",&[("{or}",(met.join(" or ")).to_string())])).then(self.the(Term::Condition(afraid))).say(", one stack per level");
                if let Some(status)=self.saved.world.links.conditions.get(afraid.index()).copied().flatten() {
                    let def=&pack.statuses[status.index()];
                    if !def.modifiers.is_empty() {said=said.say(": ").then(self.modifiers(&def.modifiers));}
                }
                said.say(".")
            }
            None=>Prose::default(),
        };
        let per_level=content.fighting.feared_danger_per_level;
        if per_level>0&&!feared.places.is_empty() {
            said=said.say(self.say_counted("codex-feared-rates",per_level,&[("{places}",feared.places.iter().map(kind).collect::<Vec<_>>().join(" and "))]));
        }
        said
    }
    /// A family of sheet traits as a rule: what holding one does in play, what it costs
    /// and how it is dealt, with the numbers of this run's pack. What the code does with
    /// a family beyond its traits' stat changes is worded by hand in each arm.
    fn family(&self,family:TraitFamily)->Explained {
        let (saved,content)=(self.saved,&self.saved.content);let (population,tuning)=(&content.population,&content.tuning);
        let members:Vec<&TraitDef>=content.traits.iter().filter(|def|def.family==family).collect();
        let one=character::family_words(family).0.to_lowercase();
        let levels=format!("at level {} to {}",scales::numeral(1),scales::numeral(5));
        let steps=LEVEL_COST.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
        let weights=match (members.iter().map(|def|def.weight.unsigned_abs()).min(),members.iter().map(|def|def.weight.unsigned_abs()).max()) {
            (Some(least),Some(most)) if least==most=>format!(". Weight: {least}"),(Some(least),Some(most))=>format!(". Weights: {least} to {most}"),_=>String::new(),
        };
        let budget=population.sheet_budget;
        let mut changed:Vec<Stat>=Vec::new();
        for modifier in members.iter().flat_map(|def|&def.modifiers) {if !changed.contains(&modifier.stat) {changed.push(modifier.stat);}}
        let unread:Vec<Stat>=changed.iter().copied().filter(|stat|!self.stat_is_read(*stat)).collect();
        let stats=|stats:&[Stat]|cut(self,stats.iter().map(|stat|self.the(Term::PersonStat(*stat))));
        let acts="Changes stats by a fixed amount per level, given in its entry.";
        let purchase=|wanted:Purchase|{let total:i64=population.buys.iter().map(|(_,share)|i64::from(*share)).sum();population.buys.iter().find(|(purchase,_)|*purchase==wanted).filter(|_|total>0).map(|(_,share)|percent(mul_div(i64::from(*share),1000,total)))};
        let bought=matches!(family,TraitFamily::Gift|TraitFamily::Aptitude|TraitFamily::Knack|TraitFamily::Appetite|TraitFamily::Keeping);
        let mut dealt=match (family,purchase(Purchase::New(family))) {
            (TraitFamily::Flaw|TraitFamily::Fear,_)=>self.say_plain("codex-rule-chance-of-a-first-flaw",&[("{flaw_chance}",(percent(i64::from(population.flaw_chance))).to_string()),("{flaw_chance2}",(percent(i64::from(population.flaw_chance))).to_string()),("{value}",(scales::numeral(2)).to_string()),("{flaw_level_two}",(percent(i64::from(population.flaw_level_two))).to_string()),("{value2}",(scales::numeral(1)).to_string())]),
            (_,Some(share)) if bought=>self.say_plain("codex-rule-leftover-sheet-points-are-spent",&[("{one}",(one).to_string()),("{share}",(share).to_string()),("{raise}",(purchase(Purchase::Raise).map_or(String::new(),|raise|format!(", a level of something held {raise}"))).to_string())]),
            _=>String::new(),
        };
        let mut told=match family {
            TraitFamily::Temperament=>unreachable!("temperament is values on axes, not a family of sheet traits"),
            TraitFamily::Gift=>Explained::new("","",Prose::new(self.say_plain("codex-rule-bought-with-sheet-points-fixed",&[("{levels}",(levels).to_string()),("{acts}",(acts).to_string())]))),
            TraitFamily::Flaw=>Explained::new("","",Prose::new(self.say_plain("codex-rule-taken-for-sheet-points-back",&[("{levels}",(levels).to_string()),("{acts}",(acts).to_string())]))),
            TraitFamily::Fear=>{
                let afraid=content.fighting.afraid.map_or_else(Prose::default,|afraid|Prose::new("A fight against a feared creature, or in a feared place, starts its holder ").then(self.the(Term::Condition(afraid))).say(", one stack per level; the deepest fear counts."));
                let per_level=content.fighting.feared_danger_per_level;
                let danger=if per_level==0 {String::new()} else {self.say_counted("codex-feared-place",per_level,&[])};
                Explained::new("","",Prose::new(self.say_plain("codex-rule-a-flaw-about-one-thing",&[("{levels}",(levels).to_string())])).say(if afraid.is_empty() {""} else {" "}).then(afraid).say(danger))
            },
            TraitFamily::Aptitude=>{
                let gains:Vec<i64>=members.iter().flat_map(|def|&def.modifiers).filter(|modifier|matches!(modifier.stat,Stat::FamilyGain(_)|Stat::ProficiencyGain(_))&&modifier.per_level).map(|modifier|i64::from(modifier.amount)).collect();
                let faster=match (gains.iter().min(),gains.iter().max()) {(Some(least),Some(most)) if least==most=>self.say_plain("codex-rule-each-level-turns-practice-into",&[("{least}",(percent(*least)).to_string())]),(Some(least),Some(most))=>self.say_plain("codex-rule-each-level-turns-practice-into-2",&[("{least}",(percent(*least)).to_string()),("{most}",(percent(*most)).to_string())]),_=>String::new()};
                // Which weapon a person arrives with is read off their sheet when they are made,
                // and decisions about weapons afterwards read the same type off it.
                let types=&population.weapon_types;let total:i64=types.iter().map(|(_,share)|i64::from(*share)).sum();
                let common=types.iter().max_by_key(|(kind,share)|(*share,std::cmp::Reverse(*kind))).filter(|_|total>0).map_or(String::new(),|(kind,share)|self.say_plain("codex-rule-most-often-for-the",&[("{to_lowercase}",(content.weapon_types[kind.index()].title.to_lowercase()).to_string()),("{total}",(percent(mul_div(i64::from(*share),1000,total))).to_string())]));
                dealt=self.say_plain("codex-rule-a-sheet-with-no-weapon",&[("{value}",(scales::numeral(1)).to_string()),("{common}",(common).to_string()),("{dealt}",(if dealt.is_empty() {String::new()} else {format!(". Then {dealt}")}).to_string())]);
                Explained::new("","",Prose::new(self.say_plain("codex-rule-bought-with-sheet-points-for",&[("{levels}",(levels).to_string()),("{faster}",(faster).to_string())])))
                    .fact("Arrives with",Prose::new("the practice weapon of their weapon type; between equal aptitudes, the type dealt to more arrivals, then the pack's first. With no weapon aptitude: ").then(self.the(Ref::Kind(population.weapon))))
                    .fact("Keeps to it",Prose::new(self.say_plain("codex-rule-wields-and-buys-their-own",&[("{weapon_type_margin}",(percent(i64::from(tuning.weapon_type_margin))).to_string())])))
            },
            TraitFamily::Knack=>Explained::new("","",Prose::new(self.say_plain("codex-rule-bought-with-sheet-points-for-2",&[("{levels}",(levels).to_string())]))),
            TraitFamily::Appetite|TraitFamily::Keeping=>{
                let summary=Prose::new(self.say_plain("codex-rule-bought-with-sheet-points",&[("{levels}",(levels).to_string())]));
                Explained::new("","",if unread.len()==changed.len() {summary} else {summary.say(format!(" {acts}"))})
            },
            // Nothing in the code gives a person a lifestyle or takes one away.
            TraitFamily::Lifestyle=>Explained::new("","",Prose::new("Earned by how a person lives, not bought.")),
            TraitFamily::Innate=>{
                let crime=&content.crime;
                dealt=self.say_plain("codex-rule-each-arrival-is-dealt-each",&[("{evil_chance}",(percent(i64::from(crime.evil_chance))).to_string()),("{selfless_chance}",(percent(i64::from(crime.selfless_chance))).to_string()),("{vain_chance}",(percent(i64::from(crime.vain_chance))).to_string()),("{light_fingered_chance}",(percent(i64::from(crime.light_fingered_chance))).to_string())]);
                Explained::new("","",Prose::new("Dealt on arrival, not bought. Present at level I or absent, never raised. Fixed after arrival. Changes no stat: what each nature does is in its entry."))
            },
        };
        told.title=proper_name(word_name(Word::of_family(family)));
        if members.is_empty() {return told;}
        let holders=saved.world.players.iter().filter(|player|player.sheet.traits.iter().any(|(kind,_)|content.traits[kind.index()].family==family)).count();
        let price=self.say_plain("codex-rule-weight-points-for-levels-to",&[("{steps}",(steps).to_string()),("{value}",(scales::numeral(1)).to_string()),("{value2}",(scales::numeral(5)).to_string())]);
        told.fact("Price",Prose::new(if bought {self.say_plain("codex-rule-out-of-sheet-points-background",&[("{price}",(price).to_string()),("{budget}",(budget).to_string()),("{weights}",(weights).to_string())])} else {String::new()}))
            .fact("Gives back",Prose::new(if matches!(family,TraitFamily::Flaw|TraitFamily::Fear) {format!("{price}{weights}.{}",self.say_counted("codex-refund-cap",a2_content::sheet::refund_cap(content,budget),&[]))} else {String::new()}))
            .fact("Dealt",Prose::new(dealt))
            .fact("Changes",stats(&changed))
            .fact("Held by",Prose::new(self.say_counted("codex-holders",saved.world.players.len(),&[("{holders}",holders.to_string())])))
    }
}

/// The words for a trait's levels: one for each from I to V, or one that serves them all.
fn level_words(names:&[String])->Prose {
    Prose::new(match names {
        [name]=>format!("{name} at every level, {} to {}",scales::numeral(1),scales::numeral(5)),
        names=>names.iter().zip(1..=5u8).map(|(name,level)|format!("{} {name}",scales::numeral(level))).collect::<Vec<_>>().join(" · "),
    })
}
/// Whether a flat change to a stat is so many points of it. Every other stat is a pace
/// kept in thousandths of the ordinary one, where a flat amount is a share like any other.
fn counted_in_points(stat:Stat)->bool {matches!(stat,Stat::Persuasion|Stat::LeisureNeed|Stat::ComfortNeed|Stat::Carry|Stat::BeliefCapacity|Stat::Haggle|Stat::ShakenAt|Stat::Fight(_))}
/// A change to a person stat as a signed figure: points where the stat is counted in them, else a percentage.
fn stat_amount(modifier:&ModifierDef)->String {
    if modifier.kind==ModifierKind::Flat&&counted_in_points(modifier.stat) {format!("{:+}",modifier.amount)} else {signed_percent(i64::from(modifier.amount))}
}
/// What a curve read along an axis gives, where its whole-number result changes: "0 below
/// 30.1%, 1 from 30.1%, 2 from 70%". The axis runs from 0% to 100%.
fn stepped(curve:&Curve,said:impl Fn(i32)->String)->String {
    let mut steps:Vec<(i32,i32)>=Vec::new();
    for at in 0..=1000 {let value=curve.eval(at);if steps.last().is_none_or(|(_,last)|*last!=value) {steps.push((at,value));}}
    let next=steps.get(1).map(|(at,_)|*at);
    steps.iter().map(|&(at,value)|match (at,next) {
        (0,Some(next))=>format!("{} below {} along the axis",said(value),percent(i64::from(next))),(0,None)=>format!("{} anywhere along the axis",said(value)),
        (1000,_)=>format!("{} at 100% alone",said(value)),_=>format!("{} from {}",said(value),percent(i64::from(at))),
    }).collect::<Vec<_>>().join(", ")
}
/// Where along an axis a gating curve lets someone through: wherever it gives anything but zero.
fn open_where(curve:&Curve)->String {
    let open=|at:&i32|curve.eval(*at)!=0;
    match ((0..=1000).find(open),(0..=1000).rev().find(open)) {
        (Some(0),Some(1000))=>"anywhere along the axis".into(),(Some(from),Some(1000))=>format!("from {} along the axis",percent(i64::from(from))),
        (Some(0),Some(to))=>format!("up to {} along the axis",percent(i64::from(to))),(Some(from),Some(to))=>format!("from {} to {} along the axis",percent(i64::from(from)),percent(i64::from(to))),
        _=>"nowhere along the axis".into(),
    }
}

/// A span of shares as one figure: "10–30%".
fn percent_span(from:i64,to:i64)->String {format!("{}–{}",percent(from).trim_end_matches('%'),percent(to))}
fn article(noun:&str)->String {format!("{} {noun}",if noun.starts_with(['a','e','i','o','u']) {"an"} else {"a"})}

// ── What no pack defines ─────────────────────────────────────────────────────
// The tables below are the only hand-written explanations in the report.

/// How a change to one of a person's stats is said: what it is a rate of, and the word
/// for more of it and for less. The stats are a closed set the world's rules read, so
/// their words are written here and not in a pack.
fn stat_words(stat:Stat)->(&'static str,&'static str,&'static str) {
    match stat {
        Stat::FatigueRate=>("tires","faster","slower"),Stat::RestRate=>("rests off fatigue","faster","slower"),
        Stat::MendingRate=>("wounds mend","faster","slower"),Stat::HpRecovery=>("recovers health","faster","slower"),
        Stat::StressGain|Stat::StressGainFrom(_)=>("takes","more stress","less stress"),Stat::StressFade=>("stress eases","faster","slower"),
        Stat::Steadiness=>("nerve thresholds","higher","lower"),Stat::ShakenAt=>("takes","more stress to shake","less stress to shake"),Stat::LeisureNeed=>("needs","more leisure","less leisure"),
        Stat::TrustGain=>("trusts people","faster","slower"),Stat::ProposalValue=>("values proposals","more","less"),Stat::DutyWeight=>("values duties","more","less"),Stat::PlainFood=>("stays fed","longer","less long"),Stat::WarmthGain=>("warms to people","faster","slower"),Stat::Persuasion=>("persuades","better","worse"),
        Stat::ComfortNeed=>("needs","more comfort","less comfort"),Stat::Speed(_)=>("works","faster","slower"),
        Stat::HabitGain(_)=>("takes hold","faster","slower"),Stat::Fight(_)=>("fights","better","worse"),
        Stat::XpGain=>("gains experience","faster","slower"),Stat::ProficiencyGain(_)|Stat::FamilyGain(_)=>("learns","faster","slower"),
        Stat::Carry=>("carries","more","less"),Stat::BeliefCapacity=>("remembers","more","less"),Stat::Haggle=>("bargains","better","worse"),
        Stat::Reach(_)=>("searches","better","worse"),Stat::Yield(_)=>("finds","more","less"),
        Stat::Enjoys(_)=>("enjoys a pastime","more","less"),Stat::EnjoysFood(_)=>("enjoys a kind of food","more","less"),Stat::AlcoholTolerance=>("holds drink","better","worse"),Stat::Notice=>("notices quiet things","more","less"),
    }
}
fn stress_cause_name(content:&a2_content::Content,cause:a2_base::ids::StressCauseId)->String {content.stress_causes[cause.index()].title.to_lowercase()}

/// The word for one of the engine's notions, as a sheet's title and in a sentence.
fn concept_name(concept:Concept)->&'static str {
    match concept {
        Concept::Miss=>"miss",Concept::Graze=>"graze",Concept::Hit=>"hit",Concept::Precise=>"precise hit",Concept::Block=>"block",Concept::Parry=>"parry",
        Concept::Sound=>"sound",Concept::Wounded=>"wounded",Concept::Crippled=>"crippled",Concept::Gone=>"gone",Concept::Severed=>"severed",Concept::Death=>"death",
        Concept::Timing=>"timing",Concept::Choice=>"choice",Concept::Stat=>"stat",Concept::Reading=>"reading",Concept::Margin=>"margin",Concept::Location=>"hit location",
        Concept::Guard=>"guard",Concept::Armor=>"armor",Concept::Barrier=>"barrier",Concept::Damage=>"damage",Concept::Wound=>"wound choice",Concept::Threshold=>"threshold",
        Concept::Capacity=>"capacity",Concept::Tick=>"tick",Concept::Integrity=>"integrity",Concept::Severity=>"severity",Concept::Depth=>"depth",Concept::Specificity=>"specificity",
        Concept::Perturbation=>"perturbation",Concept::Posture=>"posture",Concept::CalledShot=>"called shot",Concept::Helpless=>"helpless",Concept::Coverage=>"coverage",
        Concept::Protection=>"protection",Concept::Stage=>"stage",Concept::Exchange=>"exchange",
    }
}
/// What a word of the rules is about, so that a glossary names it in the colour of that: what makes a person ("lore"), the care
/// of a hurt ("care"), the floor's boss ("boss") or the fight and its luck ("fight"). Nothing for a word that is none of these and every
/// other term, whose own family colours its mentions.
pub(super) fn tone(term:Term)->&'static str {
    match term {
        Term::Word(Word::FloorBoss)=>"boss",
        Term::Word(Word::Temperament|Word::Gift|Word::Flaw|Word::Fear|Word::Aptitude|Word::Knack|Word::Appetite|Word::Keeping|Word::Lifestyle|Word::Innate)=>"lore",
        Term::Word(Word::Dressing|Word::Infection|Word::BleedingOut|Word::PaidCare|Word::Foraging)=>"care",
        Term::Word(Word::Karma|Word::Attack|Word::Defense|Word::Phase|Word::AdvisedPower|Word::LastBlow|Word::DamageDealt|Word::DamageTaken|Word::Outcome|Word::Kills|Word::Side|Word::Draughts|Word::OldWounds)=>"fight",
        _=>"",
    }
}
fn word_name(word:Word)->&'static str {
    match word {
        Word::Level=>"level",Word::Xp=>"XP",Word::Rank=>"server rank",Word::Col=>"col",Word::Health=>"health",Word::Attack=>"attack",Word::Defense=>"defense",
        Word::SkillSlot=>"skill slot",Word::Proficiency=>"proficiency",Word::Belief=>"belief",Word::Durability=>"durability",Word::Upgrade=>"upgrade",
        Word::Vendor=>"vendor",Word::Drops=>"drops",Word::SafeHaven=>"safe haven",Word::DangerousGround=>"dangerous ground",Word::LevelBand=>"level band",Word::Phase=>"phase",
        Word::AdvisedPower=>"advised power",Word::LastBlow=>"last blow",
        Word::DamageDealt=>"damage dealt",Word::DamageTaken=>"damage taken",Word::Outcome=>"outcome",Word::Kills=>"kills",Word::Side=>"side",Word::Draughts=>"draughts",
        Word::OldWounds=>"old wounds",Word::Commission=>"commission",Word::FloorBoss=>"floor boss",Word::Party=>"party",Word::Temperament=>"temperament",
        Word::Gift=>"gift",Word::Flaw=>"flaw",Word::Fear=>"fear",Word::Aptitude=>"aptitude",Word::Knack=>"knack",Word::Appetite=>"appetite",Word::Keeping=>"keeping",Word::Lifestyle=>"lifestyle",Word::Innate=>"innate",
        Word::Dressing=>"dressing",Word::Infection=>"infection",Word::BleedingOut=>"bleeding out",Word::PaidCare=>"care for pay",Word::Foraging=>"foraging",
        Word::Karma=>"karma",
    }
}
/// What the engine itself does with a gauge it knows by role, whatever the pack calls it.
fn gauge_role(pack:&BattlePack,gauge:GaugeId)->Option<&'static str> {
    let core=&pack.core;let is=|role:Option<GaugeId>|role==Some(gauge);
    Some(if core.vitality==gauge {"Life in a fight. At zero the combatant dies or goes down."}
    else if is(core.blood) {"Wounds drain it until they clot or are treated. Low blood causes faintness."}
    else if is(core.stamina) {"Pays for actions and guards. A shortfall is paid in recovery time."}
    else if is(core.shock) {"Pain. Damage and wounds raise it; it fades with time."}
    else if is(core.poise) {"Footing. Blows and blocked blows wear it down; when it breaks the fighter is staggered."}
    else if is(core.morale) {"Nerve. Falls when hurt and when allies fall or flee."}
    else if is(core.momentum) {"Rises on blows landed and guarded, falls on misses and hits taken, fades when idle."}
    else if is(core.barrier) {"Absorbs damage before it reaches the body."}
    else if is(core.control) {"A shield against control effects. While any is left, a control effect is absorbed and drains it by the effect's duration."}
    else if is(core.rage) {"Fury. Rises when hurt and when allies fall."}
    else if is(core.stress) {"Mental strain. Armed level crossings can break or hold during the fight. What remains is carried into the next fight."}
    else {return None})
}
/// What the engine itself does with a stat it knows by role.
fn stat_role(pack:&BattlePack,stat:StatId)->Option<&'static str> {
    let core=&pack.core;let is=|role:Option<StatId>|role==Some(stat);
    Some(if core.rate==stat {"Action speed. Scales the ticks of every action."}
    else if is(core.accuracy) {"Attack. Added to the attacker's side of a blow's margin."}
    else if is(core.evasion) {"Dodge. The defender's side of a blow's margin when free to move."}
    else if is(core.guard) {"Defense when blocking or parrying."}
    else if is(core.power) {"Force added to every blow."}
    else if is(core.perception) {"Reads an opponent's tells."}
    else if is(core.resolve) {"Resistance to losing nerve."}
    else if is(core.leadership) {"Strength of a leader's presence and orders."}
    else if is(core.fleet) {"Speed in flight and pursuit."}
    else if is(core.frame) {"Build. Scales the integrity of every part."}
    else {return None})
}
/// What the engine itself does to put a status it knows by role on someone.
fn status_role(pack:&BattlePack,status:StatusId)->Option<&'static str> {
    let core=&pack.core;let is=|role:Option<StatusId>|role==Some(status);
    Some(if is(core.staggered) {"poise breaking"}
    else if is(core.downed) {"vitality reaching zero in a kind that goes down instead of dying"}
    else if is(core.shaken) {"nerve wavering"}
    else if is(core.broken) {"nerve giving out"}
    else if is(core.disarmed) {"a dropped weapon lying within reach"}
    else if is(core.stabilized) {"a downed combatant's decline being halted"}
    else {return None})
}
/// What kind of place a location is, as the kind line of its sheet says it.
pub(super) fn place_name(kind:LocationKind)->String {match kind {LocationKind::Boss=>"boss arena".into(),other=>spaced(other)}}
/// What class of item a kind of item is, as the kind line of its sheet says it.
pub(super) fn class_name(kind:ItemKind)->String {match kind {ItemKind::Page=>"blank page".into(),ItemKind::Prosthetic=>"made part".into(),other=>spaced(other)}}

/// The sheet of a weapon family: what its weapons share, the techniques it opens as proficiency grows, and its weapons by attack.
impl Ctx<'_> {
    fn family_sheet(&self,id:a2_battle::FamilyId)->Entry {
        use super::skeleton::{More,Row};
        let (saved,pack,content)=(self.saved,self.pack(),&self.saved.content);
        let def=&pack.families[id.index()];
        let title=proper_name(&self.term_label(Term::Rule(Rule::Family(id))));
        let kind=saved.world.links.family_types.get(id.index()).copied().flatten();
        // The weapons that are of this family's type, and who holds the aptitude for it.
        let weapons:Vec<&a2_content::ItemKindDef>=content.items.iter().filter(|item|matches!(item.kind,ItemKind::Weapon)&&kind.is_some()&&item.weapon_type==kind).collect();
        let held=kind.map(|kind|{
            let aptitudes:Vec<&TraitDef>=content.traits.iter().filter(|held|held.about==TraitAbout::Weapon(kind)).collect();
            saved.world.players.iter().filter(|player|aptitudes.iter().any(|held|player.sheet.level(held.id)>0)).count()
        });
        let gain=pack.bridge.as_ref().map(|bridge|percent(i64::from(bridge.use_gain)));
        let lede=match gain {
            Some(gain)=>format!("Every {} shares one proficiency, which each action teaches {gain} of what is still to learn; the techniques below open as it grows.",readable(&def.name)),
            None=>format!("Every {} shares one proficiency; the techniques below open as it grows.",readable(&def.name)),
        };
        let tip=lede.clone();
        let mut sheet=super::skeleton::Skeleton::new(escape(&lede)).highlight("Weapons",weapons.len());
        if let Some(held)=held {sheet=sheet.highlight("Aptitude held by",format!("{held} of {}",saved.world.players.len()));}
        // Techniques by the proficiency they need; the ones that need none follow, and the ultimate is the accent.
        let mut ladder:Vec<(AbilityId,&AbilityDef)>=def.abilities.iter().map(|id|(*id,&pack.abilities[id.index()])).collect();
        // A named technique (what a weapon is known for, and its ultimate) comes before one that only needs proficiency.
        let ranks=saved.text.ranks;
        let named=|id:AbilityId,ability:&AbilityDef|matches!(saved.text.standing(pack,id),Standing::Ultimate)||(matches!(saved.text.standing(pack,id),Standing::Skill)&&ranks.skill.is_some_and(|tag|ability.tags.contains(&tag)));
        ladder.sort_by_key(|(id,ability)|(!named(*id,ability),ability.proficiency<=0,ability.proficiency,*id));
        let status_of=|effects:&[Effect]|->Option<StatusId> {
            fn first(effects:&[Effect])->Option<StatusId> {
                effects.iter().find_map(|effect|match effect {
                    Effect::ApplyStatus {status,who:Who::Target,..}=>Some(*status),
                    Effect::If {then,otherwise,..}=>first(then).or_else(||first(otherwise)),
                    Effect::Repeat {effects,..}=>first(effects),
                    Effect::Damage(spec)=>first(&spec.on_hit).or_else(||first(&spec.on_contact)),
                    _=>None,
                })
            }
            first(effects)
        };
        let techniques:Vec<Row>=ladder.iter().map(|(ability_id,ability)|{
            let ultimate=matches!(saved.text.standing(pack,*ability_id),Standing::Ultimate);
            let name=self.mention(Term::Rule(Rule::Ability(*ability_id)));
            let name=if ultimate {format!("<span class=\"accent\">{name}</span>")} else {name};
            let says=match (ultimate,ability.charges,status_of(&ability.effects)) {
                (true,1,_)=>escape("once a fight"),
                (true,uses,_) if uses>1=>escape(&format!("{uses} a fight")),
                (_,_,Some(status))=>self.mention_as(Rule::Status(status),&self.term_label(Term::Rule(Rule::Status(status))).to_lowercase()),
                _=>String::new(),
            };
            let rank=if ability.proficiency>0 {scales::read(content,ScaleName::SkillProficiency,ability.proficiency).word().to_owned()} else {String::new()};
            Row::Plain {name,detail:if says.is_empty() {String::new()} else {format!(" {says}")},value:if rank.is_empty() {String::new()} else {Self::muted(&rank)}}
        }).collect();
        // The rest of them are kept with the weapon type, whose sheet also lists every weapon of it.
        let fight_techniques=kind.map_or_else(||super::sheets::IndexPart::Fight.folded_under(),|kind|Ref::Term(Term::WeaponType(kind))).key();
        sheet=sheet.section("techniques","Techniques, by the proficiency they need",None,super::skeleton::rows(self.assets,techniques,|left|More {said:format!("and {left} more {}",if left==1 {"technique"} else {"techniques"}),key:fight_techniques,kind:"gear"}));
        // Weapons by attack, from the cheapest to the strongest: the two ends and the boss prizes, then the cheapest that remain.
        let prizes:Vec<usize>=weapons.iter().enumerate().filter(|(_,item)|content.bosses.iter().any(|boss|boss.reward==item.id&&self.reached_boss(boss.id))).map(|(at,_)|at).collect();
        let mut chosen:Vec<usize>=Vec::new();
        let lowest=(0..weapons.len()).min_by_key(|at|(weapons[*at].attack,weapons[*at].id));
        let highest=(0..weapons.len()).max_by_key(|at|(weapons[*at].attack,std::cmp::Reverse(weapons[*at].id)));
        for at in lowest.into_iter().chain(highest).chain(prizes) {if !chosen.contains(&at) {chosen.push(at);}}
        let mut rest:Vec<usize>=(0..weapons.len()).filter(|at|!chosen.contains(at)).collect();
        rest.sort_by_key(|at|(weapons[*at].attack,weapons[*at].id));
        for at in rest {if chosen.len()>=super::skeleton::MAX_ROWS {break;} chosen.push(at);}
        chosen.truncate(super::skeleton::MAX_ROWS);
        chosen.sort_by_key(|at|(weapons[*at].attack,weapons[*at].id));
        let left=weapons.len()-chosen.len();
        let ladder:Vec<Row>=chosen.iter().map(|at|{
            let item=weapons[*at];
            let mut told=Vec::new();
            let prize=content.bosses.iter().find(|boss|boss.reward==item.id&&self.reached_boss(boss.id));
            if let Some(boss)=prize {
                let mut said=format!("prize of {}",self.mention(Ref::Boss(boss.id)));
                if let Some(piece)=saved.world.items.iter().find(|piece|piece.kind==item.id) {
                    if let a2_sim::state::ItemOwner::Player(holder)=piece.owner {said.push_str(&format!(", now {}'s",self.mention(Ref::Player(holder))));}
                    if piece.kills>0 {said.push_str(&format!(" · {} fell to it",piece.kills));}
                }
                told.push(said);
            } else if item.buy_price>0 {
                told.push(format!("buys for <span class=\"money\">{} col</span>",super::grouped(u64::from(item.buy_price))));
            }
            Row::Plain {name:self.mention(Ref::Kind(item.id)),detail:if told.is_empty() {String::new()} else {format!(" {}",told.join(""))},value:item.attack.to_string()}
        }).collect();
        let weapon_list=super::skeleton::rows(self.assets,ladder,|_|unreachable!("a list cut to its length has no link"));
        let weapon_list=match (left,kind) {
            (0,_)|(_,None)=>weapon_list,
            (left,Some(kind))=>format!("{weapon_list}<a class=\"more\" data-ref=\"{}\" data-kind=\"gear\">and {left} more</a>",self.key(Ref::Term(Term::WeaponType(kind)))),
        };
        sheet=sheet.section("weapons","Weapons, by attack",None,weapon_list);
        let eyebrow=match kind {Some(kind)=>format!("Weapon family · {}",content.weapon_types[kind.index()].title.to_lowercase()),None=>"Weapon family".to_owned()};
        Entry {kind:Term::Rule(Rule::Family(id)).kind(),eyebrow,title,tip,body:sheet.html(self.assets),attrs:String::new()}
    }
}
