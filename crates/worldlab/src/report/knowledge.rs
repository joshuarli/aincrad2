//! What people knew: a sheet for every fact of note that draws how it went from hand to
//! hand, a block on a person's sheet of what they knew, got wrong and passed on, and a
//! board of the world's knowledge. `a2_analysis::knowledge` reads the records; this words
//! and draws them.
use minijinja::context;
use super::assets::html;
use std::collections::BTreeSet;
use a2_analysis::knowledge::{self,Hearing,Travel};
use a2_base::ids::PlayerId;
use a2_sim::state::FactKey;
use super::sheets::{Ctx,Entry,Facts,Ref};
use super::works::{capital,col as col_said,detail_row,money,more_line};
use super::{escape,grouped,Scope};

/// How many first hearings a fact's drawing shows, a row each.
const DRAWN:usize=36;
/// The drawing of a fact's days, in its own units: how many days it draws bars with words beside them for, how far apart those bars
/// sit and how wide they are, the room slim bars share, and where the baseline and the tallest bar stand.
const BARS_WITH_WORDS:usize=4;
const BAR_SLOT:i64=128;
const BAR_WIDE:i64=56;
const BAR_ROOM:i64=528;
const BAR_VIEW:i64=560;
const BAR_ORIGIN:i64=40;
const BAR_MARGIN:i64=16;
const BAR_LABEL:i64=56;
const BAR_BASE:i64=98;
const BAR_TALL:i64=63;
const BAR_AXIS:i64=24;
/// How many of anything a list tells before it says how many more there are.
const LISTED:usize=5;
/// How many rows of first sales a fact's sheet lists.
const SALE_ROWS:usize=5;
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
    /// A fact's first hearings by the day they happened: a bar for each day, the part of it who saw the thing themselves in solid
    /// green and the part who were told it in light, and the busiest day in the accent. Who they were is for the rows and sheets of
    /// the people; the drawing says how fast it went.
    pub(super) fn hearing_days(&self,travel:&Travel)->String {
        let drawn=&travel.hearings[..travel.hearings.len().min(DRAWN)];
        let (first,last)=drawn.iter().fold((u32::MAX,0),|(first,last),hearing|(first.min(hearing.time.day()),last.max(hearing.time.day())));
        let span=usize::try_from(last-first+1).expect("days fit");
        // Their own eyes: no one told them, no book and no registry.
        let mut days=vec![(0u32,0u32);span];
        for hearing in drawn {
            let day=&mut days[usize::try_from(hearing.time.day()-first).expect("days fit")];
            if hearing.from.is_none()&&!hearing.read&&hearing.registry.is_none() {day.0+=1;} else {day.1+=1;}
        }
        let (seen,told)=days.iter().fold((0,0),|(seen,told),day|(seen+day.0,told+day.1));
        let busiest=days.iter().enumerate().fold(0,|best,(index,day)|if day.0+day.1>days[best].0+days[best].1 {index} else {best});
        let tallest=i64::from((days[busiest].0+days[busiest].1).max(1));
        // A few days are wide bars with their words beside them; many are slim, and their figures are in the tooltips.
        let inline=span<=BARS_WITH_WORDS;
        let slot=if inline {BAR_SLOT} else {(BAR_ROOM/i64::try_from(span).expect("days fit")).max(2)};
        let bar=(slot*3/4).clamp(2,BAR_WIDE);
        let origin=if inline {BAR_ORIGIN} else {BAR_MARGIN};
        // Drawn about as wide as the sheet, so the figure's words are the sheet's small size. Where a bar cannot be slimmer than
        // two units, a span of more than the room allows widens the drawing, which the sheet scales, so no bar falls outside it.
        let reach=origin+i64::try_from(span).expect("days fit")*slot+BAR_MARGIN;
        let width=if inline {(reach+BAR_LABEL).max(BAR_VIEW)} else {reach.max(BAR_VIEW)};
        let step=span.div_ceil(8);
        let height=|count:u32|a2_base::fixed::mul_div(i64::from(count),BAR_TALL,tallest);
        let bars:Vec<_>=days.iter().enumerate().map(|(index,(seen,told))|{
            let x=origin+i64::try_from(index).expect("days fit")*slot+(slot-bar)/2;
            let (seen_high,total_high)=(height(*seen),height(seen+told));
            let day=first+u32::try_from(index).expect("days fit");
            context! {
                x,wide=>bar,day,total=>seen+told,peak=>index==busiest,seen_y=>BAR_BASE-seen_high,seen_high,told_y=>BAR_BASE-total_high,told_high=>total_high-seen_high,
                count_y=>BAR_BASE-total_high-6,counted=>bar>=12&&seen+told>0,
                said=>if index==0||index+1==span||index%step==0 {Some(if inline {format!("Day {day}")} else {day.to_string()})} else {None},
                tip=>format!("Day {day}: {seen} saw it, {told} were told"),
            }
        }).collect();
        // The words beside the bars: how many saw it, at the first day any did, and how many were told, where the day was busiest.
        let beside=|index:usize|origin+i64::try_from(index).expect("days fit")*slot+(slot-bar)/2+bar+8;
        let saw=days.iter().position(|day|day.0>0).filter(|_|inline&&seen>0).map(|index|context! {x=>beside(index),said=>format!("{seen} saw it")});
        let was_told=Some(days[busiest].1).filter(|told|inline&&*told>0).map(|told|context! {x=>beside(busiest),y=>BAR_BASE-height(days[busiest].0+days[busiest].1)/2,said=>format!("{told} told")});
        self.assets.render("travel-tree.html",context! {
            width,base=>BAR_BASE,view_height=>BAR_BASE+BAR_AXIS,line_to=>width-BAR_MARGIN,bars,saw,was_told,
            said=>self.say_counted("knowledge-tree-said",drawn.len(),&[("{heard}",travel.hearings.len().to_string()),("{seen}",seen.to_string()),("{told}",told.to_string())]),
            split=>if span>BARS_WITH_WORDS {Some(format!("{seen} saw it, {told} were told"))} else {None},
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
        // The strip says how often it was told and what it fetched; the first sales are rows, a repeated pair of seller and buyer one row.
        let mut facts=Facts::default();
        if travel.tracked {facts=facts.add("Told",self.say_counted("knowledge-tellings",travel.tellings,&[]));}
        let mut sections=Vec::new();
        if !travel.sales.is_empty() {
            facts=facts.add("Sold",self.say_counted("knowledge-sold-all",travel.sales.len(),&[("{col}",money(i64::try_from(travel.col()).expect("col fits")))]));
            // A seller who sold to the same buyer again is one row, at the place of their first sale.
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
                let price=if each.is_none() {format!(" · {}",col_said(days.iter().map(|(_,price)|i64::from(*price)).sum::<i64>()))} else {String::new()};
                detail_row(&self.say_plain("knowledge-sale-row",&[("{seller}",self.mention(Ref::Player(*seller))),("{buyer}",self.mention(Ref::Player(*buyer))),("{times}",times)]),&format!("{}\u{a0}{when}{price}",if days.len()>1 {"Days"} else {"Day"}))
            }).collect();
            let rest=travel.sales.len()-shown;
            let lead=match each {Some(price)=>format!("First sales, {} each",money(price)),None=>"First sales".to_owned()};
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
        let body=self.assets.render("fact-sheet.html",context! {lede=>html(lede),facts_rows=>facts.rows(),tree=>html(self.hearing_days(travel)),sections});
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
