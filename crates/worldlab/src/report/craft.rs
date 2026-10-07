//! One person's record in one craft: what they made of it that the run still holds, by
//! kind and grade, with every named piece a link. The player directory's field rankings and a person's
//! own sheet both open it, so the figures beside a name can be looked into.
use std::collections::BTreeMap;
use std::fmt::Write;
use a2_base::ids::{ItemId,ItemKindId,PlayerId,SkillId};
use a2_content::Made;
use super::codex::Term;
use super::escape;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::plural;

/// The grade under which a made thing is not worth a line of its own: the lowest there is.
pub(super) const LOWEST_GRADE:u8=1;
/// How many named pieces of one kind and grade a row links before it counts the rest.
const PIECES:usize=6;

/// Everything of one kind and grade someone made: how many, and the pieces that carry their name.
#[derive(Default)]
struct Batch {count:u32,pieces:Vec<ItemId>}

impl Ctx<'_> {
    /// Whether a skill is a craft: some recipe that makes a thing is worked by it.
    pub(super) fn is_craft(&self,skill:SkillId)->bool {
        self.saved.content.recipes.iter().any(|recipe|recipe.craft==skill&&matches!(recipe.makes,Made::Item(_)))
    }
    /// What the run holds of someone's work in a craft, by kind and grade: the pieces that
    /// carry their name, and the batches whose making was theirs.
    fn made_in(&self,who:PlayerId,skill:SkillId)->BTreeMap<(std::cmp::Reverse<u8>,ItemKindId),Batch> {
        let (world,content)=(&self.saved.world,&self.saved.content);
        let craft_of=|kind:ItemKindId|content.recipes.iter().find(|recipe|recipe.makes==Made::Item(kind)).map(|recipe|recipe.craft);
        let mut made=BTreeMap::<_,Batch>::new();
        for item in world.items.iter().filter(|item|item.maker==Some(who)&&item.grade>0&&craft_of(item.kind)==Some(skill)) {
            let held=made.entry((std::cmp::Reverse(item.grade),item.kind)).or_default();held.count+=1;held.pieces.push(item.id);
        }
        // A batch is its maker's by the event it came of; a part split off another batch is counted with it.
        for lot in world.lots.iter().filter(|lot|lot.of.is_none()&&lot.grade>0&&craft_of(lot.kind)==Some(skill)) {
            if world.chronicle[lot.origin.index()].actors.first()==Some(&who) {made.entry((std::cmp::Reverse(lot.grade),lot.kind)).or_default().count+=u32::from(lot.count);}
        }
        made
    }
    /// The link from someone's figures in a craft to their record in it; nothing for a field that is no craft.
    pub(super) fn craft_link(&self,who:PlayerId,skill:Option<SkillId>)->String {
        match skill.filter(|skill|self.is_craft(*skill)) {Some(skill)=>format!(" · {}",self.mention_as(Ref::Craft(who,skill),"what they made")),None=>String::new()}
    }
    pub(super) fn craft_label(&self,who:PlayerId,skill:SkillId)->String {
        format!("{}: {}",self.label(Ref::Player(who)),self.term_label(Term::Skill(skill)).to_lowercase())
    }
    pub(super) fn craft_sheet(&self,who:PlayerId,skill:SkillId)->Entry {
        let field=self.fields().iter().find(|field|field.skill==Some(skill));
        let placed=field.and_then(|field|field.place(who).map(|(place,placing)|(field,place,placing)));
        let craft=self.mention(Term::Skill(skill));
        let mut body=match placed {
            Some((field,place,placing))=>format!("<p class=\"lede\">{} stood {} of {} at {craft}: {}.</p>",self.mention(Ref::Player(who)),super::livelihood::ordinal(place),field.placings.len(),placing.figures.iter().map(|figure|self.told(&figure.text,&figure.mentions)).collect::<Vec<_>>().join(" · ")),
            None=>format!("<p class=\"lede\">{} has no place at {craft}.</p>",self.mention(Ref::Player(who))),
        };
        let made=self.made_in(who,skill);
        let row=|(grade,kind):&(std::cmp::Reverse<u8>,ItemKindId),held:&Batch|{
            // Pieces of one kind share a name, so each is a number that opens it.
            let pieces=held.pieces.iter().take(PIECES).enumerate().map(|(index,item)|self.mention_as(Ref::Gear(*item),&(index+1).to_string())).collect::<Vec<_>>().join(" · ");
            let rest=held.pieces.len().saturating_sub(PIECES);
            format!("<tr><th scope=\"row\">{}</th><td>{}</td><td class=\"num\">{}</td><td>{pieces}{}</td></tr>",self.mention(Ref::Kind(*kind)),self.grade(*kind,grade.0),held.count,if rest>0 {format!(" · and {rest} more")} else {String::new()})
        };
        let table=|rows:String|format!("<div class=\"tally-scroll\"><table class=\"tally-table doings\"><thead><tr><th scope=\"col\">Made</th><th scope=\"col\">Grade</th><th scope=\"col\" class=\"num\">How many</th><th scope=\"col\">Each piece</th></tr></thead><tbody>{rows}</tbody></table></div>");
        // What is above the lowest grade is shown; the rest is one line that opens.
        let (good,poor):(Vec<_>,Vec<_>)=made.iter().partition(|((grade,_),_)|grade.0>LOWEST_GRADE);
        if !good.is_empty() {write!(body,"<h3>What they made</h3>{}",table(good.iter().map(|(key,held)|row(key,held)).collect())).expect("string write");}
        if !poor.is_empty() {
            let count:u32=poor.iter().map(|(_,held)|held.count).sum();
            write!(body,"{}<details class=\"more\"><summary>{} of the lowest grade</summary>{}</details>",if good.is_empty() {"<h3>What they made</h3><p class=\"note\">Nothing above the lowest grade.</p>"} else {""},plural(count,"thing","things"),table(poor.iter().map(|(key,held)|row(key,held)).collect())).expect("string write");
        }
        if made.is_empty() {body.push_str("<p class=\"note\">The run holds none of it piece by piece: what was made was used up, or was never followed. The figures above are the run's own count.</p>");}
        body.push_str(&Facts::default().add("Their own sheet",self.mention(Ref::Player(who))).html(self.assets,"wide"));
        Entry {kind:"record",eyebrow:"Work record".into(),title:escape(&self.craft_label(who,skill)),tip:placed.map_or(String::new(),|(field,place,_)|format!("{} of {} at {}",super::livelihood::ordinal(place),field.placings.len(),field.title.to_lowercase())),body,attrs:String::new()}
    }
}
