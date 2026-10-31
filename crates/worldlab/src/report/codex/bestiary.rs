//! The sheets of what a kind of combatant fights by, each drawn as the thing it is titled with:
//! the kind itself (its blows, its moves on one clock, its armor and doctrine), one move as a
//! clock of what an opponent can read, a doctrine as its ordered rules and a body plan as the
//! split of the blows that land.
//!
//! These terms are stored as sheets of their own. A part of a body and a natural weapon are
//! drawn inside the sheet they belong to, so a mention of one opens that sheet.
use minijinja::{context,Value};
use a2_analysis::scales::percent;
use a2_analysis::told::Rule;
use a2_base::ids::{BossId,MonsterId};
use a2_battle::pack::{AbilityRef,DamageSpec,Effect,EquipKind,Power};
use a2_battle::{AbilityId,BodyPlanId,ChannelId,DoctrineId,EquipmentId,PartId,SpeciesId};
use a2_battle_text::pack::Standing;
use super::{sentence,Term};
use super::super::assets::html;
use super::super::sheets::{Ctx,Entry,Prose,Ref};
use super::super::{proper_name,readable};

/// Pixels a tick takes on a move's bar, where the longest move on the sheet fits the drawing.
const TICK_PX:i64=8;
/// The kinds of combatant a body plan's sheet names as built on it, where the world has more.
const KINDS_SHOWN:usize=1;
/// The width the drawing of a move's bar may use, its label beside it not counted.
const BAR_PX:i64=530;

/// The fewest moves of a kind that must strike in one manner for the sheet to say it once and not in every move of them.
const SHARED_STRIKE_MOVES:usize=3;

/// How the leading blow of a move strikes: the damage channel and the figures that ride on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Strike {channel:ChannelId,accuracy:i32,penetration:i32,unavoidable:bool}

/// The manner of striking a move opens with, where its blow is its weapon's power in a channel of its own.
fn leading_strike(effects:&[Effect])->Option<Strike> {
    match effects.first() {
        Some(Effect::Damage(DamageSpec {power:Power::Weapon,channel:Some(channel),accuracy,penetration,unavoidable,..}))=>
            Some(Strike {channel:*channel,accuracy:*accuracy,penetration:*penetration,unavoidable:*unavoidable}),
        _=>None,
    }
}

/// The manner of striking that a kind's moves open with more often than any other, where enough of them share it for it to be a
/// habit of the kind (the first of those that tie). A kind with fewer alike keeps the manner in each move's own words.
fn shared_strike(moves:&[&[Effect]])->Option<Strike> {
    let strikes:Vec<Strike>=moves.iter().filter_map(|effects|leading_strike(effects)).collect();
    let (count,strike)=strikes.iter().map(|strike|(strikes.iter().filter(|other|*other==strike).count(),*strike)).max_by_key(|(count,_)|*count)?;
    // `max_by_key` keeps the last of those that tie; the habit is the first.
    let strike=strikes.iter().copied().find(|other|strikes.iter().filter(|again|*again==other).count()==count).unwrap_or(strike);
    (count>=SHARED_STRIKE_MOVES).then_some(strike)
}

/// The effects of a move with its leading blow's shared manner taken out, leaving its share of the weapon's power and what it does on a hit.
fn without_strike(effects:&[Effect])->Vec<Effect> {
    let mut rest=effects.to_vec();
    if let Some(Effect::Damage(spec))=rest.first_mut() {
        spec.channel=None;spec.accuracy=0;spec.penetration=0;spec.unavoidable=false;
    }
    rest
}

/// One stretch of a body's blows: a part, or the parts that are alike on both sides.
struct Zone {label:String,permille:i64,tip:String}

impl Ctx<'_> {
    /// The sheet of a term of this family, where it is one: a kind of combatant that has a creature
    /// of the world, a move that kind carries, a doctrine or a body plan.
    pub(super) fn bestiary_entry(&self,term:Term)->Option<Entry> {
        match term {
            Term::Doctrine(id)=>Some(self.doctrine_sheet(id)),
            Term::Body(id)=>Some(self.body_sheet(id)),
            Term::Rule(Rule::Species(id)) if self.fold_parent(term).is_none()=>Some(self.species_sheet(id)),
            Term::Rule(Rule::Ability(id)) if self.fold_parent(term).is_none()=>Some(self.move_sheet(id)),
            _=>None,
        }
    }

    /// The creature of the world that is this kind of combatant, if the world has one.
    fn monster_of(&self,species:SpeciesId)->Option<MonsterId> {
        let at=self.saved.world.links.monsters.iter().position(|mirrored|*mirrored==Some(species))?;
        Some(MonsterId(u16::try_from(at).expect("a monster fits")))
    }
    /// The boss that fights as this kind of combatant, if the world has one.
    fn boss_of(&self,species:SpeciesId)->Option<BossId> {
        let bridge=self.pack().bridge.as_ref()?;
        let at=self.saved.world.links.bosses.iter().position(|mapping|mapping.is_some_and(|mapping|bridge.bosses[usize::from(mapping)].species==species))?;
        Some(BossId(u16::try_from(at).expect("a boss fits")))
    }
    /// The sheet of the creature or boss that is this kind of combatant, where this tab has reached it.
    fn creature_ref(&self,species:SpeciesId)->Option<Ref> {
        self.monster_of(species).filter(|monster|self.reached_monster(*monster)).map(Ref::Monster)
            .or_else(||self.boss_of(species).filter(|boss|self.reached_boss(*boss)).map(Ref::Boss))
    }

    /// Where a body's blows land: a part's share of them is its weight against the body's. A part
    /// that has a twin on the other side, alike in every figure, is drawn with its twin where `paired`.
    fn zones(&self,body:BodyPlanId,paired:bool)->Vec<Zone> {
        let plan=&self.pack().bodies[body.index()];
        let total:i64=plan.parts.iter().map(|part|i64::from(part.weight)).sum::<i64>().max(1);
        let alike=|part:&a2_battle::pack::PartDef,candidate:&a2_battle::pack::PartDef|
            part.name!=candidate.name&&Self::unsided(&candidate.name)==Self::unsided(&part.name)
            &&candidate.weight==part.weight&&candidate.integrity==part.integrity&&candidate.vital_share==part.vital_share&&candidate.parent==part.parent&&candidate.capacities==part.capacities;
        let mut seen=vec![false;plan.parts.len()];
        let mut zones=Vec::new();
        for (at,part) in plan.parts.iter().enumerate() {
            if seen[at] {continue;}
            seen[at]=true;
            let twin=plan.parts.iter().enumerate().find(|(other,candidate)|paired&&!seen[*other]&&alike(part,candidate)).map(|(other,_)|other);
            let share=|count:i64|i64::from(part.weight)*1000*count/total;
            let vital=percent(i64::from(part.vital_share));
            match twin {
                Some(other)=>{
                    seen[other]=true;
                    let name=Self::unsided(&part.name);
                    let figure=percent(share(1));
                    zones.push(Zone {
                        label:Self::part_plural(&proper_name(&name)),permille:share(2),
                        tip:format!("{} and {} · integrity {} each · {figure} of blows each\nvital share {vital} each",proper_name(&part.name),proper_name(&plan.parts[other].name),part.integrity),
                    });
                },
                None=>zones.push(Zone {
                    label:proper_name(&part.name),permille:share(1),
                    tip:format!("{} · integrity {} · {} of blows\nvital share {vital}{}",proper_name(&part.name),part.integrity,percent(share(1)),if part.severable {"\nseverable"} else {""}),
                }),
            }
        }
        zones
    }
    /// A part's name without the side it is on: "left eye" is "eye".
    fn unsided(name:&str)->String {
        let lower=readable(name);
        lower.strip_prefix("left ").or_else(||lower.strip_prefix("right ")).unwrap_or(&lower).to_owned()
    }
    /// A part name said of two: "Eye" is "Eyes". Parts are named in a small set of body words.
    fn part_plural(name:&str)->String {
        let (head,last)=name.rsplit_once(' ').unwrap_or(("",name));
        let plural=match last {
            "Foot"=>"Feet".to_owned(),"Tooth"=>"Teeth".to_owned(),
            word if word.ends_with(['s','x'])||word.ends_with("ch")||word.ends_with("sh")=>format!("{word}es"),
            word=>match word.strip_suffix('y').filter(|stem|!stem.ends_with(['a','e','i','o','u'])) {Some(stem)=>format!("{stem}ies"),None=>format!("{word}s")},
        };
        if head.is_empty() {plural} else {format!("{head} {plural}")}
    }
    /// Plain words as markup in which a status, wound, gauge or stat named is a link, as an explanation's are.
    fn said(&self,text:&str)->Value {html(self.prose(&Prose::new(text)))}
    /// A figure of permille as the number a width is given in: "14.1".
    fn share_number(permille:i64)->String {percent(permille).trim_end_matches('%').to_owned()}

    // ── A kind of combatant ───────────────────────────────────────────────────────────────

    /// What a move of a kind of combatant is on the sheet of its kind: its name, what it costs and
    /// how long it takes, drawn as a bar.
    fn move_of(&self,id:AbilityId,species_name:&str,scale:i64,shared:Option<Strike>)->Value {
        let (pack,saved)=(self.pack(),self.saved);
        let def=&pack.abilities[id.index()];
        let stamina=def.costs.first().is_some_and(|(gauge,_)|Some(*gauge)==pack.core.stamina);
        let cost=Prose::join(def.costs.iter().map(|(gauge,amount)|Prose::new(format!("{amount} ")).then(self.the(Rule::Gauge(*gauge)))),", ");
        let heavy=saved.text.ranks.heavy.is_some_and(|tag|def.tags.contains(&tag));
        let named=self.term_label(Term::Rule(Rule::Ability(id)));
        let effect=if shared.is_some()&&leading_strike(&def.effects)==shared {self.effects(&without_strike(&def.effects))} else {self.effects(&def.effects)};
        let total=i64::from(def.startup)+i64::from(def.active)+i64::from(def.recovery);
        let mut tells:Vec<_>=def.telegraph.iter().collect();
        tells.sort_by_key(|tell|(tell.at,tell.cue));
        let count=i64::try_from(tells.len()).expect("a few tells fit");
        // The tells stand one above another, the first highest, so each line comes down to the bar clear of the words above it.
        let bar_y=8+14*count;
        let prefix=species_name.to_lowercase();
        let tells:Vec<Value>=tells.iter().enumerate().map(|(at,tell)|{
            let said=self.term_label(Term::Rule(Rule::Cue(tell.cue)));
            let said=said.strip_prefix(&prefix).map_or(said.as_str(),str::trim_start).to_owned();
            let top=15+14*i64::try_from(at).expect("a few tells fit");
            context! {x=>i64::from(tell.at)*scale,text_x=>i64::from(tell.at)*scale+5,top,said,title=>format!("specificity {}",tell.specificity)}
        }).collect();
        let mut label=format!("{} + {}",def.startup,def.recovery);
        if def.active>0 {label=format!("{} + {} + {}",def.startup,def.active,def.recovery);}
        context! {
            name=>html(self.mention_as(Rule::Ability(id),&proper_name(&named))),tag=>if heavy {"heavy blow"} else {""},cost=>html(self.prose(&cost)),stamina,
            cooldown=>if def.cooldown>0 {def.cooldown.to_string()} else {String::new()},
            effect=>html(self.prose(&effect)),height=>bar_y+16,bar_y,tells,
            startup_w=>i64::from(def.startup)*scale,active_w=>i64::from(def.active)*scale,recovery_w=>i64::from(def.recovery)*scale,
            active_x=>i64::from(def.startup)*scale,recovery_x=>(i64::from(def.startup)+i64::from(def.active))*scale,
            label_x=>total*scale+8,label=>format!("{label} ticks"),
            alt=>format!("Windup {} ticks, recovery {} ticks",def.startup,def.recovery),
            startup_tip=>format!("{} startup",self.ticks(def.startup)),active_tip=>format!("{} active",self.ticks(def.active)),recovery_tip=>format!("{} recovery",self.ticks(def.recovery)),
        }
    }

    fn species_sheet(&self,id:SpeciesId)->Entry {
        let (pack,saved)=(self.pack(),self.saved);
        let def=&pack.species[id.index()];let plan=&pack.bodies[def.body.index()];
        let term=Term::Rule(Rule::Species(id));
        let title=proper_name(&self.term_label(term));
        let monster=self.monster_of(id).filter(|monster|self.reached_monster(*monster));
        let lede=self.prose(&sentence(self.the(Term::Body(def.body)).say(" body, ").then(self.the(Term::Doctrine(def.doctrine))).say(" doctrine")));

        let mut facts:Vec<Value>=Vec::new();
        if let Some(monster)=monster {facts.push(context! {label=>"Level",value=>saved.content.monsters[monster.index()].level.to_string()});}
        if def.bulk!=1000 {facts.push(context! {label=>"Part integrity",value=>self.said(&self.say_plain("codex-rule-of-the-body-plan-s",&[("{bulk}",percent(i64::from(def.bulk)))]))});}
        if plan.engage>1 {facts.push(context! {label=>"Engages",value=>format!("{} at once",self.count(plan.engage,"enemy"))});}
        let attributes:Vec<Value>=def.attributes.iter().enumerate()
            .map(|(index,value)|context! {label=>html(self.mention(Rule::Attribute(a2_battle::AttributeId(u8::try_from(index).expect("an attribute fits"))))),value=>value.to_string()}).collect();

        let mut zones=self.zones(def.body,true);
        zones.sort_by(|a,b|(std::cmp::Reverse(a.permille),&a.label).cmp(&(std::cmp::Reverse(b.permille),&b.label)));
        let zones:Vec<Value>=zones.into_iter().map(|zone|context! {label=>zone.label,w=>Self::share_number(zone.permille),tip=>zone.tip}).collect();

        // The moves that stand above a basic action, on one scale of ticks.
        let mut carried:Vec<AbilityId>=Vec::new();
        for piece in &def.equipment {
            for ability in &pack.equipment[piece.index()].abilities {if !carried.contains(ability) {carried.push(*ability);}}
        }
        for ability in &def.abilities {if !carried.contains(ability) {carried.push(*ability);}}
        carried.retain(|ability|saved.text.standing(pack,*ability)!=Standing::Basic);
        let longest=carried.iter().map(|ability|{let def=&pack.abilities[ability.index()];i64::from(def.startup)+i64::from(def.active)+i64::from(def.recovery)}).max().unwrap_or(1).max(1);
        let scale=if longest*TICK_PX<=BAR_PX {TICK_PX} else {(BAR_PX/longest).max(1)};
        // Moves that all strike in one manner say it once, above them.
        let shared=shared_strike(&carried.iter().map(|ability|pack.abilities[ability.index()].effects.as_slice()).collect::<Vec<_>>());
        let strike=shared.map(|strike|{
            let mut said=self.prose_of("codex-e-damage-channel",vec![("{power}",Prose::new("weapon")),("{channel}",self.rule(Rule::Channel(strike.channel)))]);
            if strike.accuracy!=0 {said=said.say(self.say_plain("codex-e-accuracy",&[("{accuracy}",format!("{:+}",strike.accuracy))]));}
            if strike.penetration!=0 {said=said.say(self.say_plain("codex-e-penetration",&[("{share}",percent(i64::from(strike.penetration)))]));}
            if strike.unavoidable {said=said.say(self.say_plain("codex-e-unavoidable",&[]));}
            html(self.prose(&said))
        });
        let moves:Vec<Value>=carried.iter().map(|ability|self.move_of(*ability,&self.term_label(term),scale,shared)).collect();

        // What it wears and what it strikes with, then how it chooses.
        let named=|piece:&EquipmentId|proper_name(&self.term_label(Term::Rule(Rule::Equipment(*piece))));
        let mut gear:Vec<Value>=Vec::new();
        let (mut armor,mut weapons)=(false,Vec::<String>::new());
        let natural:Vec<&EquipmentId>=def.equipment.iter().filter(|piece|pack.equipment[piece.index()].natural).collect();
        for piece in natural.iter().filter(|piece|matches!(pack.equipment[piece.index()].kind,EquipKind::Armor(_))) {
            let EquipKind::Armor(armor_def)=&pack.equipment[piece.index()].kind else {continue;};
            armor=true;
            let covers=armor_def.covers.iter().map(|(tag,share)|format!("{} parts {}",self.tag(*tag),percent(i64::from(*share)))).collect::<Vec<_>>().join(", ");
            let stops=armor_def.protection.iter().map(|(channel,amount)|format!("{amount} {}",self.term_label(Term::Rule(Rule::Channel(*channel))))).collect::<Vec<_>>().join(" · ");
            gear.push(context! {name=>named(piece),detail=>self.said(&if covers.is_empty() {String::new()} else {format!("covers {covers}")}),value=>self.said(&if stops.is_empty() {String::new()} else {format!("stops {stops}")})});
        }
        // Weapons that reach alike and pierce alike are one row, each by its own word; one apart stands by itself.
        let species_prefix=format!("{} ",self.term_label(term).to_lowercase());
        let mut groups:Vec<((u8,i32),Vec<(String,String)>)>=Vec::new();
        for piece in natural.iter().filter(|piece|matches!(pack.equipment[piece.index()].kind,EquipKind::Weapon(_))) {
            let EquipKind::Weapon(weapon)=&pack.equipment[piece.index()].kind else {continue;};
            let strikes=format!("{} {}",weapon.power,self.term_label(Term::Rule(Rule::Channel(weapon.channel))));
            let key=(weapon.reach,weapon.penetration);
            match groups.iter_mut().find(|(known,_)|*known==key) {Some((_,held))=>held.push((named(piece),strikes)),None=>groups.push((key,vec![(named(piece),strikes)]))}
        }
        for ((reach,penetration),mut held) in groups {
            let mut detail=format!("reach {}",self.count(reach,"band"));
            if penetration!=0 {detail.push_str(&format!(", ignore {} of armor",percent(i64::from(penetration))));}
            let name=if let [(only,_)]=held.as_slice() {only.clone()} else {
                held.sort();
                held.iter().map(|(full,_)|{let lower=full.to_lowercase();match lower.strip_prefix(&species_prefix) {Some(short)=>proper_name(short),None=>full.clone()}}).collect::<Vec<_>>().join(" and ")
            };
            weapons.push(if held.len()==1 {held[0].0.clone()} else {String::new()});
            gear.push(context! {name,detail=>self.said(&detail),value=>self.said(&held.iter().map(|(_,strikes)|strikes.as_str()).collect::<Vec<_>>().join(" · "))});
        }
        let doctrine=&pack.doctrines[def.doctrine.index()];
        gear.push(context! {
            name=>html(self.mention_as(Term::Doctrine(def.doctrine),&proper_name(&self.term_label(Term::Doctrine(def.doctrine))))),
            detail=>self.said(&self.doctrine_habits(def.doctrine,true).join(", ")),
            value=>self.said(&doctrine.utility.iter().map(|(intent,weight)|format!("{} {}",super::spaced(intent),Self::share_number(i64::from(*weight)))).collect::<Vec<_>>().join(" · ")),
        });
        // The heading says what the rows are: the one weapon by its own word where it has one.
        let weapon_words=match weapons.as_slice() {
            []=>None,
            [only] if !only.is_empty()=>{let lower=only.to_lowercase();let word=lower.strip_prefix(&species_prefix).unwrap_or(&lower);Some(if word.contains(' ') {"bare weapons".to_owned()} else {word.to_owned()})},
            _=>Some("bare weapons".to_owned()),
        };
        let mut names:Vec<String>=Vec::new();
        if armor {names.push("armor".into());}
        names.extend(weapon_words);
        names.push("doctrine".into());
        let heading=match names.split_last() {Some((last,rest)) if !rest.is_empty()=>format!("{} and {last}",rest.join(", ")),_=>names.join(", ")};
        let heading=heading[..1].to_uppercase()+&heading[1..];

        let body=self.assets.render("bestiary.html",context! {sheet=>"species",lede=>html(lede),facts,attributes,zones,moves,strike,gear_heading=>heading,gear});
        let icon=monster.and_then(|monster|saved.codex.creature_icon(monster));
        let title_of=monster.map(|monster|self.data("title-of",self.key(Ref::Monster(monster)))).unwrap_or_default();
        Entry {kind:"creature",eyebrow:"Kind of combatant".into(),title,tip:String::new(),body,attrs:format!("{}{}",self.icon_attr(icon),title_of)}
    }

    // ── A doctrine ────────────────────────────────────────────────────────────────────────

    /// What a doctrine does on its own, as the short habits a row of its kind says: "never retreats",
    /// "never drinks", "ignores 90% of danger to itself".
    fn doctrine_habits(&self,id:DoctrineId,boldness:bool)->Vec<String> {
        let def=&self.pack().doctrines[id.index()];
        let below=|share:i32|self.say_plain("codex-rule-below-vitality-2",&[("{share}",percent(i64::from(share)))]);
        let mut habits=vec![
            if def.retreat_below==0 {"never retreats".to_owned()} else {format!("retreats {}",below(def.retreat_below))},
            if def.potion_below==0 {"never drinks".to_owned()} else {format!("drinks {}",below(def.potion_below))},
        ];
        if boldness&&def.boldness>0 {habits.push(self.say_plain("codex-rule-ignores-of-danger-to-itself",&[("{boldness}",percent(i64::from(def.boldness)))]));}
        habits
    }

    fn doctrine_sheet(&self,id:DoctrineId)->Entry {
        let pack=self.pack();
        let def=&pack.doctrines[id.index()];
        let below=|share:i32|if share==0 {"never".to_owned()} else {self.say_plain("codex-rule-below-vitality-2",&[("{share}",percent(i64::from(share)))])};
        let habits=self.doctrine_habits(id,false).join(" and ");
        let lede=match def.rules.len() {
            0=>format!("Chooses by its heaviest intent alone; it {habits}."),
            1=>format!("Takes its one rule when it holds, and its heaviest intent when it does not; it {habits}."),
            count=>format!("Takes the first of its {} that holds, and its heaviest intent when none does; it {habits}.",super::super::works::plural_words(count,"rule","rules")),
        };
        let mut facts:Vec<Value>=vec![context! {label=>"Retreats",value=>self.said(&below(def.retreat_below)),share=>""},context! {label=>"Drinks",value=>self.said(&below(def.potion_below)),share=>""}];
        if def.boldness>0 {facts.push(context! {label=>"Ignores danger to itself",value=>self.said(&percent(i64::from(def.boldness))),share=>Self::share_number(i64::from(def.boldness))});}
        if def.mercy {facts.push(context! {label=>"Mercy",value=>"accepts a surrender",share=>""});}
        if def.focus {facts.push(context! {label=>"Targeting",value=>"joins its allies' target",share=>""});}
        let rules:Vec<Value>=def.rules.iter().map(|rule|{
            let when=self.predicate(&rule.when);
            let does=match rule.ability {
                AbilityRef::Id(ability)=>self.rule(Rule::Ability(ability)),
                AbilityRef::Tag(tag)=>Prose::new(self.say_plain("codex-rule-any-action",&[("{value}",self.tag(tag))])),
            };
            let said=if when.is_empty() {Prose::new("otherwise: ").then(does)} else {when.say(": ").then(does)};
            context! {said=>html(self.prose(&said))}
        }).collect();
        let weights=def.utility.iter().map(|(intent,weight)|format!("{} {}",super::spaced(intent),Self::share_number(i64::from(*weight)))).collect::<Vec<_>>().join(" · ");

        let mut users:Vec<SpeciesId>=pack.species.iter().enumerate().filter(|(_,species)|species.doctrine==id).map(|(index,_)|SpeciesId(u16::try_from(index).expect("a species fits"))).collect();
        users.extend(pack.bridge.iter().flat_map(|bridge|&bridge.bosses).filter(|boss|boss.phases.iter().any(|phase|phase.doctrine==id)).map(|boss|boss.species));
        let mut listed:Vec<SpeciesId>=Vec::new();
        for user in users {if !listed.contains(&user) {listed.push(user);}}
        // A kind with a creature this tab has reached is a link; the rest are named plainly, with no sheet to open.
        let fought_by:Vec<Value>=listed.iter().map(|species|match self.creature_ref(*species) {
            Some(target)=>context! {link=>html(self.mention(target)),plain=>""},
            None=>context! {link=>"",plain=>proper_name(&self.term_label(Term::Rule(Rule::Species(*species))))},
        }).collect();
        let body=self.assets.render("bestiary.html",context! {sheet=>"doctrine",lede=>self.said(&lede),facts,rules,weights=>self.said(&weights),fought_by});
        Entry {kind:"doctrine",eyebrow:"Doctrine".into(),title:proper_name(&self.term_label(Term::Doctrine(id))),tip:String::new(),body,attrs:String::new()}
    }

    // ── A body plan ───────────────────────────────────────────────────────────────────────

    fn body_sheet(&self,id:BodyPlanId)->Entry {
        let pack=self.pack();
        let plan=&pack.bodies[id.index()];
        let total:i64=plan.parts.iter().map(|part|i64::from(part.weight)).sum::<i64>().max(1);
        let permille=|part:&a2_battle::pack::PartDef|i64::from(part.weight)*1000/total;
        let title=proper_name(&self.term_label(Term::Body(id)));
        // The two parts most of the blows land on open the lede.
        let mut by_blows:Vec<&a2_battle::pack::PartDef>=plan.parts.iter().collect();
        by_blows.sort_by_key(|part|std::cmp::Reverse(part.weight));
        let engaged=format!("{} at once",self.count(plan.engage,"enemy"));
        let lede=match by_blows.as_slice() {
            [first,second,..]=>format!("{} of the blows that land strike the {} and {} the {}; {}, {engaged}.",percent(permille(first)),readable(&first.name),percent(permille(second)),readable(&second.name),self.count(i64::try_from(plan.parts.len()).expect("parts fit"),"part")),
            [only]=>format!("Every blow that lands strikes the {}; {engaged}.",readable(&only.name)),
            []=>String::new(),
        };
        let zones:Vec<Value>=self.zones(id,false).into_iter().map(|zone|context! {w=>Self::share_number(zone.permille),tip=>zone.tip}).collect();

        // The parts as a tree by what each is attached to, in the body's own order.
        fn walk(plan:&a2_battle::pack::BodyPlanDef,parent:Option<PartId>,depth:usize,order:&mut Vec<(usize,usize)>) {
            for (at,part) in plan.parts.iter().enumerate() {
                if part.parent==parent {order.push((at,depth));walk(plan,Some(PartId(u8::try_from(at).expect("a part fits"))),depth+1,order);}
            }
        }
        let mut order=Vec::new();
        walk(plan,None,0,&mut order);
        let parts:Vec<Value>=order.into_iter().map(|(at,depth)|{
            let part=&plan.parts[at];
            let mut detail:Vec<Prose>=part.capacities.iter().map(|(capacity,amount)|self.the(Rule::Capacity(*capacity)).say(format!(" {}",percent(i64::from(*amount))))).collect();
            if part.severable {detail.push(Prose::new("severable"));}
            context! {
                name=>proper_name(&part.name),depth=>vec![0;depth],detail=>html(self.prose(&Prose::join(detail,", "))),
                blows=>percent(permille(part)),integrity=>part.integrity,vitality=>percent(i64::from(part.vital_share)),
            }
        }).collect();

        // The kinds of combatant built on it, which the world has met.
        let users:Vec<SpeciesId>=pack.species.iter().enumerate().filter(|(_,species)|species.body==id).map(|(index,_)|SpeciesId(u16::try_from(index).expect("a species fits"))).collect();
        let body_word=readable(&plan.name);
        let met:Vec<SpeciesId>=users.into_iter().filter(|species|self.creature_ref(*species).is_some()).collect();
        let kinds:Vec<Value>=met.iter().take(KINDS_SHOWN)
            .map(|species|context! {key=>self.key(Ref::Term(Term::Rule(Rule::Species(*species)))),said=>format!("{}, the {body_word} in the world",proper_name(&self.term_label(Term::Rule(Rule::Species(*species)))))}).collect();
        let more_kinds=met.len().saturating_sub(KINDS_SHOWN);
        let body=self.assets.render("bestiary.html",context! {sheet=>"body",lede=>self.said(&lede),vitality=>html(self.mention_as(Rule::Gauge(pack.core.vitality),"Vitality")),zones,parts,kinds,more_kinds});
        Entry {kind:"part",eyebrow:"Body plan".into(),title,tip:String::new(),body,attrs:String::new()}
    }

    // ── A move ────────────────────────────────────────────────────────────────────────────

    fn move_sheet(&self,id:AbilityId)->Entry {
        let (pack,saved)=(self.pack(),self.saved);
        let def=&pack.abilities[id.index()];
        let term=Term::Rule(Rule::Ability(id));
        let standing=saved.text.standing(pack,id);
        let tagged=|tag:Option<a2_battle::TagId>|tag.is_some_and(|tag|def.tags.contains(&tag));
        let ranks=saved.text.ranks;
        let how=match standing {
            Standing::Ultimate=>"ultimate",
            Standing::Signature if tagged(ranks.heavy)=>"signature, a heavy blow",
            Standing::Signature if def.charges>0=>"signature, limited uses",
            Standing::Signature=>"signature, costs momentum",
            Standing::Skill if tagged(ranks.skill)=>"skill, a named technique",
            Standing::Skill if def.proficiency>0=>"skill, needs proficiency",
            Standing::Skill=>"skill, has a cooldown",
            Standing::Basic=>"basic",
        };
        let effects=self.effects(&def.effects);
        let lede=match self.authored(a2_battle_text::pack::TermKind::Ability,id.0) {
            Some(note) if effects.is_empty()=>note,
            Some(note)=>note.say(" ").then(sentence(effects)),
            None if effects.is_empty()=>Prose::new(if def.intents.is_empty() {"No effect of its own.".to_owned()} else {format!("Purpose: {}.",def.intents.iter().map(super::spaced).collect::<Vec<_>>().join(" and "))}),
            None=>sentence(effects),
        };
        // Who has it: the kinds of combatant it is carried by, in their own or their natural weapons.
        let carriers:Vec<SpeciesId>=pack.species.iter().enumerate()
            .filter(|(_,species)|species.abilities.contains(&id)||species.equipment.iter().any(|piece|pack.equipment[piece.index()].abilities.contains(&id)))
            .map(|(index,_)|SpeciesId(u16::try_from(index).expect("a species fits"))).collect();
        let used_by:Vec<Value>=carriers.iter().map(|species|match self.creature_ref(*species) {
            Some(target)=>context! {link=>html(self.mention(target)),plain=>""},
            None=>context! {link=>"",plain=>proper_name(&self.term_label(Term::Rule(Rule::Species(*species))))},
        }).collect();
        let stamina=def.costs.first().is_some_and(|(gauge,_)|Some(*gauge)==pack.core.stamina);
        let cost=html(self.prose(&Prose::join(def.costs.iter().map(|(gauge,amount)|Prose::new(format!("{amount} ")).then(self.the(Rule::Gauge(*gauge)))),", ")));
        let cooldown=if def.cooldown>0 {self.count(def.cooldown,"tick")} else {String::new()};
        let uses=if def.charges>0 {self.say_plain("codex-rule-per-fight",&[("{charges}",def.charges.to_string())])} else {String::new()};

        // The clock: each tell where it shows, then the bar of startup and recovery under them.
        let total=i64::from(def.startup)+i64::from(def.active)+i64::from(def.recovery);
        let top=pack.abilities.iter().flat_map(|ability|ability.telegraph.iter().map(|tell|tell.specificity)).max().unwrap_or(1).max(1);
        let mut tells:Vec<_>=def.telegraph.iter().collect();
        tells.sort_by_key(|tell|(tell.at,tell.cue));
        let tells:Vec<Value>=tells.iter().map(|tell|context! {
            at=>tell.at,name=>html(self.mention(Rule::Cue(tell.cue))),
            pips=>(1..=top).map(|pip|pip<=tell.specificity).collect::<Vec<_>>(),said=>format!("specificity {} of {top}",tell.specificity),
        }).collect();
        let step=[10,20,50,100,200,500].into_iter().find(|step|total/step<=10).unwrap_or(1000);
        let axis:Vec<i64>=(0..=total).step_by(usize::try_from(step).expect("a step fits")).collect();
        let segments:Vec<Value>=[
            ("startup",0,i64::from(def.startup),false),
            ("active",i64::from(def.startup),i64::from(def.active),false),
            ("recovery",i64::from(def.startup)+i64::from(def.active),i64::from(def.recovery),true),
        ].into_iter().filter(|(_,_,width,_)|*width>0).map(|(word,at,width,rest)|context! {at,width,word,rest,said=>format!("{word} {width}")}).collect();

        let body=self.assets.render("bestiary.html",context! {
            sheet=>"move",lede=>html(self.prose(&lede)),used_by,cost,stamina,cooldown,uses,
            tells,segments,max=>total.max(1),axis,
        });
        let eyebrow=format!("{} · {how}",if pack.families.iter().any(|family|family.abilities.contains(&id)) {"Technique"} else {"Action"});
        Entry {kind:"technique",eyebrow,title:proper_name(&self.term_label(term)),tip:String::new(),body,attrs:self.standing_attr(term)}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blow(channel:Option<u8>,accuracy:i32)->Vec<Effect> {
        vec![Effect::Damage(DamageSpec {
            guard_damage:0,local_tags:Vec::new(),local_tissues:Vec::new(),on_contact:Vec::new(),on_guard:Vec::new(),on_miss:Vec::new(),
            power:Power::Weapon,scale:1500,channel:channel.map(ChannelId),accuracy,penetration:0,unavoidable:false,on_hit:Vec::new(),
        })]
    }

    #[test]
    fn moves_that_strike_alike_say_how_once_and_keep_only_their_share() {
        let (a,b,c)=(blow(Some(1),5),blow(Some(1),5),blow(Some(1),5));
        let strike=shared_strike(&[&a,&b,&c]).expect("three moves that strike alike share a manner");
        assert_eq!((strike.channel,strike.accuracy),(ChannelId(1),5));
        let Effect::Damage(rest)=&without_strike(&a)[0] else {panic!("a blow stays a blow")};
        assert_eq!((rest.channel,rest.accuracy,rest.scale),(None,0,1500));
    }

    #[test]
    fn a_manner_too_few_moves_share_stays_in_their_own_words() {
        let (a,b,c,other)=(blow(Some(1),5),blow(Some(1),5),blow(Some(1),5),blow(Some(1),3));
        assert_eq!(shared_strike(&[&a,&b]),None);
        assert_eq!(shared_strike(&[&a,&b,&other]),None);
        assert_eq!(shared_strike(&[&a,&b,&c,&blow(None,5)]).map(|strike|strike.accuracy),Some(5));
    }

    #[test]
    fn the_habit_of_a_kind_is_the_manner_most_of_its_moves_share() {
        let (slash,blunt)=(blow(Some(1),5),blow(Some(2),5));
        let strike=shared_strike(&[&slash,&blunt,&slash,&slash,&blunt,&slash]).expect("four of six strike alike");
        assert_eq!(strike.channel,ChannelId(1));
        assert_eq!(shared_strike(&[&slash,&blunt,&slash,&blunt]),None);
    }
}
