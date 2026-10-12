//! Named wild ingredients, the effects that survive cooking, and field treats.
use a2_base::{SimTime,Weather,ids::*,fixed::mul_div};
use a2_content::{AfterWeather,CreatureResponse,DrawKind,LookAlikeDef,SmallRuleKind,runtime::FactName};
use a2_content::stats::Stat;
use a2_protocol::{Failure,Graded};
use serde::{Deserialize,Serialize};
use crate::{World,receipt::Receipt,state::{Belief,FactKey,Source}};

#[derive(Clone,Copy,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct CountrysideTally {pub named_found:u32,pub timed_found:u32,pub mistakes:u32,pub doubles_spotted:u32,pub consumed:u32,pub treats_taken:u32,pub treats_wasted:u32,pub driven_off:u32,pub enraged:u32,
    /// Times a double made its eater ill, and times a step of preparation went wrong for a cook.
    pub harmed:u32,pub slipped:u32}
/// A thrown serving is already spent. Only the next matching creature in that place
/// may take it; travelling elsewhere leaves the offering behind.
#[derive(Clone,PartialEq,Eq,Debug,Default,Serialize,Deserialize)]
pub struct Countryside {pub pending_treat:Option<(MonsterId,ItemKindId,LocationId)>,pub last_enraged:Option<(MonsterId,SimTime)>,pub tally:CountrysideTally}
fn at_hour(hour:u8,hours:(u8,u8))->bool {if hours.0<=hours.1 {(hours.0..=hours.1).contains(&hour)}else{hour>=hours.0||hour<=hours.1}}
impl World {
    /// A storm is recorded rain on the heels of rain or wind, never a separate
    /// weather token. History is the actual sky retained by the daily resolver.
    pub(crate) fn after_weather(&self,after:AfterWeather)->bool {
        match after {AfterWeather::Rain=>self.weather_history[0]==Some(Weather::Rain),AfterWeather::Fog=>self.weather_history[0]==Some(Weather::Fog),AfterWeather::Snow=>self.weather_history[0]==Some(Weather::Snow),AfterWeather::Heat=>self.weather_history[0]==Some(Weather::Heat),AfterWeather::Storm=>self.weather_history[0]==Some(Weather::Rain)&&matches!(self.weather_history[1],Some(Weather::Rain|Weather::Wind))}
    }
    pub(crate) fn validate_countryside_state(&self)->Result<(),String> {
        if self.weather_day.is_some_and(|day|day>self.time.day())||self.weather_day.is_none()&&self.weather_history.iter().any(Option::is_some)||self.weather_history[1].is_some()&&self.weather_history[0].is_none() {return Err("countryside weather history is invalid".into());}
        for player in &self.players {if player.larder.countryside.last_enraged.is_some_and(|(monster,at)|monster.index()>=self.content.monsters.len()||at>self.time) {return Err("countryside enraged encounter is invalid".into());}if let Some((monster,item,at))=player.larder.countryside.pending_treat {if at.index()>=self.locations.len()||!self.content.countryside.tastes.iter().any(|taste|taste.monster==monster&&(taste.loves==item||taste.hates==item)) {return Err("countryside offering is invalid".into());}}}
        Ok(())
    }
    pub(crate) fn countryside_forageable(&self,location:LocationId)->Vec<ItemKindId> {
        let hour=u8::try_from(mul_div(i64::from(self.time.minute_of_day()),1,60)).expect("hour fits");
        Self::forageable(&self.content,location).into_iter().filter(|kind| {
            if self.content.countryside.finds.iter().any(|find|find.lookalike.as_ref().is_some_and(|double|double.item==*kind)) {return false;}
            // What is out of its season is not there to be found.
            if !self.content.in_season(*kind,self.time.day()) {return false;}
            self.content.countryside.finds.iter().find(|find|find.item==*kind).is_none_or(|find|at_hour(hour,find.hours)&&find.weather.is_none_or(|weather|weather==self.weather)&&find.after.is_none_or(|after|self.after_weather(after)))
        }).collect()
    }
    pub(crate) fn identify_find(&mut self,id:PlayerId,kind:ItemKindId,reach:u16,rng:&mut crate::chance::ChanceStream)->ItemKindId {
        let Some(find)=self.content.countryside.finds.iter().find(|find|find.item==kind).cloned() else {return kind;};
        if let Some(double)=find.lookalike {
            let notice=self.stat(id,Stat::Notice,0);
            // Someone who has been made ill by the double, or told what it is, knows it at a glance.
            if self.knows_harm(id,double.item)||i32::from(reach)+notice>=i32::from(double.difficulty) {
                self.players[id.index()].larder.countryside.tally.doubles_spotted+=1;
                self.record(Receipt::LookAlikeSpotted {finder:id,ingredient_kind:double.item},find.location);
            }else if rng.range(self,DrawKind::ForageKind,id,0,1000)<u32::from(double.chance) {
                self.players[id.index()].larder.countryside.tally.mistakes+=1;
                self.record(Receipt::LookAlikeTaken {finder:id,ingredient_kind:double.item},find.location);
                self.take_for_harmless(id,double.item);
                return double.item;
            }
        }
        kind
    }
    /// The double a thing is, or the cooked dish of one: whatever the cooking, the harm stays.
    pub(crate) fn double_of(&self,kind:ItemKindId)->Option<&LookAlikeDef> {
        self.content.countryside.finds.iter().filter_map(|find|find.lookalike.as_ref()).find(|double|double.item==kind||double.cooked_as==kind)
    }
    /// What is so of a thing's harm, the truth a word about it is held to: 1 where eating it as it is
    /// brings harm (a double, the dish of one, or a raw thing with a hazard), and 0 where it does not.
    pub(crate) fn harm_truth(&self,item:u32)->Option<i32> {
        let kind=ItemKindId(u16::try_from(item).ok()?);
        let def=self.content.items.get(kind.index())?;
        if !matches!(def.kind,a2_content::ItemKind::Ingredient|a2_content::ItemKind::Food) {return None;}
        Some(i32::from(self.double_of(kind).is_some_and(|double|double.harm.is_some())||self.content.hazard(kind).is_some()))
    }
    /// What someone holds of a double's harm: that it harms (1), learned by being made ill or by being
    /// told, or that it is the harmless thing it was taken for (0).
    pub(crate) fn harm_belief(&self,id:PlayerId,double:ItemKindId)->Option<&Belief> {
        let kind=self.content.runtime.fact(FactName::IngredientHarm)?;
        let key=FactKey {kind,a:u32::from(double.0),b:0};
        let beliefs=&self.players[id.index()].beliefs;
        beliefs.binary_search_by_key(&key,|belief|belief.key).ok().map(|at|&beliefs[at])
    }
    /// Whether the person's own knowledge marks a thing as harmful to eat: it is a double, or the dish
    /// of one, and they hold with confidence that it harms. Nothing else is known by this.
    pub fn knows_harm(&self,id:PlayerId,kind:ItemKindId)->bool {
        let Some(double)=self.double_of(kind) else {return false;};
        self.harm_belief(id,double.item).is_some_and(|belief|belief.value==1&&belief.confidence.get()>=self.content.tuning.assumption_confidence)
    }
    /// The kinds of thing the person's own knowledge marks as harmful to eat: each double they hold
    /// with confidence to harm, and the dish cooked of it.
    pub(crate) fn avoided_kinds(&self,id:PlayerId)->Vec<ItemKindId> {
        let Some(kind)=self.content.runtime.fact(FactName::IngredientHarm) else {return Vec::new();};
        let beliefs=&self.players[id.index()].beliefs;
        let (from,to)=(beliefs.partition_point(|belief|belief.key.kind<kind),beliefs.partition_point(|belief|belief.key.kind<=kind));
        let mut avoided=Vec::new();
        for belief in &beliefs[from..to] {
            if belief.value!=1||belief.confidence.get()<self.content.tuning.assumption_confidence {continue;}
            let Some(double)=u16::try_from(belief.key.a).ok().and_then(|raw|self.double_of(ItemKindId(raw))) else {continue;};
            avoided.extend([double.item,double.cooked_as]);
        }
        avoided
    }
    /// The one rule against poisoning, shared by every act that puts food into another's hands: a
    /// person does not hand over, serve, sell, or give food that their own knowledge says harms. The
    /// same act by someone who does not know goes ahead, and is the accident of ignorance it would be.
    pub(crate) fn refuse_harmful_food(&self,giver:PlayerId,kind:ItemKindId)->Result<(),Failure> {
        if self.knows_harm(giver,kind) {Err(Failure::HarmfulFood)} else {Ok(())}
    }
    /// Whether any good in a bundle is food its giver knows to harm.
    pub(crate) fn bundle_known_harmful(&self,giver:PlayerId,bundle:&a2_protocol::Bundle)->bool {
        bundle.goods.iter().any(|good|matches!(good,a2_protocol::Good::Graded {kind,..}|a2_protocol::Good::Items {kind,..} if self.refuse_harmful_food(giver,*kind).is_err()))
    }
    /// Who a double's harm falls on when one person eats it: the eater, and, for a harm that sours
    /// the mood of a table, everyone of their company standing with them.
    fn harm_reaches(&self,eater:PlayerId,harm:ConditionId)->Vec<PlayerId> {
        let at=self.players[eater.index()].body.location;
        let diners=if self.content.conditions[harm.index()].name=="worn-down" {self.group_members(eater)}else{vec![eater]};
        diners.into_iter().filter(|diner|self.players[diner.index()].is_alive()&&self.players[diner.index()].body.location==at).collect()
    }
    /// Eating is the one act by which a person's food can harm someone else without passing to them:
    /// a double whose harm reaches the company at the table. Someone who knows that is refused it
    /// while anyone else would share the harm; alone, what they eat is their own affair.
    pub(crate) fn refuse_harm_to_company(&self,eater:PlayerId,kind:ItemKindId)->Result<(),Failure> {
        let Some(harm)=self.double_of(kind).and_then(|double|double.harm) else {return Ok(());};
        if self.knows_harm(eater,kind)&&self.harm_reaches(eater,harm).iter().any(|diner|*diner!=eater) {Err(Failure::HarmfulFood)} else {Ok(())}
    }
    /// The finder took the double for its harmless twin and holds it so. This is a belief of theirs
    /// like any other: held, acted on and, once they find it false, corrected. It is not written over
    /// what they already know, and it is held as loosely as a belief can be, so that a word to the
    /// contrary from anyone they trust outweighs it.
    pub(crate) fn take_for_harmless(&mut self,id:PlayerId,double:ItemKindId) {
        let Some(kind)=self.content.runtime.fact(FactName::IngredientHarm) else {return;};
        if self.harm_belief(id,double).is_some() {return;}
        let confidence=a2_base::Permille::new(i32::from(self.content.facts[kind.index()].floor));
        self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(double.0),b:0},value:0,confidence,source:Source::Observed,hops:0,learned:self.time,contested:false});
    }
    /// Made ill by the double, the person knows it for what it is.
    pub(crate) fn learn_harm(&mut self,id:PlayerId,double:ItemKindId) {
        let Some(kind)=self.content.runtime.fact(FactName::IngredientHarm) else {return;};
        self.learn(id,Belief {learned_event:None,origin:None,evidence:Default::default(),key:FactKey {kind,a:u32::from(double.0),b:0},value:1,confidence:a2_base::Permille::ONE,source:Source::Observed,hops:0,learned:self.time,contested:false});
    }
    pub(crate) fn gathered_named_find(&mut self,id:PlayerId,kind:ItemKindId) {
        let Some(find)=self.content.countryside.finds.iter().find(|find|find.item==kind) else {return;};
        let timed=find.hours!=(0,23)||find.weather.is_some()||find.after.is_some();let location=find.location;
        let tally=&mut self.players[id.index()].larder.countryside.tally;tally.named_found+=1;tally.timed_found+=u32::from(timed);
        self.record(Receipt::NamedFind {finder:id,ingredient_kind:kind},location);
    }
    /// The named ingredient improves this making once, regardless of quantity or
    /// how many lots of it were selected. It cannot raise a grade past superb.
    pub(crate) fn countryside_grade(&self,inputs:&[Graded],grade:u8)->u8 {
        if inputs.iter().any(|input|self.content.small_rule(input.kind).is_some_and(|rule|rule.kind==SmallRuleKind::GradeGentler)) {grade.saturating_add(1).min(5)}else{grade}
    }
    /// Heat does not remove a double's harm. Actual chosen inputs determine the
    /// output identity even in recipes accepting any ingredient of a food group.
    /// Ascending ingredient ID breaks ties when more than one double was used.
    pub(crate) fn countryside_output(&self,inputs:&[Graded])->Option<ItemKindId> {
        self.content.countryside.finds.iter().filter_map(|find|find.lookalike.as_ref()).filter(|double|inputs.iter().any(|input|input.kind==double.item)).min_by_key(|double|double.item).map(|double|double.cooked_as)
    }
    pub(crate) fn sound_sleep(&self,id:PlayerId)->bool {self.content.countryside.rules.iter().any(|rule|rule.kind==SmallRuleKind::SoundSleep&&rule.condition.is_some_and(|condition|self.holds(id,condition)))}
    /// Effects run after one serving was successfully spent. The actual double's
    /// harm wins over the true find's effect and therefore cannot be laundered by trade.
    pub(crate) fn consume_named_food(&mut self,id:PlayerId,kind:ItemKindId,grade:u8) {
        let content=std::sync::Arc::clone(&self.content);
        if let Some(double)=content.countryside.finds.iter().filter_map(|find|find.lookalike.as_ref()).find(|double|double.item==kind||double.cooked_as==kind) {if let Some(harm)=double.harm {
            for diner in self.harm_reaches(id,harm) {self.apply_condition(diner,harm,1);}
            // The eater knows now what it was.
            let knew=self.knows_harm(id,double.item);
            self.players[id.index()].larder.countryside.tally.harmed+=1;
            self.tuning_harmed(id,double.item,crate::tuning_trace::HarmCause::Double,knew);
            self.learn_harm(id,double.item);
        }self.players[id.index()].larder.countryside.tally.consumed+=1;return;}
        let Some(rule)=content.small_rule(kind) else {return;};
        let Some(fare)=content.fare.as_ref() else {return;};
        use SmallRuleKind::*;
        match rule.kind {
            FillsMore|NoKitchen=>{
                // Something eaten raw is food that keeps, however hearty or kitchenless the find: it feeds on the
                // terms of a ration and no better, so that it cannot go round the tiers. A cooked dish keeps its
                // rule: a hearty one stretches the meal eaten at its table.
                let raw=content.items[kind.index()].kind==a2_content::ItemKind::Ingredient;
                let meals=if raw||rule.kind==NoKitchen {1} else {rule.amount};
                let lasts=u32::from(content.conditions[fare.fed.index()].lasts_minutes);
                let (grade,lasts)=if raw {(grade.min(fare.ration_grade),u32::try_from(mul_div(i64::from(lasts),i64::from(fare.ration_fed),1000)).expect("ration duration fits"))} else {(grade,lasts)};
                self.apply_condition_lasting(id,fare.fed,grade,lasts.checked_mul(u32::from(meals)).expect("meal duration fits"));
                self.players[id.index()].larder.ate_today=true;let added=meals-u16::from(content.items[kind.index()].kind==a2_content::ItemKind::Food);
                self.players[id.index()].larder.tally.meals=self.players[id.index()].larder.tally.meals.saturating_add(added);
            },
            EndsHangover=>{let hungover=content.conditions.iter().find(|row|row.name=="hungover").expect("hangover remedy needs hungover").id;self.players[id.index()].conditions.retain(|held|held.kind!=hungover);},
            EasesHomesick=>self.players[id.index()].conditions.retain(|held|held.kind!=fare.homesick),
            SettlesStomach=>{let poisoned=content.conditions.iter().find(|row|row.name=="food-poisoned").expect("stomach remedy needs food-poisoned").id;self.players[id.index()].conditions.retain(|held|held.kind!=poisoned);},
            GivesLight=>{let until=SimTime(self.time.0.checked_add(u32::from(rule.amount)).expect("light time fits"));self.players[id.index()].nerve.course.light_until=self.players[id.index()].nerve.course.light_until.max(until);},
            LiftsTable=>{let condition=rule.condition.expect("table lift has condition");let at=self.players[id.index()].body.location;for member in self.group_members(id) {if self.players[member.index()].is_alive()&&self.players[member.index()].body.location==at {self.apply_condition(member,condition,1);}}},
            LoosensTongue=>self.slip_named_food_secret(id),
            GradeGentler=>{},
            _=>{},
        }
        if rule.kind!=LiftsTable&&let Some(condition)=rule.condition {if rule.amount==0 {self.apply_condition(id,condition,1);}else {self.apply_condition_lasting(id,condition,1,u32::from(rule.amount));}}
        self.players[id.index()].larder.countryside.tally.consumed+=1;
    }
    pub(crate) fn throw_treat(&mut self,id:PlayerId,monster:MonsterId,kind:ItemKindId,grade:u8)->Result<(),Failure> {
        let location=self.players[id.index()].body.location;
        if self.players[id.index()].larder.countryside.pending_treat.is_some_and(|(_,_,at)|at==location) {return Err(Failure::NotAllowedHere);}
        let Some(table)=self.content.locations[location.index()].encounter_table else {return Err(Failure::NotAllowedHere);};
        if !self.content.encounter_tables[table.index()].groups.iter().any(|group|group.monster==monster) {return Err(Failure::NotAllowedHere);}
        if self.content.ingredients.iter().all(|ingredient|ingredient.item!=kind)&&self.content.dishes.iter().all(|dish|dish.item!=kind) {return Err(Failure::InvalidParams);}
        let matches=self.content.countryside.tastes.iter().any(|taste|taste.monster==monster&&(taste.loves==kind||taste.hates==kind));
        self.take_graded(id,kind,grade,1,Some(crate::ledger::Loss::Used))?;
        if matches {self.players[id.index()].larder.countryside.pending_treat=Some((monster,kind,location));}
        else {self.players[id.index()].larder.countryside.tally.treats_wasted+=1;self.record(Receipt::TreatWasted {giver:id,monster,ingredient_kind:kind},location);}
        Ok(())
    }
    /// Returns true only when this actual encounter was averted. No win, experience,
    /// loot or combat practice is awarded for a creature that ate or kept its distance.
    pub(crate) fn countryside_encounter(&mut self,members:&[PlayerId],location:LocationId,monster:MonsterId)->bool {
        for &id in members {self.players[id.index()].larder.countryside.last_enraged=None;if self.players[id.index()].larder.countryside.pending_treat.is_some_and(|(_,_,at)|at!=location) {self.players[id.index()].larder.countryside.pending_treat=None;}}
        let Some(taste)=self.content.countryside.tastes.iter().find(|taste|taste.monster==monster).cloned() else {return false;};
        for &id in members {
            let pending=self.players[id.index()].larder.countryside.pending_treat.filter(|(target,_,at)|*target==monster&&*at==location);
            let held=self.players[id.index()].larder.pantry.iter().any(|held|held.kind==taste.hates);
            let kind=if let Some((_,kind,_))=pending {self.players[id.index()].larder.countryside.pending_treat=None;kind}else if held {taste.hates}else {continue;};
            if kind==taste.loves {
                self.players[id.index()].larder.countryside.tally.treats_taken+=1;self.record(Receipt::TreatTaken {giver:id,monster,ingredient_kind:kind},location);return true;
            }
            if taste.hated_response==CreatureResponse::DrivenOff {self.players[id.index()].larder.countryside.tally.driven_off+=1;self.record(Receipt::CreatureDrivenOff {giver:id,monster,ingredient_kind:kind},location);return true;}
            self.players[id.index()].larder.countryside.last_enraged=Some((monster,self.time));
            self.players[id.index()].larder.countryside.tally.enraged+=1;self.record(Receipt::CreatureEnraged {giver:id,monster,ingredient_kind:kind},location);
        }
        false
    }
    /// The bridge reads this marker for the actual encounter being set up. Each
    /// subsequent encounter clears it before considering its own held or thrown food.
    pub(crate) fn countryside_enrages(&self,members:&[PlayerId],monster:MonsterId)->bool {
        members.iter().any(|id|self.players[id.index()].larder.countryside.last_enraged==Some((monster,self.time)))
    }
}
#[cfg(test)]
mod tests;
#[cfg(test)]
mod chain;
