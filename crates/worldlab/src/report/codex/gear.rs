//! The sheets of what is carried into a fight: a weapon family and its type, a piece of
//! equipment as the fight reckons it, and a draught. They read as a comparison of figures on
//! shared scales rather than as one card to a technique: the rungs a family's techniques open at,
//! a technique to a line with its damage, cost and clock, every weapon of the family by its attack.
use a2_battle::pack::TriggerKind;
use a2_content::ItemRarity;
use minijinja::{context,Value};
use super::*;
use crate::report::assets::html;

/// The weapons of one family, in the order the sheets list them: the strongest first, and of
/// the same attack the rarer first, then by the order the pack lists them.
fn by_attack(weapons:&mut [&a2_content::ItemKindDef]) {
    weapons.sort_by_key(|item|(std::cmp::Reverse(item.attack),std::cmp::Reverse(item.rarity),item.id));
}

/// A figure as a share of the largest, in the tenths a bar's width is set by.
fn share(figure:i64,of:i64)->String {
    let tenths=if of<=0 {0} else {(figure*1000/of).clamp(0,1000)};
    format!("{}.{}",tenths/10,tenths%10)
}

impl Ctx<'_> {
    /// The rungs of proficiency that open a technique of any weapon family, lowest first, as the
    /// scale's words. A family's ladder is read against all of them, so the pips of a rung mean
    /// the same on every family's sheet.
    fn rungs(&self)->Vec<String> {
        let pack=self.pack();
        let mut gates:Vec<i32>=pack.families.iter().flat_map(|family|&family.abilities).map(|id|pack.abilities[id.index()].proficiency).filter(|gate|*gate>0).collect();
        gates.sort_unstable();
        let scale=self.scale(ScaleName::SkillProficiency);
        let mut words:Vec<String>=Vec::new();
        for gate in gates {
            let word=scale.read(gate).word().to_owned();
            if !words.contains(&word) {words.push(word);}
        }
        words
    }
    fn rung_of(&self,ability:&AbilityDef)->Option<String> {
        (ability.proficiency>0).then(||self.scale(ScaleName::SkillProficiency).read(ability.proficiency).word().to_owned())
    }

    /// A gauge by its name in a sentence, as the link that opens it.
    fn gauge_name(&self,gauge:GaugeId)->String {
        self.mention_as(Rule::Gauge(gauge),&self.term_label(Term::Rule(Rule::Gauge(gauge))).to_lowercase())
    }

    /// The first thing a technique does to its target on a hit, in a word: the status it puts on them, else the gauge it drains.
    fn gist(&self,effects:&[Effect])->Option<String> {
        for effect in effects {
            let found=match effect {
                Effect::ApplyStatus {status,who:Who::Target,..}=>Some(self.mention_as(Rule::Status(*status),&self.term_label(Term::Rule(Rule::Status(*status))).to_lowercase())),
                Effect::Gauge {gauge,amount:Quantity::Const(value),share:false,who:Who::Target} if *value<0=>Some(self.gauge_name(*gauge)),
                Effect::Damage(spec)=>self.gist(&spec.on_hit),
                Effect::If {then,..}=>self.gist(then),
                _=>None,
            };
            if found.is_some() {return found;}
        }
        None
    }

    /// What a technique does beyond its blow, as the short clauses of its line: a channel it
    /// strikes in, what it puts on its target or on itself and for how long, what it drains.
    fn effect_clauses(&self,effects:&[Effect],out:&mut Vec<String>) {
        let pack=self.pack();
        for effect in effects {
            match effect {
                Effect::Damage(spec)=>{
                    if let Some(channel)=spec.channel {out.push(self.mention_as(Rule::Channel(channel),&self.term_label(Term::Rule(Rule::Channel(channel))).to_lowercase()));}
                    self.effect_clauses(&spec.on_hit,out);
                },
                Effect::ApplyStatus {status,ticks,who,..}=>{
                    let def=&pack.statuses[status.index()];
                    let lasting=if *ticks>0 {*ticks} else {def.duration};
                    let name=self.mention_as(Rule::Status(*status),&self.term_label(Term::Rule(Rule::Status(*status))).to_lowercase());
                    let lasting=if lasting>0 {Some(self.ticks(lasting))} else {None};
                    out.push(match (who,lasting) {
                        (Who::Actor,Some(lasting))=>format!("{name} on itself, {lasting}"),
                        (Who::Actor,None)=>format!("{name} on itself"),
                        (Who::Target,Some(lasting))=>format!("{name} {lasting}"),
                        (Who::Target,None)=>name,
                    });
                },
                Effect::Gauge {gauge,amount:Quantity::Const(value),share:false,who:Who::Target}=>{
                    out.push(format!("{} {}{}",self.gauge_name(*gauge),if *value<0 {"−"} else {"+"},value.abs()));
                },
                Effect::If {when,then,..}=>{
                    let mut inner=Vec::new();
                    self.effect_clauses(then,&mut inner);
                    if !inner.is_empty() {out.push(format!("{}, if {}",inner.join(", "),self.prose(&self.predicate(when))));}
                },
                _=>{},
            }
        }
    }

    /// The conditions on a technique that are not its effect: how many times a fight, what
    /// must hold, and what sets a reaction off.
    fn condition_clauses(&self,ability:&AbilityDef)->Vec<String> {
        let mut out=Vec::new();
        match ability.charges {0=>{},1=>out.push("once a fight".to_owned()),many=>out.push(format!("{many} a fight"))}
        match &ability.requires {
            Predicate::True=>{},
            Predicate::InRange(0)|Predicate::Opening(0)=>out.push("when an enemy is within reach".to_owned()),
            other=>out.push(format!("when {}",self.prose(&self.predicate(other)))),
        }
        if let Some(reaction)=ability.reaction {
            let when=match reaction.on {
                TriggerKind::Attacked=>"when struck".to_owned(),TriggerKind::AllyAttacked=>"when an ally is struck".to_owned(),
                TriggerKind::LeavesReach=>"when the enemy leaves reach".to_owned(),
                TriggerKind::ActionBegun=>match reaction.tag {Some(tag)=>format!("when an enemy begins a {} action",self.tag(tag)),None=>"when an enemy begins an action".to_owned()},
                TriggerKind::HitTaken=>"when hit".to_owned(),TriggerKind::HitDealt=>"when it lands".to_owned(),TriggerKind::PartLost=>"when a part is lost".to_owned(),
                TriggerKind::Kill=>"when it kills".to_owned(),TriggerKind::AllyDown=>"when an ally falls".to_owned(),
                TriggerKind::Applied=>"when a status lands".to_owned(),TriggerKind::Expired=>"when a status ends".to_owned(),
                TriggerKind::Parried=>"when parried".to_owned(),
            };
            out.push(when);
        }
        out
    }

    /// The weapon damage a technique deals, as thousandths of the weapon's own, when it deals any.
    fn weapon_damage(&self,ability:&AbilityDef)->Option<i32> {
        let mut found=None;
        each_effect(&ability.effects,&mut |effect|if let Effect::Damage(spec)=effect && spec.power==Power::Weapon && found.is_none() {found=Some(spec.scale);});
        found
    }

    /// One technique as a line of the weapon type's sheet.
    fn technique_line(&self,id:AbilityId,ability:&AbilityDef,most:i32)->Value {
        let pack=self.pack();
        let mut clauses=Vec::new();
        self.effect_clauses(&ability.effects,&mut clauses);
        clauses.extend(self.condition_clauses(ability));
        let damage=self.weapon_damage(ability);
        let stamina=pack.core.stamina;
        let paid=ability.costs.iter().find(|(gauge,_)|Some(*gauge)==stamina).map_or(0,|(_,amount)|*amount);
        let also=ability.costs.iter().filter(|(gauge,_)|Some(*gauge)!=stamina).map(|(gauge,amount)|format!("+ {amount} {}",self.gauge_name(*gauge))).collect::<Vec<_>>().join(" ");
        // Under its family's sheet a technique goes by what sets it apart ("Back Swing"), not the family's name before it.
        let full=self.term_label(Term::Rule(Rule::Ability(id)));
        let family=pack.families.iter().find(|family|family.abilities.contains(&id)).map(|family|readable(&family.name));
        let short=family.and_then(|family|full.strip_prefix(&format!("{family} ")).map(proper_name)).unwrap_or(full);
        let name=self.mention_as(Term::Rule(Rule::Ability(id)),&short);
        context! {
            name=>html(name),
            effect=>html(clauses.join(", ")),
            damage=>damage.map(|damage|percent(i64::from(damage))),
            share=>share(i64::from(damage.unwrap_or(0)),i64::from(most)),
            cost=>paid,
            also=>html(also),
            instant=>ability.startup==0&&ability.recovery==0&&ability.active==0,
            timing=>self.ability_timing(ability),
            startup=>ability.startup,
            active=>ability.active,
            recovery=>ability.recovery,
            rank=>self.rung_of(ability).unwrap_or_default(),
        }
    }

    /// The weapons as two columns of rows, each with its bar on the largest attack, `most`.
    fn weapon_list(&self,weapons:&[&a2_content::ItemKindDef],most:u16)->String {
        let rows:Vec<Value>=weapons.iter().map(|item|context! {
            name=>html(self.mention(Ref::Kind(item.id))),
            share=>share(i64::from(item.attack),i64::from(most)),
            attack=>item.attack,
        }).collect();
        let (left,right)=rows.split_at(rows.len().div_ceil(2));
        self.assets.render("gear.html",context! {view=>"weapons",columns=>vec![left.to_vec(),right.to_vec()]})
    }

    /// The weapons of a type, strongest first, and what is left of its family that no sheet
    /// of it is for: which of the type's weapons are the family's.
    fn weapons_of_type(&self,kind:WeaponTypeId)->Vec<&a2_content::ItemKindDef> {
        let mut weapons:Vec<&a2_content::ItemKindDef>=self.saved.content.items.iter().filter(|item|matches!(item.kind,ItemKind::Weapon)&&item.weapon_type==Some(kind)).collect();
        by_attack(&mut weapons);
        weapons
    }

    /// The boss each weapon is the prize of, where the run has met the boss, as a line under the list.
    fn prize_lines(&self,weapons:&[&a2_content::ItemKindDef])->String {
        let content=&self.saved.content;
        let lines:Vec<String>=weapons.iter().filter_map(|item|{
            let boss=content.bosses.iter().find(|boss|boss.reward==item.id&&self.reached_boss(boss.id))?;
            Some(format!("<p class=\"remark\">{} is the prize of {}.</p>",self.mention(Ref::Kind(item.id)),self.mention(Ref::Boss(boss.id))))
        }).collect();
        lines.concat()
    }

    /// The word for what a draught's ability does, as the verb the reader would use ("drink"),
    /// from the name the fight's telling gives the action.
    fn verb_of(&self,ability:AbilityId)->String {
        self.term_label(Term::Rule(Rule::Ability(ability))).split(' ').next().unwrap_or_default().to_lowercase()
    }
    /// "drink" as "drinking".
    fn gerund(verb:&str)->String {
        match verb.strip_suffix('e') {Some(stem) if !stem.ends_with('e')=>format!("{stem}ing"),_=>format!("{verb}ing")}
    }

    /// The sheet of a weapon as the fight reckons it: how hard it strikes and what it costs to carry, in four figures and a sentence.
    pub(super) fn equipment_weapon_sheet(&self,id:a2_battle::EquipmentId)->Option<Entry> {
        use super::super::skeleton::{Row,Skeleton};
        let (saved,pack)=(self.saved,self.pack());
        let def=&pack.equipment[id.index()];
        let EquipKind::Weapon(weapon)=&def.kind else {return None;};
        let term=Term::Rule(Rule::Equipment(id));
        let family=self.term_label(Term::Rule(Rule::Family(weapon.family)));
        let kind=saved.world.links.equipment.iter().position(|mirrored|*mirrored==Some(id)).map(|kind|a2_base::ids::ItemKindId(kind as u16));

        // How it is held and what carrying it does, as one sentence.
        let mut held=Vec::new();
        if weapon.hands>0 {held.push(format!("held in {} {}",a2_base::prose::number_word(usize::from(weapon.hands)),if weapon.hands==1 {"hand"} else {"hands"}));}
        held.push(format!("reach {}",self.count(weapon.reach,"band")));
        let mut carried:Vec<Prose>=def.modifiers.iter().map(|modifier|match modifier.kind {
            ModKind::Flat if modifier.amount<0=>Prose::new(format!("costs {} ",modifier.amount.unsigned_abs())).then(self.rule(Rule::Stat(modifier.stat))),
            _=>Prose::new("gives ").then(self.modifier(modifier)),
        }).collect();
        if def.encumbrance!=0 {carried.push(Prose::new(self.say_plain("codex-rule-slows-its-bearer",&[("{encumbrance}",percent(i64::from(def.encumbrance)))])));}
        let mut lede=Prose::new(held.join(", "));
        if !carried.is_empty() {lede=lede.say("; carrying it ").then(Prose::join(carried," and "));}
        let lede=sentence(lede);

        let mut sheet=Skeleton::new(self.prose(&lede));
        sheet=sheet.highlight("Damage",self.prose(&Prose::new(format!("{} ",weapon.power)).then(self.rule(Rule::Channel(weapon.channel)))));
        if weapon.penetration!=0 {
            let gauge=self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"meter",kind=>"",share=>weapon.penetration,said=>format!("Armor ignored {}",percent(i64::from(weapon.penetration))),reveal=>""}]});
            sheet=sheet.highlight("Armor ignored",format!("{} {}",percent(i64::from(weapon.penetration)),gauge.trim()));
        }
        if weapon.block!=0 {sheet=sheet.highlight("Blocks",weapon.block);}
        sheet=sheet.highlight("Integrity",self.prose(&Prose::default().name(Rule::Concept(Concept::Integrity),def.integrity.to_string())));
        let techniques:Vec<Row>=def.abilities.iter().map(|ability|Row::Plain {name:self.mention(Term::Rule(Rule::Ability(*ability))),detail:String::new(),value:String::new()}).collect();
        if !techniques.is_empty() {sheet=sheet.section("techniques","Techniques",None,self.listed(techniques,|left|format!("and {left} more")));}
        let rarity=kind.map_or_else(String::new,|kind|self.data("rarity",crate::report::rarity_name(saved.content.items[kind.index()].rarity)));
        let eyebrow=format!("{} · {family}",if def.natural {"Natural weapon"} else {"Weapon in a fight"});
        let sorted=self.data("eyebrow-of",self.key(Ref::Term(Term::Rule(Rule::Family(weapon.family)))));
        let attrs=format!("{}{}{}{}{}{rarity}{sorted}",self.data("size","narrow"),self.standing_attr(term),self.reference_status_attr(term),self.valence_attr(term),self.icon_attr(self.term_icon(term)));
        Some(Entry {kind:term.kind(),eyebrow,title:proper_name(&self.term_label(term)),tip:String::new(),body:sheet.html(self.assets),attrs})
    }

    /// The sheet of a draught as the fight reckons it: the words it is told in, what it costs and how long
    /// it takes, and what drinking it does as a few amounts on one scale.
    pub(super) fn draught_sheet(&self,id:ItemRef)->Option<Entry> {
        use super::super::skeleton::Skeleton;
        let (saved,pack)=(self.saved,self.pack());
        let def=&pack.items[id.index()];
        let used=&pack.abilities[def.ability?.index()];
        let term=Term::Consumable(id);
        let kind=saved.world.links.consumables.iter().position(|mirrored|*mirrored==Some(id)).map(|kind|a2_base::ids::ItemKindId(kind as u16))?;
        let item=&saved.content.items[kind.index()];
        let verb=self.verb_of(def.ability?);
        let described=saved.codex.item(kind).map(|text|self.naming(text));
        let lede=described.unwrap_or_else(||if used.effects.is_empty() {escape("Used up in a fight.")} else {self.prose(&sentence(self.effects(&used.effects)))});
        let mut sheet=Skeleton::new(lede);
        if item.buy_price>0 {
            sheet=sheet.highlight("Buy",format!("<span class=\"col-n\">{} col</span>",super::super::grouped(u64::from(item.buy_price))))
                .highlight("Sell",format!("<span class=\"col-n\">{} col</span>",super::super::grouped(u64::from(item.sell_price))));
        }
        let clock=self.assets.render("gear.html",context! {view=>"ticks",unit=>4,timing=>self.ability_timing(used),startup=>used.startup,recovery=>used.recovery,said=>format!("{} + {} ticks",used.startup,used.recovery)});
        sheet=sheet.highlight(format!("To {verb}"),clock);

        // What it does: the amounts of each case and then of every case, drawn on one scale.
        let core=&pack.core;
        let gain=|gauge:GaugeId|if Some(gauge)==core.stamina {"amber"} else if Some(gauge)==core.morale {"blue"} else {"green"};
        let mut amounts:Vec<Value>=Vec::new();
        let mut cased=false;
        let lay=|label:String,effects:&[Effect],amounts:&mut Vec<Value>|{
            for effect in effects {
                match effect {
                    Effect::Gauge {gauge,amount:Quantity::Const(value),share,who:_}=>{
                        let name=self.gauge_name(*gauge);
                        let (said,bar)=if *share {(format!("{} max {name}",signed_percent(i64::from(*value))),value.abs()/10)} else {(format!("{value:+} {name}"),value.abs())};
                        amounts.push(context! {label=>html(label.clone()),bar=>bar,fill=>if *value<0 {"red"} else {gain(*gauge)},said=>html(said)});
                    },
                    Effect::ApplyStatus {status,ticks,..}=>{
                        let lasting=if *ticks>0 {*ticks} else {pack.statuses[status.index()].duration};
                        let name=self.mention_as(Rule::Status(*status),&self.term_label(Term::Rule(Rule::Status(*status))).to_lowercase());
                        amounts.push(context! {label=>html(label.clone()),bar=>lasting,unit=>"1.2".to_owned(),fill=>"grey",said=>html(format!("{name}, {}",self.ticks(lasting)))});
                    },
                    other=>amounts.push(context! {label=>html(label.clone()),bar=>0,said=>html(self.prose(&self.effect(other)))}),
                }
            }
        };
        for effect in &used.effects {
            match effect {
                Effect::If {when,then,otherwise}=>{
                    cased=true;
                    let when=self.prose(&self.predicate(when));
                    lay(format!("Not {when}"),otherwise,&mut amounts);
                    lay(format!("While {when}"),then,&mut amounts);
                },
                other=>lay(if cased {"Then (either way)".to_owned()} else {"Always".to_owned()},std::slice::from_ref(other),&mut amounts),
            }
        }
        let mut body=if amounts.is_empty() {String::new()} else {self.assets.render("gear.html",context! {view=>"amounts",amounts=>amounts})};
        let mut stopped=Vec::new();
        if used.interrupt.by_stagger {stopped.push(match core.staggered {Some(status)=>format!("being {}",self.mention_as(Rule::Status(status),&self.term_label(Term::Rule(Rule::Status(status))).to_lowercase())),None=>"a stagger".to_owned()});}
        if used.interrupt.by_damage {stopped.push("taking any damage".to_owned());}
        if !stopped.is_empty() {body.push_str(&format!("<p class=\"remark\">Stopped by {} during the {} of startup.</p>",stopped.join(" or "),self.ticks(used.startup)));}
        // A verb that is also the name of a status, a wound, a gauge or a stat ("binding") would name that term in plain words.
        let doing=Self::gerund(&verb);
        let a_term=pack.statuses.iter().map(|status|&status.name).chain(pack.wounds.iter().map(|wound|&wound.name)).chain(pack.gauges.iter().map(|gauge|&gauge.name)).chain(pack.stats.iter().map(|stat|&stat.name)).any(|name|readable(name)==doing);
        let heading=if a_term {"What it does".to_owned()} else {format!("What {doing} does")};
        sheet=sheet.section("does",heading,None,body);
        let rarity=crate::report::rarity_name(item.rarity);
        let attrs=format!("{}{}{}",self.data("size","narrow"),self.data("rarity",rarity),self.icon_attr(self.term_icon(term)));
        Some(Entry {kind:term.kind(),eyebrow:format!("Carried into a fight · {rarity}"),title:proper_name(&self.term_label(term)),tip:String::new(),body:sheet.html(self.assets),attrs})
    }

    /// The sheet of a weapon family: what its weapons share, the rungs of proficiency its techniques open at, and every weapon of it by its attack.
    pub(super) fn family_sheet(&self,id:a2_battle::FamilyId)->Entry {
        use super::super::skeleton::Skeleton;
        let (saved,pack,content)=(self.saved,self.pack(),&self.saved.content);
        let def=&pack.families[id.index()];
        let title=proper_name(&self.term_label(Term::Rule(Rule::Family(id))));
        let kind=saved.world.links.family_types.get(id.index()).copied().flatten();
        let mut weapons=kind.map_or_else(Vec::new,|kind|self.weapons_of_type(kind));
        by_attack(&mut weapons);
        let held=kind.map(|kind|{
            let aptitudes:Vec<&TraitDef>=content.traits.iter().filter(|held|held.about==TraitAbout::Weapon(kind)).collect();
            saved.world.players.iter().filter(|player|aptitudes.iter().any(|held|player.sheet.level(held.id)>0)).count()
        });
        let name=readable(&def.name);
        let lede=match pack.bridge.as_ref().map(|bridge|percent(i64::from(bridge.use_gain))) {
            Some(gain)=>format!("One proficiency serves every {name}; each action teaches {gain} of what is still to learn, and the techniques open as it grows."),
            None=>format!("One proficiency serves every {name}, and the techniques open as it grows."),
        };
        let mut sheet=Skeleton::new(escape(&lede)).highlight("Weapons",weapons.len());
        if let Some(held)=held {sheet=sheet.highlight("Aptitude held by",format!("{held} of {}",saved.world.players.len()));}

        // The techniques that need proficiency stand on the rung that opens them; the ones that need none are the weapon type's.
        let words=self.rungs();
        let mut opened:Vec<(AbilityId,&AbilityDef)>=def.abilities.iter().map(|id|(*id,&pack.abilities[id.index()])).filter(|(_,ability)|ability.proficiency>0).collect();
        opened.sort_by_key(|(id,ability)|(ability.proficiency,*id));
        let free=def.abilities.iter().filter(|id|pack.abilities[id.index()].proficiency<=0).count();
        let mut rungs:Vec<Value>=Vec::new();
        for (at,word) in words.iter().enumerate() {
            let techniques:Vec<Value>=opened.iter().filter(|(_,ability)|self.rung_of(ability).as_deref()==Some(word.as_str())).map(|(id,ability)|{
                let ultimate=matches!(saved.text.standing(pack,*id),Standing::Ultimate);
                let says=match (ultimate,ability.charges) {
                    (true,1)=>escape("once a fight"),
                    (true,uses) if uses>1=>escape(&format!("{uses} a fight")),
                    _=>self.gist(&ability.effects).unwrap_or_default(),
                };
                context! {name=>html(self.mention(Term::Rule(Rule::Ability(*id)))),says=>html(says),accent=>ultimate}
            }).collect();
            if techniques.is_empty() {continue;}
            rungs.push(context! {word=>word,pips=>(0..words.len()).map(|pip|pip<=at).collect::<Vec<_>>(),techniques=>techniques});
        }
        let more=match kind {
            Some(kind) if free>0=>format!("<a class=\"more\" data-ref=\"{}\" data-kind=\"gear\">and {free} more that need no proficiency</a>",self.key(Ref::Term(Term::WeaponType(kind)))),
            _=>String::new(),
        };
        let ladder=if rungs.is_empty() {String::new()} else {self.assets.render("gear.html",context! {view=>"ladder",rungs=>rungs})};
        sheet=sheet.section("techniques","Techniques, by the proficiency they need",None,format!("{ladder}{more}"));
        let most=weapons.iter().map(|item|item.attack).max().unwrap_or(0);
        let listed=self.weapon_list(&weapons,most);
        sheet=sheet.section("weapons","Weapons, by attack",None,format!("{listed}{}",self.prize_lines(&weapons)));
        let eyebrow=match kind {Some(kind)=>format!("Weapon family · {}",content.weapon_types[kind.index()].title.to_lowercase()),None=>"Weapon family".to_owned()};
        Entry {kind:Term::Rule(Rule::Family(id)).kind(),eyebrow,title,tip:lede,body:sheet.html(self.assets),attrs:String::new()}
    }

    /// The sheet of a weapon type: the techniques of its family one to a line, and its weapons, the rarest first.
    pub(super) fn weapon_type_sheet(&self,kind:WeaponTypeId)->Option<Entry> {
        use super::super::skeleton::Skeleton;
        let (saved,pack,content)=(self.saved,self.pack(),&self.saved.content);
        let family=saved.world.links.family_types.iter().position(|held|*held==Some(kind)).map(|index|a2_battle::FamilyId(index as u8))?;
        let def=&pack.families[family.index()];
        let title=content.weapon_types[kind.index()].title.clone();
        let mut techniques:Vec<(AbilityId,&AbilityDef)>=def.abilities.iter().map(|id|(*id,&pack.abilities[id.index()])).collect();
        // The ones that need proficiency go by how much; the rest by how hard they hit, then by name.
        techniques.sort_by_cached_key(|(id,ability)|(ability.proficiency<=0,if ability.proficiency>0 {ability.proficiency} else {-self.weapon_damage(ability).unwrap_or(0)},self.term_label(Term::Rule(Rule::Ability(*id)))));
        let most=techniques.iter().filter_map(|(_,ability)|self.weapon_damage(ability)).max().unwrap_or(0);
        let (opened,open):(Vec<&(AbilityId,&AbilityDef)>,Vec<&(AbilityId,&AbilityDef)>)=techniques.iter().partition(|(_,ability)|ability.proficiency>0);
        let lines=|which:&[&(AbilityId,&AbilityDef)]|which.iter().map(|(id,ability)|self.technique_line(*id,ability,most)).collect::<Vec<_>>();
        let stamina=html(pack.core.stamina.map_or_else(||"Stamina".to_owned(),|gauge|self.mention_as(Rule::Gauge(gauge),"Stamina")));
        let words=|count:usize|a2_base::prose::number_word(count);
        let family_name=self.mention_as(Rule::Family(family),&readable(&def.name));
        let said=|family_name:&str|match (opened.len(),open.len()) {
            (0,_)=>format!("The {} techniques of the {family_name}; none needs proficiency.",words(techniques.len())),
            (_,0)=>format!("The {} techniques of the {family_name}; all open as proficiency grows.",words(techniques.len())),
            (some,none)=>format!("The {} techniques of the {family_name}; {} open as proficiency grows, {} need none.",words(techniques.len()),words(some),words(none)),
        };
        let lede=said(&family_name);
        let tip=said(&readable(&def.name));
        // The family is named in the lede and opened by the link under it, which stands in a card of its own.
        let mut sheet=Skeleton::new(lede).section("family","",None,self.rules_link(Rule::Family(family),"The family: aptitude and proficiency"));
        if !opened.is_empty() {sheet=sheet.section("opened","Opened by proficiency",None,self.assets.render("gear.html",context! {view=>"techniques",header=>true,stamina=>stamina.clone(),lines=>lines(&opened)}));}
        if !open.is_empty() {sheet=sheet.section("open","Open to any wielder",None,self.assets.render("gear.html",context! {view=>"techniques",header=>opened.is_empty(),stamina=>stamina.clone(),lines=>lines(&open)}));}

        // Every weapon of the type, the rarest first; the plain ones are said as a count, not listed.
        let mut weapons=self.weapons_of_type(kind);
        let top=weapons.iter().map(|item|item.attack).max().unwrap_or(0);
        weapons.sort_by_key(|item|(std::cmp::Reverse(item.rarity),std::cmp::Reverse(item.attack),item.id));
        let (notable,plain):(Vec<_>,Vec<_>)=weapons.iter().copied().partition(|item|item.rarity>=ItemRarity::Uncommon);
        let tail=if plain.is_empty() {String::new()} else {format!("<p class=\"remark\">and {} common or poor</p>",plain.len())};
        let total=weapons.len();
        sheet=sheet.section("weapons",format!("Its {}, rarest first",super::super::works::plural(i64::try_from(total).expect("weapon count fits"),"weapon","weapons")),None,format!("{}{tail}",if notable.is_empty() {String::new()} else {self.weapon_list(&notable,top)}));
        Some(Entry {kind:Term::WeaponType(kind).kind(),eyebrow:"Weapon type".into(),title,tip,body:sheet.html(self.assets),attrs:self.data("size","narrow")})
    }
}
