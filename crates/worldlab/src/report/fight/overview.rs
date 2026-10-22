//! A fight's moves drawn as one figure: each move a column numbered as the log numbers it, the party's blows
//! rising above a line and the opponents' falling below it, with who had the tide underneath. Lengths are in
//! tenths of a unit of the drawing so that the figure is made of whole numbers.
use minijinja::context;
use a2_battle_text::sheet::{Overview,Tide};
use super::super::sheets::Ctx;

/// The drawing's width, and the margin its row labels stand in.
const WIDTH:i64=8000;
const GUTTER:i64=760;
/// Where the line the blows start from lies, how high the tallest blow of the party may rise above it
/// and how far the tallest of the opponents may fall below it.
const AXIS:i64=640;
const RISE:i64=500;
const FALL:i64=360;
/// The thinnest a blow is drawn, so that a scratch is still a mark.
const SLIVER:i64=30;
/// The baseline of the move numbers, and of the tide below them.
const NUMBERS:i64=1100;
const TIDE:i64=1400;
/// How tall one step of the tide is, and the room a drawing with a tide ends in.
const STEP:i64=100;
const BOTTOM:i64=1760;
const BOTTOM_NO_TIDE:i64=1120;
/// The narrowest column that a number is written under, and the narrowest run of the tide that is named.
const NUMBER_PITCH:i64=200;
const NAMED_RUN:i64=1000;
const ROUND_NAME:i64=600;

fn px(tenths:i64)->String {format!("{}.{}",tenths/10,tenths%10)}

impl Ctx<'_> {
    /// The figure for a fight whose moves are `overview`; empty for a fight told in no moves.
    pub(super) fn fight_overview(&self,overview:&Overview)->String {
        let count=i64::try_from(overview.moves.len()).expect("a fight's moves fit");
        if count==0 {return String::new();}
        let foes=overview.foes.as_deref().unwrap_or("enemies");
        let pitch=(WIDTH-GUTTER)/count;
        let left=|index:i64|GUTTER+index*pitch;
        let thickness=(pitch*7/10).max(15);
        let middle=|index:i64|left(index)+pitch/2;
        // One scale for both sides, so that a blow of either is as long as it is large; the party's tallest takes the room above
        // the line and the opponents' tallest the room below it, whichever limit is reached first.
        let tallest=|party:bool|overview.moves.iter().filter(|mark|mark.party==party&&!mark.missed).map(|mark|i64::from(mark.damage)).max().unwrap_or(0).max(1);
        let per_damage=(RISE*1000/tallest(true)).min(FALL*1000/tallest(false));
        let tide_shown=overview.tide.iter().any(|tide|tide.strength>0);
        let bottom=if tide_shown {BOTTOM} else {BOTTOM_NO_TIDE};

        let mut bars=Vec::new();let mut misses=Vec::new();let mut falls=Vec::new();let mut numbers=Vec::new();
        let mut written:Option<i64>=None;
        for (at,mark) in overview.moves.iter().enumerate() {
            let at=i64::try_from(at).expect("a fight's moves fit");
            if mark.missed {
                misses.push(context! {x=>px(middle(at)),y=>px(AXIS),title=>format!("Move {}: missed",mark.number)});
            } else {
                let height=(i64::from(mark.damage)*per_damage/1000).max(SLIVER);
                let top=if mark.party {AXIS-height} else {AXIS};
                let said=if mark.damage==0 {"no damage".to_owned()} else {format!("{} damage",mark.damage)};
                bars.push(context! {x=>px(left(at)+(pitch-thickness)/2),y=>px(top),width=>px(thickness),height=>px(height),side=>if mark.party {"us"} else {"them"},title=>format!("Move {}: {said}",mark.number)});
                if mark.fell {falls.push(context! {x=>px(middle(at)),y=>px(if mark.party {top-30} else {top+height+110})});}
            }
            // A number stands under each column while there is room for it, else under every few.
            if written.is_none_or(|last|middle(at)-last>=NUMBER_PITCH) {
                numbers.push(context! {x=>px(middle(at)),n=>mark.number});
                written=Some(middle(at));
            }
        }
        // Each round begins where its first move's column does; a round too narrow to carry its name is a dashed line alone.
        let mut rounds=Vec::new();
        let mut began=0;
        for (at,mark) in overview.moves.iter().enumerate() {
            if at>0&&overview.moves[at-1].round==mark.round {continue;}
            let at=i64::try_from(at).expect("a fight's moves fit");
            let width=overview.moves[usize::try_from(at).expect("a fight's moves fit")..].iter().take_while(|other|other.round==mark.round).count();
            let width=i64::try_from(width).expect("a fight's moves fit")*pitch;
            rounds.push(context! {x=>px(left(at)),label_x=>px(left(at)+40),name=>format!("Round {}",mark.round),named=>width>=ROUND_NAME,divided=>began>0});
            began+=1;
        }

        // The tide is drawn from the move that changed it: a run of the same side and strength is one block.
        let mut blocks=Vec::new();let mut turned:Vec<u32>=Vec::new();
        let mut at=0usize;
        while at<overview.tide.len() {
            let Tide {party,strength}=overview.tide[at];
            let end=overview.tide[at..].iter().take_while(|tide|**tide==overview.tide[at]).count()+at;
            let previous=at.checked_sub(1).map(|index|overview.tide[index]).unwrap_or(Tide {party:true,strength:0});
            if previous!=overview.tide[at] {turned.push(overview.moves[at].number);}
            if strength>0 {
                let (from,to)=(left(i64::try_from(at).expect("a fight's moves fit")),left(i64::try_from(end).expect("a fight's moves fit")));
                let height=i64::from(strength)*STEP;
                let who=if party {"party"} else {foes};
                let name=format!("{} {}",if party {"party"} else {"enemies"},if strength==2 {"surging"} else {"pressing"});
                blocks.push(context! {
                    x=>px(from),y=>px(if party {TIDE-height} else {TIDE}),width=>px(to-from),height=>px(height),side=>if party {"us"} else {"them"},
                    title=>format!("The tide with the {who} from move {}",overview.moves[at].number),
                    // Only a run wide enough to hold its words says them, at the end that is its own: the party's tide ends at its right.
                    said=>(strength==2&&to-from>=NAMED_RUN).then_some(name),
                    said_x=>px(if party {to-60} else {from+60}),said_y=>px(if party {TIDE-60} else {TIDE+160}),said_end=>party,
                });
            }
            at=end;
        }
        let caption=if tide_shown {
            let list=match turned.as_slice() {
                [only]=>only.to_string(),
                [rest@..,last]=>format!("{} and {last}",rest.iter().map(u32::to_string).collect::<Vec<_>>().join(", ")),
                []=>String::new(),
            };
            format!("Damage of each move, the party up and the {foes} down; † a fighter fell. The tide below turned at {} {list}.",if turned.len()==1 {"move"} else {"moves"})
        } else {
            format!("Damage of each move, the party up and the {foes} down; † a fighter fell. Neither side held the tide.")
        };
        self.assets.render("fight-overview.html",context! {
            height=>px(bottom),axis=>px(AXIS),gutter=>px(GUTTER),width=>px(WIDTH),bottom_rule=>px(bottom-80),
            party_y=>px(460),foes_y=>px(860),foes_label=>super::super::works::capital(foes),numbers_y=>px(NUMBERS),
            bars,misses,falls,numbers,rounds,blocks,tide=>tide_shown,
            tide_y=>px(TIDE),tide_label_y=>px(TIDE-120),tide_even_y=>px(TIDE+40),
            label=>match overview.moves.len() {
                1=>format!("Damage of the move, the party above the line and the {foes} below, and which side had the tide"),
                moves=>format!("Damage of each of the {moves} moves, the party above the line and the {foes} below, and which side had the tide"),
            },
            caption,
        })
    }
}
