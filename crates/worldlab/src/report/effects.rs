//! What a thing does when it is used, as the short signed lines of a game's item card:
//! "+40% max stamina", "+hasted (120 ticks)". Each line is toned by whether it is to the
//! good or the ill of whoever it lands on, so a reader sees the bargain at a glance. The
//! figures are the ones a fight or a use would reckon at the item's quality, not the
//! plain ones.
use a2_analysis::scales::signed_percent;
use a2_base::fixed::mul_div;
use a2_battle::expr::Quantity;
use a2_battle::pack::{Effect,Who};
use a2_battle::StatusId;
use a2_content::RemedyDef;
use minijinja::{context,Value};
use super::assets::html;
use super::codex::Term;
use super::sheets::{Ctx,Prose};

/// Whether a line is to the good or the ill of whoever it lands on. A line that only says
/// what happens, with no good or ill in it, has neither.
#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum Tone {Gain,Loss,Plain}
impl Tone {
    fn name(self)->&'static str {match self {Self::Gain=>"gain",Self::Loss=>"loss",Self::Plain=>"plain"}}
}

pub(super) struct EffectLine {pub(super) tone:Tone,pub(super) said:Prose}

/// A figure at a quality, permille, as a fight scales what a better-made thing restores.
fn at_quality(value:i32,quality:i32)->i32 {
    i32::try_from(mul_div(i64::from(value),i64::from(quality),1000)).expect("a quality-scaled figure fits")
}

impl Ctx<'_> {
    /// Whether having this status is to its bearer's ill: it takes their actions or movement,
    /// leaves them helpless or controlled, wears them down every interval, or on the whole
    /// lowers what they can do. The pack authors no such mark; this is read from what the
    /// status does.
    fn status_harms(&self,status:StatusId)->bool {
        let def=&self.pack().statuses[status.index()];
        let draining=def.periodic.iter().any(|effect|matches!(effect,Effect::Damage(_))||matches!(effect,Effect::Gauge {amount:Quantity::Const(value),..} if *value<0));
        let sign=def.modifiers.iter().map(|modifier|modifier.amount.signum()).sum::<i32>();
        def.no_act||def.no_move||def.helpless||def.control||draining||sign<0
    }

    /// The lines for what a list of effects does at a quality, permille. An effect with no
    /// good or ill figure to give is said in the codex's own words, without a tone.
    pub(super) fn effect_lines(&self,effects:&[Effect],quality:i32)->Vec<EffectLine> {
        let pack=self.pack();
        let on=|who:&Who|if *who==Who::Target {" (target)"} else {""};
        let stress=pack.core.stress;
        effects.iter().map(|effect|match effect {
            Effect::Gauge {gauge,amount:Quantity::Const(value),share,who}=>{
                // What an action costs or drains is not a thing's quality to change.
                let value=if *value>0 {at_quality(*value,quality)} else {*value};
                let figure=if *share {format!("{} max ",signed_percent(i64::from(value)))} else {format!("{value:+} ")};
                // More stress is the ill; every other gauge is better full.
                let better=(value>0)!=(Some(*gauge)==stress);
                EffectLine {tone:if better {Tone::Gain} else {Tone::Loss},said:Prose::new(figure).then(self.the(a2_analysis::told::Rule::Gauge(*gauge))).say(on(who))}
            },
            Effect::Strain {amount,who}=>EffectLine {tone:Tone::Loss,said:Prose::new(format!("+{amount} stress{}",on(who)))},
            Effect::Ease {amount,who}=>EffectLine {tone:Tone::Gain,said:Prose::new(format!("-{} stress{}",at_quality(*amount,quality),on(who)))},
            Effect::ApplyStatus {status,ticks,stacks,who,..}=>{
                let def=&pack.statuses[status.index()];
                let lasting=if *ticks>0 {*ticks} else {def.duration};
                let lasting=u32::try_from(at_quality(i32::try_from(lasting).expect("a duration fits"),quality)).expect("a scaled duration is not negative");
                let said=Prose::new("+").then(self.the(a2_analysis::told::Rule::Status(*status)))
                    .say(if *stacks>1 {format!(" ×{stacks}")} else {String::new()})
                    .say(if lasting>0 {format!(" ({lasting} ticks)")} else {String::new()}).say(on(who));
                EffectLine {tone:if self.status_harms(*status) {Tone::Loss} else {Tone::Gain},said}
            },
            Effect::RemoveStatus {tag,who}=>EffectLine {tone:Tone::Gain,said:Prose::new(format!("-{}{}",self.tag(*tag),on(who)))},
            other=>EffectLine {tone:Tone::Plain,said:self.effect(other)},
        }).collect()
    }

    /// What a remedy does outside a fight at the grade it was made to, one line each: the
    /// same figures a use reckons.
    pub(super) fn remedy_lines(&self,remedy:&RemedyDef,quality:i32)->Vec<EffectLine> {
        let content=&self.saved.content;let rules=&content.apothecary;
        let line=|tone,said:Prose|EffectLine {tone,said};
        let mut lines=Vec::new();
        if remedy.heals>0 {lines.push(line(Tone::Gain,Prose::new(format!("+{} ",at_quality(i32::from(remedy.heals),quality))).then(self.the(super::codex::Word::Health))));}
        if remedy.eases>0 {lines.push(line(Tone::Gain,Prose::new(format!("-{} stress",at_quality(i32::from(remedy.eases),quality)))));}
        if let Some(condition)=remedy.condition {
            let def=&content.conditions[condition.index()];
            lines.push(line(Tone::Gain,Prose::new("+").then(self.the(Term::Condition(condition))).say(format!(" ({} minutes)",super::grouped(u64::from(def.lasts_minutes))))));
        }
        if remedy.kind==a2_content::RemedyKind::Poultice {lines.push(line(Tone::Plain,Prose::new("sets one unset wound, as a healer would")));}
        if remedy.kind.sickens() && let Some(sick)=rules.draught_sick {
            let def=&content.conditions[sick.index()];
            lines.push(line(Tone::Loss,Prose::new("+").then(self.the(Term::Condition(sick))).say(format!(" ({} minutes)",super::grouped(u64::from(def.lasts_minutes))))));
            lines.push(line(Tone::Loss,Prose::new(self.say_plain("effect-line-from-other-draughts-meanwhile",&[("{sick_share}",(100-rules.sick_share/10).to_string())]))));
        }
        lines
    }

    /// Lines as the sheet draws them: a list a tooltip can lift whole. `when` says what the
    /// list is the effects of.
    pub(super) fn effect_list(&self,when:&str,lines:&[EffectLine])->String {
        let lines:Vec<Value>=lines.iter().map(|line|context! {tone=>line.tone.name(),said=>html(self.prose(&line.said))}).collect();
        self.assets.render("effects.html",context! {when,lines})
    }
}
