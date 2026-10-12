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
use super::presentation::LIST_ROWS;
use super::timeline::{axis,Scale,LIFE_WIDTH};
use super::works::{capital,col as col_said};
use super::{escape,grouped,Scope};

/// How many first hearings a fact's drawing shows, a row each.
const DRAWN:usize=36;
/// How far apart the rows of the drawing sit.
const PITCH:i64=14;
/// How many of anything a list tells before it says how many more there are.
const LISTED:usize=6;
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
        let (mut edges,mut nodes)=(Vec::new(),Vec::new());
        for (index,hearing) in drawn.iter().enumerate() {
            let x=scale.x(hearing.time);
            if let Some(from)=parent[index] {edges.push(context! {sold=>hearing.sold.is_some(),from_x=>scale.x(drawn[from].time),from_y=>y(from),y=>y(index),x});}
            let (anchor,tx)=if x>scale.width-120 {("end",x-7)} else {("start",x+7)};
            nodes.push(context! {
                key=>self.key(Ref::Player(hearing.learner)),note=>html(self.say_plain("knowledge-note",&[("{day}",hearing.time.day().to_string()),("{said}",self.hearing_said(hearing,false))])),name=>self.label(Ref::Player(hearing.learner)),
                root=>parent[index].is_none(),wrong=>travel.misheard.iter().any(|misheard|misheard.learner==hearing.learner&&misheard.heard==hearing.time),x,y=>y(index),tx,anchor,
            });
        }
        self.assets.render("travel-tree.html",context! {
            width=>scale.width,height,edges,nodes,figure=>format!("{} of {}",drawn.len(),travel.hearings.len()),said=>self.say_counted("knowledge-tree-said",drawn.len(),&[]),days=>axis(&scale,world.time.day()),
        })
    }

    pub(super) fn fact_sheet(&self,key:FactKey)->Entry {
        let saved=self.saved;let world=&saved.world;let travel=self.travel(key);
        let people=world.players.len();let heard=travel.hearings.len();
        let found=travel.found().expect("a fact that travelled was held by someone");
        let lede=if travel.tracked {
            let first=self.say_plain("knowledge-lede-first",&[("{fact}",capital(&self.fact_said(key))),("{who}",self.mention(Ref::Player(found.learner))),("{day}",found.time.day().to_string()),("{how}",self.hearing_said(found,true))]);
            let came=self.say_counted("knowledge-came",people,&[("{heard}",heard.to_string()),("{never}",(people-heard.min(people)).to_string())]);
            let holders=self.say_counted("knowledge-holders",travel.holders,&[("{when}",self.moment.when(&self.saved.world.telling).to_string())]);
            format!("{first} {came} {holders}")
        } else {
            self.say_counted("knowledge-lede-held",people,&[("{fact}",capital(&self.fact_said(key))),("{heard}",heard.to_string()),("{when}",self.moment.when(&self.saved.world.telling).to_string()),("{who}",self.mention(Ref::Player(found.learner))),("{day}",found.time.day().to_string())])
        };
        let mut facts=Facts::default();
        if travel.tracked {facts=facts.add("Told",self.say_counted("knowledge-tellings",travel.tellings,&[]));}
        if !travel.sales.is_empty() {
            let sales=travel.sales.iter().take(LIST_ROWS).map(|(event,seller,buyer,col)|self.say_plain("knowledge-sale-row",&[("{day}",world.chronicle[event.index()].time.day().to_string()),("{seller}",self.mention(Ref::Player(*seller))),("{buyer}",self.mention(Ref::Player(*buyer))),("{col}",col_said(*col))])).collect::<Vec<_>>();
            facts=facts.add("Sold",self.lines([self.say_counted("knowledge-sold-all",travel.sales.len(),&[("{col}",grouped(travel.col()))]),self.capped(sales,travel.sales.len())]));
        }
        let who=|id:PlayerId|html(self.mention(Ref::Player(id)));
        let body=self.assets.render("fact-sheet.html",context! {
            lede=>html(lede),facts_rows=>facts.rows(),tree=>html(self.travel_tree(travel)),drawn=>DRAWN,heard,
            misheard=>travel.misheard.iter().take(LISTED).map(|misheard|context! {who=>who(misheard.learner),from=>who(misheard.from),heard=>misheard.heard.day(),found=>misheard.found.day(),value=>html(self.fact_value(key,misheard.value)),actual=>html(self.fact_value(key,misheard.actual))}).collect::<Vec<_>>(),
            more_misheard=>travel.misheard.len().saturating_sub(LISTED),
            costs=>travel.costs.iter().map(|cost|html(self.cost_said(cost))).collect::<Vec<_>>(),
        });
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
            let col:u64=dealings.sold.iter().map(|sale|u64::from(sale.3)).sum();
            let told=dealings.sold.iter().take(KNOWN_ROWS).map(|(event,buyer,key,col)|self.say_plain("sheet-knowledge-sale",&[("{day}",world.chronicle[event.index()].time.day().to_string()),("{fact}",match key.filter(|key|self.travels().binary_search_by_key(key,|travel|travel.key).is_ok()) {Some(key)=>self.mention(Ref::Fact(key)),None=>key.map_or_else(||self.say_plain("sheet-knowledge-a-fact",&[]),|key|self.fact_said(key))}),("{buyer}",self.mention(Ref::Player(*buyer))),("{col}",col_said(*col))])).collect::<Vec<_>>();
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

    /// The world's knowledge as a section of the story: a few cards of what stands out.
    pub(super) fn knowledge_section(&self,anchor:&str,scope:Scope)->String {
        let saved=self.saved;let world=&saved.world;let travels=self.travels();
        if !any(self,scope) {return String::new();}
        let board=knowledge::board_since(world,&saved.content,travels,scope.since());let people=world.players.len();
        let mut cards=Vec::new();
        let mut card=|title:&str,by:&str,said:String,note:String|cards.push(context! {title,by,said=>html(said),note=>html(note)});
        if let Some(travel)=board.secret.map(|key|self.travel(key)) {
            let found=travel.found().expect("a fact that travelled was held by someone");
            card("The best-kept secret","Of the facts the pack calls secret, the most days of people not knowing it.",self.mention(Ref::Fact(travel.key)),self.say_counted("knowledge-card-secret",people,&[("{day}",found.time.day().to_string()),("{who}",self.mention(Ref::Player(found.learner))),("{heard}",travel.hearings.len().to_string()),("{today}",world.time.day().to_string())]));
        }
        if let Some(travel)=board.most_sold.map(|key|self.travel(key)) {
            card("The most-sold fact","By sales, then by the col they fetched.",self.mention(Ref::Fact(travel.key)),self.say_counted("knowledge-card-sold",knowledge::sales_since(world,travel,scope.since()).count(),&[("{col}",grouped(knowledge::sales_since(world,travel,scope.since()).map(|sale|u64::from(sale.3)).sum())),("{span}",self.say_plain(if scope.is_partial() {"knowledge-in-stretch"} else {"knowledge-in-all"},&[]))]));
        }
        card("The costliest falsehood","The harm the world attributes to acting on something untrue; a death before any figure.",match &board.costliest {
            Some(cost)=>self.cost_said(cost),
            None=>self.say_plain("knowledge-no-cost",&[]),
        },String::new());
        if let Some((who,times))=board.found_out {
            card("Most often found false","Whose word someone they told later saw for themselves was not so.",self.mention(Ref::Player(who)),self.say_counted("knowledge-times",times,&[]));
        }
        if let Some((who,times))=board.first {
            card("Most often first to know","The first of anyone to hold a fact the world tracks.",self.mention(Ref::Player(who)),self.say_counted("knowledge-facts",times,&[]));
        }
        self.assets.render("knowledge.html",context! {anchor,title=>TITLE,when=>self.moment.when(&self.saved.world.telling),cards,omitted=>self.fact_budget().omitted,sheets=>super::sheets::FACT_SHEETS})
    }
}

/// What the guide's chapter list calls the section.
pub(super) const TITLE:&str="What was known";
/// Whether anyone learned anything tracked in the stretch told.
pub(super) fn any(ctx:&Ctx,scope:Scope)->bool {ctx.travels().iter().any(|travel|travel.hearings.iter().any(|hearing|scope.tells(hearing.time)))}
