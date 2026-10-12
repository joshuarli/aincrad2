use std::collections::BTreeSet;
use a2_base::ids::PlayerId;
use minijinja::context;
use super::super::assets::html;
use super::super::{escape,grouped,sheets::{Ctx,Ref}};

/// One item of a life story: a line of the biography, or an outing the biography does not tell.
pub(in crate::report) enum StoryItem<'l,'e> {Line(&'l a2_analysis::biography::BiographyLine),Outing(&'e a2_sim::expedition::Expedition)}

/// How many outings a life story tells beside its lines. A life tells its highlights, and an outing is one of them
/// only if its lines chose it; the one outing the lines did not tell that the boss fell in or someone was lost in is told as well.
const OUTINGS_TOLD:usize=1;

impl Ctx<'_> {
    /// The outings of a life that its lines do not tell, those most worth telling, in the order they began: an
    /// outing the boss fell in or someone was lost in first, then the ones that went best or worst.
    fn outings_told(&self,id:PlayerId,covered:&BTreeSet<a2_base::ids::ExpeditionId>)->Vec<&a2_sim::expedition::Expedition> {
        let mut outings:Vec<_>=self.expeditions_of(id).into_iter().filter(|expedition|!covered.contains(&expedition.id)).collect();
        let interest=|expedition:&a2_sim::expedition::Expedition|self.outings.judged(expedition).map_or((false,0),|judged|(matches!(judged.beat,a2_analysis::verdicts::Beat::BossFell|a2_analysis::verdicts::Beat::Lost(_)),judged.verdict.goodness().abs_diff(4)));
        // Only an outing the boss fell in or someone was lost in is a turn of a life that its lines did not choose.
        outings.retain(|expedition|interest(expedition).0);
        outings.sort_by_key(|expedition|(std::cmp::Reverse(interest(expedition)),expedition.id));
        outings.truncate(OUTINGS_TOLD);
        outings.sort_by_key(|expedition|(expedition.started,expedition.id));
        outings
    }
    /// The life as one chronology: each line of the biography and each expedition they went
    /// on, in the order they began. An outing a line already tells, by the events it rests
    /// on, is told once, as that line; the outing's own sheet opens from the line.
    pub(in crate::report) fn story_items(&self,id:PlayerId)->Vec<StoryItem<'_,'_>> {
        let life=self.biographies.lines(id);
        let told:BTreeSet<_>=life.iter().flat_map(|line|&line.evidence).filter_map(|event|self.saved.world.chronicle.get(event.index()).and_then(|event|event.expedition)).collect();
        let outings=self.outings_told(id,&told).into_iter();
        // The lines and the outings between them, in the order they began.
        let mut outings=outings.peekable();
        let mut merged=Vec::with_capacity(life.len());
        for line in life {
            while let Some(expedition)=outings.next_if(|expedition|expedition.started<line.from) {merged.push(StoryItem::Outing(expedition));}
            merged.push(StoryItem::Line(line));
        }
        merged.extend(outings.map(StoryItem::Outing));
        merged
    }

    /// The life as the rows of its section: each line of the biography, each stretch of nerve kept and the sale of what
    /// they knew, a row, in the order they began. A life that has more than [`LIFE_ROWS`] of them tells those that put the
    /// most at stake. Returns the rows and the day the sheet turns on: the day someone fell, or for the living the line
    /// that put the most at stake.
    pub(super) fn person_life(&self,id:PlayerId)->(String,Option<u32>) {
        let world=&self.saved.world;
        // What a line puts at stake is the most its events do; the later of equals is the turn the life took.
        let stakes=|line:&a2_analysis::biography::BiographyLine|line.evidence.iter().map(|event|world.telling.stakes(world.chronicle[event.index()].kind)).max().unwrap_or(0);
        // A stretch of nerve kept is a turn of a life whatever it put at stake, so it outweighs a line that is only a tally.
        let item=|line:&a2_analysis::biography::BiographyLine,least:u16|Item {from:line.from,to:line.to,told:self.told(&line.text,&line.mentions),stakes:stakes(line).max(least)};
        let mut items:Vec<Item>=self.biographies.lines(id).iter().map(|line|item(line,0)).chain(self.biographies.nerve(id).iter().map(|line|item(line,2))).collect();
        // What they sold of what they knew is one line of the life, on the day of the first sale.
        let dealings=&self.dealings.get_or_init(||a2_analysis::frozen::dealings(world,&self.saved.content,self.travels()))[id.index()];
        if let Some(&(first,..))=dealings.sold.first() {
            let col:u64=dealings.sold.iter().map(|sale|u64::from(sale.3)).sum();
            let sold=self.say_counted("sheet-knowledge-sold",dealings.sold.len(),&[("{col}",grouped(col))]);
            let mut buyers:Vec<PlayerId>=dealings.sold.iter().map(|sale|sale.1).collect();buyers.sort();buyers.dedup();
            let told=match buyers[..] {[buyer]=>self.say_html("sheet-life-sold-to",&[("{sold}",escape(&sold)),("{buyer}",self.mention(Ref::Player(buyer)))]),_=>escape(&sold)+"."};
            let at=world.chronicle[first.index()].time;
            items.push(Item {from:at,to:world.chronicle[dealings.sold[dealings.sold.len()-1].0.index()].time,told,stakes:2});
        }
        items.sort_by_key(|item|(item.from,item.to));
        let fell=match world.players[id.index()].life {a2_sim::state::Life::Dead {at,..}=>Some(at.day()),a2_sim::state::Life::Alive=>None};
        let turn=match fell {
            Some(day)=>items.iter().rposition(|item|item.to.day()==day),
            None=>items.iter().enumerate().filter(|(_,item)|item.stakes>2).max_by_key(|(at,item)|(item.stakes,*at)).map(|(at,_)|at),
        };
        // Past the room a life has beside its drawing, those that put the most at stake stay, and the turn always does: at most
        // [`LIFE_ROWS`] rows and about [`LIFE_TEXT`] letters, of equals the later, for what a life came to says more of it than where it began.
        let mut chosen:Vec<usize>=(0..items.len()).collect();
        let plain=|told:&str|{let mut inside=false;told.chars().filter(|letter|match letter {'<'=>{inside=true;false},'>'=>{inside=false;false},_=>!inside}).count()};
        if chosen.len()>LIFE_MIN_ROWS {
            chosen.sort_by_key(|at|(Some(*at)!=turn,std::cmp::Reverse(items[*at].stakes),std::cmp::Reverse(*at)));
            let (mut letters,mut kept)=(0,Vec::new());
            for at in chosen {
                let size=plain(&items[at].told);
                if kept.len()<LIFE_MIN_ROWS||(kept.len()<LIFE_ROWS&&letters+size<=LIFE_TEXT) {kept.push(at);letters+=size;}
            }
            chosen=kept;
            chosen.sort_unstable();
        }
        let mut rows:Vec<_>=chosen.iter().map(|at|{
            let item=&items[*at];
            let when=if item.from.day()==item.to.day() {format!("Day {}",item.from.day())} else {format!("Days {}–{}",item.from.day(),item.to.day())};
            // The day they fell opens the death's own sheet: the one place a life says how it ended.
            let when=if fell.is_some()&&turn==Some(*at) {self.mention_as(Ref::Death(id),&when)} else {escape(&when)};
            context! {when=>html(when),told=>html(item.told.clone()),accent=>turn==Some(*at)}
        }).collect();
        // A life that ended on a day none of its lines is of still says how it ended, once.
        if let (Some(day),None)=(fell,turn) {
            let when=self.mention_as(Ref::Death(id),&format!("Day {day}"));
            rows.push(context! {when=>html(when),told=>html(escape(&super::super::works::capital(&self.death_clause(id)))),accent=>true});
        }
        let day=fell.or_else(||turn.map(|at|items[at].from.day()));
        (self.assets.render("life-story.html",context! {view=>"life",rows}),day)
    }
}

/// One row of a life before it is chosen: the days it spans, what it says (markup) and how much it puts at stake.
struct Item {from:a2_base::SimTime,to:a2_base::SimTime,told:String,stakes:u16}

/// How many rows a life tells: the lines a sheet's column holds beside the drawing of the same life.
const LIFE_ROWS:usize=7;
/// The fewest rows a life with more tells however long they are, and how many letters the rest may add up to.
const LIFE_MIN_ROWS:usize=4;
const LIFE_TEXT:usize=620;
