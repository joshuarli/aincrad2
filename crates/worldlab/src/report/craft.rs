//! One person's record in one craft: what they made of it that the run still holds, by
//! kind and grade, with every named piece a link. The player directory's field rankings and a person's
//! own sheet both open it, so the figures beside a name can be looked into.
use minijinja::context;
use super::assets::html;
use std::collections::BTreeMap;
use a2_base::ids::{ItemId,ItemKindId,PlayerId,SkillId};
use a2_content::Made;
use super::codex::Term;
use super::escape;
use super::sheets::{Ctx,Entry,Facts,Ref};


/// The grade under which a made thing is not worth a line of its own: the lowest there is.
pub(super) const LOWEST_GRADE:u8=1;
/// How many named pieces of one kind and grade a row links before it counts the rest.
const PIECES:usize=6;
/// How many kinds and grades of what someone made a record lists before it says how many more there are.
const KINDS_LISTED:usize=5;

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
    /// What a placing says of the work, told. The best grade made is left out where it is the
    /// lowest there is: pieces all alike say nothing of skill.
    pub(super) fn placing_figures(&self,placing:&a2_analysis::fields::Placing)->Vec<String> {
        let all_lowest=placing.best.is_some_and(|best|best<=LOWEST_GRADE);
        placing.figures.iter().filter(|figure|!(all_lowest&&figure.text.starts_with("best "))).map(|figure|self.told(&figure.text,&figure.mentions)).collect()
    }
    pub(super) fn craft_label(&self,who:PlayerId,skill:SkillId)->String {
        format!("{}: {}",self.label(Ref::Player(who)),self.term_label(Term::Skill(skill)).to_lowercase())
    }
    pub(super) fn craft_sheet(&self,who:PlayerId,skill:SkillId)->Entry {
        let field=self.fields().iter().find(|field|field.skill==Some(skill));
        let placed=field.and_then(|field|field.place(who).map(|(place,placing)|(field,place,placing)));
        let craft=self.mention(Term::Skill(skill));
        // A rank is a place on a line of everyone ranked, so the sheet needs the place, the field's size and how many pieces were made; the
        // other figures of the placing stay under the line, said in the words they were counted in.
        let (lede,standing,figures_rest)=match placed {
            Some((field,place,placing))=>{
                let of=field.placings.len();
                let ordinal=|place:usize|super::livelihood::ordinal(&self.saved.world.telling,place);
                // The pieces-made figure leads a placing's figures whenever it is there, and the figures left out for being all of the lowest
                // grade are never it.
                let pieces=placing.figures.first().and_then(|figure|figure.text.strip_suffix(" pieces made").or_else(||figure.text.strip_suffix(" piece made")));
                let said=self.say_plain("life-placing",&[("{ordinal}",ordinal(place)),("{of}",of.to_string()),("{figures}",String::new()),("{link}",String::new())]);
                let mut facts=Facts::default().add("Stood",&said);
                if let Some(pieces)=pieces {facts=facts.add("Pieces made",pieces);}
                // The line has a dot for each of those ranked (never fewer than two, so that its ends are two places).
                let standing=context! {said,facts=>facts.rows(),of=>of.max(2),before=>place-1,first=>ordinal(1),last=>ordinal(of)};
                let rest=self.placing_figures(placing).into_iter().skip(usize::from(pieces.is_some())).collect::<Vec<_>>();
                (String::new(),Some(standing),rest)
            },
            None=>(self.say_plain("craft-no-place",&[("{who}",self.mention(Ref::Player(who))),("{craft}",craft.clone())]),None,Vec::new()),
        };
        let made=self.made_in(who,skill);
        // A row is a kind of thing made, its grade and its pieces beside it, and how many at the right. Pieces of one kind share a name,
        // so each is a number that opens it.
        let row=|((grade,kind),held):(&(std::cmp::Reverse<u8>,ItemKindId),&Batch)|{
            let pieces=held.pieces.iter().take(PIECES).enumerate().map(|(index,item)|self.mention_as(Ref::Gear(*item),&(index+1).to_string())).collect::<Vec<_>>().join(" · ");
            let rest=held.pieces.len().saturating_sub(PIECES);
            let each=if pieces.is_empty() {String::new()} else {format!(" · {pieces}{}",if rest>0 {format!(" · and {rest} more")} else {String::new()})};
            context! {kind=>html(self.mention(Ref::Kind(*kind))),detail=>html(format!("{}{each}",self.grade(*kind,grade.0))),count=>held.count}
        };
        let (good,poor):(Vec<_>,Vec<_>)=made.iter().partition(|((grade,_),_)|grade.0>LOWEST_GRADE);
        let listed=|batches:&[(&(std::cmp::Reverse<u8>,ItemKindId),&Batch)]|(batches.iter().take(KINDS_LISTED).map(|batch|row(*batch)).collect::<Vec<_>>(),batches.len().saturating_sub(KINDS_LISTED));
        let (good,good_rest)=listed(&good);let (poor_count,poor_rest)=(poor.iter().map(|(_,held)|held.count).sum::<u32>(),poor.len().saturating_sub(KINDS_LISTED));
        let poor=poor.iter().take(KINDS_LISTED).map(|batch|row(*batch)).collect::<Vec<_>>();
        let body=self.assets.render("craft-sheet.html",context! {
            lede=>html(lede),standing,figures_rest=>html(figures_rest.join(" · ")),unexplained=>placed.is_some_and(|(_,_,placing)|placing.best.is_none_or(|best|best>LOWEST_GRADE)),poor_count=>self.say_counted("expedition-unlogged",poor_count,&[]),
            good,good_rest=>(good_rest>0).then(||self.say_counted("sheet-more-unlisted",good_rest,&[])),poor,poor_rest=>(poor_rest>0).then(||self.say_counted("sheet-more-unlisted",poor_rest,&[])),
        });
        let gone=!self.saved.world.players[who.index()].is_alive();
        Entry {kind:"record",eyebrow:"Work record".into(),title:escape(&self.craft_label(who,skill)),tip:placed.map_or(String::new(),|(field,place,_)|self.say_plain("craft-tip",&[("{ordinal}",super::livelihood::ordinal(&self.saved.world.telling,place)),("{of}",field.placings.len().to_string()),("{field}",field.title.to_lowercase())])),body,attrs:if gone {self.data("gone","true")} else {String::new()}}
    }
}
