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
use a2_content::stats::{FightAttribute,ModifierDef,ModifierKind,Stat,FIGHT_ATTRIBUTE_STEP};
use a2_content::{ConsiderationArgument,ConsiderationDef,FearedDef,ItemKind,LocationKind,Purchase,TraitAbout,TraitDef,TraitFamily,LEVEL_COST};
use a2_sim::state::MAX_BELIEFS;
use super::sheets::{Ctx,Entry,Facts,Prose,Ref};
use super::{escape,proper_name,readable};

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
    Draughts,DrinkBelow,LeaveBelow,OldWounds,Commission,FloorBoss,Party,
    Temperament,Gift,Flaw,Fear,Aptitude,Knack,Appetite,Keeping,Lifestyle,
    Dressing,Infection,BleedingOut,PaidCare,Foraging,
}
impl Word {
    pub(super) const ALL:[Word;46]=[Word::Level,Word::Xp,Word::Rank,Word::Col,Word::Health,Word::Attack,Word::Defense,Word::SkillSlot,Word::Proficiency,Word::Belief,
        Word::Durability,Word::Upgrade,Word::Vendor,Word::Drops,Word::SafeHaven,Word::DangerousGround,Word::LevelBand,Word::Phase,Word::AdvisedPower,
        Word::LastBlow,Word::DamageDealt,Word::DamageTaken,Word::Outcome,Word::Kills,Word::Side,
        Word::Draughts,Word::DrinkBelow,Word::LeaveBelow,Word::OldWounds,Word::Commission,Word::FloorBoss,Word::Party,
        Word::Temperament,Word::Gift,Word::Flaw,Word::Fear,Word::Aptitude,Word::Knack,Word::Appetite,Word::Keeping,Word::Lifestyle,
        Word::Dressing,Word::Infection,Word::BleedingOut,Word::PaidCare,Word::Foraging];
    /// The word for a family of trait: what is true of every trait of the family is said there, once.
    pub(super) fn of_family(family:TraitFamily)->Word {
        match family {
            TraitFamily::Temperament=>Word::Temperament,TraitFamily::Gift=>Word::Gift,TraitFamily::Flaw=>Word::Flaw,TraitFamily::Fear=>Word::Fear,TraitFamily::Aptitude=>Word::Aptitude,
            TraitFamily::Knack=>Word::Knack,TraitFamily::Appetite=>Word::Appetite,TraitFamily::Keeping=>Word::Keeping,TraitFamily::Lifestyle=>Word::Lifestyle,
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
fn count(n:impl Into<i64>,one:&str)->String {let n=n.into();format!("{n} {one}{}",if n==1 {""} else {"s"})}
fn ticks(n:u32)->String {count(n,"tick")}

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
fn cut(parts:impl IntoIterator<Item=Prose>)->Prose {
    const SHOWN:usize=14;
    let mut parts=parts.into_iter();
    let listed=Prose::join(parts.by_ref().take(SHOWN)," · ");
    match parts.count() {0=>listed,more=>listed.say(format!(" · and {more} more"))}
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
    fn pack(&self)->&'a BattlePack {&self.saved.battle}
    /// One of the pack's scales with what its figures count. Carried stress is counted
    /// against the most the fight rules' stress gauge holds.
    pub(super) fn scale(&self,name:ScaleName)->scales::Scale<'a> {
        let scale=scales::scale(&self.saved.content,name);
        match (name,self.pack().core.stress) {(ScaleName::Stress,Some(gauge))=>scale.of(self.pack().gauges[gauge.index()].max_base),_=>scale}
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
                Rule::Equipment(id)=>readable(&pack.equipment[id.index()].name),Rule::Species(id)=>readable(&pack.species[id.index()].name),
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
        let told=self.explain(term);
        let mut facts=Facts::default();
        for (label,value) in &told.facts {facts=facts.add(label,self.prose(value));}
        let body=format!("<p class=\"lede\">{}</p>{}",self.prose(&told.summary),if told.facts.is_empty() {String::new()} else {facts.html("wide")});
        // A term's tooltip is its lede, which the page's script reads from the sheet.
        Entry {kind:term.kind(),eyebrow:told.eyebrow,title:told.title,tip:String::new(),body,attrs:format!(" data-size=\"narrow\"{}{}{}",self.standing_attr(term),self.reference_status_attr(term),self.valence_attr(term))}
    }

    fn rule(&self,rule:Rule)->Prose {self.the(rule)}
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
    fn list(&self,terms:impl IntoIterator<Item=Term>)->Prose {cut(terms.into_iter().map(|term|self.the(term)))}
    /// Reverse indexes describe other definitions without expanding the linked codex
    /// to every weapon and technique that shares a stat, gauge or tell.
    fn related(&self,terms:impl IntoIterator<Item=Term>)->Prose {cut(terms.into_iter().map(|term|Prose::new(self.term_label(term))))}
    /// A tag as a word. A namespaced tag (`treat:bleed`) is called by what follows the namespace.
    fn tag(&self,tag:TagId)->String {let name=&self.pack().tags[tag.index()];readable(name.rsplit(':').next().unwrap_or(name))}
    fn tags(&self,tags:&[TagId])->String {tags.iter().map(|tag|self.tag(*tag)).collect::<Vec<_>>().join(", ")}
    fn modifier(&self,modifier:&Modifier)->Prose {
        let amount=match modifier.kind {ModKind::Flat=>format!(" {:+}",modifier.amount),ModKind::Stage=>format!(" {:+} stage{}",modifier.amount,if modifier.amount.abs()==1 {""} else {"s"}),ModKind::Permille=>format!(" {}",signed_percent(i64::from(modifier.amount)))};
        self.rule(Rule::Stat(modifier.stat)).say(amount).say(if modifier.per_stack {" per stack"} else {""})
    }
    /// One change a condition or a trait makes to whoever carries it, in words: "tires
    /// 1.5% slower per grade". `step` is what the carrier counts it in, a condition's
    /// grade or a trait's level. A rate is kept in thousandths of the ordinary rate, so a
    /// flat amount on one and a scaling of one are the same share of it; a flat amount on
    /// a stat counted in points is that many points. The words that say which stat
    /// changed open that stat's own entry, where the rule that reads it is told.
    fn person_modifier(&self,modifier:&ModifierDef,step:&str)->Prose {
        let amount=i64::from(modifier.amount);
        let per=if modifier.per_level {format!(" per {step}")} else {String::new()};
        let own=Term::PersonStat(modifier.stat);
        let said=match (modifier.stat,modifier.kind) {
            (Stat::Fight(attribute),kind)=>{
                Prose::new(match kind {ModifierKind::Flat=>format!("{amount:+} "),ModifierKind::Scale=>format!("{} ",signed_percent(amount))})
                    .then(self.fight_attribute(attribute).map_or_else(||Prose::new(attribute.name()),|rule|self.rule(rule))).say(" ").name(own,"in a fight")
            },
            (Stat::ShakenAt,ModifierKind::Flat)=>Prose::default().name(own,"nerve is shaken").say(format!(" {} of stress {}",count(amount.abs(),"point"),if amount>0 {"later"} else {"sooner"})),
            (stat,kind)=>{
                let (lead,more,less)=stat_words(stat);
                let lead=match stat {
                    Stat::HabitGain(habit)=>self.the(Term::Habit(habit)).say(" ").name(own,lead),
                    Stat::ProficiencyGain(skill)=>Prose::default().name(own,lead).say(" ").then(self.the(Term::Skill(skill))),
                    Stat::FamilyGain(kind)=>Prose::default().name(own,lead).say(" the ").name(Term::WeaponType(kind),self.term_label(Term::WeaponType(kind)).to_lowercase()),
                    _=>Prose::default().name(own,lead),
                };
                let by=if kind==ModifierKind::Flat&&counted_in_points(stat) {count(amount.abs(),"point")} else {percent(amount.abs())};
                let said=lead.say(format!(" {by} {}",if amount>0 {more} else {less}));
                match stat {
                    Stat::StressGainFrom(cause)=>said.say(format!(" from {}",stress_cause_name(&self.saved.content,cause))),
                    Stat::Speed(skill)=>said.say(" at ").then(self.the(Term::Skill(skill))),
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
            Quantity::GaugeShare(gauge)=>self.rule(Rule::Gauge(*gauge)).say(" (share of its maximum)"),
            Quantity::StatusStacks(status)=>Prose::new("stacks of ").then(self.rule(Rule::Status(*status))),
            Quantity::PartCondition(tag)=>Prose::new(format!("the worst condition of a {} part",self.tag(*tag))),
            Quantity::PartIntegrityShare(tag)=>Prose::new(format!("the least share of integrity left in a {} part",self.tag(*tag))),
            Quantity::Capacity(capacity)=>self.rule(Rule::Capacity(*capacity)).say(" (share of full)"),
            Quantity::Count(_)=>Prose::new("a count of combatants"),
            Quantity::TicksSince(moment)=>Prose::new(format!("ticks since {}",spaced(moment))),
            Quantity::KnownConfidence(fact)=>Prose::new("confidence in ").then(self.rule(Rule::Fact(*fact))),
            Quantity::ThreatEta=>Prose::new("ticks until the next blow seen coming lands"),
            Quantity::OfActor(inner)=>Prose::new("the user's ").then(self.quantity(inner)),
            Quantity::Proficiency=>self.the(Word::Proficiency).say(" with the weapon in hand"),
            Quantity::RetreatThreshold=>Prose::new("its own retreat threshold"),
            Quantity::PotionThreshold=>Prose::new("its own drinking threshold"),
            Quantity::Threat=>Prose::new("harm taken from them"),
            Quantity::Distance=>Prose::new("distance in bands"),
            Quantity::ThreatRead=>Prose::new("how well the blow coming was read (0–3)"),
            Quantity::Tide=>Prose::new("the run of play from this fighter's side"),
            Quantity::WatchedRead=>Prose::new("how well a blow at someone else was read (0–3)"),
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
        let within=|bands:&u8|format!("within {}",count(*bands,"band"));
        match predicate {
            Predicate::True=>Prose::default(),
            Predicate::Cmp(left,op,right)=>self.side(left,right).say(match op {Op::Lt=>" below ",Op::Le=>" at most ",Op::Eq=>" exactly ",Op::Ge=>" at least ",Op::Gt=>" above "}).then(self.side(right,left)),
            Predicate::HasTag(tag)=>Prose::new(format!("is {}",self.tag(*tag))),
            Predicate::Not(inner)=>Prose::new("not (").then(self.predicate(inner)).say(")"),
            Predicate::And(all)=>Prose::join(all.iter().map(|each|self.predicate(each))," and "),
            Predicate::Or(any)=>Prose::new("(").then(Prose::join(any.iter().map(|each|self.predicate(each))," or ")).say(")"),
            Predicate::Known(fact)=>Prose::new("knows ").then(self.rule(Rule::Fact(*fact))),
            Predicate::Exposed(tag)=>Prose::new(format!("an unarmored {}part shows",tag.map_or(String::new(),|tag|format!("{} ",self.tag(tag))))),
            Predicate::InRange(bands)=>Prose::new(format!("an enemy stands {}",within(bands))),
            Predicate::AbilityReady(ability)=>self.rule(Rule::Ability(*ability)).say(" is ready"),
            Predicate::Opening(bands)=>Prose::new(format!("an enemy {} is open",within(bands))),
            Predicate::Believes(fact,value)=>Prose::new("believes ").then(self.rule(Rule::Fact(*fact))).say(format!(" is {value}")),
            Predicate::Expects(tag)=>Prose::new(format!("expects a {} move",self.tag(*tag))),
            Predicate::Leads=>Prose::new("leads its side"),
        }
    }
    fn effect(&self,effect:&Effect)->Prose {
        let pack=self.pack();
        let on=|who:&Who|if *who==Who::Actor {" on the user"} else {""};
        let bands=|bands:&u8|count(*bands,"band");
        match effect {
            Effect::Damage(spec)=>{
                let mut said=Prose::new(match spec.power {Power::Weapon=>format!("strikes for {} of the weapon's power",percent(i64::from(spec.scale))),Power::Fixed(power)=>format!("strikes with {} of {power} force",percent(i64::from(spec.scale)))});
                if let Some(channel)=spec.channel {said=said.say(" as ").then(self.rule(Rule::Channel(channel))).say(" damage");}
                if spec.accuracy!=0 {said=said.say(format!(", accuracy {:+}",spec.accuracy));}
                if spec.penetration!=0 {said=said.say(format!(", past {} of armor",percent(i64::from(spec.penetration))));}
                if spec.unavoidable {said=said.say(", unavoidably");}
                if !spec.on_hit.is_empty() {said=said.say("; on a hit ").then(self.effects(&spec.on_hit));}
                said
            },
            Effect::Gauge {gauge,amount,share,who}=>{
                let verb=match amount {Quantity::Const(value) if *value<0=>"drains ",Quantity::Const(_)=>"restores ",_=>"changes by "};
                let amount_is_fixed=matches!(amount,Quantity::Const(_));
                // An amount given as a share is thousandths of the gauge's maximum.
                let amount=match amount {Quantity::Const(value) if *share=>Prose::new(percent(i64::from(value.abs()))),Quantity::Const(value)=>Prose::new(value.abs().to_string()),other=>self.quantity(other)};
                let of=match (share,amount_is_fixed) {(false,_)=>" ",(true,true)=>" of maximum ",(true,false)=>" thousandths of maximum "};
                Prose::new(verb).then(amount).say(of).then(self.rule(Rule::Gauge(*gauge))).say(on(who))
            },
            Effect::Treat {class,who}=>Prose::new(format!("treats what answers to {}{}",self.tag(*class),on(who))),
            Effect::ApplyStatus {status,ticks:lasting,stacks,who}=>Prose::new("applies ").then(self.rule(Rule::Status(*status)))
                .say(if *stacks>1 {format!(" ×{stacks}")} else {String::new()}).say(if *lasting>0 {format!(" for {}",ticks(*lasting))} else {String::new()}).say(on(who)),
            Effect::RemoveStatus {tag,who}=>Prose::new(format!("removes {} statuses{}",self.tag(*tag),on(who))),
            Effect::Wound {wound,part}=>Prose::new("leaves ").then(self.rule(Rule::Wound(*wound))).say(format!(" on a {} part",self.tag(*part))),
            Effect::Sever {part}=>Prose::new(format!("severs a {} part",self.tag(*part))),
            Effect::ShiftTime {ticks:shift,who}=>Prose::new(format!("{} the next action by {}{}",if *shift>0 {"delays"} else {"hastens"},ticks(shift.unsigned_abs()),on(who))),
            Effect::Move {dir,bands:far,careful}=>Prose::new(format!("moves {} {}{}",bands(far),if *dir==MoveDir::Toward {"closer"} else {"away"},if *careful {", carefully"} else {""})),
            Effect::Push {bands:far}=>Prose::new(format!("pushes the target {}",bands(far))),
            Effect::Pull {bands:far}=>Prose::new(format!("pulls the target {}",bands(far))),
            Effect::Summon {species,count:many}=>Prose::new(format!("summons {many} ")).then(self.rule(Rule::Species(*species))),
            Effect::Reveal {fact,..}=>Prose::new("reveals ").then(self.rule(Rule::Fact(*fact))),
            Effect::Trigger {ability}=>Prose::new("sets off ").then(self.rule(Rule::Ability(*ability))),
            Effect::If {when,then,otherwise}=>{
                let said=Prose::new("if ").then(self.predicate(when)).say(": ").then(self.effects(then));
                if otherwise.is_empty() {said} else {said.say("; otherwise ").then(self.effects(otherwise))}
            },
            Effect::Repeat {times,effects}=>Prose::new(format!("{times} times: ")).then(self.effects(effects)),
            Effect::Leave(how)=>Prose::new(match how {Leave::Flee=>"the user leaves the fight in flight",Leave::Surrender=>"the user yields"}),
            Effect::Stabilize=>Prose::new("halts a downed combatant's decline"),
            Effect::Protect {status,ticks:lasting}=>Prose::new("the user steps in front of blows at the target, ").then(self.rule(Rule::Status(*status))).say(format!(" for {}",ticks(*lasting))),
            Effect::Tempo=>Prose::new("grants the target an immediate decision"),
            Effect::Rearm=>Prose::new("takes a dropped weapon back up"),
            Effect::Rouse {vitality}=>Prose::new(format!("brings a stabilized combatant back up with {vitality} ")).then(self.rule(Rule::Gauge(pack.core.vitality))),
            Effect::Zone {state,present}=>Prose::new(format!("{} {} where the target stands",if *present {"leaves"} else {"clears"},pack.zone_tags.get(usize::from(*state)).map_or_else(||"a ground state".to_owned(),|zone|readable(&zone.name)))),
            Effect::Swap=>Prose::new("stows the weapon in hand and draws another"),
            Effect::Warn=>Prose::new("passes on the user's reading of every blow in flight"),
            Effect::Tell {share}=>Prose::new(format!("tells the target what the user is sure of, held at {} of the user's confidence",percent(i64::from(*share)))),
            Effect::Order {part}=>Prose::new(format!("orders the side onto the target{}",part.map_or(String::new(),|part|format!("'s {}",self.tag(part))))),
        }
    }
    fn effects(&self,effects:&[Effect])->Prose {Prose::join(effects.iter().map(|effect|self.effect(effect)),"; ")}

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
            if applies(&other.periodic)||other.triggers.iter().any(|(_,effects)|applies(effects)) {causes.push(Prose::new("bearing ").then(Prose::new(self.term_label(Term::Rule(Rule::Status(StatusId(index as u16)))))));}
        }
        for zone in pack.zone_tags.iter().filter(|zone|zone.status==Some(status)) {causes.push(Prose::new(format!("acting on {} ground",readable(&zone.name))));}
        for boss in pack.bridge.iter().flat_map(|bridge|&bridge.bosses) {
            for phase in boss.phases.iter().filter(|phase|phase.status==Some(status)) {causes.push(Prose::new(self.term_label(Term::Rule(Rule::Species(boss.species)))).say(format!(" below {} of its strength",percent(i64::from(phase.below)))));}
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
        let mut timing=format!("{} to begin",ticks(ability.startup));
        if ability.active>0 {timing.push_str(&format!(", {} active",ticks(ability.active)));}
        timing.push_str(&format!(", {} to recover",ticks(ability.recovery)));
        if ability.cooldown>0 {timing.push_str(&format!(", then {} before it can be used again",ticks(ability.cooldown)));}
        timing
    }

    fn explain(&self,term:Term)->Explained {
        let (pack,content,saved)=(self.pack(),&self.saved.content,self.saved);
        let title=proper_name(&self.term_label(term));
        match term {
            Term::Rule(Rule::Status(id))=>{
                let def=&pack.statuses[id.index()];
                let lasts=if def.duration>0 {ticks(def.duration)} else {"until something ends it".to_owned()};
                let stacking=match def.stacking {Stacking::Refresh=>"gaining it again starts its time over".to_owned(),Stacking::Add=>format!("gaining it again adds a stack, up to {}",def.max_stacks.max(1)),Stacking::Replace=>"gaining it again keeps whichever would end later".to_owned()};
                let mut changes:Vec<Prose>=Vec::new();
                if !def.modifiers.is_empty() {changes.push(self.modifiers(&def.modifiers));}
                if def.helpless {changes.push(Prose::new("cannot avoid, guard or react"));}
                if def.no_act {changes.push(Prose::new("cannot begin actions"));}
                if def.no_move {changes.push(Prose::new("cannot move"));}
                if def.open {changes.push(Prose::new(format!("is open: precise hits come {} easier",pack.rules.open_crit_shift)));}
                if !def.seals.is_empty() {changes.push(Prose::new(format!("cannot begin {} actions",self.tags(&def.seals))));}
                if let Some(guard)=def.defend {changes.push(Prose::new("meets blows with a ").name(Rule::Concept(if guard.kind==GuardKind::Block {Concept::Block} else {Concept::Parry}),spaced(guard.kind)).say(format!(" at guard {:+}",guard.bonus)));}
                for bias in &def.bias {changes.push(Prose::new(match bias {Bias::Compel(intent)=>format!("must choose {} actions",spaced(intent)),Bias::Forbid(intent)=>format!("may not choose {} actions",spaced(intent)),Bias::Fixate=>"must go for whoever caused it".to_owned(),Bias::Confuse=>"picks targets from both sides".to_owned()}));}
                let periodic=if def.periodic.is_empty() {Prose::default()} else {Prose::new(format!("Every {}: ",ticks(def.interval))).then(self.effects(&def.periodic))};
                let mut summary=Prose::new(format!("Lasts {lasts}; {stacking}."));
                if !changes.is_empty() {summary=summary.say(" While it lasts: ").then(Prose::join(changes,"; ")).say(".");}
                if !periodic.is_empty() {summary=summary.say(" ").then(periodic).say(".");}
                let causes=self.causes(id);
                let mut ends:Vec<Prose>=Vec::new();
                if def.duration>0 {ends.push(Prose::new(format!("its {} running out",ticks(def.duration))));}
                if !def.treat_tags.is_empty() {ends.push(Prose::new(format!("treatment of {}",self.tags(&def.treat_tags))));}
                let removers:Vec<Term>=pack.abilities.iter().enumerate().filter(|(_,ability)|any_effect(&ability.effects,|effect|matches!(effect,Effect::RemoveStatus {tag,..} if def.tags.contains(tag))||matches!(effect,Effect::Treat {class,..} if def.treat_tags.contains(class))))
                    .map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect();
                if !removers.is_empty() {ends.push(self.related(removers));}
                if pack.gauges.iter().any(|gauge|gauge.thresholds.iter().any(|threshold|threshold.status==id)) {ends.push(Prose::new(format!("the gauge coming back {} past its line",percent(i64::from(pack.rules.threshold_slack)))));}
                Explained::new("Status effect",title,summary).fact("Told as",self.told_as(TermKind::Status,id.0,&def.name))
                    .fact("On a trigger",Prose::join(def.triggers.iter().map(|(on,effects)|Prose::new(format!("when {}: ",spaced(on))).then(self.effects(effects))),"; "))
                    .fact("Caused by",causes).fact("Ended by",Prose::join(ends," · "))
                    .fact("Afterwards",Prose::new(if def.immunity>0 {format!("{} of immunity to control of its kind",ticks(def.immunity))} else {String::new()}))
                    .fact("After the fight",Prose::new(if def.lasting {"Carried out of the fight by whoever bears it"} else {""}))
            },
            Term::Rule(Rule::Wound(id))=>{
                let def=&pack.wounds[id.index()];
                let bleeding=if def.bleed==0 {String::new()} else if def.clots==0 {format!("Bleeds {} blood each upkeep until treated",def.bleed)} else {format!("Bleeds {} blood each upkeep for {}",def.bleed,count(def.clots,"upkeep"))};
                let healing=if def.permanent {"Never mends".to_owned()} else {format!("Mends in {}{}",count(def.heal_days,"day"),if def.needs_treatment {format!(", once treated; left untreated it takes {} as long",times(i64::from(pack.bridge.as_ref().map_or(1000,|bridge|bridge.untreated_heal))))} else {String::new()})};
                let mut summary=Prose::new(format!("A severity {} wound left by a blow that goes {} deep into ",def.severity,percent_span(i64::from(def.depth_min),i64::from(def.depth_max))))
                    .say(if def.part_tags.is_empty() {"a part".to_owned()} else {format!("a {} part",self.tags(&def.part_tags))});
                if !def.channels.is_empty() {summary=summary.say(" with ").then(Prose::join(def.channels.iter().map(|channel|self.rule(Rule::Channel(*channel)))," or ")).say(" damage");}
                let lost=if def.penalty>0 {format!("Takes {} of what the part gives",percent(i64::from(def.penalty)))} else {String::new()};
                let costs:Vec<&str>=[lost.as_str(),bleeding.as_str()].into_iter().filter(|cost|!cost.is_empty()).collect();
                summary=summary.say(if costs.is_empty() {".".to_owned()} else {format!(". {}.",costs.join("; "))}).say(format!(" {healing}."));
                Explained::new("Wound",title,summary).fact("Told as",self.told_as(TermKind::Wound,u16::from(id.0),&def.name))
                    .fact("Crippling",Prose::new(if def.cripples {"The part can be no better than crippled"} else {""}))
                    .fact("Pain",match pack.core.shock {Some(shock) if def.shock!=0=>Prose::new(format!("{:+} ",def.shock)).then(self.rule(Rule::Gauge(shock))),_=>Prose::default()})
            },
            Term::Rule(Rule::Part {body,part})=>{
                let (plan,def)=(&pack.bodies[body.index()],&pack.bodies[body.index()].parts[part.index()]);
                let weight:u32=plan.parts.iter().map(|other|u32::from(other.weight)).sum();
                let struck=u32::from(def.weight)*1000/weight.max(1);
                let mut summary=Prose::new("Part of a ").then(self.the(Term::Body(body))).say(format!(" body with {} ",def.integrity)).name(Rule::Concept(Concept::Integrity),"integrity")
                    .say(format!(": {} of the blows that land on the body find it, and {} of the damage done to it also comes off ",percent(i64::from(struck)),percent(i64::from(def.vital_share)))).then(self.rule(Rule::Gauge(pack.core.vitality)))
                    .say(format!(". It is wounded once {} of its integrity is gone and crippled at {}.",percent(i64::from(plan.wounded_at)),percent(i64::from(plan.crippled_at))));
                if def.severable {summary=summary.say(" It can be severed.");}
                Explained::new("Body part",title,summary).fact("Told as",self.told_as(TermKind::Part,def.name_tag.0,&def.name))
                    .fact("Attached to",def.parent.map_or_else(Prose::default,|parent|self.rule(Rule::Part {body,part:parent})))
                    .fact("Gives",Prose::join(def.capacities.iter().map(|(capacity,amount)|self.rule(Rule::Capacity(*capacity)).say(format!(" {}",percent(i64::from(*amount)))))," · "))
                    .fact("Holds",Prose::new(def.slots.iter().map(|slot|readable(&pack.slots[slot.index()])).collect::<Vec<_>>().join(", ")))
            },
            Term::Rule(Rule::Ability(id))=>{
                let def=&pack.abilities[id.index()];let named=saved.text.term(TermKind::Ability,id.0);
                let technique=pack.families.iter().any(|family|family.abilities.contains(&id));
                let intents=def.intents.iter().map(spaced).collect::<Vec<_>>().join(" and ");
                let costs=Prose::join(def.costs.iter().map(|(gauge,amount)|Prose::new(format!("{amount} ")).then(self.rule(Rule::Gauge(*gauge))))," and ");
                let mut summary=Prose::new(format!("{} {} that takes {}.",if technique {"A weapon technique for"} else {"An action for"},if intents.is_empty() {"no purpose of its own".to_owned()} else {intents},self.ability_timing(def)));
                if !costs.is_empty() {summary=summary.say(" Costs ").then(costs).say(if def.overdraw {", or recovery time for what cannot be paid." } else {"."});}
                if !def.effects.is_empty() {summary=summary.say(" It ").then(self.effects(&def.effects)).say(".");}
                let tells=Prose::join(def.telegraph.iter().map(|tell|Prose::new(format!("at tick {}: ",tell.at)).then(self.rule(Rule::Cue(tell.cue))).say(" (").name(Rule::Concept(Concept::Specificity),"specificity").say(format!(" {})",tell.specificity)))," · ");
                let mut needs:Vec<Prose>=Vec::new();
                if def.hands>0 {needs.push(Prose::new(count(def.hands,"hand")));}
                if def.proficiency>0 {needs.push(self.scaled(ScaleName::SkillProficiency,def.proficiency).say(" ").then(self.the(Word::Proficiency)));}
                if def.requires!=Predicate::True {needs.push(self.predicate(&def.requires));}
                if def.target_requires!=Predicate::True {needs.push(Prose::new("of the target: ").then(self.predicate(&def.target_requires)));}
                let mut stopped:Vec<Prose>=Vec::new();
                if def.interrupt.by_stagger {stopped.push(match pack.core.staggered {Some(status)=>Prose::new("being ").then(self.rule(Rule::Status(status))).say(" while it begins"),None=>Prose::new("a stagger while it begins")});}
                if def.interrupt.by_damage {stopped.push(Prose::new("any damage while it begins"));}
                // Where it stands is what its mentions are marked by, said here with the reason.
                let standing=saved.text.standing(pack,id);
                let tagged=|tag:Option<a2_battle::TagId>|tag.is_some_and(|tag|def.tags.contains(&tag));
                let ranks=saved.text.ranks;
                let why=match standing {
                    Standing::Ultimate=>"Ultimate: the one technique of its kind, marked as such.",
                    Standing::Signature if tagged(ranks.heavy)=>"Signature: a heavy blow.",
                    Standing::Signature if def.charges>0=>"Signature: it can be used only so many times in a fight.",
                    Standing::Signature=>"Signature: it is paid for in momentum, which only fighting builds.",
                    Standing::Skill if tagged(ranks.skill)=>"Skill: a named technique.",
                    Standing::Skill if def.proficiency>0=>"Skill: it asks a proficiency.",
                    Standing::Skill=>"Skill: it cannot be used again at once.",
                    Standing::Basic=>"Basic: free to repeat, and told by its verb.",
                };
                let eyebrow=match (technique,standing) {(false,_)=>"Action",(true,Standing::Basic)=>"Technique",(true,Standing::Skill)=>"Skill technique",(true,Standing::Signature)=>"Signature technique",(true,Standing::Ultimate)=>"Ultimate technique"};
                Explained::new(eyebrow,title,summary)
                    .fact("Standing",Prose::new(why))
                    .fact("Told as",match named {Some(named) if named.known.is_some()=>Prose::new(format!("“{}” by those who do not know it by name",named.text)),Some(named)=>Prose::new(format!("“{}”",named.text)),None=>Prose::default()})
                    .fact("Reach",Prose::new(match def.reach {Some(reach)=>format!("{}, at {} target",count(reach,"band"),article(&spaced(def.target))),None=>format!("the weapon's, at {} target",article(&spaced(def.target)))}))
                    .fact("Needs",Prose::join(needs,"; ")).fact("Tells",tells)
                    .fact("Stopped by",if stopped.is_empty() {Prose::default()} else {Prose::join(stopped," or ").say(if def.interrupt.refund {"; its cost comes back"} else {""})})
                    .fact("Fires when",def.reaction.map_or_else(Prose::default,|reaction|Prose::new(format!("{}{}",spaced(reaction.on),reaction.tag.map_or(String::new(),|tag|format!(" by a {} action",self.tag(tag)))))))
                    .fact("Uses",Prose::new(if def.charges>0 {format!("{} a fight",def.charges)} else {String::new()}))
                    .fact("Comes with",self.granted_by(id))
            },
            Term::Rule(Rule::Gauge(id))=>{
                let def=&pack.gauges[id.index()];
                let mut maximum=Prose::new(if def.max_base!=0||def.max_stat.is_none() {def.max_base.to_string()} else {String::new()});
                if let Some(stat)=def.max_stat {let joiner=if maximum.is_empty() {""} else {" + "};maximum=maximum.say(joiner).then(self.rule(Rule::Stat(stat)));}
                let mut drift=Prose::default();
                if def.regen!=0||def.regen_stat.is_some() {
                    drift=Prose::new(format!("{} each upkeep",def.regen.abs()));
                    if let Some(stat)=def.regen_stat {drift=drift.say(" + ").then(self.rule(Rule::Stat(stat)));}
                    drift=drift.say(format!(", toward {} of its maximum; an upkeep comes every {}",percent(i64::from(def.rest)),ticks(pack.rules.upkeep_ticks)));
                }
                let lines=Prose::join(def.thresholds.iter().map(|threshold|Prose::new(format!("{} {}: ",if threshold.below {"below"} else {"at or above"},percent(i64::from(threshold.share)))).then(self.rule(Rule::Status(threshold.status))))," · ");
                let mut summary=Prose::new(gauge_role(pack,id).unwrap_or("A measure every combatant carries through a fight."))
                    .say(" Its maximum is ").then(maximum).say(match def.start {1000=>" and it starts full.".to_owned(),0=>" and it starts empty.".to_owned(),share=>format!(" and it starts at {} of that.",percent(i64::from(share)))});
                if !drift.is_empty() {summary=summary.say(" It drifts by ").then(drift).say(".");}
                let spent:Vec<Term>=pack.abilities.iter().enumerate().filter(|(_,ability)|ability.costs.iter().any(|(gauge,_)|*gauge==id)).map(|(index,_)|Term::Rule(Rule::Ability(AbilityId(index as u16)))).collect();
                Explained::new("Gauge",title,summary).fact("Told as",self.told_as(TermKind::Gauge,u16::from(id.0),&def.name))
                    .fact("Lines",lines)
                    .fact("Seen by others",Prose::new(match def.visibility {Visibility::Banded=>format!("in {} coarse bands",pack.rules.health_bands),Visibility::Hidden=>"never".to_owned()}))
                    .fact("After the fight",Prose::new(if def.persistent {"Leaves the fight with whoever carries it"} else {""})).fact("Spent by",self.related(spent))
            },
            Term::Rule(Rule::Stat(id))=>{
                let def=&pack.stats[id.index()];
                let terms=Prose::join(def.terms.iter().map(|term|match term.source {StatSource::Attribute(attribute)=>self.rule(Rule::Attribute(attribute)),StatSource::Stat(stat)=>self.rule(Rule::Stat(stat))}.say(format!(" × {}",scales::factor(i64::from(term.permille)))))," + ");
                let mut formula=if def.base!=0||terms.is_empty() {Prose::new(def.base.to_string())} else {Prose::default()};
                if !terms.is_empty() {let joiner=if formula.is_empty() {""} else {" + "};formula=formula.say(joiner).then(terms);}
                if !def.scale_by.is_empty() {formula=formula.say(", scaled by ").then(self.list(def.scale_by.iter().map(|capacity|Term::Rule(Rule::Capacity(*capacity)))));}
                formula=formula.say(format!(", kept within {} to {}",def.min,def.max));
                let mut changed:Vec<Term>=pack.statuses.iter().enumerate().filter(|(_,status)|status.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Status(StatusId(index as u16)))).collect();
                changed.extend(pack.equipment.iter().enumerate().filter(|(_,piece)|piece.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16)))));
                changed.extend(pack.stances.iter().enumerate().filter(|(_,stance)|stance.modifiers.iter().any(|modifier|modifier.stat==id)).map(|(index,_)|Term::Rule(Rule::Stance(a2_battle::StanceId(index as u8)))));
                let mut feeds:Vec<Term>=pack.stats.iter().enumerate().filter(|(_,stat)|stat.terms.iter().any(|term|term.source==StatSource::Stat(id))).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8)))).collect();
                feeds.extend(pack.gauges.iter().enumerate().filter(|(_,gauge)|gauge.max_stat==Some(id)||gauge.regen_stat==Some(id)).map(|(index,_)|Term::Rule(Rule::Gauge(GaugeId(index as u8)))));
                let summary=Prose::new(stat_role(pack,id).unwrap_or("A number worked out for each combatant from what they are and what they carry.")).say(" It is ").then(formula).say(".");
                Explained::new("Stat",title,summary)
                    .fact("Stages",if def.stage_cap>0 {Prose::new("each ").name(Rule::Concept(Concept::Stage),"stage").say(format!(" moves it {}, up to {} either way",percent(i64::from(def.stage_step)),def.stage_cap))} else {Prose::default()})
                    .fact("Changed by",self.related(changed)).fact("Feeds",self.related(feeds))
            },
            Term::Rule(Rule::Channel(id))=>{
                let def=&pack.channels[id.index()];
                let summary=Prose::new(format!("A way damage is delivered. Of what armor absorbs of it, {} wears the armor and {} still reaches the body as blunt trauma; {} of the force that lands comes off footing, and it takes a part off once {} of the part's integrity is gone.{}",
                    percent(i64::from(def.ablation)),percent(i64::from(def.transfer)),percent(i64::from(def.poise)),percent(i64::from(def.sever_at)),if def.elemental {" It is elemental."} else {""}));
                let wounds=pack.wounds.iter().enumerate().filter(|(_,wound)|wound.channels.contains(&id)).map(|(index,_)|Term::Rule(Rule::Wound(a2_battle::WoundId(index as u8))));
                let weapons=pack.equipment.iter().enumerate().filter(|(_,piece)|matches!(&piece.kind,EquipKind::Weapon(weapon) if weapon.channel==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16))));
                Explained::new("Damage channel",title,summary).fact("Told as",self.told_as(TermKind::Channel,u16::from(id.0),&def.name))
                    .fact("Pain",match pack.core.shock {Some(shock)=>Prose::new(format!("{} of the damage that reaches the body, as ",percent(i64::from(def.shock)))).then(self.rule(Rule::Gauge(shock))),None=>Prose::default()})
                    .fact("Wounds",self.list(wounds)).fact("Dealt by",self.related(weapons))
            },
            Term::Rule(Rule::Family(id))=>{
                let def=&pack.families[id.index()];
                let weapons:Vec<Term>=pack.equipment.iter().enumerate().filter(|(_,piece)|matches!(&piece.kind,EquipKind::Weapon(weapon) if weapon.family==id)).map(|(index,_)|Term::Rule(Rule::Equipment(a2_battle::EquipmentId(index as u16)))).collect();
                let learning=pack.bridge.as_ref().map_or(String::new(),|bridge|format!(" Each action resolved with one teaches {} of what is still to learn of the family.",percent(i64::from(bridge.use_gain))));
                let summary=Prose::new(format!("A family of weapons that share their techniques: {} and {}. Skill with one is ",count(def.abilities.len() as i64,"technique"),count(weapons.len() as i64,"weapon")))
                    .then(self.the(Word::Proficiency)).say(format!(" with them all.{learning}"));
                Explained::new("Weapon family",title,summary).fact("Told as",self.told_as(TermKind::Family,u16::from(id.0),&def.name))
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability))))).fact("Weapons",self.related(weapons))
            },
            Term::Rule(Rule::Cue(id))=>{
                let shown:Vec<Prose>=pack.abilities.iter().enumerate().flat_map(|(index,ability)|ability.telegraph.iter().filter(|tell|tell.cue==id).map(move |tell|(index,tell)))
                    .map(|(index,tell)|Prose::new(self.term_label(Term::Rule(Rule::Ability(AbilityId(index as u16))))).say(format!(" at tick {} (specificity {})",tell.at,tell.specificity))).collect();
                let thresholds=pack.rules.read_thresholds.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
                let summary=Prose::new(format!("What a watcher sees as a technique begins: {} show it. How much it gives away is its ",count(shown.len() as i64,"technique"))).name(Rule::Concept(Concept::Specificity),"specificity")
                    .say(format!(", and reading each level takes perception of {thresholds}."));
                Explained::new("Tell",title,summary).fact("Told as",self.told_as(TermKind::Cue,id.0,&pack.cues[id.index()].name)).fact("Shown by",Prose::join(shown," · "))
            },
            Term::Rule(Rule::Attribute(id))=>{
                let feeds=pack.stats.iter().enumerate().filter(|(_,stat)|stat.terms.iter().any(|term|term.source==StatSource::Attribute(id))).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8))));
                let grows=pack.bridge.as_ref().and_then(|bridge|bridge.attributes.iter().find(|(attribute,_,_)|*attribute==id)).map_or(String::new(),|(_,base,per_level)|format!(" A player's is {base}, and {} more for each level past the first.",percent(i64::from(*per_level))));
                let summary=Prose::new(format!("A raw measure of a combatant, set by its kind, that stats are worked out from.{grows}"));
                Explained::new("Attribute",title,summary).fact("Feeds",self.related(feeds))
            },
            Term::Rule(Rule::Capacity(id))=>{
                let scales=pack.stats.iter().enumerate().filter(|(_,stat)|stat.scale_by.contains(&id)).map(|(index,_)|Term::Rule(Rule::Stat(StatId(index as u8))));
                let role=if pack.core.grip==Some(id) {" The engine reads it as grip: what holds a weapon."} else if pack.core.mobility==Some(id) {" The engine reads it as mobility: what moves a body."} else {""};
                let summary=Prose::new(format!("What a body's parts give together. A wounded part gives {} of its share and a crippled one {}; what is lost scales the stats that rest on it.{role}",percent(i64::from(pack.rules.capacity_wounded)),percent(i64::from(pack.rules.capacity_crippled))));
                Explained::new("Capacity",title,summary).fact("Scales",self.related(scales))
            },
            Term::Rule(Rule::Stance(id))=>{
                let def=&pack.stances[id.index()];
                Explained::new("Stance",title,Prose::new("A way of standing an action is taken in. While held: ").then(self.modifiers(&def.modifiers)).say("."))
            },
            Term::Rule(Rule::Prosthetic(id))=>{
                let def=&pack.prosthetics[id.index()];
                let gives=Prose::join(def.capacities.iter().map(|(capacity,share)|Prose::new(format!("{} of the ",percent(i64::from(*share)))).then(self.rule(Rule::Capacity(*capacity))))," and ");
                let summary=Prose::new(format!("A made part worn where a lost {} part was. It gives back ",self.tags(&def.part_tags))).then(gives).say(format!(" the natural part gave, and is knocked off after taking {} of that part's integrity.",percent(i64::from(def.integrity))));
                Explained::new("Made part",title,summary)
            },
            Term::Rule(Rule::Fact(id))=>{
                let def=&pack.facts[id.index()];
                let role=if pack.core.signature==Some(id) {" The engine reads it as knowing the look of a technique: its tells can then be read for what they are."} else if pack.core.resists==Some(id) {" The engine reads it as knowing that a kind of creature shrugs off a channel."} else {""};
                let mut summary=Prose::new(format!("Something a combatant can know about an opponent, learned by watching or brought in as a briefing; it is acted on once held with confidence {} of 255.{role}",pack.rules.known_confidence));
                if let Some(other)=def.contradicts {summary=summary.say(" Seeing it firsthand discards ").then(self.rule(Rule::Fact(other))).say(" held on someone's word.");}
                Explained::new("Battle knowledge",title,summary).fact("Told as",self.told_as(TermKind::Fact,id.0,&def.name))
            },
            Term::Rule(Rule::Equipment(id))=>{
                let def=&pack.equipment[id.index()];
                let (eyebrow,mut summary)=match &def.kind {
                    EquipKind::Weapon(weapon)=>(if def.natural {"Natural weapon"} else {"Weapon in a fight"},Prose::new(if def.natural {"Part of the body that bears it, in the "} else {"A weapon of the "}).then(self.rule(Rule::Family(weapon.family)))
                        .say(format!(" family: power {} as ",weapon.power)).then(self.rule(Rule::Channel(weapon.channel)))
                        .say(format!(" damage at reach {}, held in {}, past {} of armor, and stopping {} when it blocks.",weapon.reach,count(weapon.hands,"hand"),percent(i64::from(weapon.penetration)),weapon.block))),
                    EquipKind::Armor(armor)=>("Armor in a fight",Prose::new("Armor over ").say(armor.covers.iter().map(|(tag,share)|format!("{} parts ({})",self.tag(*tag),percent(i64::from(*share)))).collect::<Vec<_>>().join(", ")).say(", stopping ")
                        .then(Prose::join(armor.protection.iter().map(|(channel,amount)|Prose::new(format!("{amount} ")).then(self.rule(Rule::Channel(*channel))))," · ")).say(".")),
                };
                summary=summary.say(format!(" It has {} ",def.integrity)).name(Rule::Concept(Concept::Integrity),"integrity").say(if def.encumbrance!=0 {format!(" and slows its bearer by {}.",percent(i64::from(def.encumbrance)))} else {".".to_owned()});
                let world=saved.world.links.equipment.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|kind|self.the(Ref::Kind(a2_base::ids::ItemKindId(kind as u16))));
                Explained::new(eyebrow,title,summary).fact("Told as",self.told_as(TermKind::Equipment,id.0,&def.name)).fact("In the world",world)
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability))))).fact("While carried",self.modifiers(&def.modifiers))
            },
            Term::Rule(Rule::Species(id))=>{
                let def=&pack.species[id.index()];
                let mut summary=Prose::new("A kind of combatant with a ").then(self.the(Term::Body(def.body))).say(" body that fights by the ").then(self.the(Term::Doctrine(def.doctrine)))
                    .say(format!(" doctrine. Its parts are {} as sturdy as the body plan's, and at zero ",percent(i64::from(def.bulk)))).then(self.rule(Rule::Gauge(pack.core.vitality))).say(if def.downed {" it falls unconscious instead of dying."} else {" it dies."});
                if !def.scales.is_empty() {summary=summary.say(" It holds ").then(Prose::join(def.scales.iter().map(|(gauge,scale)|Prose::new(format!("{} of the usual ",percent(i64::from(*scale)))).then(self.rule(Rule::Gauge(*gauge)))),", ")).say(".");}
                let world=saved.world.links.monsters.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|monster|self.the(Ref::Monster(a2_base::ids::MonsterId(monster as u16))));
                Explained::new("Kind of combatant",title,summary).fact("Told as",self.told_as(TermKind::Species,id.0,&def.name)).fact("In the world",world)
                    .fact("Attributes",Prose::join(def.attributes.iter().enumerate().map(|(index,value)|self.rule(Rule::Attribute(a2_battle::AttributeId(index as u8))).say(format!(" {value}")))," · "))
                    .fact("Gauges",self.list(def.gauges.iter().map(|gauge|Term::Rule(Rule::Gauge(*gauge)))))
                    .fact("Natural weapons",self.list(def.equipment.iter().map(|piece|Term::Rule(Rule::Equipment(*piece))))).fact("Carries",self.list(def.loadout.iter().map(|piece|Term::Rule(Rule::Equipment(*piece)))))
                    .fact("Techniques",self.list(def.abilities.iter().map(|ability|Term::Rule(Rule::Ability(*ability)))))
            },
            Term::Rule(Rule::Concept(concept))=>Explained::new("Rule of the fight",title,self.concept(concept)),
            Term::Consumable(id)=>{
                let def=&pack.items[id.index()];let used=&pack.abilities[def.ability.index()];
                let summary=Prose::new("Something carried into a fight and used up: using it is ").then(self.rule(Rule::Ability(def.ability))).say(format!(", which takes {}",self.ability_timing(used)))
                    .say(if used.effects.is_empty() {".".to_owned()} else {" and ".to_owned()}).then(if used.effects.is_empty() {Prose::default()} else {self.effects(&used.effects).say(".")});
                let world=saved.world.links.consumables.iter().position(|mirrored|*mirrored==Some(id)).map_or_else(Prose::default,|kind|self.the(Ref::Kind(a2_base::ids::ItemKindId(kind as u16))));
                Explained::new("Carried into a fight",title,summary).fact("Told as",self.told_as(TermKind::Item,id.0,&def.name)).fact("In the world",world)
            },
            Term::Doctrine(id)=>{
                let def=&pack.doctrines[id.index()];
                let weights=def.utility.iter().map(|(intent,weight)|format!("{} {}",spaced(intent),percent(i64::from(*weight)))).collect::<Vec<_>>().join(", ");
                let mut summary=Prose::new(format!("A way of fighting: {} tried in order, then whatever weighs most{}. Leaves below {} ",count(def.rules.len() as i64,"rule"),if weights.is_empty() {String::new()} else {format!(" ({weights})")},percent(i64::from(def.retreat_below))))
                    .then(self.rule(Rule::Gauge(pack.core.vitality))).say(format!(" and drinks below {}, where the combatant brings no thresholds of its own (0% is never); it discounts danger to itself by {}.",percent(i64::from(def.potion_below)),percent(i64::from(def.boldness))));
                if def.mercy {summary=summary.say(" It accepts a surrender.");}
                if def.focus {summary=summary.say(" It joins the target its allies are on.");}
                let mut users:Vec<Term>=pack.species.iter().enumerate().filter(|(_,species)|species.doctrine==id).map(|(index,_)|Term::Rule(Rule::Species(a2_battle::SpeciesId(index as u16)))).collect();
                users.extend(pack.bridge.iter().flat_map(|bridge|&bridge.bosses).filter(|boss|boss.phases.iter().any(|phase|phase.doctrine==id)).map(|boss|Term::Rule(Rule::Species(boss.species))));
                let mut users_listed:Vec<Term>=Vec::new();
                for user in users {if !users_listed.contains(&user) {users_listed.push(user);}}
                Explained::new("Doctrine",title,summary).fact("Fought by",self.related(users_listed))
                    .fact("First rules",Prose::join(def.rules.iter().take(6).map(|rule|{
                        let when=self.predicate(&rule.when);
                        let does=match rule.ability {a2_battle::pack::AbilityRef::Id(ability)=>self.rule(Rule::Ability(ability)),a2_battle::pack::AbilityRef::Tag(tag)=>Prose::new(format!("the first {} action that can be taken",self.tag(tag)))};
                        if when.is_empty() {does} else {Prose::new("when ").then(when).say(": ").then(does)}
                    })," · "))
            },
            Term::Body(id)=>{
                let def=&pack.bodies[id.index()];
                let summary=Prose::new(format!("A body plan of {}. A part is wounded once {} of its integrity is gone and crippled at {}; the body holds {} {} in engagement at once.",count(def.parts.len() as i64,"part"),percent(i64::from(def.wounded_at)),percent(i64::from(def.crippled_at)),def.engage,if def.engage==1 {"enemy"} else {"enemies"}));
                Explained::new("Body plan",title,summary).fact("Parts",self.list((0..def.parts.len()).map(|part|Term::Rule(Rule::Part {body:id,part:PartId(part as u8)}))))
            },
            Term::Skill(id)=>{
                let careers=content.careers.iter().filter(|career|career.slot==Some(id)).map(|career|Term::Career(career.id));
                let holders=saved.world.players.iter().filter(|player|player.slots.contains(&Some(id))).count();
                let ladder=self.scale(ScaleName::SkillProficiency);
                let (least,most)=(ladder.read(i32::MIN),ladder.read(i32::MAX));
                let summary=Prose::new("A skill a player holds in one of two ").then(self.the(Word::SkillSlot)).say("s. ").name(Word::Proficiency,"Proficiency")
                    .say(" with it grows with use, from ").name(Term::Scale(ladder.def.id),least.short()).say(" toward ").name(Term::Scale(ladder.def.id),most.short())
                    .say(format!(", and is lost when the skill leaves its slot. {}.",self.moment.count(holders,saved.world.players.len(),"ended the run with it slotted","had it slotted")));
                Explained::new("Skill",title,summary).fact("Slotted by",self.list(careers))
            },
            Term::Fact(id)=>{
                let def=&content.facts[id.index()];
                let about=def.args.iter().map(spaced).collect::<Vec<_>>().join(" and ");
                // What it is in a sentence; how it fades, is kept back, spreads and sells are figures of their own under it.
                let summary=Prose::new("Something a player can hold a ").then(self.the(Word::Belief)).say(format!(" about: {} of {}.",
                    match def.value {a2_content::FactType::Bool=>"whether something is so".to_owned(),other=>article(&spaced(other))},if about.is_empty() {"the world at large".to_owned()} else {article(&about)}));
                let holders=saved.world.players.iter().filter(|player|player.beliefs.iter().any(|belief|belief.key.kind==id)).count();
                Explained::new("Kind of fact",title,summary)
                    .fact("Certainty",Prose::new(if def.decay_per_day>0 {format!("fades by {} a day unless confirmed",percent(i64::from(def.decay_per_day)))} else {"does not fade".to_owned()}))
                    .fact("Telling",Prose::new(format!("kept back at secrecy {}, spreads as news at {}{}",percent(i64::from(def.secrecy.get())),percent(i64::from(def.news.get())),if def.price>0 {format!(", sells for about {} col",def.price)} else {String::new()})))
                    .fact("Held by",Prose::new(format!("{holders} of {} players {}",saved.world.players.len(),self.moment.when())))
                    .fact("Lies",Prose::new(if def.lie_allowed {"May be told falsely"} else {"Cannot be told falsely"}))
            },
            Term::Career(id)=>{
                let def=&content.careers[id.index()];
                let holders=saved.world.players.iter().filter(|player|player.mind.career.as_ref().is_some_and(|held|*held==id)).count();
                let goals=def.goals.iter().map(|(goal,weight)|format!("{} {}",readable(&content.goals[goal.index()].name),percent(i64::from(*weight)))).collect::<Vec<_>>().join(", ");
                let mut summary=Prose::new(format!("A career: a player's own chosen way of getting by, which weights the goals they take up{}.",if goals.is_empty() {String::new()} else {format!(" ({goals})")}));
                if let Some(skill)=def.slot {summary=summary.say(" It wants ").then(self.the(Term::Skill(skill))).say(" slotted.");}
                summary=summary.say(format!(" {}; a change of career takes one better by {} on {} reviews running.",self.moment.count(holders,saved.world.players.len(),"ended the run in it","were in it"),percent(i64::from(content.tuning.career_margin)),content.tuning.career_reviews));
                Explained::new("Career",title,summary)
            },
            Term::Trait(id)=>{
                let def=&content.traits[id.index()];
                // What is true of every axis alike is said once, under the word for them all.
                if def.family==TraitFamily::Temperament {return self.axis(def);}
                let about=match &def.about {
                    TraitAbout::Nothing=>None,
                    TraitAbout::Weapon(kind)=>Some(("For",self.the(Term::WeaponType(*kind)))),
                    TraitAbout::Skill(skill)=>Some(("For",self.the(Term::Skill(*skill)))),
                    // A knack is a build node of the fight rules: it is for the techniques that node changes in its holder's hands.
                    TraitAbout::Knack(node)=>Some(("Technique",Prose::new(self.knack_techniques(node)))),
                    TraitAbout::Feared(feared)=>Some(("Feared",Prose::new(&feared.what))),
                };
                let prices=(1..=5u8).map(|level|{let points=def.cost(level).abs();if level==1 {format!("{} at level {}",count(points,"point"),scales::numeral(level))} else {format!("{points} at {}",scales::numeral(level))}}).collect::<Vec<_>>().join(", ");
                let (costs,refunds)=match def.weight.signum() {1=>(prices,String::new()),-1=>(String::new(),prices),_=>(String::new(),String::new())};
                let holders=saved.world.players.iter().filter(|player|player.sheet.level(id)>0).count();
                let mut told=Explained::new(character::family_words(def.family).0,def.title.clone(),self.trait_summary(def)).fact("Levels",level_words(&def.levels))
                    .fact("What it does",Prose::join(def.modifiers.iter().map(|modifier|self.person_modifier(modifier,"level")),"; "));
                if let Some((label,value))=about {told=told.fact(label,value);}
                told.fact("Opposite",def.opposite.map_or_else(Prose::default,|opposite|self.the(Term::Trait(opposite)).say(": nobody holds both")))
                    .fact("Costs",Prose::new(costs)).fact("Gives back",Prose::new(refunds))
                    .fact("Comes with",self.list(content.backgrounds.iter().filter(|background|background.grants.iter().any(|(granted,_)|*granted==id)).map(|background|Term::Background(background.id))))
                    .fact("Held by",Prose::new(format!("{holders} of {} players in this run",saved.world.players.len())))
                    .fact("Described as",Prose::new(&def.describe))
            },
            Term::Background(id)=>{
                let def=&content.backgrounds[id.index()];
                let lived=saved.world.players.iter().filter(|player|player.sheet.background==id).count();
                let summary=Prose::new(format!("A life someone had outside, which a life story opens on: “{}”. {lived} of {} players in this run came from it.",character::first_line_of_all(def),saved.world.players.len()));
                Explained::new("Background",def.title.clone(),summary).fact("Ages",Prose::new(if def.age_min==def.age_max {def.age_min.to_string()} else {format!("{} to {}",def.age_min,def.age_max)}))
                    .fact("Costs",Prose::new(format!("{} of the {} a sheet is built from",count(def.cost,"point"),content.population.sheet_budget)))
                    .fact("Comes with",Prose::join(def.grants.iter().map(|(kind,level)|self.the(Term::Trait(*kind)).say(format!(" {}",scales::numeral(*level))))," · "))
                    .fact("Comfort foods",Prose::new(def.comfort_foods.iter().map(|dish|content.comfort_foods[dish.index()].as_str()).collect::<Vec<_>>().join(" · ")))
            },
            Term::WeaponType(id)=>{
                let def=&content.weapon_types[id.index()];
                let aptitudes:Vec<&a2_content::TraitDef>=content.traits.iter().filter(|held|held.about==TraitAbout::Weapon(id)).collect();
                let apt=saved.world.players.iter().filter(|player|aptitudes.iter().any(|held|player.sheet.level(held.id)>0)).count();
                let family=saved.world.links.family_types.iter().position(|kind|*kind==Some(id)).map(|index|Rule::Family(a2_battle::FamilyId(index as u8)));
                let summary=Prose::new(format!("A kind of weapon the world knows: what an aptitude is for and what a weapon is one of. {apt} of {} players in this run hold an aptitude for it.",saved.world.players.len()));
                Explained::new("Weapon type",def.title.clone(),summary)
                    .fact("Aptitude",self.list(aptitudes.iter().map(|held|Term::Trait(held.id))))
                    .fact("Weapons",Prose::join(content.items.iter().filter(|item|item.weapon_type==Some(id)).map(|item|self.the(Ref::Kind(item.id)))," · "))
                    .fact("In a fight",family.map_or_else(Prose::default,|family|self.rule(family).say(": the family whose techniques its weapons share")))
            },
            Term::Pattern(id)=>{
                let phases:Vec<Prose>=content.bosses.iter().filter(|boss|self.reached_boss(boss.id)).flat_map(|boss|boss.phases.iter().enumerate().filter(|(_,phase)|phase.pattern==id).map(move |(index,phase)|(boss,index,phase)))
                    .map(|(boss,index,phase)|self.the(Ref::Boss(boss.id)).say(if index==0 {" from the start".to_owned()} else {format!(" below {} of its strength",percent(i64::from(phase.below_hp.get())))})).collect();
                let name=&content.patterns[id.index()].name;
                let looks=pack.bridge.iter().flat_map(|bridge|&bridge.bosses).flat_map(|boss|&boss.patterns).find(|(pattern,_)|pattern==name).map(|(_,tag)|self.tagged(*tag)).unwrap_or_default();
                let summary=Prose::new("A named way a ").then(self.the(Word::FloorBoss)).say(" fights through one of its ").name(Word::Phase,"phases")
                    .say(format!(". Believing a phase follows it is knowing the look of {} before they are thrown.",count(looks.len() as i64,"technique")));
                Explained::new("Boss pattern",title,summary).fact("Fought as",Prose::join(phases," · ")).fact("Techniques",self.list(looks))
            },
            Term::Condition(id)=>{
                let def=&content.conditions[id.index()];
                let summary=Prose::new(&def.describe).say(format!(" Lasts {}{}.",scales::duration(u32::from(def.lasts_minutes)),if def.graded {format!(", held at a grade from {} to {}",scales::numeral(1),scales::numeral(5))} else {String::new()}));
                let mut fight=Prose::new(def.in_a_fight.as_deref().unwrap_or_default());
                if let Some(status)=saved.world.links.conditions.get(id.index()).copied().flatten() {
                    let lead=if fight.is_empty() {"Whoever carries it enters a fight "} else {" Whoever carries it enters a fight "};
                    fight=fight.say(lead).then(self.rule(Rule::Status(status))).say(if def.graded {", a stack for each grade."} else {"."});
                }
                let craved=Prose::join(content.habits.iter().filter(|habit|habit.without==id).map(|habit|Prose::new("a day without, once dependent on ").then(self.the(Term::Habit(habit.id))))," · ");
                Explained::new("Condition",def.title.clone(),summary)
                    .fact("Slot",def.slot.map_or_else(Prose::default,|slot|Prose::new(format!("{}: another {} condition takes its place",slot.name(),slot.name()))))
                    .fact("While it lasts",Prose::join(def.modifiers.iter().map(|modifier|self.person_modifier(modifier,"grade")),"; "))
                    .fact("In a fight",fight)
                    .fact("Becomes",def.then.map_or_else(Prose::default,|next|self.the(Term::Condition(next)).say(" when it runs out")))
                    .fact("Follows",self.list(content.conditions.iter().filter(|other|other.then==Some(id)).map(|other|Term::Condition(other.id))))
                    .fact("Brought on by",craved)
            },
            Term::Trap(kind)=>{
                let rules=content.dungeon;
                let Some(def)=content.trap_kind(kind) else {return Explained::new("Trap",kind.name().to_owned(),Prose::new("A kind of trap this world does not set."));};
                let set:Vec<&a2_content::TrapDef>=content.traps.iter().filter(|trap|trap.kind==kind&&self.reached_location(trap.location)).collect();
                let (sprung,spotted,disarmed)=set.iter().fold((0u32,0u32,0u32),|(sprung,spotted,disarmed),trap|{let state=saved.world.traps[trap.id.index()];(sprung+u32::from(state.sprung),spotted+u32::from(state.spotted),disarmed+u32::from(state.disarmed))});
                let searching=content.runtime.skill(a2_content::runtime::SkillName::Searching).map(Term::Skill);
                let reach=|said:&str|match searching {Some(skill)=>Prose::default().name(skill,said),None=>Prose::new(said)};
                let mut does=Vec::new();
                if def.harm>0 {does.push(Prose::new(format!("takes {} of the most hit points of whoever springs it",percent(i64::from(def.harm)))));}
                if def.fatigue>0 {does.push(Prose::new(format!("adds {} to their fatigue",percent(i64::from(def.fatigue)))));}
                if let Some((part,wound))=&def.wound {does.push(Prose::new(format!("leaves a {} in the {}, open until it is dressed",wound.replace('-'," "),part.replace('-'," "))));}
                if let Some(condition)=def.condition {does.push(Prose::new("leaves them ").then(self.the(Term::Condition(condition))).say(format!(" for {}",scales::duration(u32::from(content.conditions[condition.index()].lasts_minutes)))));}
                if def.brings>0 {does.push(Prose::new(format!("brings {} of the place's creatures down on everyone there",count(u32::from(def.brings),"more group"))));}
                Explained::new("Trap",def.title.clone(),Prose::new(&def.describe))
                    .fact("Noticed",Prose::new("by the best ").then(reach("searching reach")).say(format!(" in the group plus {} when walking through or {} when searching the place, less the trap's difficulty, as odds in a thousand; a trap anyone there holds to be set is found",rules.notice_walking,rules.notice_searching)))
                    .fact("Made safe",if def.disarm==0 {Prose::new("by nobody: one that is noticed is gone round")} else {Prose::new("while searching, by a ").then(reach("searching reach")).say(format!(" of {} or more, for {}; noticed while walking, it is gone round",def.disarm,scales::duration(rules.rearm_minutes)))})
                    .fact("Sprung",if does.is_empty() {Prose::new("it does nothing")} else {Prose::new("it ").then(Prose::join(does,"; "))})
                    .fact("Set in",if set.is_empty() {Prose::new("nowhere this history has reached")} else {Prose::join(set.iter().map(|trap|self.the(Ref::Location(trap.location)).say(format!(" (difficulty {})",trap.difficulty))),", ")})
                    .fact("So far",Prose::new(format!("sprung {sprung} times, spotted {spotted} and made safe {disarmed} {}",self.moment.when())))
            },
            Term::Habit(id)=>{
                let def=&content.habits[id.index()];
                let holders=saved.world.players.iter().filter(|player|player.habits.iter().any(|known|known.kind==id)).count();
                let summary=Prose::new(&def.describe).say(format!(" Giving in to it strengthens its hold by {} of the whole, each day eases it by {}, and {} without it lift it altogether.",
                    percent(i64::from(def.gain_per_use)),percent(i64::from(def.fade_per_day)),count(def.dry_days_to_clear,"day")));
                Explained::new("Habit",def.title.clone(),summary)
                    .fact("Read on",self.the(Term::Scale(self.scale(ScaleName::Habit).def.id)))
                    .fact("Tolerance",Prose::new("from ").then(self.scaled(ScaleName::Habit,i32::from(def.tolerance_at))))
                    .fact("Dependence",Prose::new("from ").then(self.scaled(ScaleName::Habit,i32::from(def.dependence_at))).say(": a day without then brings on ").then(self.the(Term::Condition(def.without))))
                    .fact("Held by",Prose::new(format!("{holders} of {} players {}",saved.world.players.len(),self.moment.when())))
            },
            Term::Scale(id)=>{
                let def=&content.scales[id.index()];
                // A scale the rules ask for by name says what its figures count; any other is its rungs alone.
                let scale=ScaleName::ALL.iter().find(|name|content.runtime.scale(**name)==Some(id)).map_or(scales::Scale {def,measure:scales::Measure::Plain},|name|self.scale(*name));
                let words=std::iter::once(def.below.as_str()).chain(def.rungs.iter().map(|rung|rung.word.as_str())).collect::<Vec<_>>().join(", ");
                let summary=Prose::new(&def.describe).say(format!(" The words for {}, from the least: {words}.",def.quantity));
                Explained::new("Scale",title,summary).fact("Rungs",Prose::new(scale.ladder()))
            },
            Term::PersonStat(stat)=>{
                let (what,readers)=self.stat_rules(stat);
                let mut name=self.stat_name(stat);
                if let Some(first)=name.get(..1) {name=format!("{}{}",first.to_uppercase(),&name[1..]);}
                // How a stat is counted is its reader's to say, so one nothing reads is not counted at all.
                let counted=if readers.is_empty() {"Nothing reads this yet."} else if matches!(stat,Stat::ShakenAt) {""}
                    else if counted_in_points(stat) {"Counted in points: 0 with nothing changing it."} else {"A multiplier: 100% with nothing changing it, and never below 0%."};
                let adds=if readers.is_empty() {String::new()} else if matches!(stat,Stat::Fight(_)) {format!("one trait or condition moves it by {FIGHT_ATTRIBUTE_STEP} at most, however high its level; several add up")}
                    else if counted_in_points(stat) {String::new()} else {"every percentage is summed and applied once: two of +10% make +20% and do not compound".to_owned()};
                Explained::new("Person stat",name,Prose::new(what).say(if counted.is_empty() {""} else {" "}).say(counted))
                    .fact("Read by",Prose::join(readers," · ")).fact("Changes add",Prose::new(adds)).fact("Changed by",self.stat_changers(stat))
            },
            Term::Word(word)=>match word.family() {
                Some(TraitFamily::Temperament)=>self.temperament(),
                Some(family)=>self.family(family),
                None=>Explained::new("",title,self.word(word)),
            },
        }
    }

    /// The engine's own notions, with the numbers this pack gives them.
    fn concept(&self,concept:Concept)->Prose {
        let pack=self.pack();let rules=&pack.rules;
        let margin=||Prose::default().name(Rule::Concept(Concept::Margin),"margin");
        let gauge=|gauge:Option<GaugeId>,word:&str|match gauge {Some(gauge)=>Prose::default().name(Rule::Gauge(gauge),word),None=>Prose::new(word)};
        match concept {
            Concept::Miss=>Prose::new("A blow whose ").then(margin()).say(format!(" fell below −{}: it does nothing.",rules.graze_band)),
            Concept::Graze=>Prose::new("A blow whose ").then(margin()).say(format!(" fell within {} below zero: it lands with {} of its power.",rules.graze_band,percent(i64::from(rules.graze_damage)))),
            Concept::Hit=>Prose::new("A blow whose ").then(margin()).say(format!(" was zero or more and below {}: it lands in full.",rules.crit_margin)),
            Concept::Precise=>Prose::new("A blow whose ").then(margin()).say(format!(" reached {} (an opening lowers that by {}): armor covers {} as much against it and it wounds {} as deep.",rules.crit_margin,rules.open_crit_shift,percent(i64::from(rules.crit_coverage)),times(i64::from(rules.precise_depth)))),
            Concept::Block=>Prose::new("A guard that puts a weapon or shield in the way: it absorbs what the piece can stop, at a cost in ").then(gauge(pack.core.stamina,"stamina")).say(" and ").then(gauge(pack.core.poise,"poise")).say(" for the force it took."),
            Concept::Parry=>Prose::new("A guard that turns a blow aside: when it holds, the blow is spent and whoever parried may answer; when it fails, the blow lands as if unguarded."),
            Concept::Sound=>Prose::new("A part that gives everything it has to give."),
            Concept::Wounded=>Prose::new(format!("A part that has lost enough of its integrity to give only {} of what it gave.",percent(i64::from(rules.capacity_wounded)))),
            Concept::Crippled=>Prose::new(format!("A part past use: it gives {} of what it gave, and what it held is dropped.",percent(i64::from(rules.capacity_crippled)))),
            Concept::Gone=>Prose::new("A part severed or ruined beyond any use; everything that hung below it went with it."),
            Concept::Severed=>Prose::new("A part taken off by a blow whose channel reached its severing share of the part's integrity. The loss never mends."),
            Concept::Death=>Prose::new("A combatant out of the fight for good. Someone downed and left untreated dies after ").say(count(rules.downed_upkeeps,"upkeep")).say("."),
            Concept::Timing=>Prose::new("How long an action took: its authored ticks scaled by the actor's rate, plus recovery owed for stamina it could not pay."),
            Concept::Choice=>Prose::new("Why the combatant did this: the rule of its doctrine that fired, or the weight of the best choice among the candidates."),
            Concept::Stat=>Prose::new("One of the numbers behind the blow, and everything that went into it."),
            Concept::Reading=>Prose::new(format!("What having seen the blow coming did: evasion {:+} for a watcher who had it timed to within {}, {:+} for one who had it timed for another moment.",rules.read_evasion,ticks(rules.read_slack),rules.misread_evasion)),
            Concept::Margin=>Prose::new(format!("Attack less defense, moved by a perturbation of at most ±{}. Below −{} it misses, below 0 it grazes, and from {} it is precise.",rules.margin_spread,rules.graze_band,rules.crit_margin)),
            Concept::Location=>Prose::new("Where the blow landed: a draw over the body's parts by their weight, tilted toward a part that was aimed at."),
            Concept::Guard=>Prose::new("What a guard did to the blow before it reached armor or body."),
            Concept::Armor=>Prose::new("What each piece of armor over the spot stopped, outer layers first, and what that cost the piece."),
            Concept::Barrier=>Prose::new("What a barrier soaked up before the blow reached the body."),
            Concept::Damage=>Prose::new("The force that reached the body: what it did to the part and what came off ").then(gauge(Some(pack.core.vitality),"vitality")).say("."),
            Concept::Wound=>Prose::new("Which wound the blow left: chosen by how deep it went into the part, among the kinds its channel and the part allow."),
            Concept::Threshold=>Prose::new("A part crossing from one condition to the next."),
            Concept::Capacity=>Prose::new("What the body can still do after the blow."),
            Concept::Tick=>Prose::new(format!("The fight's unit of time. Every action is so many ticks; a combatant's upkeep comes every {}.",rules.upkeep_ticks)),
            Concept::Integrity=>Prose::new("How much a part or a piece of equipment takes before it gives way. Wounds are measured in shares of it."),
            Concept::Severity=>Prose::new("How grave a wound is, from 1 (light) to 3 (grave)."),
            Concept::Depth=>Prose::new(format!("How far one blow went into a part, as a share of the part's integrity; a precise hit counts {} as deep. Depth chooses the wound.",times(i64::from(rules.precise_depth)))),
            Concept::Specificity=>Prose::new("How much a tell gives away: 1 that something is coming, 2 when, 3 what."),
            Concept::Perturbation=>Prose::new(format!("The part of a blow no one controls: a draw of at most ±{} from a stream named by the fight's seed, the actor and a counter, so the same fight always draws the same.",rules.margin_spread)),
            Concept::Posture=>Prose::new(format!("How much of its evasion a combatant keeps: all of it when free, {} while beginning an action and {} while recovering from one.",percent(i64::from(rules.evasion_startup)),percent(i64::from(rules.evasion_recovery)))),
            Concept::CalledShot=>Prose::new(format!("A blow aimed at a part: the aimed parts weigh {} in where it lands, at a cost of {} accuracy.",percent(i64::from(rules.aim_focus)),rules.aim_penalty)),
            Concept::Helpless=>Prose::new("Unable to avoid, guard or react: blows are met with no defense at all."),
            Concept::Coverage=>Prose::new(format!("The share of a spot a piece of armor covers; a roll under it finds armor, and a precise hit faces {} of it.",percent(i64::from(rules.crit_coverage)))),
            Concept::Protection=>Prose::new("How much of a channel's force a piece of armor stops when it covers the spot."),
            Concept::Stage=>Prose::new("A categorical step on a stat: stages from every source add up, are capped, and each moves the stat by its authored share."),
            Concept::Exchange=>Prose::new("A stretch of the fight between two pauses: the telling starts a new one when more than a few ticks pass with nothing to tell."),
        }
    }

    /// The report's own vocabulary, with the numbers this run was played under.
    /// Medicine's mechanics, each with the pack's own numbers.
    fn medicine_word(&self,word:Word)->Prose {
        let (content,pack)=(&self.saved.content,self.pack());
        let rules=&content.medicine;
        if !rules.on() {return Prose::new("This pack has no rules of medicine: a wound is dressed by nobody and nothing goes bad.");}
        let percent=|permille:u16|scales::percent(i64::from(permille));
        let list=|values:&[u16],of:&dyn Fn(u16)->String|values.iter().map(|value|of(*value)).collect::<Vec<_>>().join(", ");
        let named=|condition:a2_base::ids::ConditionId|content.conditions[condition.index()].title.to_lowercase();
        let minutes=|condition:a2_base::ids::ConditionId|scales::duration(u32::from(content.conditions[condition.index()].lasts_minutes));
        let places=a2_content::CarePlace::ALL.iter().map(|place|format!("{} {:+}",match place {a2_content::CarePlace::Fight=>"in a fight",a2_content::CarePlace::Road=>"on the road",a2_content::CarePlace::Town=>"in a town",a2_content::CarePlace::Practice=>"at the hand's own practice"},rules.place_points[*place as usize])).collect::<Vec<_>>().join(", ");
        match word {
            Word::Dressing=>{
                let kits=rules.dressings.iter().map(|kit|format!("{} {}{}",content.items[kit.item.index()].name,kit.points,if kit.uses>1 {format!(" (it holds {} dressings)",kit.uses)} else {String::new()})).collect::<Vec<_>>().join(", ");
                Prose::new(format!("A wound that broke the skin is open until someone dresses it, and how well it was dressed stays on the wound. A dressing's quality runs from 1 (crude) to 5 (fine): 1, and one more for every {} points. The points are {} for each level of first aid in the hand that did it (none for an untrained hand, five levels at most); those of what it was done with ({kits}; {} more or fewer for each grade it was made above or below plain; nothing for bare hands and torn cloth); and those of where it was done ({places}). A company's wounds are dressed by its most practised hand with the best kit any of them carries. A wound takes {} of its days left open, and {} of them dressed, crude to fine. A dressing is bettered by dressing the wound again, never worsened. How it is dressed sets how readily it meets ",
                    rules.quality_step,rules.hand_points,rules.kit_per_grade,percent(rules.mend_share[0]),list(&rules.mend_share[1..],&|share|percent(share)))).then(self.the(Word::Infection)).say(".")
            }
            Word::Infection=>{
                let karma=content.chance_rule(a2_content::DrawKind::Infection).lean;
                let fouls=rules.fouls.iter().map(|foul|format!("{} ×{}",foul.word,scales::factor(i64::from(foul.share)))).collect::<Vec<_>>().join(", ");
                let stages=rules.stages.iter().enumerate().map(|(at,stage)|format!("{} ({}; ended by a dressing of quality {} or better; thrown off unaided {} of the time when it runs out)",named(*stage),minutes(*stage),rules.cures_at[at],percent(rules.throws_off[at]))).collect::<Vec<_>>().join(", then ");
                Prose::new(format!("Each morning every open wound on someone who carries no infection yet may go bad. The chance is by its ")).then(self.the(Word::Dressing)).say(format!(": {} a day left open, and {} more for every day it has stayed so; dressed, crude to fine, {} a day, growing by {} a day. A light wound has {} of that chance, a serious one {} and a grave one {}. What made it counts too: {fouls}. An infection worsens by stages, each a condition with its own costs that becomes the next when it runs out: {stages}. A poultice ends the first {} of them; a town's healer ends any, for a fee. When the last stage runs out and nothing has ended it, a wound in a limb takes the limb and spares the life {} of the time, and anything else kills. Care that cannot end the last stage of a wound in a limb takes the limb off, which always saves the rest. A wound that has gone bad does not close until the infection is ended. Karma leans these odds by at most {karma} per thousand.",
                    scales::percent(i64::from(rules.chance[0])),scales::percent(i64::from(rules.rise[0])),list(&rules.chance[1..],&|chance|scales::percent(i64::from(chance))),list(&rules.rise[1..],&|rise|scales::percent(i64::from(rise))),
                    percent(rules.severity_share[0]),percent(rules.severity_share[1]),percent(rules.severity_share[2]),rules.poultice_cures,percent(rules.rot_limb)))
            }
            Word::BleedingOut=>{
                let human=pack.bridge.as_ref().map(|bridge|&pack.bodies[pack.species[bridge.player_species.index()].body.index()]);
                let blood=pack.core.blood.map_or(0,|blood|pack.gauges[blood.index()].max_base);
                Prose::new(format!("A part cut off is the gravest thing a fight does short of killing. In the fight its stump loses {} blood at every upkeep, of the {} a person has, until someone binds it; a deep wound loses three. Whoever leaves a fight with a stump unbound, or with an unclosed wound that loses {} blood or more at an upkeep and will not clot, is bleeding out: {} with all their blood, less by the share of it already lost, and never under {}. When that runs out they die, unless a treatment begun before then has stopped it: their own, a companion's, a medic's or a town healer's. Stopping it is a ",
                    human.map_or(0,|body|body.stump_bleed),blood,rules.heavy_bleed,scales::duration(u32::from(rules.bleed_minutes)),scales::duration(u32::from(rules.bleed_floor)))).then(self.the(Word::Dressing)).say(format!(" like any other, and a stump stays open for {} days by how it was dressed: bound crudely, it is very likely to go bad.",rules.close_days))
            }
            Word::PaidCare=>Prose::new(format!("Every town and village has a healer, who dresses at quality {}, ends any infection, and is dear: {} col to be seen, {} more to stop a bleed, and {} more to end an infection, by its stage. A player with first aid in a slot ({} or more) may open a practice in a town; while they are in that town anyone there may be tended by them, for {} of what the town's healer would ask, paid to the medic. Their work is as good as their hand and their kit, with the practice's points for the place. Nobody is shown how good a medic is: whoever is tended learns it, and tells others.",
                rules.town_quality,rules.visit_fee,rules.staunch_fee,list(&rules.cure_fees,&|fee|fee.to_string()),match rules.practice_level.max(1) {1=>"one level".to_owned(),levels=>format!("{levels} levels")},percent(rules.practice_share))),
            Word::Foraging=>Prose::new(format!("Going off the path in a field for what grows there: the herbs, mushrooms and honey that remedies and medkits are made from. An hour finds {} things; {} more at full reach in the foraging skill, and {} more for each level of first aid. What is found is as good as the eye that picked it. A forager meets {} of what a hunter would in the same place. In a place where something grows, for every {} off the path a forager has {} of an explorer's chance of each hidden way out of it, by the better of their searching and their foraging.",
                scales::factor(i64::from(rules.forage_per_hour)),percent(rules.forage_skill),percent(rules.forage_aid),percent(rules.forage_encounters),scales::duration(u32::from(content.tuning.explore_minutes)),percent(rules.forage_discovery))),
            _=>unreachable!("only medicine's words are told here"),
        }
    }
    fn word(&self,word:Word)->Prose {
        let (saved,tuning,pack)=(self.saved,&self.saved.content.tuning,self.pack());
        let bridge=pack.bridge.as_ref();
        match word {
            Word::Level=>Prose::new(format!("How far a player or creature has come. A player gains one for every {} ",tuning.xp_per_level)).then(self.the(Word::Xp)).say(format!(", and each brings {} more maximum health.",tuning.hp_per_level)),
            Word::Xp=>Prose::new(format!("Experience, earned by winning encounters and by discoveries ({} each). Every {} makes a level; the standings count all of it.",tuning.discovery_xp,tuning.xp_per_level)),
            Word::Rank=>Prose::new("A player's place among everyone in the run, living and dead, by total experience; ties go to the lower player id."),
            Word::Col=>Prose::new(format!("The world's money. Everyone starts with {}; creatures carry it, vendors trade in it, and players pay one another with it.",saved.content.population.wallet)),
            Word::Health=>Prose::new(format!("Hit points as the world keeps them: {} and {} per level for a player, a fixed number for each kind of creature. A fight is fought in vitality instead, and the share lost there is the share of health lost here.",tuning.hp_base,tuning.hp_per_level)),
            Word::Attack=>Prose::new("The world's measure of how hard something strikes. A weapon's attack, with its upgrades, sets how well made its counterpart is in a fight."),
            Word::Defense=>Prose::new("The world's measure of how much something shrugs off. In a fight a piece of armor is known by its coverage and protection instead."),
            Word::SkillSlot=>Prose::new("One of the two places a player holds a skill. A skill taken out of its slot loses all its proficiency, so a late change of trade is dear."),
            Word::Proficiency=>{
                let ladder=self.scale(ScaleName::SkillProficiency);
                Prose::new("Practice, read on the ").then(self.the(Term::Scale(ladder.def.id))).say(format!(" scale ({}). A skill's grows with use; in a fight {} of the world's combat skill carries over to the weapon in hand, on top of what that family of weapons has taught by use.",
                    std::iter::once(ladder.def.below.as_str()).chain(ladder.def.rungs.iter().map(|rung|rung.word.as_str())).collect::<Vec<_>>().join(", "),percent(i64::from(bridge.map_or(0,|bridge|bridge.proficiency)))))
            },
            Word::Belief=>Prose::new(format!("What a player holds true, with a confidence and a source: seen, told or read. A player keeps at most {} and acts on beliefs, never on the truth.",tuning.belief_limit)),
            Word::Durability=>Prose::new(format!("How much use a piece has left. A fight wears it by {} of the integrity it lost there, and mending restores it.",percent(i64::from(bridge.map_or(0,|bridge|bridge.wear))))),
            Word::Upgrade=>Prose::new(match saved.content.tempering(1) {Some(recipe)=>format!("Work on a weapon at a forge that raises its plus, each plus adding to its attack. A try takes {} minutes and what the tempering asks for, and can fail.",recipe.minutes),None=>"Work on a weapon that raises its plus, each plus adding to its attack. A try can fail.".to_owned()}),
            Word::Vendor=>Prose::new("A shop that sells from a fixed stock and buys anything at its lower price."),
            Word::Drops=>Prose::new(format!("What a creature may leave behind, each with its chance for every one killed. Karma leans these odds by at most {} per thousand.",saved.content.chance_rule(a2_content::DrawKind::DropItem).lean)),
            Word::SafeHaven=>Prose::new("A place where nothing attacks and players can rest, trade and meet."),
            Word::DangerousGround=>Prose::new("A place where creatures are met; how often and which is set by its encounter table."),
            Word::LevelBand=>Prose::new("The levels a place is meant for. Hunting there far above it earns little experience; far below it is how people die."),
            Word::Phase=>Prose::new("A stretch of a boss fight. Each begins when the boss's strength falls below a share of its full and can change how it fights, call in its guard or enrage it."),
            Word::AdvisedPower=>Prose::new("The combined strength the world's lore advises bringing against a boss. It is advice players may hold as a belief, not a rule."),
            Word::LastBlow=>Prose::new("The blow that felled the last to fall. Whoever lands it on a ").then(self.the(Word::FloorBoss)).say(" takes the boss's reward, and the rest of the raid remember who did."),
            Word::DamageDealt=>Prose::new("The ").then(self.rule(Rule::Gauge(pack.core.vitality))).say(" a combatant's blows took from others. A blow that asked for more than its target had left counts for what was left."),
            Word::DamageTaken=>Prose::new("The ").then(self.rule(Rule::Gauge(pack.core.vitality))).say(" blows took from a combatant, whoever struck them."),
            Word::Outcome=>Prose::new("How a combatant left the fight: alive, down (unconscious and alive only if tended), dead, fled or yielded."),
            Word::Kills=>Prose::new("How many fell to this combatant's blow."),
            Word::Side=>Prose::new("Who fought together. The party is the players; everything they met is on the other side, with whatever its fight called in."),
            Word::Draughts=>Prose::new("Healing draughts carried into the fight."),
            Word::DrinkBelow=>Prose::new("The share of full strength below which this fighter means to drink a draught: their own policy."),
            Word::LeaveBelow=>Prose::new(format!("The share of full strength below which this fighter means to break off: {} of their own retreat policy, and sooner once stress has shaken them.",percent(i64::from(bridge.map_or(1000,|bridge|bridge.flee_share))))),
            Word::OldWounds=>Prose::new(format!("Injuries carried in from earlier fights. A person keeps a record of at most {}.",bridge.map_or(0,|bridge|bridge.injury_limit))),
            Word::Commission=>Prose::new("An agreement between two players for work on a piece of equipment: the customer hands over the piece and materials, the smith attempts the upgrade, returns it and is paid."),
            Word::FloorBoss=>{
                let asks=saved.content.floors.iter().filter_map(|floor|floor.boss).map(|boss|&saved.content.bosses[boss.index()]).map(|boss|format!("{} asks level {} and a raid of at least {}",boss.name,boss.raid_min_level,boss.raid_min_size)).collect::<Vec<_>>().join("; ");
                Prose::new(format!("The enemy whose defeat clears its floor and opens the way up; the fall of the highest floor's ends the run. {asks}."))
            },
            Word::Party=>Prose::new("Players who travel and fight together and share what a fight earns."),
            Word::Dressing|Word::Infection|Word::BleedingOut|Word::PaidCare|Word::Foraging=>self.medicine_word(word),
            Word::Temperament|Word::Gift|Word::Flaw|Word::Fear|Word::Aptitude|Word::Knack|Word::Appetite|Word::Keeping|Word::Lifestyle=>unreachable!("a family of trait is told as a rule, with rows of its own"),
        }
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
            Stat::StressGain=>"stress gain".into(),Stat::StressGainFrom(cause)=>format!("stress from {}",stress_cause_name(&self.saved.content,cause)),Stat::StressFade=>"stress fade".into(),Stat::Steadiness=>"steadiness".into(),Stat::ShakenAt=>"shaken threshold".into(),
            Stat::LeisureNeed=>"leisure need".into(),Stat::TrustGain=>"trust gain".into(),Stat::ProposalValue=>"proposal worth".into(),Stat::DutyWeight=>"promise weight".into(),Stat::PlainFood=>"plain food satisfaction".into(),Stat::WarmthGain=>"warmth gain".into(),Stat::Persuasion=>"persuasion".into(),Stat::ComfortNeed=>"comfort need".into(),
            Stat::Speed(id)=>format!("speed at {}",skill(id)),Stat::HabitGain(id)=>format!("{} habit gain",content.habits[id.index()].title.to_lowercase()),
            Stat::Fight(attribute)=>format!("{} in a fight",attribute.name()),Stat::XpGain=>"experience gain".into(),
            Stat::ProficiencyGain(id)=>format!("learning of {}",skill(id)),Stat::FamilyGain(id)=>format!("learning of the {}",content.weapon_types[id.index()].title.to_lowercase()),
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
            Stat::FatigueRate=>("How fast activity tires a person.".into(),vec![format!("tiring: an hour adds {} points of fatigue hunting, {} exploring and {} travelling, times this stat. Fatigue runs to 1000; a person plans hunts to stay under {}{}",
                tuning.hunt_fatigue,tuning.explore_fatigue,tuning.travel_fatigue,tuning.emergency_fatigue.min(tuning.fatigue_penalty_at),bridge.map_or(String::new(),|bridge|format!(", and one fully tired enters a fight without {} of their stamina",percent(i64::from(bridge.fatigue_stamina)))))]),
            Stat::RestRate=>("How fast rest clears fatigue.".into(),vec![format!("resting: an hour of rest clears {} points of fatigue, times this stat",tuning.rest_fatigue_per_hour)]),
            Stat::HpRecovery=>("How fast rest restores health.".into(),vec![format!("resting: {} of rest restores full health, and each hour restores its share of that times this stat",scales::duration(u32::from(tuning.rest_full_hp_minutes)))]),
            Stat::MendingRate=>("How fast wounds mend.".into(),std::iter::once(format!("mending, once a day: every wound that has been tended closes sooner by {} for each 10% this stat stands above 100%, and later by as much for each 10% below",scales::duration(a2_base::time::MINUTES_PER_DAY/10)))
                .chain(bridge.filter(|bridge|bridge.convalesce>0).map(|bridge|format!("bed rest: an hour in bed takes {} more off the time every mending wound has left, times this stat",scales::duration(u32::try_from(bridge.convalesce).expect("checked positive"))))).collect()),
            Stat::StressFade=>("How fast carried stress eases.".into(),bridge.map_or_else(Vec::new,|bridge|vec![format!("easing, once a day: {} of carried stress go, times this stat",count(bridge.stress_fade.max(0),"point")),format!("bed rest: an hour in bed eases {}, times this stat",count(bridge.convalesce_stress.max(0),"point"))])),
            Stat::StressGain=>("How much of the stress a fight adds a person carries out of it.".into(),pack.core.stress.map_or_else(Vec::new,|gauge|vec![format!("after a fight: the stress it added to what was carried in is multiplied by this stat, and what is carried out stays within the {} the gauge holds",pack.gauges[gauge.index()].max_base)])),
            Stat::StressGainFrom(cause)=>(format!("How much stress {} puts on a person.",stress_cause_name(&self.saved.content,cause)),vec![format!("strain: the {} cause is multiplied by this stat before the bounded nerve meter rises; a reprieve suppresses new strain",stress_cause_name(content,cause))]),
            Stat::Steadiness=>("The points shifting all five nerve thresholds.".into(),vec![format!("crossings and standing effects: thresholds {} are shifted by this stat, bounded within 1 to 100",content.nerve.levels.iter().map(|level|level.at.to_string()).collect::<Vec<_>>().join(", "))]),
            Stat::ShakenAt=>("The carried stress at which a person loses their nerve.".into(),bridge.map_or_else(Vec::new,|bridge|vec![format!("breaking off a fight: with carried stress at or above this, {} with nothing changing it, a person leaves a fight at {} of the share of health they would otherwise leave at",count(bridge.stress_shaken,"point"),percent(i64::from(bridge.shaken_retreat)))])),
            Stat::LeisureNeed=>("How much leisure a person needs.".into(),Vec::new()),
            Stat::TrustGain=>("How readily trust grows.".into(),vec!["relationships: positive trust gains from authored relationship rules are multiplied by this stat".into()]),Stat::ProposalValue=>("How much an offer is worth to its recipient.".into(),vec!["proposal decisions: the subjective value of the offer is multiplied by this stat; held marks retain their trait reasons".into()]),Stat::DutyWeight=>("How much a promise weighs while strained.".into(),vec!["decisions: the authored obligation base is multiplied by this stat at level II and above".into()]),Stat::PlainFood=>("How long a plain meal feeds its eater.".into(),vec!["eating: the plain meal condition duration is multiplied by this stat".into()]),
            Stat::WarmthGain=>{
                let warming:Vec<&a2_content::RelRuleDef>=content.rel_rules.iter().filter(|rule|rule.affinity>0).collect();
                ("How readily a person warms to others.".into(),warming.iter().max_by_key(|rule|(rule.affinity,std::cmp::Reverse(rule.id))).map_or_else(Vec::new,|most|vec![format!("relationships: every gain of warmth toward someone is multiplied by this stat. {} give warmth, the most {} for {}; warmth lost is never scaled",count(warming.len() as i64,"relationship rule"),count(most.affinity,"point"),readable(&most.name))]))
            },
            Stat::Persuasion=>("How well a person puts a proposal.".into(),vec![format!("proposals: each point adds {} to what any proposal they send is worth to whoever receives it; a proposal is taken up when all it is worth comes to {} or more",tuning.persuasion_weight,tuning.proposal_threshold)]),
            Stat::ComfortNeed=>("How much comfort a person needs around them.".into(),Vec::new()),
            Stat::Speed(id)=>(format!("How fast work at {} goes.",named(id)),if is(id,SkillName::Searching) {vec![format!("exploring: the {} a search of a place takes is divided by this stat",scales::duration(u32::from(tuning.explore_minutes)))]} else {Vec::new()}),
            Stat::HabitGain(id)=>(format!("How much faster each use lets {} take hold.",content.habits[id.index()].title.to_lowercase()),Vec::new()),
            Stat::Fight(attribute)=>(format!("Points added to a person's {} when they enter a fight.",attribute.name()),if self.fight_attribute(attribute).is_some()&&bridge.is_some() {vec!["entering a fight: added, for the whole fight, to what the fighter's level gives of their ".to_owned()]} else {Vec::new()}),
            Stat::XpGain=>("How fast a person gains experience.".into(),vec![format!("experience: every award is multiplied by this stat, a won encounter's and the {} for a place first reached alike",tuning.discovery_xp)]),
            Stat::ProficiencyGain(id)=>(format!("How fast practice at {} turns into proficiency.",named(id)),
                if is(id,SkillName::Combat) {vec![format!("practice: a won encounter teaches up to {} of what is left to learn of the skill, times this stat, while the skill is slotted",share(tuning.combat_skill_gain))]}
                else if is(id,SkillName::Searching) {vec![format!("practice: an hour hunting or exploring teaches up to {} of what is left to learn of the skill, times this stat, while the skill is slotted",share(tuning.searching_skill_gain))]}
                else if is(id,SkillName::Smithing) {vec![format!("practice: a repair teaches {} of what is left to learn of the skill, and a try at an upgrade as much for each plus tried, {} over when it succeeds, times this stat, while the skill is slotted",share(tuning.smithing_skill_gain),count(tuning.smithing_success_gain_multiplier,"time"))]}
                else {Vec::new()}),
            Stat::FamilyGain(id)=>(format!("How fast fighting with weapons of the {} type turns into proficiency with them.",content.weapon_types[id.index()].title.to_lowercase()),
                match bridge {Some(bridge) if self.saved.world.links.family_types.contains(&Some(id))=>vec![format!("practice in a fight: each action resolved with such a weapon teaches {} of what is left to learn of its family, times this stat",percent(i64::from(bridge.use_gain)))],_=>Vec::new()}),
            Stat::Carry=>("How much a person can carry.".into(),{
                let (rules,places)=(&content.apothecary,&content.household.places);
                if rules.pack_places==0 {Vec::new()} else {vec![format!("the pack: each point is {} more places than the ordinary {}, and a pack never has fewer than one; a place holds one spare thing of its own, {} of a stack, {} of one kind and grade of remedy or field tool, {} units of one stock of bulk, or {} made parts; a full pack takes nothing more up",rules.pack_per_carry,rules.pack_places,places.stack,places.remedy,places.stock,places.parts)]}
            }),
            Stat::BeliefCapacity=>("How many beliefs a person can hold.".into(),vec![format!("remembering: each point is {} more beliefs than the ordinary {}, never more than {MAX_BELIEFS}",tuning.belief_capacity_step,tuning.belief_limit)]),
            Stat::Haggle=>("How well a person bargains with a vendor.".into(),vec![format!("vendors: each point takes {} off what a vendor charges them and adds as much to what it pays them",share(tuning.haggle_step))]),
            Stat::Reach(id)=>(format!("How far proficiency at {} reaches in what it can find or make.",named(id)),if is(id,SkillName::Searching) {vec!["exploring: proficiency, from 0 to 1000, is multiplied by this stat (to 1000 at most) before a hidden way is looked for. The chance of finding one is 100%, more by a tenth of a percent for each point of that and less by as much for each point of the hidden place's difficulty".to_owned()]} else {Vec::new()}),
            Stat::Yield(id)=>(format!("How much comes of what {} finds or makes.",named(id)),Vec::new()),
            Stat::Enjoys(id)=>(format!("How much more {} eases a person.",content.pastimes[id.index()].title.to_lowercase()),Vec::new()),
            Stat::EnjoysFood(group)=>(format!("How much more a dish of {} pleases a person.",readable(group.name())),Vec::new()),
            Stat::AlcoholTolerance=>("How much drink it takes for a person to be drunk.".into(),Vec::new()),
            Stat::Notice=>("Attention paid to quiet discoveries.".into(),vec!["An unhurried episode can reveal a moment when notice reaches its authored threshold.".into()]),
        };
        let mut readers:Vec<Prose>=readers.into_iter().map(Prose::new).collect();
        // The attribute a fight stat moves is a term of the fight rules, and is linked as one.
        if let (Stat::Fight(attribute),Some(line))=(stat,readers.first_mut())&&let Some(rule)=self.fight_attribute(attribute) {*line=std::mem::take(line).then(self.rule(rule));}
        (what,readers)
    }
    /// Whether any rule reads a person stat under this run's packs.
    pub(super) fn stat_is_read(&self,stat:Stat)->bool {!self.stat_rules(stat).1.is_empty()}
    /// A change to a person stat as a figure beside the stat's name: "fatigue rate -2%".
    fn stat_change(&self,modifier:&ModifierDef)->Prose {self.the(Term::PersonStat(modifier.stat)).say(format!(" {}",stat_amount(modifier)))}
    /// Everything in the pack that changes a person stat: each trait and condition with a
    /// modifier on it, and by how much.
    fn stat_changers(&self,stat:Stat)->Prose {
        let content=&self.saved.content;
        let by=|modifiers:&[ModifierDef],term:Term,step:&str|modifiers.iter().filter(|modifier|modifier.stat==stat).map(|modifier|self.the(term).say(format!(" {}{}",stat_amount(modifier),if modifier.per_level {format!(" per {step}")} else {String::new()}))).collect::<Vec<_>>();
        cut(content.traits.iter().flat_map(|def|by(&def.modifiers,Term::Trait(def.id),"level")).chain(content.conditions.iter().flat_map(|def|by(&def.modifiers,Term::Condition(def.id),"grade"))))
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
        let ends=|at_low:String,at_high:String|format!("{at_low} at the {low} end, {at_high} at the {high} end");
        let needed=format!("a proposal is taken up when all it is worth comes to {} or more",tuning.proposal_threshold);
        let worth=|points:i64|if points==0 {"nothing".to_owned()} else {points.to_string()};
        let mut rows:Vec<(&'static str,Prose)>=Vec::new();
        let mut row=|label:&'static str,text:String|rows.push((label,Prose::new(text)));
        match axis {
            TraitName::Boldness=>{
                if let Some(curve)=self.curve(CurveName::PolicyPotionByBoldness) {row("Draughts",format!("drinks a draught in a fight once below a share of their health: {}",ends(percent(i64::from(curve.eval(0))),percent(i64::from(curve.eval(1000))))));}
                if let Some(curve)=self.curve(CurveName::PolicyRetreatByBoldness) {
                    row("Breaking off",format!("turns back after an encounter once anyone with them is below a share of their health: {}{}",ends(percent(i64::from(curve.eval(0))),percent(i64::from(curve.eval(1000)))),bridge.map_or(String::new(),|bridge|if bridge.flee_share==1000 {"; leaves a fight already joined at the same share".to_owned()} else {format!("; leaves a fight already joined at {} of that",percent(i64::from(bridge.flee_share)))})));
                }
                if let Some(curve)=self.curve(CurveName::RiskLevelsByBoldness) {
                    let weighed=self.weighing_inputs(&[Input::BelievedFrontierDangerMinusRiskTolerance,Input::BelievedTrainingDangerMinusRiskTolerance]);
                    row("Danger accepted",format!("will not hunt, explore or travel where enemies are believed more than so many levels above their own, and leaves a group bound there: {}{}",stepped(curve,|levels|count(levels,"level")),if weighed.is_empty() {String::new()} else {format!(". The same limit is weighed by these ways of working: {weighed}")}));
                }
                let weighed=self.weighing_inputs(&[Input::BelievedZoneDangerMinusRiskTolerance]);
                if !weighed.is_empty() {row("Hunting grounds",format!("in weighing a known hunting ground, every 10% along the axis cancels one level of believed danger above their own. Weighed by: {weighed}"));}
                row("Raid sign-ups",format!("a call to join a raid is worth less by {}; {needed}",ends(worth(1000),worth(0))));
                rows.extend(self.offers_requiring(Requirement::Bold));
            },
            TraitName::Ambition=>{
                row("Raid sign-ups",format!("a call to join a raid is worth {}; {needed}",ends(worth(0),worth(1000))));
                if tuning.last_attack_envy_divisor>0 {row("Last blow",format!("warmth toward whoever took the last blow on a floor boss falls by {}",ends("nothing".into(),count(mul_div(1000,1,i64::from(tuning.last_attack_envy_divisor)),"point"))));}
            },
            TraitName::Curiosity=>{},
            TraitName::Greed=>{
                if let Some(curve)=self.curve(CurveName::ProposalCommercialByGreed) {row("Trades",format!("an exchange, commission or escort offered to them is worth more by {}; {needed}",ends(worth(i64::from(curve.eval(0))),worth(i64::from(curve.eval(1000))))));}
                row("Parting with facts",format!("a fact given away in an exchange counts as costing them a share of its price: {}",ends(percent(0),percent(1000))));
                if let Some(curve)=self.curve(CurveName::PolicyShareByGreed) {
                    let said=stepped(curve,|mode|match mode {0=>"anything".to_owned(),1=>"facts kept at secrecy under 30%".to_owned(),_=>"only reputations and deaths".to_owned()});
                    row("Tavern talk",format!("what they will tell of what they know: {said}{}",if tuning.gossip_facts==0 {". Tavern talk passes on no facts under this pack, so nothing comes of this yet"} else {""}));
                }
            },
            TraitName::Longing=>{},
            TraitName::Loyalty=>{
                let fades=|at:i64|match mul_div(i64::from(tuning.relationship_trust_decay),1000-at,1000) {0=>"nothing".to_owned(),points=>format!("{} a day",count(points,"point"))};
                let weight=i64::from(tuning.obligation_loyalty_weight);
                row("Promises",format!("keeping a commitment is worth {}, and more by {}, against whatever else they could be doing",tuning.obligation_base,ends(worth(0),worth(weight))));
                row("Staying with a group",format!("staying with a party headed elsewhere than their own plan is worth more by {}",ends(worth(0),worth(weight))));
                row("Trust earned and lost",format!("trust gained from what someone does is {}; trust lost is {}",ends("the rule's amount".into(),"twice it".into()),ends("the rule's amount".into(),"nothing".into())));
                row("Trust fading",format!("trust in someone not met that day fades by {}",ends(fades(0),fades(1000))));
                rows.extend(self.offers_requiring(Requirement::Loyal));
            },
            TraitName::Sociability=>{
                if let Some(curve)=self.curve(CurveName::PolicyTalkBySociability) {row("Company",format!("how many people they talk with at one tavern sitting: {}",stepped(curve,|partners|partners.to_string())));}
                row("Invitations",format!("an offer of friendship, a party or a meeting is worth {}; {needed}",ends(worth(0),worth(1000))));
            },
        }
        rows
    }
    /// The offers a person makes only when far enough along an axis: those the pack requires it of.
    fn offers_requiring(&self,requirement:Requirement)->Option<(&'static str,Prose)> {
        let content=&self.saved.content;
        let names:Vec<Prose>=content.storylets.iter().filter(|def|{let known=content.runtime.storylet(def.id);known.requires.contains(&requirement)||known.roles.iter().any(|role|role.requires.contains(&requirement))}).map(|def|Prose::new(readable(&def.name))).collect();
        (!names.is_empty()).then(||("Offers made",Prose::new(format!("only from {} along the axis: ",percent(i64::from(content.tuning.offer_trait_threshold)))).then(cut(names))))
    }
    /// The ways of working that weigh a consideration reading one of `inputs`, by name.
    fn weighing_inputs(&self,inputs:&[Input])->String {
        let content=&self.saved.content;
        let read=|id:a2_base::ids::ConsiderationId|inputs.contains(&content.runtime.input(id));
        cut(content.methods.iter().filter(|method|method.considerations.iter().any(|weighed|read(weighed.consideration))).map(|method|Prose::new(readable(&method.name)))).text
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
                if !counting.is_empty()&&most!=0 {clauses.push(Prose::new(if at_high>=at_low {"toward "} else {"against "}).then(cut(counting)).say(format!(", up to {most:+} at the {} end",if at_high>=at_low {high} else {low})));}
                let gated=users(consideration,true);
                if !gated.is_empty() {clauses.push(Prose::new(format!("open only {}: ",open_where(curve))).then(cut(gated)));}
            }
            if clauses.is_empty() {Prose::default()} else {Prose::join(clauses,"; ").say(margin)}
        };
        let counts=|weighed:&[a2_content::WeightedConsideration],consideration:&ConsiderationDef,gated:bool|weighed.iter().any(|known|known.consideration==consideration.id&&(known.gate||!gated));
        [("Careers",row(&|consideration,gated|content.careers.iter().filter(|career|counts(&career.considerations,consideration,gated)).map(|career|self.the(Term::Career(career.id))).collect(),format!(". A career is left for one scoring {} higher at {} reviews running",tuning.career_margin,tuning.career_reviews))),
         ("Ways of working",row(&|consideration,gated|content.methods.iter().filter(|method|counts(&method.considerations,consideration,gated)).map(|method|Prose::new(readable(&method.name))).collect(),format!(". Work in hand is dropped for work scoring {} higher",tuning.method_margin))),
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
        let ends=match (def.low.last(),def.levels.last()) {(Some(low),Some(high))=>format!(" from {low} (0%) to {high} (100%)"),_=>String::new()};
        let read=if rows.is_empty() {"Nothing reads this yet.".to_owned()} else {format!("A person's own decisions read it, for: {}.",rows.iter().map(|(label,_)|label.to_lowercase()).collect::<Vec<_>>().join(", "))};
        let mut told=Explained::new(character::family_words(def.family).0,def.title.clone(),Prose::new(format!("A temperament axis{ends}. {read}")))
            .fact("Toward one end",level_words(&def.low)).fact("Toward the other",level_words(&def.levels))
            .fact("Levels",self.the(Term::Scale(self.scale(ScaleName::TemperamentLevel).def.id)).say(": how far from the middle each level begins"));
        for (label,value) in rows {told=told.fact(label,value);}
        told.fact("Moved by",Prose::new(moved)).fact("Described as",Prose::new(&def.describe))
    }
    /// Temperament as a rule: how many axes, how a value is set, read and moved.
    fn temperament(&self)->Explained {
        let (content,tuning)=(&self.saved.content,&self.saved.content.tuning);
        let axes:Vec<&TraitDef>=content.traits.iter().filter(|def|def.family==TraitFamily::Temperament).collect();
        let unread:Vec<Term>=axes.iter().filter(|def|self.axis_readers(def).is_empty()).map(|def|Term::Trait(def.id)).collect();
        let named=self.scale(ScaleName::TemperamentLevel).def.rungs.first().map_or(String::new(),|rung|format!(" It is called by its axis's word once it stands {} from the middle, at a level from {} to {}.",percent(i64::from(rung.at)),scales::numeral(1),scales::numeral(5)));
        let ranges:Vec<(u16,u16,u16)>=content.population.trait_ranges.iter().map(|&(_,least,usual,most)|(least,usual,most)).collect();
        let drawn=match ranges.first() {
            Some(&(least,usual,most)) if ranges.iter().all(|range|*range==(least,usual,most))=>format!("each axis is drawn on arrival between {} and {}, most often near {}",percent(i64::from(least)),percent(i64::from(most)),percent(i64::from(usual))),
            Some(_)=>"each axis is drawn on arrival from its own range in the pack".to_owned(),
            None=>String::new(),
        };
        let authored=if content.cast.iter().any(|member|!member.temperament.is_empty()) {"; an authored person stands where their author put them"} else {""};
        let summary=Prose::new(format!("A value from 0% to 100% on each of {}, which that person's own decisions read: each axis says which, with the numbers.{named}",match axes.len() {1=>"one axis".to_owned(),many=>format!("{many} axes")}));
        Explained::new("",proper_name(word_name(Word::Temperament)),summary).fact("Axes",self.list(axes.iter().map(|def|Term::Trait(def.id))))
            .fact("Set",Prose::new(if drawn.is_empty() {String::new()} else {format!("{drawn}{authored}")}))
            .fact("Drift",Prose::new(format!("what happens to a person moves an axis by a fixed amount, listed under “Moved by” in its entry, never more than {} from where it began; a week's drift past {} is told in their life",percent(i64::from(tuning.trait_drift_limit)),percent(i64::from(tuning.trait_drift_significance)))))
            .fact("Unread",if unread.is_empty() {Prose::default()} else {self.list(unread).say(": nothing reads this yet")})
    }

    /// What holding a sheet trait changes, as figures beside each stat's name, and which
    /// of those changes no rule reads. What the code leaves unread of a knack and of a
    /// fear is no stat's to say, and is worded here.
    fn trait_summary(&self,def:&TraitDef)->Prose {
        let one=character::family_words(def.family).0.to_lowercase();
        let one=if matches!(def.family,TraitFamily::Appetite|TraitFamily::Keeping|TraitFamily::Lifestyle) {format!("{one} trait")} else {one};
        let about=match &def.about {
            TraitAbout::Nothing=>Prose::default(),
            TraitAbout::Weapon(kind)=>Prose::new(" for the ").name(Term::WeaponType(*kind),self.term_label(Term::WeaponType(*kind)).to_lowercase()),
            TraitAbout::Skill(skill)=>Prose::new(" for ").then(self.the(Term::Skill(*skill))),
            TraitAbout::Knack(node)=>Prose::new(format!(" for {}",self.knack_techniques(node))),
            TraitAbout::Feared(feared)=>Prose::new(format!(" of {}",feared.what)),
        };
        let changes=|per_level:bool|Prose::join(def.modifiers.iter().filter(|modifier|modifier.per_level==per_level).map(|modifier|self.stat_change(modifier)),", ");
        let (levelled,flat)=(changes(true),changes(false));
        let mut summary=Prose::new(format!("{} {one}",if one.starts_with(['a','e','i','o','u']) {"An"} else {"A"})).then(about).say(".");
        if let TraitAbout::Feared(feared)=&def.about {summary=summary.say(" ").then(self.fear_in_play(feared));}
        if !levelled.is_empty() {summary=summary.say(" For each level held: ").then(levelled).say(".");}
        if !flat.is_empty() {summary=summary.say(" At any level: ").then(flat).say(".");}
        if def.modifiers.is_empty()&&!matches!(def.about,TraitAbout::Knack(_)|TraitAbout::Feared(_)) {summary=summary.say(" It changes none of a person's stats.");}
        if def.family==TraitFamily::Knack {summary=summary.say(" In a fight, ").then(self.knack_in_a_fight(def));}
        let mut unread:Vec<Stat>=Vec::new();
        for modifier in &def.modifiers {if !self.stat_is_read(modifier.stat)&&!unread.contains(&modifier.stat) {unread.push(modifier.stat);}}
        if !unread.is_empty() {
            let all=def.modifiers.iter().all(|modifier|unread.contains(&modifier.stat))&&!matches!(def.about,TraitAbout::Knack(_)|TraitAbout::Feared(_));
            summary=summary.say(" Nothing reads ").then(Prose::join(unread.iter().map(|stat|self.the(Term::PersonStat(*stat)))," or ")).say(if all {" yet, so holding it changes nothing in play."} else {" yet."});
        }
        summary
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
        let Some(node)=pack.spec_nodes.iter().find(|node|node.name==*named) else {return Prose::new("the fight rules define nothing under this knack's name, so it changes nothing.");};
        // What a node changes of one tag's techniques under one condition is said together.
        let mut groups:Vec<(&Tune,Vec<String>)>=Vec::new();
        for tune in &node.tunes {
            let amount=match tune.what {
                Tuned::Accuracy=>format!("{:+} accuracy",tune.amount),Tuned::Guard=>format!("{:+} guard",tune.amount),Tuned::Evasion=>format!("{:+} evasion",tune.amount),
                Tuned::Power=>format!("{} of the weapon's power",signed_percent(i64::from(tune.amount))),Tuned::Toll=>format!("{} to what a guard held with it costs",signed_percent(i64::from(tune.amount))),
                Tuned::Startup=>format!("{} to the time it takes to begin",signed_percent(i64::from(tune.amount))),
                Tuned::Care=>format!("{} to what it restores and to how long what it puts on lasts",signed_percent(i64::from(tune.amount))),
            };
            match groups.iter_mut().find(|(first,_)|first.tag==tune.tag&&first.when==tune.when&&first.per_level==tune.per_level) {Some((_,amounts))=>amounts.push(amount),None=>groups.push((tune,vec![amount]))}
        }
        let tunes=Prose::join(groups.into_iter().map(|(tune,amounts)|{
            let said=Prose::new(format!("{} techniques get {}{}",self.tag(tune.tag),amounts.join(", "),if tune.per_level {" for each level held"} else {""}));
            if tune.when==Predicate::True {said} else {said.say(", when ").then(self.predicate(&tune.when))}
        }),"; ");
        Prose::new("its holder's ").then(tunes).say(". It teaches no technique: with a weapon that has none of that kind it changes nothing.")
    }
    /// What holding a fear does: what sets it off, what a fight begun that way puts on
    /// its holder, and how much more dangerous the places it is of seem to them.
    fn fear_in_play(&self,feared:&FearedDef)->Prose {
        let (content,pack)=(&self.saved.content,self.pack());
        let kind=|kind:&LocationKind|match kind {LocationKind::Town=>"a town",LocationKind::Village=>"a village",LocationKind::Field=>"open country",LocationKind::Labyrinth=>"the labyrinth",LocationKind::Boss=>"a boss room"};
        let met:Vec<String>=feared.creatures.iter().map(|tag|format!("against any {}",readable(tag))).chain(feared.places.iter().map(|place|format!("in {}",kind(place)))).collect();
        if met.is_empty() {return Prose::new("Nothing this world holds sets it off, so in play it only gives points back.");}
        let mut said=match content.fighting.afraid {
            Some(afraid)=>{
                let mut said=Prose::new(format!("A fight begun {} puts its holder into it ",met.join(" or "))).then(self.the(Term::Condition(afraid))).say(" at the grade of the fear's level, a stack for each grade");
                if let Some(status)=self.saved.world.links.conditions.get(afraid.index()).copied().flatten() {
                    let def=&pack.statuses[status.index()];
                    if !def.modifiers.is_empty() {said=said.say(": ").then(self.modifiers(&def.modifiers));}
                }
                said.say(".")
            }
            None=>Prose::new(format!("This pack names no condition for fear, so a fight begun {} is fought as any other.",met.join(" or "))),
        };
        let per_level=content.fighting.feared_danger_per_level;
        if per_level>0&&!feared.places.is_empty() {
            said=said.say(format!(" When its holder weighs where to hunt or which way to go, {} counts as {} more dangerous than they believe it for each level of the fear.",feared.places.iter().map(kind).collect::<Vec<_>>().join(" and "),count(i32::from(per_level),"level")));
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
        let levels=format!("at a level from {} to {}",scales::numeral(1),scales::numeral(5));
        let steps=LEVEL_COST.iter().map(i32::to_string).collect::<Vec<_>>().join(", ");
        let weights=match (members.iter().map(|def|def.weight.unsigned_abs()).min(),members.iter().map(|def|def.weight.unsigned_abs()).max()) {
            (Some(least),Some(most)) if least==most=>format!(". Every one in this pack weighs {least}"),(Some(least),Some(most))=>format!(". This pack's weigh {least} to {most}"),_=>String::new(),
        };
        let budget=population.sheet_budget;
        let mut changed:Vec<Stat>=Vec::new();
        for modifier in members.iter().flat_map(|def|&def.modifiers) {if !changed.contains(&modifier.stat) {changed.push(modifier.stat);}}
        let unread:Vec<Stat>=changed.iter().copied().filter(|stat|!self.stat_is_read(*stat)).collect();
        let stats=|stats:&[Stat]|cut(stats.iter().map(|stat|self.the(Term::PersonStat(*stat))));
        // A family whose every change is to a stat no rule reads does nothing in play.
        let nothing=||Prose::new(" Nothing reads this yet: ").then(match changed.len() {
            0=>Prose::new(format!("this pack's {one} traits change none of a person's stats")),
            1=>Prose::new(format!("the only stat this pack's {one} traits change is ")).then(stats(&changed)).say(", which no rule reads"),
            _=>Prose::new(format!("the only stats this pack's {one} traits change are ")).then(stats(&changed)).say(", which no rule reads"),
        });
        let acts="It changes one or more of the person's stats by a fixed amount for each level held, listed under “What it does” in its own entry; each stat's entry names the rule that reads it.";
        let purchase=|wanted:Purchase|{let total:i64=population.buys.iter().map(|(_,share)|i64::from(*share)).sum();population.buys.iter().find(|(purchase,_)|*purchase==wanted).filter(|_|total>0).map(|(_,share)|percent(mul_div(i64::from(*share),1000,total)))};
        let bought=matches!(family,TraitFamily::Gift|TraitFamily::Aptitude|TraitFamily::Knack|TraitFamily::Appetite|TraitFamily::Keeping);
        let mut dealt=match (family,purchase(Purchase::New(family))) {
            (TraitFamily::Flaw|TraitFamily::Fear,_)=>format!("a sheet takes a first flaw or fear {chance} of the time and after one a second {chance} of the time, each drawn evenly from both families and held at level {} {} of the time, else at {}",scales::numeral(2),percent(i64::from(population.flaw_level_two)),scales::numeral(1),chance=percent(i64::from(population.flaw_chance))),
            (_,Some(share)) if bought=>format!("the points left after a background, a weapon aptitude and any flaws go one purchase at a time: a new {one} {share} of the time while one can be afforded{}",purchase(Purchase::Raise).map_or(String::new(),|raise|format!(", one more level of something held {raise}"))),
            _=>String::new(),
        };
        let mut told=match family {
            TraitFamily::Temperament=>unreachable!("temperament is values on axes, not a family of sheet traits"),
            TraitFamily::Gift=>Explained::new("","",Prose::new(format!("A trait bought for a character sheet {levels}. {acts} It never changes after arrival."))),
            TraitFamily::Flaw=>Explained::new("","",Prose::new(format!("A trait taken on a character sheet {levels}, for points back. {acts} It never changes after arrival."))),
            TraitFamily::Fear=>{
                let afraid=content.fighting.afraid.map_or_else(||Prose::new("This pack names no condition for fear, so meeting what is feared changes nothing in a fight."),|afraid|Prose::new("A fight that begins against a creature the fear is of, or in a place it is of, puts its holder into that fight ").then(self.the(Term::Condition(afraid))).say(" at the grade of the fear's level, the deepest fear counting where two apply."));
                let per_level=content.fighting.feared_danger_per_level;
                let danger=if per_level==0 {String::new()} else {format!(" A place a fear is of counts as {} more dangerous than its holder believes it for each level of the fear, when they weigh where to hunt and which way to go.",count(i32::from(per_level),"level"))};
                Explained::new("","",Prose::new(format!("A flaw about one thing, which its entry names, taken on a character sheet {levels} for points back. ")).then(afraid).say(danger))
            },
            TraitFamily::Aptitude=>{
                let gains:Vec<i64>=members.iter().flat_map(|def|&def.modifiers).filter(|modifier|matches!(modifier.stat,Stat::FamilyGain(_)|Stat::ProficiencyGain(_))&&modifier.per_level).map(|modifier|i64::from(modifier.amount)).collect();
                let faster=match (gains.iter().min(),gains.iter().max()) {(Some(least),Some(most)) if least==most=>format!(" Each level makes practice with it turn into proficiency {} faster.",percent(*least)),(Some(least),Some(most))=>format!(" Each level makes practice with it turn into proficiency {} to {} faster.",percent(*least),percent(*most)),_=>String::new()};
                // Which weapon a person arrives with is read off their sheet when they are made,
                // and decisions about weapons afterwards read the same type off it.
                let types=&population.weapon_types;let total:i64=types.iter().map(|(_,share)|i64::from(*share)).sum();
                let common=types.iter().max_by_key(|(kind,share)|(*share,std::cmp::Reverse(*kind))).filter(|_|total>0).map_or(String::new(),|(kind,share)|format!(", most often for the {} ({})",content.weapon_types[kind.index()].title.to_lowercase(),percent(mul_div(i64::from(*share),1000,total))));
                dealt=format!("a sheet whose background brought no weapon aptitude is first dealt one at level {}, by the population's shares{common}{}",scales::numeral(1),if dealt.is_empty() {String::new()} else {format!(". Then {dealt}")});
                Explained::new("","",Prose::new(format!("A trait bought for a character sheet {levels}, for one kind of weapon or one skill.{faster} The highest weapon aptitude on a sheet is the person's weapon type: it decides the weapon they arrive with and the kind they keep to.")))
                    .fact("Arrives with",Prose::new("the practice weapon of the type of their highest weapon aptitude; between equal aptitudes the type more arrivals are dealt, then the one the pack defines first. With no weapon aptitude: ").then(self.the(Ref::Kind(population.weapon))))
                    .fact("Keeps to it",Prose::new(format!("wields and shops for a weapon of their own type first, and takes up one of another type only when its attack is more than {} higher",percent(i64::from(tuning.weapon_type_margin)))))
            },
            TraitFamily::Knack=>Explained::new("","",Prose::new(format!("A trait bought for a character sheet {levels}, for one kind of technique of the fight; a sheet holds one at most. Its holder uses every technique of that kind with better numbers, by a fixed amount for each level held, given in the knack's own entry. It teaches no technique: with a weapon that has none of that kind it changes nothing."))),
            TraitFamily::Appetite|TraitFamily::Keeping=>{
                let summary=Prose::new(format!("A trait bought for a character sheet {levels}."));
                Explained::new("","",if unread.len()==changed.len() {summary.then(nothing()).say(". In play it only costs points.")} else {summary.say(format!(" {acts}")).say(if family==TraitFamily::Appetite {" No rule of eating or drinking reads it."} else {""})})
            },
            // Nothing in the code gives a person a lifestyle or takes one away.
            TraitFamily::Lifestyle=>Explained::new("","",Prose::new(format!("A trait earned by how a person lives and not bought: it costs nothing and is no part of the sheet they arrive with. Nothing reads this yet: no rule gives anyone one, and this pack defines {}.",if members.is_empty() {"none".to_owned()} else {members.len().to_string()}))),
        };
        told.title=proper_name(word_name(Word::of_family(family)));
        if members.is_empty() {return told;}
        let holders=saved.world.players.iter().filter(|player|player.sheet.traits.iter().any(|(kind,_)|content.traits[kind.index()].family==family)).count();
        let price=format!("its weight × {steps} points in all for levels {} to {}",scales::numeral(1),scales::numeral(5));
        told.fact("Price",Prose::new(if bought {format!("{price}, from the {budget} a sheet is built from{weights}. What a background comes with is free")} else {String::new()}))
            .fact("Gives back",Prose::new(if matches!(family,TraitFamily::Flaw|TraitFamily::Fear) {format!("{price}, to spend on the rest of the sheet{weights}. A sheet is given back {} at most, of the {budget} it is built from",count(a2_content::sheet::refund_cap(content,budget),"point"))} else {String::new()}))
            .fact("Dealt",Prose::new(dealt))
            .fact("Changes",stats(&changed))
            .fact("Unread",if unread.is_empty()||unread.len()==changed.len() {Prose::default()} else {stats(&unread).say(if unread.len()==1 {": nothing reads this yet"} else {": nothing reads these yet"})})
            .fact("Held by",Prose::new(format!("{holders} of {} players in this run hold at least one",saved.world.players.len())))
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
fn word_name(word:Word)->&'static str {
    match word {
        Word::Level=>"level",Word::Xp=>"XP",Word::Rank=>"server rank",Word::Col=>"col",Word::Health=>"health",Word::Attack=>"attack",Word::Defense=>"defense",
        Word::SkillSlot=>"skill slot",Word::Proficiency=>"proficiency",Word::Belief=>"belief",Word::Durability=>"durability",Word::Upgrade=>"upgrade",
        Word::Vendor=>"vendor",Word::Drops=>"drops",Word::SafeHaven=>"safe haven",Word::DangerousGround=>"dangerous ground",Word::LevelBand=>"level band",Word::Phase=>"phase",
        Word::AdvisedPower=>"advised power",Word::LastBlow=>"last blow",
        Word::DamageDealt=>"damage dealt",Word::DamageTaken=>"damage taken",Word::Outcome=>"outcome",Word::Kills=>"kills",Word::Side=>"side",Word::Draughts=>"draughts",
        Word::DrinkBelow=>"drinking threshold",Word::LeaveBelow=>"retreat threshold",Word::OldWounds=>"old wounds",Word::Commission=>"commission",Word::FloorBoss=>"floor boss",Word::Party=>"party",Word::Temperament=>"temperament",
        Word::Gift=>"gift",Word::Flaw=>"flaw",Word::Fear=>"fear",Word::Aptitude=>"aptitude",Word::Knack=>"knack",Word::Appetite=>"appetite",Word::Keeping=>"keeping",Word::Lifestyle=>"lifestyle",
        Word::Dressing=>"dressing",Word::Infection=>"infection",Word::BleedingOut=>"bleeding out",Word::PaidCare=>"care for pay",Word::Foraging=>"foraging",
    }
}
/// What the engine itself does with a gauge it knows by role, whatever the pack calls it.
fn gauge_role(pack:&BattlePack,gauge:GaugeId)->Option<&'static str> {
    let core=&pack.core;let is=|role:Option<GaugeId>|role==Some(gauge);
    Some(if core.vitality==gauge {"How much fight a body has left. Blows take it; at zero the combatant dies or goes down."}
    else if is(core.blood) {"Blood in the body. Wounds drain it each upkeep until they clot or are treated, and running low brings faintness."}
    else if is(core.stamina) {"Wind. Actions and guards spend it; an action it cannot pay for costs recovery time instead."}
    else if is(core.shock) {"Pain. Damage and wounds raise it and it fades with time; enough of it sets a fighter reeling, then on the ground."}
    else if is(core.poise) {"Footing. Blows and blocked blows knock it down; when it breaks the fighter is staggered and open."}
    else if is(core.morale) {"Nerve. Being hurt and seeing allies fall or flee lower it; a fighter with none left breaks and runs."}
    else if is(core.momentum) {"The run of a fight. Landing and guarding blows raise it, missing and being hit lower it, and it fades when nothing happens."}
    else if is(core.barrier) {"A shield that soaks up damage before it reaches the body."}
    else if is(core.control) {"Resistance to being controlled: each control effect spends it, and effects it cannot cover are shrugged off."}
    else if is(core.rage) {"Fury. Being hurt and seeing allies fall raise it; at the top it takes over."}
    else if is(core.stress) {"What a fight costs the mind. It does nothing inside the fight and leaves with the fighter, who breaks off sooner while it lasts."}
    else {return None})
}
/// What the engine itself does with a stat it knows by role.
fn stat_role(pack:&BattlePack,stat:StatId)->Option<&'static str> {
    let core=&pack.core;let is=|role:Option<StatId>|role==Some(stat);
    Some(if core.rate==stat {"How fast a combatant acts: every action's ticks are scaled by it."}
    else if is(core.accuracy) {"The attack side of a blow's margin."}
    else if is(core.evasion) {"The defense side of a blow's margin, for a combatant free to move."}
    else if is(core.guard) {"How well a block or parry meets a blow."}
    else if is(core.power) {"Force added to every blow."}
    else if is(core.perception) {"How much of an opponent's tells a combatant reads."}
    else if is(core.resolve) {"How well a combatant's nerve holds."}
    else if is(core.leadership) {"How much a leader's presence and words carry."}
    else if is(core.fleet) {"How hard a combatant is to run from or to run down."}
    else if is(core.frame) {"How sturdily built a combatant is against its kind: it scales the integrity of every part."}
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
