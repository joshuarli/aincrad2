//! The work and living blocks of a person's sheet. Work: the trade they follow, where
//! they stand in every field they worked in with the figures the player directory shows,
//! the best of what they made and landed, and what they have to work with. Living: what
//! their table, their bed and their col came to. Every figure is one the simulation kept
//! on the person or the field's own; a row with nothing to say is left out, and so is a
//! block with no rows.
use a2_base::ids::{ItemKindId,PlayerId};
use a2_base::{Part,Stock};
use a2_content::runtime::{ScaleName,SkillName};
use a2_sim::life::whimsy::First;
use super::codex::{Term,Word};
use super::sheets::{Ctx,Facts,Ref};
use super::readable;

/// "1st", "2nd", "3rd", "4th", "11th", "22nd": the figure, then the suffix the pack gives its last digits.
pub(super) fn ordinal(telling:&a2_content::telling::TellingPack,place:usize)->String {
    let suffix=match (place%10,place%100) {(_,11..=13)=>"th",(1,_)=>"st",(2,_)=>"nd",(3,_)=>"rd",_=>"th"};
    format!("{place}{}",super::told::say(telling,&format!("ordinal-suffix-{suffix}"),&[]))
}

impl Ctx<'_> {
    /// A grade in the words of the scale its kind of thing is read on, as a mention of the scale.
    pub(super) fn grade(&self,kind:ItemKindId,grade:u8)->String {
        let content=&self.saved.content;
        let fare=matches!(content.items[kind.index()].kind,a2_content::ItemKind::Food|a2_content::ItemKind::Drink|a2_content::ItemKind::Ingredient);
        let scale=self.scale(if fare {ScaleName::FareGrade} else {ScaleName::GearGrade});
        self.mention_as(Term::Scale(scale.def.id),scale.read(i32::from(grade)).word())
    }
    /// The work and living blocks of one person's sheet, each a grid of facts with no heading
    /// of its own; an empty one for what there is nothing to say of.
    pub(super) fn livelihood(&self,id:PlayerId)->(String,String) {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let player=&world.players[id.index()];
        let mut rows=[0usize;2];
        // A row of the work they did, or of what living cost them.
        let mut add=|block:usize,facts:Facts,label:String,value:String|{rows[block]+=1;facts.add(label,value)};
        let (mut facts,mut living)=(Facts::default(),Facts::default());
        if let Some(career)=player.mind.career {
            facts=add(0,facts,"Trade".into(),self.say_plain("life-trade",&[("{career}",self.mention(Term::Career(career))),("{day}",player.mind.career_since.day().to_string())]));
        }
        // Fighting is the standings' own field, and the sheet opens on where they stand in it.
        let fought=content.runtime.skill(SkillName::Combat);
        for field in self.fields().iter().filter(|field|field.skill!=fought) {
            let Some((place,placing))=field.place(id) else {continue;};
            let label=match field.skill {Some(skill)=>self.mention_as(Term::Skill(skill),&field.title),None=>super::escape(&field.title)};
            let figures=self.placing_figures(placing);
            facts=add(0,facts,label,self.say_plain("life-placing",&[("{ordinal}",ordinal(&saved.world.telling,place)),("{of}",field.placings.len().to_string()),("{figures}",if figures.is_empty() {String::new()} else {self.say_plain("life-placing-figures",&[("{figures}",figures.join(" · "))])}),("{link}",self.craft_link(id,field.skill))]));
        }
        // What they made that carries their name, the rarest and best first.
        // A piece of the lowest grade is not among anyone's best works.
        let mut made:Vec<_>=world.items.iter().filter(|item|item.maker==Some(id)&&item.grade>super::craft::LOWEST_GRADE).collect();
        made.sort_by_key(|item|(std::cmp::Reverse(content.items[item.kind.index()].rarity),std::cmp::Reverse(item.grade),item.id));
        if !made.is_empty() {
            let more=made.len().saturating_sub(3);
            let shown:Vec<String>=made.iter().take(3).map(|item|self.meta(self.mention(Ref::Gear(item.id)),format!("({})",self.grade(item.kind,item.grade)))).collect();
            facts=add(0,facts,"Best works".into(),format!("{}{}",shown.join(" · "),if more>0 {self.say_counted("life-more",more,&[])} else {String::new()}));
        }
        let mut catches=player.larder.angling.records.clone();
        catches.sort_by_key(|record|(std::cmp::Reverse(content.items[record.fish.index()].rarity),std::cmp::Reverse(record.grade),record.fish));
        if !catches.is_empty() {
            facts=add(0,facts,"Best catches".into(),catches.iter().take(3).map(|record|self.meta(self.mention(Ref::Kind(record.fish)),format!("({})",self.grade(record.fish,record.grade)))).collect::<Vec<_>>().join(" · "));
        }
        // What they have to work with: bulk by stock, made parts, and the recipes they know.
        let making=&player.making;
        let mut held:Vec<String>=Stock::ALL.iter().filter(|stock|making.stocks[stock.index()]>0).map(|stock|format!("{} {}",making.stocks[stock.index()],stock.name())).collect();
        held.extend(Part::ALL.iter().filter(|part|making.parts[part.index()]>0).map(|part|format!("{} {}",making.parts[part.index()],readable(part.name()))));
        if !making.recipes.is_empty() {held.push(self.say_counted("life-recipes",making.recipes.len(),&[]));}
        if !held.is_empty() {facts=add(0,facts,"Materials".into(),held.join(" · "));}
        let tally=&player.larder.tally;
        if tally.days>0 {
            let mut table=vec![self.say_counted("life-meals",tally.meals,&[]),self.say_counted("life-fed",tally.days,&[("{fed}",tally.fed_days.to_string())])];
            if tally.cups+tally.drinks>0 {table.push(self.say_plain("life-cups-drinks",&[("{cups}",self.say_counted("life-cups",tally.cups,&[])),("{drinks}",self.say_counted("life-drinks",tally.drinks,&[]))]));}
            if tally.drunk_days>0 {table.push(self.say_counted("life-drunk-days",tally.drunk_days,&[]));}
            living=add(1,living,"Table".into(),table.join(" · "));
        }
        // Nights by where they were slept, the best bed first.
        let nights=&player.home.nights;
        let beds:Vec<String>=[(3,"life-nights-home"),(2,"life-nights-inn"),(1,"life-nights-bunk"),(0,"life-nights-rough")].into_iter().filter(|(at,_)|nights[*at]>0).map(|(at,name)|self.say_plain(name,&[("{count}",nights[at].to_string())])).collect();
        if !beds.is_empty() {living=add(1,living,"Nights".into(),beds.join(" · "));}
        let spent:Vec<String>=[("life-spent-food",tally.spent_food),("life-spent-drink",tally.spent_drink),("life-spent-beds",player.home.inn_paid),("life-spent-rent",player.home.rent_paid)].into_iter().filter(|(_,col)|*col>0).map(|(on,col)|self.say_plain(on,&[("{col}",col.to_string())])).collect();
        if !spent.is_empty() {living=add(1,living,format!("{} spent",self.mention_as(Word::Col,"Col")),spent.join(" · "));}
        // What they were first to taste, land and gather, each kind a row of the things themselves.
        let firsts=|of:fn(&First)->Option<ItemKindId>|{let mut rows:Vec<_>=player.whimsy.journal.iter().filter_map(|row|of(&row.first).map(|kind|(row.day,row.first,kind))).collect();rows.sort_by_key(|(day,first,_)|(*day,*first));rows.into_iter().map(|(_,_,kind)|self.mention(Ref::Kind(kind))).collect::<Vec<_>>()};
        for (label,names) in [("Tasted",firsts(|first|match first {First::Dish(kind)=>Some(*kind),_=>None})),("Landed",firsts(|first|match first {First::Fish(kind)=>Some(*kind),_=>None})),("Gathered",firsts(|first|match first {First::Plant(kind)=>Some(*kind),_=>None}))] {
            if !names.is_empty() {living=add(1,living,label.to_owned(),names.join(" · "));}
        }
        let block=|facts:Facts,rows:usize|if rows>0 {facts.html(self.assets,"wide")} else {String::new()};
        (block(facts,rows[0]),block(living,rows[1]))
    }
}
