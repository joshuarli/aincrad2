//! The work and living blocks of a person's sheet. Work: the trade they follow, where
//! they stand in every field they worked in with the figures the player directory shows,
//! the best of what they made and landed, and what they have to work with. Living: what
//! their table, their bed and their col came to. Every figure is one the simulation kept
//! on the person or the field's own; a row with nothing to say is left out, and so is a
//! block with no rows.
use a2_base::ids::{ItemKindId,PlayerId};
use minijinja::{context,Value};
use super::assets::html;
use a2_content::runtime::{ScaleName,SkillName};
use a2_sim::life::whimsy::First;
use super::codex::{Term,Word};
use super::sheets::{Ctx,Ref};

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
    /// The work and living blocks of one person's sheet, each a few rows of a label and what it says, and nothing for a
    /// block with nothing to say. Work: what they made and what it came to, what they earned, the care they gave and
    /// the homes they kept. Living: the dishes, fish and plants they were the first to take, as the things themselves.
    pub(super) fn livelihood(&self,id:PlayerId)->(String,String) {
        let saved=self.saved;let (world,content)=(&saved.world,&saved.content);
        let player=&world.players[id.index()];
        let mut work:Vec<Value>=Vec::new();
        let row=|rows:&mut Vec<Value>,label:String,value:String|rows.push(context! {label,value=>html(value)});
        // Fighting is the standings' own field and the one rank a sheet does not repeat: a field is told by what they did in
        // it. A craft and the trade in goods and in keys are told; what is only a count of days or of tests is not.
        // What they made that carries their name, the rarest and best first, a kind once with how many. A piece of the lowest grade is
        // not among anyone's best works.
        let mut made:Vec<_>=world.items.iter().filter(|item|item.maker==Some(id)&&item.grade>super::craft::LOWEST_GRADE).collect();
        made.sort_by_key(|item|(std::cmp::Reverse(content.items[item.kind.index()].rarity),std::cmp::Reverse(item.grade),item.id));
        let mut kinds:Vec<(ItemKindId,u32)>=Vec::new();
        for item in made {match kinds.iter_mut().find(|(kind,_)|*kind==item.kind) {Some(found)=>found.1+=1,None=>kinds.push((item.kind,1))}}
        let best_works:Vec<String>=kinds.iter().take(2).map(|(kind,count)|if *count>1 {format!("{} ×{count}",self.mention(Ref::Kind(*kind)))} else {self.mention(Ref::Kind(*kind))}).collect();
        let mut best_said=(!best_works.is_empty()).then(||self.say_plain("life-best-works",&[("{works}",best_works.join(" · "))]));
        let fought=content.runtime.skill(SkillName::Combat);
        for field in self.fields().iter().filter(|field|field.skill!=fought) {
            let Some((_,placing))=field.place(id) else {continue;};
            let label=match (placing.best.is_some(),field.title.as_str()) {(true,_)=>field.title.clone(),(false,"Trading")=>"Trade".into(),(false,"Hunting for keys")=>"Keys".into(),_=>continue};
            let figures=self.placing_figures(placing);
            if figures.is_empty() {continue;}
            // The best of what they made is said once, with the first craft.
            let best=if placing.best.is_some() {best_said.take().map_or_else(String::new,|said|format!(". {said}"))} else {String::new()};
            row(&mut work,label,format!("{}{}{best}",figures.join(" · "),self.craft_link(id,field.skill)));
        }
        // Where no craft of theirs was told, what they made is a row of its own.
        if best_said.take().is_some() {row(&mut work,"Best works".into(),best_works.join(" · "));}
        // The care they gave: the practice they kept and what it came to.
        let tally=&player.medicine.tally;
        let mut tended=Vec::new();
        if let Some(at)=player.medicine.practice {tended.push(self.say_plain("facts-practice",&[("{practice}",self.mention_as(Word::PaidCare,"practice")),("{place}",self.mention(Ref::Location(at)))]));}
        if tally.patients>0 {tended.push(self.say_counted("facts-patients",tally.patients,&[("{fees}",super::grouped(u64::from(tally.fees)))]));}
        let (own,others)=(tally.dressed_own.iter().map(|count|u32::from(*count)).sum::<u32>(),tally.dressed_others.iter().map(|count|u32::from(*count)).sum::<u32>());
        if own+others>0 {tended.push(self.say_counted("facts-dressed",own,&[("{others}",others.to_string())]));}
        if tally.staunched>0 {tended.push(self.say_counted("facts-staunched",tally.staunched,&[]));}
        if tally.cured>0 {tended.push(self.say_counted("facts-cured",tally.cured,&[]));}
        if tally.limbs_taken>0 {tended.push(self.say_counted("facts-limbs",tally.limbs_taken,&[]));}
        // Only someone who keeps a practice is told of their care; the dressing of their own wounds is no practice.
        if player.medicine.practice.is_some()&&!tended.is_empty() {row(&mut work,"Practice".into(),tended.join(" · "));}
        // Where they lived and how they slept: the homes, then the nights by where they were slept, the best bed first.
        let homes:Vec<String>=self.groups().households.iter().filter(|home|home.tenancies.iter().any(|tenancy|tenancy.who==id)).map(|home|self.mention(Ref::Household(home.dwelling))).collect();
        let nights=&player.home.nights;
        let beds:Vec<String>=[(3,"life-nights-home"),(2,"life-nights-inn"),(1,"life-nights-bunk"),(0,"life-nights-rough")].into_iter().filter(|(at,_)|nights[*at]>0).map(|(at,name)|self.say_counted(name,nights[at],&[])).collect();
        if !homes.is_empty()||!beds.is_empty() {
            let lived=if homes.is_empty() {String::new()} else {format!("Lived at {}",super::list_and(&world.telling,&homes))};
            row(&mut work,"Home".into(),match (homes.is_empty(),beds.is_empty()) {(false,false)=>format!("{lived}: {}",beds.join(", ")),(false,true)=>lived,_=>beds.join(", ")});
        }
        // What they were first to taste, land and gather, each kind a row of the things themselves, their names behind the pictures.
        let mut living:Vec<Value>=Vec::new();
        let firsts=|of:fn(&First)->Option<ItemKindId>|{let mut rows:Vec<_>=player.whimsy.journal.iter().filter_map(|row|of(&row.first).map(|kind|(row.day,row.first,kind))).collect();rows.sort_by_key(|(day,first,_)|(*day,*first));rows.into_iter().map(|(_,_,kind)|self.mention_as(Ref::Kind(kind),"")).collect::<String>()};
        for (label,names) in [("Tasted",firsts(|first|match first {First::Dish(kind)=>Some(*kind),_=>None})),("Landed",firsts(|first|match first {First::Fish(kind)=>Some(*kind),_=>None})),("Gathered",firsts(|first|match first {First::Plant(kind)=>Some(*kind),_=>None}))] {
            if !names.is_empty() {row(&mut living,label.to_owned(),format!("<div class=\"chips\">{names}</div>"));}
        }
        let block=|rows:Vec<Value>|if rows.is_empty() {String::new()} else {self.assets.render("life-story.html",context! {view=>"kv",rows})};
        (block(work),block(living))
    }

    /// Where they stand in every kind of work they did, as a row each for the ledger: the work (a link to their record where it is a craft),
    /// the place as "51st of 100", where that falls on the line of everyone ranked in tenths of a percent from the best, and the figures.
    pub(super) fn ranking_rows(&self,id:PlayerId)->Vec<Value> {
        let (saved,content)=(self.saved,&self.saved.content);
        let fought=content.runtime.skill(SkillName::Combat);
        self.fields().iter().filter(|field|field.skill!=fought).filter_map(|field|{
            let (place,placing)=field.place(id)?;
            let of=field.placings.len();
            let name=match field.skill {
                Some(skill) if self.is_craft(skill)=>self.mention_as(Ref::Craft(id,skill),&field.title),
                Some(skill)=>self.mention_as(Term::Skill(skill),&field.title),
                None=>super::escape(&field.title),
            };
            let said=self.say_plain("life-placing",&[("{ordinal}",ordinal(&saved.world.telling,place)),("{of}",of.to_string()),("{figures}",String::new()),("{link}",String::new())]);
            // The best is at the left end and the last at the right; a field of one stands at the left.
            let tenths=if of>1 {a2_base::fixed::mul_div(i64::try_from(place-1).expect("a place fits"),1000,i64::try_from(of-1).expect("a field fits"))} else {0};
            Some(context! {name=>html(name),said,at=>format!("{}.{}",tenths/10,tenths%10),figures=>html(self.placing_figures(placing).join(" · "))})
        }).collect()
    }
    /// Where they stand in every kind of work they did, with the figures the directory shows: a row each, for the sheet of their ledger.
    pub(super) fn person_rankings(&self,id:PlayerId)->String {
        let (saved,content)=(self.saved,&self.saved.content);
        let fought=content.runtime.skill(SkillName::Combat);
        let rows:Vec<Value>=self.fields().iter().filter(|field|field.skill!=fought).filter_map(|field|{
            let (place,placing)=field.place(id)?;
            let label=match field.skill {Some(skill)=>self.mention_as(Term::Skill(skill),&field.title),None=>super::escape(&field.title)};
            let figures=self.placing_figures(placing);
            let said=self.say_plain("life-placing",&[("{ordinal}",ordinal(&saved.world.telling,place)),("{of}",field.placings.len().to_string()),("{figures}",if figures.is_empty() {String::new()} else {self.say_plain("life-placing-figures",&[("{figures}",figures.join(" · "))])}),("{link}",self.craft_link(id,field.skill))]);
            Some(context! {label=>html(label),value=>html(said)})
        }).collect();
        if rows.is_empty() {String::new()} else {self.assets.render("life-story.html",context! {view=>"kv",rows})}
    }
}
