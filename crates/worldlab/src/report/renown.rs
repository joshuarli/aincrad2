//! The reader's judgments alongside the delayed names people actually saw.
use std::fmt::Write;
use a2_base::ids::*;
use a2_content::runtime::FactName;
use super::{escape,sheets::{Ctx,Ref}};
pub(super) const TITLE:&str="Names and luck";
fn karma_bar(value:i16,limit:i16)->String {
    let width=if limit>0 {a2_base::fixed::mul_div(i64::from(value).abs(),58,i64::from(limit)).min(58)}else{0};
    let start=if value>=0 {60}else{60-width};
    format!("<span class=\"karma-reading\"><svg viewBox=\"0 0 120 16\" role=\"img\" aria-label=\"Hidden karma: {value:+}, zero at the centre\"><path class=\"karma-rail\" d=\"M2 8H118\"/><rect class=\"karma-fill\" data-positive=\"{}\" x=\"{start}\" y=\"4\" width=\"{width}\" height=\"8\" rx=\"2\"/><path class=\"karma-zero\" d=\"M60 2V14\"/></svg><span>{value:+}</span></span>",value>=0)
}

pub(super) fn section(ctx:&Ctx,anchor:&str)->String {
    if ctx.saved.content.deeds.is_empty() {return String::new();}
    let world=&ctx.saved.world;let mut people:Vec<_>=world.players.iter().map(|person|(world.fame(person.id),person.id)).collect();people.sort_by_key(|(fame,id)|(std::cmp::Reverse(*fame),*id));
    let mut out=format!("<section id=\"{anchor}\"><h2>Names and luck</h2><p>The game tallies what living people believe. Town registries post the names heard on their floor once a week.</p><table class=\"history-table\"><thead><tr><th>Person</th><th>True Fame</th><th>Karma, hidden in the world</th></tr></thead><tbody>");
    for (fame,id) in people {write!(out,"<tr><td>{}</td><td class=\"number\">{fame}</td><td>{}</td></tr>",ctx.mention(Ref::Player(id)),karma_bar(world.players[id.index()].renown.karma,ctx.saved.content.renown.karma_limit)).expect("string write");}
    out.push_str("</tbody></table><h3>Posted Registry history</h3><table class=\"history-table\"><thead><tr><th>Town</th><th>Day</th><th>Names as posted</th></tr></thead><tbody>");
    for board in &world.registries {write!(out,"<tr><td>{}</td><td>{}</td><td>",ctx.mention(Ref::Location(board.location)),board.day).expect("string write");for name in &board.names {write!(out,"{}: {} ({}); ",ctx.mention(Ref::Player(name.person)),escape(&ctx.saved.content.deeds[name.deed.index()].describe),name.weight).expect("string write");}out.push_str("</td></tr>");}
    out.push_str("</tbody></table><h3>Chance ceilings</h3><p>Positive karma leans favourable outcomes; negative karma leans against them. The fight engine's blows are unaffected.</p><ul>");
    for row in &ctx.saved.content.chance_rules {write!(out,"<li title=\"Karma leans this draw by at most {} per thousand\">{}: at most {} per thousand</li>",row.lean,row.kind.name(),row.lean).expect("string write");}
    out.push_str("</ul></section>");out
}
impl Ctx<'_> {
    pub(super) fn chance_tip(&self,kind:a2_content::DrawKind,text:String)->String {
        format!("<span title=\"Karma leans these odds by at most {} per thousand\">{text}</span>",self.saved.content.chance_rule(kind).lean)
    }

    pub(super) fn person_renown(&self,id:PlayerId)->String {
        if self.saved.content.deeds.is_empty() {return String::new();}
        let world=&self.saved.world;let person=&world.players[id.index()];let Some(kind)=self.saved.content.runtime.fact(FactName::Deed) else{return String::new();};
        let mut out=format!("<h3>Renown and hidden luck</h3><dl class=\"facts\"><div><dt>True Fame</dt><dd>{}</dd></div><div><dt>Hidden karma</dt><dd>{}</dd></div></dl><p class=\"note\">Nobody in the world can read this judgment.</p><ul>",world.fame(id),karma_bar(person.renown.karma,self.saved.content.renown.karma_limit));
        for deed in &self.saved.content.deeds {
            let held:Vec<_>=world.players.iter().filter(|holder|holder.is_alive()).filter_map(|holder|holder.beliefs.iter().find(|belief|belief.key.kind==kind&&belief.key.a==id.0&&belief.key.b==u32::from(deed.id.0)).map(|belief|(holder,belief))).collect();
            let actual=u32::try_from(a2_base::fixed::mul_div(i64::from(person.renown.deeds.get(deed.id.index()).copied().unwrap_or(0)),1,i64::from(deed.every))).expect("deed count fits");
            if actual==0&&held.is_empty() {continue;}
            let wrong=held.iter().filter(|(_,belief)|u32::try_from(belief.value).ok()!=Some(actual)).count();
            let mut floors:Vec<_>=held.iter().filter_map(|(holder,_)|self.saved.content.floors.iter().find(|floor|floor.locations.contains(&holder.body.location)).map(|floor|floor.number)).collect();floors.sort();floors.dedup();
            write!(out,"<li>{}: {} true occurrences, {} living holders, {} wrong accounts; floors {:?}.</li>",escape(&deed.describe),actual,held.len(),wrong,floors).expect("string write");
            let key=a2_sim::state::FactKey {kind,a:id.0,b:u32::from(deed.id.0)};
            if let Some(first)=world.propagation.iter().find(|record|record.key==key) {write!(out,"<li>First account held by {} on day {}.</li>",self.mention(Ref::Player(first.learner)),first.time.day()).expect("string write");}
        }
        out.push_str("</ul><h4>Judgments behind karma</h4><ul>");
        let mut judgments:Vec<_>=world.chronicle.iter().flat_map(|event|self.saved.content.chronicle_kinds[event.kind.index()].consequences.iter().filter_map(move |line|if let a2_content::ChronicleConsequence::Karma {role,amount}=line {let start=usize::from(*role);let group=matches!(self.saved.content.chronicle_kinds[event.kind.index()].schema.roles[start].value_type,a2_content::ChronicleValueType::Group {..});(if group {event.actors.get(start..).is_some_and(|people|people.contains(&id))} else {event.actors.get(start)==Some(&id)}).then_some((event,*amount))} else {None})).collect();
        judgments.sort_by_key(|(event,amount)|(std::cmp::Reverse(amount.unsigned_abs()),event.id));
        for (event,amount) in judgments.into_iter().take(8) {write!(out,"<li>Day {}: {}, {amount:+}.</li>",event.time.day(),self.told_event(event)).expect("string write");}
        out.push_str("</ul><h4>Fortunes</h4><ul>");
        let mut fortunes:Vec<_>=person.renown.fortunes.iter().flatten().collect();fortunes.sort_by_key(|fortune|fortune.day);
        for fortune in fortunes {write!(out,"<li>Day {}: {} Karma leaned this by {} per thousand.</li>",fortune.day,escape(&self.saved.content.fortunes[fortune.kind.index()].describe),fortune.lean).expect("string write");}
        out.push_str("</ul><h4>What people think of their luck</h4><ul>");
        if let Some(luck)=self.saved.content.runtime.fact(FactName::Luck) {for holder in world.players.iter().filter(|holder|holder.is_alive()) {if let Some(belief)=holder.beliefs.iter().find(|belief|belief.key.kind==luck&&belief.key.a==id.0) {write!(out,"<li>{}: {}, confidence {} per thousand.</li>",self.mention(Ref::Player(holder.id)),belief.value,belief.confidence.get()).expect("string write");}}}
        out.push_str("</ul>");out
    }
}
