//! What people knew: a sheet for every fact of note that draws how it went from hand to
//! hand, a block on a person's sheet of what they knew, got wrong and passed on, and a
//! board of the world's knowledge. `a2_analysis::knowledge` reads the records; this words
//! and draws them.
use std::fmt::Write;
use std::collections::BTreeSet;
use a2_analysis::knowledge::{self,Hearing,Travel};
use a2_base::ids::PlayerId;
use a2_sim::state::FactKey;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::timeline::{axis,lane,Scale,LIFE_WIDTH};
use super::works::{capital,plural};
use super::{escape,grouped};

/// How many first hearings a fact's drawing shows, a row each.
const DRAWN:usize=36;
/// How far apart the rows of the drawing sit.
const PITCH:i64=14;
/// How many of anything a list tells before it says how many more there are.
const LISTED:usize=6;
/// How many travelled facts a tab lists.
const FACTS_LISTED:usize=12;

impl<'a> Ctx<'a> {
    pub(super) fn travels(&self)->&[Travel] {self.travels.get_or_init(||knowledge::travels(&self.saved.world,&self.saved.content))}
    fn travel(&self,key:FactKey)->&Travel {&self.travels()[self.travels().binary_search_by_key(&key,|travel|travel.key).expect("a mentioned fact is one that travelled")]}
    /// Each person's first hearing of each travel, retained as positions in the frozen
    /// travel list so sheets read only their own accounts.
    fn hearings(&self,id:PlayerId)->&[(usize,usize)] {
        &self.hearings.get_or_init(||{
            let mut people=vec![Vec::new();self.saved.world.players.len()];
            for (travel_index,travel) in self.travels().iter().enumerate() {
                let mut seen=BTreeSet::new();
                for (hearing_index,hearing) in travel.hearings.iter().enumerate() {
                    if seen.insert(hearing.learner) {people[hearing.learner.index()].push((travel_index,hearing_index));}
                }
            }
            people
        })[id.index()]
    }
    /// How someone came by a fact, in a clause: "from Ren", "from Ren for 60 col", "by their own eyes".
    fn hearing_said(&self,hearing:&Hearing,linked:bool)->String {
        let name=|id:PlayerId|if linked {self.mention(Ref::Player(id))} else {escape(&self.label(Ref::Player(id)))};
        if let Some(location)=hearing.registry {return format!("from the Registry in {}",self.mention(Ref::Location(location)));}
        match (hearing.from,hearing.read,hearing.sold) {
            (Some(from),_,Some((col,_)))=>format!("from {} for {col} col",name(from)),
            (Some(from),_,None)=>format!("from {}",name(from)),
            (None,true,_)=>"from a book".into(),
            (None,false,_)=>"by their own eyes".into(),
        }
    }
    /// A fact's first hearings as a tree across the run's days: a row for each person, a
    /// dot where they first held it, and a line down and across from whoever told them.
    fn travel_tree(&self,travel:&Travel)->String {
        let world=&self.saved.world;let scale=Scale::new(world.time,LIFE_WIDTH);
        let drawn=&travel.hearings[..travel.hearings.len().min(DRAWN)];
        // Whoever told someone is their parent where they are drawn and held it first; everyone else is a root.
        let parent:Vec<Option<usize>>=drawn.iter().enumerate().map(|(index,hearing)|hearing.from.and_then(|from|drawn[..index].iter().position(|earlier|earlier.learner==from))).collect();
        let mut order=Vec::with_capacity(drawn.len());
        let mut stack:Vec<usize>=(0..drawn.len()).rev().filter(|index|parent[*index].is_none()).collect();
        while let Some(index)=stack.pop() {
            order.push(index);
            stack.extend((0..drawn.len()).rev().filter(|child|parent[*child]==Some(index)));
        }
        let mut row=vec![0i64;drawn.len()];
        for (at,index) in order.iter().enumerate() {row[*index]=i64::try_from(at).expect("rows fit");}
        let y=|index:usize|row[index]*PITCH+PITCH/2;
        let height=i64::try_from(drawn.len()).expect("rows fit")*PITCH;
        let (mut edges,mut nodes)=(String::new(),String::new());
        for (index,hearing) in drawn.iter().enumerate() {
            let x=scale.x(hearing.time);
            if let Some(from)=parent[index] {
                write!(edges,"<path class=\"kn-edge\"{} d=\"M{} {}V{}H{x}\"/>",if hearing.sold.is_some() {" data-sold"} else {""},scale.x(drawn[from].time),y(from),y(index)).expect("string write");
            }
            let key=self.key(Ref::Player(hearing.learner));
            let note=format!("Day {}: {}",hearing.time.day(),self.hearing_said(hearing,false));
            let wrong=travel.misheard.iter().any(|misheard|misheard.learner==hearing.learner&&misheard.heard==hearing.time);
            let (anchor,tx)=if x>scale.width-120 {("end",x-7)} else {("start",x+7)};
            write!(nodes,"<a class=\"tl-mark kn-node\" data-ref=\"{key}\" data-kind=\"player\" data-note=\"{note}\"{}{}><circle cx=\"{x}\" cy=\"{}\" r=\"3.5\"/><text x=\"{tx}\" y=\"{}\" text-anchor=\"{anchor}\">{}</text></a>",if parent[index].is_none() {" data-root"} else {""},if wrong {" data-wrong"} else {""},y(index),y(index)+3,escape(&self.label(Ref::Player(hearing.learner)))).expect("string write");
        }
        let said=format!("The first {} to hold it, each where they first did",drawn.len());
        format!("<div class=\"timeline life\">{}{}</div>",lane("","Heard",&format!("{} of {}",drawn.len(),travel.hearings.len()),&scale,height,&said,&format!("{edges}{nodes}")),axis(&scale,world.time.day()))
    }

    pub(super) fn fact_sheet(&self,key:FactKey)->Entry {
        let saved=self.saved;let world=&saved.world;let travel=self.travel(key);
        let people=world.players.len();let heard=travel.hearings.len();
        let found=travel.found().expect("a fact that travelled was held by someone");
        let mut body=if travel.tracked {
            format!("<p class=\"lede\">{}: first held by {} on day {}, {}. {heard} of {people} people came to hold it and {} never heard; {} hold it {}.</p>",capital(&self.fact_said(key)),self.mention(Ref::Player(found.learner)),found.time.day(),self.hearing_said(found,true),people-heard.min(people),travel.holders,self.moment.when())
        } else {
            format!("<p class=\"lede\">{}: {heard} of {people} people hold it {}, the first of them {} since day {}. The pack does not record each hearing of this kind of fact, so this is who holds it now, when each came to and from whom; whoever has since lost it is not told.</p>",capital(&self.fact_said(key)),self.moment.when(),self.mention(Ref::Player(found.learner)),found.time.day())
        };
        let mut facts=Facts::default();
        if travel.tracked {facts=facts.add("Told",format!("{} taken in, first hearings and later ones",plural(i64::from(travel.tellings),"telling","tellings")));}
        if !travel.sales.is_empty() {
            let sales=travel.sales.iter().take(LISTED).map(|(event,seller,buyer,col)|format!("Day {}: {} to {} for {col} col",world.chronicle[event.index()].time.day(),self.mention(Ref::Player(*seller)),self.mention(Ref::Player(*buyer)))).collect::<Vec<_>>().join("<br>");
            facts=facts.add("Sold",format!("{} for {} col in all<br>{sales}{}",plural(i64::try_from(travel.sales.len()).expect("sales fit"),"time","times"),grouped(travel.col()),if travel.sales.len()>LISTED {format!("<br>and {} more",travel.sales.len()-LISTED)} else {String::new()}));
        }
        body.push_str(&facts.html("wide"));
        write!(body,"<h3>How it travelled</h3>{}<p class=\"note\">A row is one person's first hearing, placed on the day it happened; a line runs down and across from whoever told them, dashed where it was sold. A filled dot came by it with their own eyes. {}</p>",self.travel_tree(travel),if heard>DRAWN {format!("The first {DRAWN} of {heard} are drawn.")} else {String::new()}).expect("string write");
        // Who was told it wrong and saw otherwise, and what acting on it cost.
        if !travel.misheard.is_empty() {
            write!(body,"<h3>Who heard it wrong</h3><ul class=\"believed\">").expect("string write");
            for misheard in travel.misheard.iter().take(LISTED) {
                write!(body,"<li>{} had it from {} on day {} as {}, and on day {} saw for themselves that it was {}.</li>",self.mention(Ref::Player(misheard.learner)),self.mention(Ref::Player(misheard.from)),misheard.heard.day(),self.fact_value(key,misheard.value),misheard.found.day(),self.fact_value(key,misheard.actual)).expect("string write");
            }
            body.push_str("</ul>");
            if travel.misheard.len()>LISTED {write!(body,"<p class=\"note\">And {} more found the same way that what they had been told was not so.</p>",travel.misheard.len()-LISTED).expect("string write");}
        }
        if !travel.costs.is_empty() {
            body.push_str("<h3>What acting on it cost</h3><ul class=\"believed\">");
            for cost in &travel.costs {write!(body,"<li>{}</li>",self.cost_said(cost)).expect("string write");}
            body.push_str("</ul>");
        }
        let tip=if travel.tracked {format!("First held day {} · {heard} of {people} heard · {} sold",found.time.day(),travel.sales.len())} else {format!("Held by {heard} of {people}")};
        Entry {kind:"fact",eyebrow:if travel.tracked {"A fact that travelled".into()} else {"A fact people hold".into()},title:capital(&self.fact_name(key)),tip,body,attrs:String::new()}
    }
    /// What acting on something false cost one person, and whose word it was.
    fn cost_said(&self,cost:&knowledge::Cost)->String {
        format!("{} acted on {} as {} when it was {}, and lost {} strength on day {}{}. {}",self.mention(Ref::Player(cost.victim)),self.fact_said(cost.key),self.fact_value(cost.key,cost.believed),self.fact_value(cost.key,cost.actual),cost.hp,cost.time.day(),if cost.died {": they died of it"} else {""},
            match cost.from {Some(from)=>format!("It was {}'s word.",self.mention(Ref::Player(from))),None=>"It was their own reading, or nobody's word the record keeps.".to_owned()})
    }

    /// What one person knew, got wrong and passed on, as a block of their sheet.
    pub(super) fn knowledge_of(&self,id:PlayerId)->String {
        let saved=self.saved;let world=&saved.world;
        let held=knowledge::held(world,id);
        let dealings=&self.dealings.get_or_init(||knowledge::dealings_all(world,&saved.content,self.travels()))[id.index()];
        let mut facts=Facts::default();
        // The facts of note they hold, in the order they came to them.
        let held_keys:BTreeSet<_>=held.iter().map(|belief|belief.key).collect();
        let mut known:Vec<(&Travel,&Hearing)>=self.hearings(id).iter().filter_map(|&(travel,hearing)|{
            let travel=&self.travels()[travel];
            held_keys.contains(&travel.key).then_some((travel,&travel.hearings[hearing]))
        }).collect();
        known.sort_by_key(|(travel,hearing)|(hearing.time,travel.key));
        if !known.is_empty() {
            let told=known.iter().take(LISTED).map(|(travel,hearing)|format!("{} <span class=\"meta\">day {}, {}</span>",self.mention(Ref::Fact(travel.key)),hearing.time.day(),self.hearing_said(hearing,true))).collect::<Vec<_>>().join("<br>");
            facts=facts.add(format!("Notable facts ({})",known.len()),format!("{told}{}",if known.len()>LISTED {format!("<br>and {} more",known.len()-LISTED)} else {String::new()}));
        }
        // What they hold that is not so at this moment, the surest first.
        let mut wrong:Vec<&knowledge::Held>=held.iter().filter(|belief|belief.wrong()==Some(true)).collect();
        wrong.sort_by_key(|belief|(std::cmp::Reverse(belief.confidence),belief.key));
        if !wrong.is_empty() {
            let told=wrong.iter().take(LISTED).map(|belief|format!("{}: holds {}; it is {} <span class=\"meta\">{}, day {}</span>",self.fact_said(belief.key),self.fact_value(belief.key,belief.value),self.fact_value(belief.key,belief.truth.expect("a wrong belief has a truth")),match (belief.told_by,belief.read) {(Some(by),_)=>format!("{}'s word",self.mention(Ref::Player(by))),(None,true)=>"a book".into(),(None,false)=>"their own eyes".into()},belief.learned.day())).collect::<Vec<_>>().join("<br>");
            facts=facts.add(format!("False beliefs {} ({} of {})",self.moment.when(),wrong.len(),held.len()),format!("{told}{}",if wrong.len()>LISTED {format!("<br>and {} more",wrong.len()-LISTED)} else {String::new()}));
        }
        if !dealings.sold.is_empty() {
            let col:u64=dealings.sold.iter().map(|sale|u64::from(sale.3)).sum();
            let told=dealings.sold.iter().take(LISTED).map(|(event,buyer,key,col)|format!("Day {}: {} to {} for {col} col",world.chronicle[event.index()].time.day(),match key.filter(|key|self.travels().binary_search_by_key(key,|travel|travel.key).is_ok()) {Some(key)=>self.mention(Ref::Fact(key)),None=>key.map_or_else(||"a fact".to_owned(),|key|self.fact_said(key))},self.mention(Ref::Player(*buyer)))).collect::<Vec<_>>().join("<br>");
            facts=facts.add(format!("Sold ({} for {} col)",dealings.sold.len(),grouped(col)),format!("{told}{}",if dealings.sold.len()>LISTED {format!("<br>and {} more",dealings.sold.len()-LISTED)} else {String::new()}));
        }
        if dealings.told>0 {facts=facts.add("Told",format!("{} of facts the world tracks, taken in by {}",plural(i64::from(dealings.told),"telling","tellings"),plural(i64::try_from(dealings.told_to).expect("people fit"),"person","people")));}
        if !dealings.first.is_empty() {facts=facts.add("Learned first",dealings.first.iter().map(|key|self.mention(Ref::Fact(*key))).collect::<Vec<_>>().join(" · "));}
        let rows=facts.html("wide");
        if rows.contains("<dt>") {format!("<h3>Knowledge</h3>{rows}")} else {String::new()}
    }

    /// The world's knowledge as a section of the story: a few cards, then the facts that travelled.
    pub(super) fn knowledge_section(&self,anchor:&str)->String {
        let saved=self.saved;let world=&saved.world;let travels=self.travels();
        if travels.is_empty() {return String::new();}
        let board=knowledge::board(world,&saved.content,travels);let people=world.players.len();
        let mut out=format!("<section id=\"{anchor}\" class=\"knowledge\"><p class=\"label\">What people knew</p><h2>{TITLE}</h2><p class=\"note\">What the world's record of who learned what, when and from whom comes to {}. Each fact opens how it travelled.</p><div class=\"field-grid\">",self.moment.when());
        let card=|out:&mut String,title:&str,by:&str,body:String|write!(out,"<article class=\"field\"><h3>{title}</h3><p class=\"field-by\">{by}</p><p class=\"field-person\">{body}</p></article>").expect("string write");
        if let Some(travel)=board.secret.map(|key|self.travel(key)) {
            let found=travel.found().expect("a fact that travelled was held by someone");
            card(&mut out,"The best-kept secret","Of the facts the pack calls secret, the most days of people not knowing it.",format!("{}<small>found day {} by {} · {} of {people} had heard it by day {}</small>",self.mention(Ref::Fact(travel.key)),found.time.day(),self.mention(Ref::Player(found.learner)),travel.hearings.len(),world.time.day()));
        }
        if let Some(travel)=board.most_sold.map(|key|self.travel(key)) {
            card(&mut out,"The most-sold fact","By sales, then by the col they fetched.",format!("{}<small>sold {} for {} col in all</small>",self.mention(Ref::Fact(travel.key)),plural(i64::try_from(travel.sales.len()).expect("sales fit"),"time","times"),grouped(travel.col())));
        }
        card(&mut out,"The costliest falsehood","The harm the world attributes to acting on something untrue; a death before any figure.",match &board.costliest {
            Some(cost)=>self.cost_said(cost),
            None=>"Nobody is recorded hurt by acting on something that was not so.".to_owned(),
        });
        if let Some((who,times))=board.found_out {
            card(&mut out,"Most often found false","Whose word someone they told later saw for themselves was not so.",format!("{}<small>{}</small>",self.mention(Ref::Player(who)),plural(i64::from(times),"time","times")));
        }
        if let Some((who,times))=board.first {
            card(&mut out,"Most often first to know","The first of anyone to hold a fact the world tracks.",format!("{}<small>{}</small>",self.mention(Ref::Player(who)),plural(i64::from(times),"fact","facts")));
        }
        out.push_str("</div>");
        let row=|out:&mut String,travel:&Travel|{
            let found=travel.found().expect("a fact that travelled was held by someone");
            write!(out,"<li><span class=\"day\">Day {}</span><span class=\"told\">{}: {} of {people} {}{}.</span></li>",found.time.day(),self.mention(Ref::Fact(travel.key)),travel.hearings.len(),if travel.tracked {"came to hold it"} else {"hold it"},if travel.sales.is_empty() {String::new()} else {format!(", sold {}",plural(i64::try_from(travel.sales.len()).expect("sales fit"),"time","times"))}).expect("string write");
        };
        for (title,tracked) in [("Facts that travelled",true),("Held, and not tracked hearing by hearing",false)] {
            let mut listed:Vec<&Travel>=travels.iter().filter(|travel|travel.tracked==tracked).collect();
            if listed.is_empty() {continue;}
            listed.sort_by_key(|travel|(std::cmp::Reverse(travel.hearings.len()),travel.key));
            write!(out,"<h3>{title}</h3><ul class=\"worklist\">").expect("string write");
            for travel in listed.iter().take(FACTS_LISTED) {row(&mut out,travel);}
            out.push_str("</ul>");
            if listed.len()>FACTS_LISTED {write!(out,"<p class=\"works-note\">{} more are linked from the sheets of the people who hold them.</p>",listed.len()-FACTS_LISTED).expect("string write");}
        }
        out.push_str("</section>");
        out
    }
}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="What was known";
pub(super) fn any(ctx:&Ctx)->bool {!ctx.travels().is_empty()}
