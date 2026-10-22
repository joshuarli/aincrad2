//! What people knew: a sheet for every fact of note that draws how it went from hand to
//! hand, a block on a person's sheet of what they knew, got wrong and passed on, and a
//! board of the world's knowledge. `a2_analysis::knowledge` reads the records; this words
//! and draws them.
use minijinja::{context,Value};
use super::assets::html;
use std::collections::BTreeSet;
use std::fmt::Write;
use a2_analysis::knowledge::{self,Hearing,Travel};
use a2_base::ids::PlayerId;
use a2_sim::state::FactKey;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::{capital,col as col_said,detail_row,money,more_line,plural};
use super::{escape,grouped,Scope};

/// The step line of how many held a fact, in its own units: where it begins and ends across, where its baseline stands and how tall
/// the whole count is.
const STEP_LEFT:i64=16;
const STEP_RIGHT:i64=544;
const STEP_BASE:i64=98;
const STEP_TALL:i64=80;
/// How far above the baseline a line's first dot must be for its words to fit under it.
const STEP_LABEL:i64=24;
/// How many of anything a list tells before it says how many more there are.
const LISTED:usize=5;
/// How many rows of first sales a fact's sheet lists.
const SALE_ROWS:usize=5;
/// How many facts of note a ledger names before it says how many more there are, and how many wrong beliefs and how many sales.
const NOTED_ROWS:usize=6;
const WRONG_ROWS:usize=4;
const SOLD_GROUPS:usize=3;
/// How many rows of one kind of what a person knew a sheet lists before it says how many more there are: nobody reads a hundred.
const KNOWN_ROWS:usize=6;

impl<'a> Ctx<'a> {
    pub(super) fn travels(&self)->&[Travel] {self.travels.get_or_init(||a2_analysis::frozen::travels(&self.saved.world,&self.saved.content))}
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
        if let Some(location)=hearing.registry {return self.say_plain("knowledge-from-registry",&[("{place}",self.mention(Ref::Location(location)))]);}
        match (hearing.from,hearing.read,hearing.sold) {
            (Some(from),_,Some((col,_)))=>self.say_plain("knowledge-from-sold",&[("{who}",name(from)),("{col}",col_said(col))]),
            (Some(from),_,None)=>self.say_plain("knowledge-from",&[("{who}",name(from))]),
            (None,true,_)=>self.say_plain("knowledge-from-book",&[]),
            (None,false,_)=>self.say_plain("knowledge-from-eyes",&[]),
        }
    }
    /// How many had come to hold a fact by each day, as a step line over the days it spread through: every first hearing counts, so the
    /// line ends at how many ever held it. The first day is marked in the accent, and the caption says how many saw it for themselves
    /// and how many were told.
    pub(super) fn hearing_steps(&self,travel:&Travel)->String {
        let mut per_day=std::collections::BTreeMap::<u32,i64>::new();
        let (mut seen,mut told)=(0,0);
        for hearing in &travel.hearings {
            *per_day.entry(hearing.time.day()).or_default()+=1;
            // Their own eyes: no one told them, no book and no registry.
            if hearing.from.is_none()&&!hearing.read&&hearing.registry.is_none() {seen+=1;} else {told+=1;}
        }
        let (first,last)=(*per_day.keys().next().expect("a fact that travelled was heard"),*per_day.keys().next_back().expect("a fact that travelled was heard"));
        let total=i64::try_from(travel.hearings.len()).expect("hearings fit");
        let reach=i64::from(last-first).max(1);
        let x=|day:u32|STEP_LEFT+a2_base::fixed::mul_div(i64::from(day-first),STEP_RIGHT-STEP_LEFT,reach);
        let y=|held:i64|STEP_BASE-a2_base::fixed::mul_div(held,STEP_TALL,total.max(1));
        let mut held=0;
        let mut path=String::new();
        let mut start=None;
        for (day,came) in &per_day {
            held+=came;
            if start.is_none() {start=Some(y(held));write!(path,"M{STEP_LEFT} {}",y(held)).expect("string write");} else {write!(path,"H{} V{}",x(*day),y(held)).expect("string write");}
        }
        let first_held=per_day[&first];
        let ticks:Vec<u32>=if last-first<=3 {(first..=last).collect()} else {let third=(last-first)/3;vec![first,first+third,first+2*third,last]};
        let said=format!("How many held it, by day: {seen} by their own eyes, {told} told.");
        self.assets.render("travel-tree.html",context! {
            width=>STEP_RIGHT+STEP_LEFT,base=>STEP_BASE,left=>STEP_LEFT,right=>STEP_RIGHT,path,said,
            // The first day's words sit under its dot, or at the top of the drawing where the dot is so low they would run into the days.
            start=>{
                let y=start.expect("a fact was heard");
                let low=y>STEP_BASE-STEP_LABEL;
                context! {y,held=>first_held,day=>first,said_x=>if low {STEP_LEFT} else {STEP_LEFT+10},said_y=>if low {12} else {y+20}}
            },
            end=>(last>first).then(||context! {held=>total,day=>last}),
            ticks=>ticks.iter().map(|day|context! {x=>x(*day),day,anchor=>if *day==first {"start"} else if *day==last {"end"} else {"middle"}}).collect::<Vec<_>>(),
        })
    }

    pub(super) fn fact_sheet(&self,key:FactKey)->Entry {
        let saved=self.saved;let world=&saved.world;let travel=self.travel(key);
        let people=world.players.len();let heard=travel.hearings.len();
        let found=travel.found().expect("a fact that travelled was held by someone");
        let lede=if travel.tracked {
            let first=self.say_plain("knowledge-lede-first",&[("{who}",self.mention(Ref::Player(found.learner))),("{day}",found.time.day().to_string()),("{how}",self.hearing_said(found,true))]);
            let came=self.say_counted("knowledge-came",people,&[("{heard}",heard.to_string()),("{never}",(people-heard.min(people)).to_string())]);
            let holders=self.say_counted("knowledge-holders",travel.holders,&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]);
            format!("{first} {came} {holders}")
        } else {
            self.say_counted("knowledge-lede-held",people,&[("{heard}",heard.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{who}",self.mention(Ref::Player(found.learner))),("{day}",found.time.day().to_string())])
        };
        // What it fetched is the heading of its sales, which are a row each; a seller who sold to the same buyer again is one row, at the
        // place of their first sale.
        let mut sections=Vec::new();
        if !travel.sales.is_empty() {
            let mut pairs:Vec<(PlayerId,PlayerId,Vec<(u32,u32)>)>=Vec::new();
            for (event,seller,buyer,price) in &travel.sales {
                let day=world.chronicle[event.index()].time.day();
                match pairs.iter().position(|(from,to,_)|from==seller&&to==buyer) {
                    Some(at)=>pairs[at].2.push((day,*price)),
                    None if pairs.len()==SALE_ROWS=>break,
                    None=>pairs.push((*seller,*buyer,vec![(day,*price)])),
                }
            }
            let shown:usize=pairs.iter().map(|(_,_,days)|days.len()).sum();
            // One price for every row is said once, in the heading.
            let prices:BTreeSet<u32>=pairs.iter().flat_map(|(_,_,days)|days.iter().map(|(_,price)|*price)).collect();
            let each=(prices.len()==1).then(||*prices.iter().next().expect("one price"));
            let rows:String=pairs.iter().map(|(seller,buyer,days)|{
                let times=match days.len() {1=>String::new(),2=>", twice".to_owned(),count=>format!(", {count} times")};
                let when=days.iter().map(|(day,_)|day.to_string()).collect::<Vec<_>>().join(", ");
                let price=if each.is_none() {format!(" · {}",money(days.iter().map(|(_,price)|i64::from(*price)).sum::<i64>()))} else {String::new()};
                detail_row(&self.say_plain("knowledge-sale-row",&[("{seller}",self.mention(Ref::Player(*seller))),("{buyer}",self.mention(Ref::Player(*buyer))),("{times}",times)]),&format!("{}\u{a0}{when}{price}",if days.len()>1 {"Days"} else {"Day"}))
            }).collect();
            let rest=travel.sales.len()-shown;
            let sold=self.say_counted("knowledge-sold-all",travel.sales.len(),&[("{col}",money(i64::try_from(travel.col()).expect("col fits")))]);
            let lead=match each {Some(price)=>format!("Sold {sold} ({} each)",money(price)),None=>format!("Sold {sold}")};
            sections.push(context! {key=>"sales",lead=>html(lead),body=>html(format!("{rows}{}",if rest>0 {more_line(&self.say_counted("sheet-more-unlisted",rest,&[]))} else {String::new()}))});
        }
        let who=|id:PlayerId|self.mention(Ref::Player(id));
        // Who had it wrong: the person, whose word it was, and the two days.
        if !travel.misheard.is_empty() {
            let rows:String=travel.misheard.iter().take(LISTED).map(|misheard|detail_row(&format!("{} had it from {} as {}, and saw for themselves that it was {}",who(misheard.learner),who(misheard.from),self.fact_value(key,misheard.value),self.fact_value(key,misheard.actual)),&format!("Days\u{a0}{}–{}",misheard.heard.day(),misheard.found.day()))).collect();
            let rest=travel.misheard.len().saturating_sub(LISTED);
            sections.push(context! {key=>"misheard",lead=>"Who heard it wrong",body=>html(format!("{rows}{}",if rest>0 {more_line(&self.say_counted("sheet-more-unlisted",rest,&[]))} else {String::new()}))});
        }
        if !travel.costs.is_empty() {
            let rows:String=travel.costs.iter().take(LISTED).map(|cost|format!("<div class=\"row\"><span>{}</span></div>",self.cost_said(cost))).collect();
            let rest=travel.costs.len().saturating_sub(LISTED);
            sections.push(context! {key=>"cost",lead=>"What acting on it cost",body=>html(format!("{rows}{}",if rest>0 {more_line(&self.say_counted("sheet-more-unlisted",rest,&[]))} else {String::new()}))});
        }
        let body=self.assets.render("fact-sheet.html",context! {lede=>html(lede),tree=>html(self.hearing_steps(travel)),sections});
        let tip=if travel.tracked {self.say_plain("knowledge-tip-tracked",&[("{day}",found.time.day().to_string()),("{heard}",heard.to_string()),("{people}",people.to_string()),("{sold}",travel.sales.len().to_string())])} else {self.say_plain("knowledge-tip-held",&[("{heard}",heard.to_string()),("{people}",people.to_string())])};
        Entry {kind:"fact",eyebrow:if travel.tracked {"A fact that travelled".into()} else {"A fact people hold".into()},title:capital(&self.fact_name(key)),tip,body,attrs:String::new()}
    }
    /// What acting on something false cost one person, and whose word it was.
    fn cost_said(&self,cost:&knowledge::Cost)->String {
        self.say_plain("knowledge-cost",&[("{victim}",self.mention(Ref::Player(cost.victim))),("{fact}",self.fact_said(cost.key)),("{believed}",self.fact_value(cost.key,cost.believed)),("{actual}",self.fact_value(cost.key,cost.actual)),("{hp}",cost.hp.to_string()),("{day}",cost.time.day().to_string()),
            ("{died}",if cost.died {self.say_plain("knowledge-cost-died",&[])} else {String::new()}),
            ("{word}",match cost.from {Some(from)=>self.say_plain("knowledge-word-of",&[("{who}",self.mention(Ref::Player(from)))]),None=>self.say_plain("knowledge-word-own",&[])})])
    }

    /// What one person knew, got wrong and passed on, as a section of their sheet: one sentence that says how much, how much of it
    /// was reports of kept promises and how much was wrong, and under it a block for each kind of it.
    pub(super) fn knowledge_section_of(&self,id:PlayerId)->Option<(String,usize,String)> {
        let saved=self.saved;let world=&saved.world;let content=&saved.content;
        let held=knowledge::held_by(world,id,&self.truths);
        let dealings=&self.dealings.get_or_init(||a2_analysis::frozen::dealings(world,content,self.travels()))[id.index()];
        // The facts of note they hold, in the order they came to them.
        let held_keys:BTreeSet<_>=held.iter().map(|belief|belief.key).collect();
        let mut known:Vec<(&Travel,&Hearing)>=self.hearings(id).iter().filter_map(|&(travel,hearing)|{
            let travel=&self.travels()[travel];
            held_keys.contains(&travel.key).then_some((travel,&travel.hearings[hearing]))
        }).collect();
        known.sort_by_key(|(travel,hearing)|(hearing.time,travel.key));
        // What they hold that is not so at this moment, the surest first.
        let mut wrong:Vec<&knowledge::Held>=held.iter().filter(|belief|belief.wrong()==Some(true)).collect();
        wrong.sort_by_key(|belief|(std::cmp::Reverse(belief.confidence),belief.key));
        let mut parts=String::new();
        // A report of a promise kept, of a person or of a band, is counted in the claim above and is one more of the same however many there are, so the rows
        // are the facts of note that are something else.
        let kept_word=|travel:&Travel|{
            let key=travel.key;
            matches!(content.facts[key.kind.index()].name.as_str(),"deed"|"guild-deed")&&content.deeds.get(usize::try_from(key.b).unwrap_or(usize::MAX)).is_some_and(|deed|deed.name=="kept-word")
        };
        let kept=known.iter().filter(|(travel,_)|kept_word(travel)).count();
        let other:Vec<&(&Travel,&Hearing)>=known.iter().filter(|(travel,_)|!kept_word(travel)).collect();
        if !other.is_empty() {
            let told=other.iter().take(KNOWN_ROWS).map(|(travel,hearing)|self.meta(self.mention(Ref::Fact(travel.key)),self.say_plain("sheet-knowledge-heard",&[("{day}",hearing.time.day().to_string()),("{how}",self.hearing_said(hearing,true))]))).collect::<Vec<_>>();
            parts.push_str(&self.kind_of_knowledge(None,told,other.len()));
        }
        if !wrong.is_empty() {
            let told=wrong.iter().take(KNOWN_ROWS).map(|belief|{
                let said=self.say_plain("sheet-knowledge-wrong-row",&[("{fact}",self.fact_said(belief.key)),("{value}",self.fact_value(belief.key,belief.value)),("{truth}",self.fact_value(belief.key,belief.truth.expect("a wrong belief has a truth")))]);
                let from=match (belief.told_by,belief.read) {(Some(by),_)=>self.say_plain("sheet-knowledge-word-of",&[("{who}",self.mention(Ref::Player(by)))]),(None,true)=>self.say_plain("sheet-knowledge-from-book",&[]),(None,false)=>self.say_plain("sheet-knowledge-from-eyes",&[])};
                self.meta(said,self.say_plain("sheet-knowledge-from",&[("{from}",from),("{day}",belief.learned.day().to_string())]))
            }).collect::<Vec<_>>();
            parts.push_str(&self.kind_of_knowledge(None,told,wrong.len()));
        }
        if !dealings.sold.is_empty() {
            let col=sold_total(world,&dealings.sold);
            let told=dealings.sold.iter().take(KNOWN_ROWS).map(|(event,buyer,key,col)|self.say_plain("sheet-knowledge-sale",&[("{day}",world.chronicle[event.index()].time.day().to_string()),("{fact}",match key.filter(|key|self.travels().binary_search_by_key(key,|travel|travel.key).is_ok()) {Some(key)=>self.mention(Ref::Fact(key)),None=>key.map_or_else(||self.say_plain("sheet-knowledge-a-fact",&[]),|key|self.fact_said(key))}),("{buyer}",self.mention(Ref::Player(*buyer))),("{col}",col_said(*col))])).collect::<Vec<_>>();
            // The same fact sold to the same person at the same price on one day reads as one line, which then says how many.
            let told=super::works::fold_alike(told.into_iter().map(|row|(String::new(),row,())).collect()).into_iter().map(|(_,row,())|row).collect();
            parts.push_str(&self.kind_of_knowledge(Some(self.say_counted("sheet-knowledge-sold",dealings.sold.len(),&[("{col}",grouped(col))])),told,dealings.sold.len()));
        }
        let mut facts=Facts::default();
        if dealings.told>0 {facts=facts.add("Told",self.say_counted("knowledge-dealt",dealings.told,&[("{to}",self.say_counted("knowledge-persons",dealings.told_to,&[]))]));}
        // Being first to hold a fact is said once with its count: the facts themselves are the world's, and each has its own sheet.
        if !dealings.first.is_empty() {
            parts.push_str(&self.kind_of_knowledge(Some(self.say_counted("sheet-knowledge-first",dealings.first.len(),&[])),Vec::new(),0));
        }
        let body=parts+&facts.html(self.assets,"wide");
        if body.trim().is_empty() {return None;}
        // The claim: how much they knew, how much of it was a promise kept, and how much was wrong.
        let mut said=vec![self.say_counted("sheet-knowledge-claim-facts",known.len(),&[])];
        if kept>0 {said.push(if kept==known.len() {self.say_plain("sheet-knowledge-kept-all",&[])} else if kept*10>=known.len()*8 {self.say_plain("sheet-knowledge-kept-almost",&[])} else {self.say_plain("sheet-knowledge-kept-some",&[("{kept}",kept.to_string())])});}
        let lead=if known.is_empty() {if wrong.is_empty() {self.say_plain("sheet-knowledge-dealings",&[])} else {self.say_counted("sheet-knowledge-claim-wrong",wrong.len(),&[])}} else {
            let wrong_said=if wrong.is_empty() {String::new()} else {self.say_counted("sheet-knowledge-claim-wrong-also",wrong.len(),&[])};
            format!("{}{wrong_said}",said.join(", "))
        };
        Some((escape(&lead),if known.is_empty() {wrong.len()+dealings.sold.len()} else {known.len()},body))
    }

    /// What one person's ledger says of what they knew: a strip of the figures (how many facts of note and how many of them reports of
    /// promises kept, what they were first to hold, what they told and what they sold), the first few facts of note and where each came
    /// from, the beliefs that proved wrong, and what they sold, a sale to one buyer on one day at one price told as one line.
    pub(super) fn ledger_knowledge(&self,id:PlayerId)->Value {
        let saved=self.saved;let world=&saved.world;let content=&saved.content;
        let held=knowledge::held_by(world,id,&self.truths);
        let dealings=&self.dealings.get_or_init(||a2_analysis::frozen::dealings(world,content,self.travels()))[id.index()];
        let held_keys:BTreeSet<_>=held.iter().map(|belief|belief.key).collect();
        let mut known:Vec<(&Travel,&Hearing)>=self.hearings(id).iter().filter_map(|&(travel,hearing)|{
            let travel=&self.travels()[travel];
            held_keys.contains(&travel.key).then_some((travel,&travel.hearings[hearing]))
        }).collect();
        known.sort_by_key(|(travel,hearing)|(hearing.time,travel.key));
        // A report of a promise kept, of a person or of a band, is counted in the strip and is one more of the same however many there are.
        let kept_word=|travel:&Travel|{
            let key=travel.key;
            matches!(content.facts[key.kind.index()].name.as_str(),"deed"|"guild-deed")&&content.deeds.get(usize::try_from(key.b).unwrap_or(usize::MAX)).is_some_and(|deed|deed.name=="kept-word")
        };
        let kept=known.iter().filter(|(travel,_)|kept_word(travel)).count();
        let other:Vec<&(&Travel,&Hearing)>=known.iter().filter(|(travel,_)|!kept_word(travel)).collect();
        let mut facts=Facts::default();
        if !known.is_empty() {
            let kept_said=if kept>0 {format!(" <span class=\"detail\">{}</span>",escape(&plural(i64::try_from(kept).expect("a count fits"),"promise kept","promises kept")))} else {String::new()};
            facts=facts.add("Facts of note",format!("{}{kept_said}",grouped(known.len() as u64)));
        }
        if !dealings.first.is_empty() {facts=facts.add("First to hold",plural(i64::try_from(dealings.first.len()).expect("a count fits"),"fact","facts"));}
        if dealings.told>0 {facts=facts.add("Told",format!("{} <span class=\"detail\">to {}</span>",grouped(u64::from(dealings.told)),escape(&plural(i64::try_from(dealings.told_to).expect("a count fits"),"person","people"))));}
        if !dealings.sold.is_empty() {
            let col:i64=dealings.sold.iter().map(|sale|i64::from(sale.3)).sum();
            facts=facts.add("Sold",format!("{} for {}",escape(&plural(i64::try_from(dealings.sold.len()).expect("a count fits"),"fact","facts")),money(col)));
        }
        // The first few facts of note, in the order they came to them; where the first came to them all in one way on one day that is said
        // once, and otherwise the days they came over.
        let first:Vec<&(&Travel,&Hearing)>=other.iter().take(NOTED_ROWS).copied().collect();
        let by_eyes=|hearing:&Hearing|hearing.from.is_none()&&!hearing.read&&hearing.registry.is_none();
        let noted=(!first.is_empty()).then(||{
            let (from,to)=(first[0].1.time.day(),first[first.len()-1].1.time.day());
            let caption=if first.iter().all(|(_,hearing)|by_eyes(hearing))&&from==to {
                format!("The first, all by their own eyes on day {from}")
            } else if from==to {
                format!("The first {}, on day {from}",a2_base::prose::number_word(first.len()))
            } else {
                format!("The first {}, from day {from} to day {to}",a2_base::prose::number_word(first.len()))
            };
            let items:Vec<String>=first.iter().map(|(travel,hearing)|{
                let name=self.mention(Ref::Fact(travel.key));
                match hearing.from {Some(from) if hearing.registry.is_none()=>format!("{name} <span class=\"detail\">from {}</span>",self.mention(Ref::Player(from))),_=>name}
            }).collect();
            context! {caption,items=>items.into_iter().map(html).collect::<Vec<_>>(),more=>(other.len()>first.len()).then(||format!("and {} more",grouped((other.len()-first.len()) as u64)))}
        });
        // What they held that is not so at this moment, the surest first.
        let mut wrong:Vec<&knowledge::Held>=held.iter().filter(|belief|belief.wrong()==Some(true)).collect();
        wrong.sort_by_key(|belief|(std::cmp::Reverse(belief.confidence),belief.key));
        let wrong_rows=(!wrong.is_empty()).then(||context! {
            rows=>wrong.iter().take(WRONG_ROWS).map(|belief|context! {
                said=>html(self.fact_said(belief.key)),
                figure=>html(format!("believed {}, is {}",self.fact_value(belief.key,belief.value),self.fact_value(belief.key,belief.truth.expect("a wrong belief has a truth")))),
                day=>belief.learned.day(),
            }).collect::<Vec<_>>(),
            more=>(wrong.len()>WRONG_ROWS).then(||format!("and {} more",wrong.len()-WRONG_ROWS)),
        });
        // What they sold: each buyer, day and price once, with what was sold as one line.
        let mut sold:Vec<(PlayerId,u32,u32,Vec<FactKey>,usize)>=Vec::new();
        for (event,buyer,key,col) in &dealings.sold {
            let day=world.chronicle[event.index()].time.day();
            let at=match sold.iter().position(|(who,when,price,..)|who==buyer&&*when==day&&price==col) {Some(at)=>at,None=>{sold.push((*buyer,day,*col,Vec::new(),0));sold.len()-1}};
            sold[at].4+=1;
            if let Some(key)=key {sold[at].3.push(*key);}
        }
        let unsold_rows=sold.len().saturating_sub(SOLD_GROUPS);
        let sold_rows:Vec<Value>=sold.iter().take(SOLD_GROUPS).map(|(buyer,day,col,keys,count)|{
            let price=if *count>1 {format!("{} each",money(i64::from(*col)))} else {format!("for {}",money(i64::from(*col)))};
            context! {to=>html(format!("to {} on day {day}, {price}",self.mention(Ref::Player(*buyer)))),road=>html(self.sale_road(keys))}
        }).collect();
        context! {facts=>facts.rows(),noted,wrong=>wrong_rows,sold=>sold_rows,unsold=>(unsold_rows>0).then(||format!("and {unsold_rows} more sold"))}
    }
    /// The facts of one sale as a line: where roads were sold, the way to the place and the places it went through in order, and any
    /// other fact as itself.
    pub(super) fn sale_road(&self,keys:&[FactKey])->String {
        let content=&self.saved.content;
        let (mut leads,mut through,mut others)=(Vec::new(),Vec::new(),Vec::<(FactKey,usize)>::new());
        for key in keys {
            match content.facts[key.kind.index()].name.as_str() {
                "route"=>for raw in [key.a,key.b] {
                    let Ok(place)=u16::try_from(raw).map(a2_base::ids::LocationId) else {continue;};
                    if place.index()<content.locations.len()&&through.last()!=Some(&place) {through.push(place);}
                },
                "location-exists"=>leads.push(self.fact_said(*key)),
                _=>match others.iter_mut().find(|(known,_)|known==key) {Some((_,count))=>*count+=1,None=>others.push((*key,1))},
            }
        }
        let mut parts:Vec<String>=Vec::new();
        parts.extend(leads);
        if !through.is_empty() {
            let places:Vec<String>=through.iter().map(|place|self.mention(Ref::Location(*place))).collect();
            parts.push(format!("<span class=\"arr\">through</span> {}",places.join(" <span class=\"arr\">→</span> ")));
        }
        parts.extend(others.into_iter().map(|(key,count)|{
            let said=self.fact_said(key);
            if count>1 {format!("{said} {}",super::told::exactly(&self.saved.world.telling,count))} else {said}
        }));
        parts.join(" ")
    }

    /// A kind of what someone knew: a line that says how much where the claim above does not, then the first few rows of it and a
    /// sentence for the rest. Nothing where there is neither a line nor a row.
    fn kind_of_knowledge(&self,summary:Option<String>,rows:Vec<String>,total:usize)->String {
        if summary.is_none()&&rows.is_empty() {return String::new();}
        let lines:String=rows.iter().map(|row|format!("<div class=\"row\">{row}</div>")).collect();
        let rest=if total>rows.len()&&!rows.is_empty() {format!("<div class=\"row\">{}</div>",escape(&self.say_counted("sheet-more-unlisted",total-rows.len(),&[])))} else {String::new()};
        self.assets.render("knowledge-kind.html",context! {summary,said=>html(lines+&rest)})
    }

    /// The world's knowledge as a section of the story: a few awards, each led by its figure, and the facts behind them.
    pub(super) fn knowledge_section(&self,anchor:&str,scope:Scope)->String {
        let saved=self.saved;let world=&saved.world;let travels=self.travels();
        if !any(self,scope) {return String::new();}
        let board=knowledge::board_since(world,&saved.content,travels,scope.since());let people=world.players.len();
        let times=|count:u64,one:&str,many:&str|if count==1 {one.to_owned()} else {many.to_owned()};
        let mut awards=Vec::new();
        if let Some(travel)=board.secret.map(|key|self.travel(key)) {
            let found=travel.found().expect("a fact that travelled was held by someone");
            let heard=travel.hearings.len();
            // One lit dot of a hundred for each hundredth of the people who had heard it.
            let lit:Vec<bool>=(0..100).map(|at|at*people<heard*100).collect();
            awards.push(context! {
                title=>"The best-kept secret",figure=>grouped(heard as u64),unit=>format!("of {} had heard it by day {}",grouped(people as u64),world.time.day()),lit,
                subject=>html(self.mention(Ref::Fact(travel.key))),by=>html(format!("found day {} by {}",found.time.day(),self.mention(Ref::Player(found.learner)))),
            });
        }
        if let Some(travel)=board.most_sold.map(|key|self.travel(key)) {
            let sales=knowledge::sales_since(world,travel,scope.since()).count();
            let col:u64=knowledge::sales_since(world,travel,scope.since()).map(|sale|u64::from(sale.3)).sum();
            let span=self.say_plain(if scope.is_partial() {"knowledge-in-stretch"} else {"knowledge-in-all"},&[]);
            awards.push(context! {
                title=>"The most-sold fact",figure=>grouped(sales as u64),unit=>html(format!("{}, <span class=\"col-n\">{} col</span> {}",times(sales as u64,"sale","sales"),grouped(col),escape(&span))),
                subject=>html(self.mention(Ref::Fact(travel.key))),
            });
        }
        if let Some((who,count)) = board.found_out {
            awards.push(context! {title=>"Most often found false",figure=>grouped(u64::from(count)),unit=>times(u64::from(count),"time","times"),subject=>html(self.mention(Ref::Player(who)))});
        }
        if let Some((who,count)) = board.first {
            awards.push(context! {title=>"Most often first to know",figure=>grouped(u64::from(count)),unit=>times(u64::from(count),"fact","facts"),subject=>html(self.mention(Ref::Player(who)))});
        }
        awards.push(match &board.costliest {
            Some(cost)=>context! {title=>"The costliest falsehood",figure=>if cost.died {"A death".to_owned()} else {grouped(u64::from(cost.hp))},unit=>if cost.died {String::new()} else {"health lost".to_owned()},detail=>html(self.cost_said(cost))},
            None=>context! {title=>"The costliest falsehood",figure=>"None",detail=>self.say_plain("knowledge-no-cost",&[])},
        });
        let omitted=self.fact_budget().omitted;
        let more=if omitted>0 {format!("{} facts open how they travelled; {} more are named without a sheet",super::sheets::FACT_SHEETS,grouped(omitted as u64))} else {"Each fact opens how it travelled".to_owned()};
        self.assets.render("knowledge.html",context! {anchor,title=>TITLE,awards,more})
    }
}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="What was known";
/// Whether anyone learned anything tracked in the stretch told.
pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {ctx.travels().iter().any(|travel|travel.hearings.iter().any(|hearing|scope.tells(hearing.time)))}

/// What a person's sales fetched. Every fact of one sale is recorded at the whole sale's price, so a sale is counted once,
/// however many facts it carried.
pub(super) fn sold_total(world:&a2_sim::World,sold:&[(a2_base::ids::EventId,a2_base::ids::PlayerId,Option<a2_sim::state::FactKey>,u32)])->u64 {
    let mut counted=BTreeSet::new();
    sold.iter().filter(|(event,..)|world.chronicle[event.index()].commitment.is_none_or(|sale|counted.insert(sale))).map(|sale|u64::from(sale.3)).sum()
}
