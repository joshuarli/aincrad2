//! Rules that are not sheets of their own.
//!
//! A technique, a tell, a piece of fighting gear, a kind of combatant, a body part and a
//! term of the rules each have an explanation, and almost none is read on its own: a reader
//! meets a technique with the weapon family that grants it, a natural weapon with the creature
//! that carries it, a status among the words the rules use. So the explanation is kept in the
//! sheet it belongs under, one block to a term, and what is stored under the term's own
//! key is its tooltip and the name of that sheet. A mention still says the term's line on hover;
//! a click opens the sheet it is folded into at the term.
//!
//! Terms that belong to nothing in particular are kept in the glossary, in parts.
use minijinja::context;
use a2_base::ids::{BossId,MonsterId};
use a2_battle::{AbilityId,EquipmentId,ItemRef,SpeciesId};
use a2_analysis::told::Rule;
use super::assets::html;
use super::codex::Term;
use minijinja::Value;
use super::sheets::{Ctx,Entry,IndexPart,Ref};

/// One term's explanation, ready to stand in the sheet it is folded into.
#[derive(Clone)]
pub(super) struct Fold {
    pub(super) key:String,pub(super) title:String,pub(super) eyebrow:String,pub(super) body:String,
    /// Its opening line as plain text: a glossary sets it beside the name.
    pub(super) tip:String,
    /// What a glossary's first screen says of it, for a term of the rules.
    pub(super) row:Option<GlossaryRow>,
}

/// A term of the rules as one line of a glossary's first screen: the term, a few words on what it is, and its figures.
#[derive(Clone)]
pub(super) struct GlossaryRow {pub(super) term:Term,pub(super) note:String,pub(super) figures:String}

/// How many entries a glossary's own sheet lists before it says how many more there are and opens them all.
const FIRST_SCREEN:usize=6;

impl IndexPart {
        pub(super) fn key(self)->&'static str {
        match self {Self::Conditions=>"glossary-conditions",Self::Stats=>"glossary-stats",Self::Words=>"glossary-words",Self::Lore=>"glossary-lore",Self::Fight=>"glossary-fight",Self::Places=>"index-places"}
    }
    pub(super) fn title(self)->&'static str {
        match self {
            Self::Conditions=>"Glossary: conditions, wounds and gauges",Self::Stats=>"Glossary: stats",Self::Words=>"Glossary: the rules' words",
            Self::Lore=>"Glossary: traits, careers and kinds of fact",Self::Fight=>"Glossary: techniques, gear and creatures of the fight",
            Self::Places=>"Places no one has been to",
        }
    }
    /// Whether the part is too long to read as one sheet: its own sheet is then its first screen, and its terms are listed whole
    /// in the sheet that `Ref::Listing` opens.
    pub(super) fn has_listing(self)->bool {matches!(self,Self::Conditions|Self::Lore|Self::Fight)}
    /// The sheet its terms are folded into.
    pub(super) fn folded_under(self)->Ref {if self.has_listing() {Ref::Listing(self)} else {Ref::Index(self)}}
    fn lede(self)->&'static str {
        match self {
            Self::Conditions=>"What the fight rules call a state a combatant can be in, a hurt it can carry and a pool it spends, with what each does.",
            Self::Stats=>"The figures a person and a fighter are made of, and what moves each.",
            Self::Words=>"The words the rules use, and what each one means in a fight and out of it.",
            Self::Lore=>"What a person can be: their gifts and flaws, their careers and backgrounds, and the kinds of fact they can hold.",
            Self::Fight=>"The techniques, gear and creatures of the fight rules that belong to no one sheet.",
            // The places no one has been to open on a line that counts them, and never come here.
            Self::Places=>unreachable!("the sheet of places no one has been to opens on its own line"),
        }
    }
}

impl Ctx<'_> {
    /// The sheet a term's explanation is folded into: its weapon family, creature or item where it
    /// has one, else the glossary. Nothing for a term that is a sheet of its own (a weapon family, a technique only a family grants).
    pub(super) fn fold_parent(&self,term:Term)->Option<Ref> {
        let (pack,links)=(self.pack(),&self.saved.world.links);
        // The rules of a creature, a piece of gear or a draught are a sheet of their own, which its world sheet links to and
        // under which every term of its fight is kept; each exists only where the world has the thing to link from.
        let creature=|species:SpeciesId|->Option<Ref> {
            let is_met=links.monsters.iter().position(|mirrored|*mirrored==Some(species)).map(|at|MonsterId(u16::try_from(at).expect("a monster fits"))).is_some_and(|monster|self.reached_monster(monster))
                ||links.bosses.iter().position(|mapping|mapping.is_some_and(|mapping|pack.bridge.as_ref().is_some_and(|bridge|bridge.bosses[usize::from(mapping)].species==species))).map(|at|BossId(u16::try_from(at).expect("a boss fits"))).is_some_and(|boss|self.reached_boss(boss));
            is_met.then_some(Ref::Term(Term::Rule(Rule::Species(species))))
        };
        let carrier=|species:&dyn Fn(&a2_battle::pack::SpeciesDef)->bool|pack.species.iter().position(species).and_then(|at|creature(SpeciesId(u16::try_from(at).expect("a species fits"))));
        let worn=|piece:EquipmentId|links.equipment.iter().any(|mirrored|*mirrored==Some(piece));
        let drunk=|drink:ItemRef|links.consumables.iter().any(|mirrored|*mirrored==Some(drink));
        let equipment=|piece:EquipmentId|->Option<Ref> {
            if pack.equipment[piece.index()].natural {carrier(&|species|species.equipment.contains(&piece))} else {worn(piece).then_some(Ref::Term(Term::Rule(Rule::Equipment(piece))))}
        };
        // A technique a weapon family grants has no owner but the family. Its family's own sheet is a short ladder of them, so
        // each card is kept with the weapon type, whose rules sheet the ladder links to.
        let granted=|id:AbilityId|->Option<Ref> {
            let family=pack.families.iter().position(|family|family.abilities.contains(&id))?;
            links.family_types.get(family).copied().flatten().map(|kind|Ref::Term(Term::WeaponType(kind)))
        };
        let ability=|id:AbilityId|->Option<Ref> {
            pack.equipment.iter().position(|piece|piece.abilities.contains(&id)).and_then(|at|equipment(EquipmentId(u16::try_from(at).expect("equipment fits"))))
                .or_else(||carrier(&|species|species.abilities.contains(&id)))
                .or_else(||granted(id))
                .or_else(||pack.items.iter().position(|piece|piece.ability==Some(id)).map(|at|ItemRef(u16::try_from(at).expect("an item fits"))).filter(|drink|drunk(*drink)).map(|drink|Ref::Term(Term::Consumable(drink))))
        };
        let kept_alone=|id:AbilityId|ability(id).is_some_and(|parent|Some(parent)==granted(id)||matches!(parent,Ref::Term(Term::Consumable(_))));
        let parent=match term {
            Term::Rule(Rule::Family(_))|Term::WeaponType(_)=>return None,
            Term::Rule(Rule::Species(species))=>{if creature(species).is_some() {return None;} None},
            Term::Rule(Rule::Equipment(piece)) if !pack.equipment[piece.index()].natural&&worn(piece)=>return None,
            Term::Consumable(drink) if drunk(drink)=>return None,
            Term::Rule(Rule::Prosthetic(made)) if links.prosthetics.iter().any(|mirrored|*mirrored==Some(made))=>return None,
            // What only a weapon family grants, or every draught shares, is a sheet of its own: the sheet of the weapon type or of
            // the draught links to it and keeps no card of it. A move a kind of combatant carries is one too, a clock of what its
            // opponent can read.
            Term::Rule(Rule::Ability(id)) if kept_alone(id)=>return None,
            Term::Rule(Rule::Ability(id))=>match ability(id) {Some(Ref::Term(Term::Rule(Rule::Species(_))))=>return None,kept=>kept},
            Term::Rule(Rule::Cue(cue))=>{
                let shown=pack.abilities.iter().position(|ability|ability.telegraph.iter().any(|tell|tell.cue==cue)).map(|at|AbilityId(u16::try_from(at).expect("an ability fits")));
                match shown.map(|id|(id,ability(id))) {
                    Some((id,_)) if kept_alone(id)=>return None,
                    Some((id,Some(Ref::Term(Term::Rule(Rule::Species(_))))))=>Some(Ref::Term(Term::Rule(Rule::Ability(id)))),
                    Some((_,kept))=>kept,
                    None=>None,
                }
            },
            Term::Rule(Rule::Equipment(piece))=>equipment(piece),
            // A doctrine and a body plan are sheets of their own, whoever fights by them; a part is drawn in its body's.
            Term::Doctrine(_)|Term::Body(_)=>return None,
            Term::Rule(Rule::Part {body,..})=>Some(Ref::Term(Term::Body(body))),
            _=>None,
        };
        parent.or_else(||Some(match term.kind() {
            "status"|"wound"|"gauge"|"channel"|"part"=>IndexPart::Conditions,
            "stat"=>IndexPart::Stats,
            "rule"|"word"=>IndexPart::Words,
            "lore"=>IndexPart::Lore,
            _=>IndexPart::Fight,
        }.folded_under()))
    }

    /// Whether the sheet a term is kept under draws the term itself, so there is no block of it to fold in and a
    /// mention only opens that sheet: a part is a row of its body plan's tree, a creature's natural weapon a row of
    /// its kind's armor and weapons.
    pub(super) fn drawn_in(target:Ref,parent:Ref)->bool {
        matches!((target,parent),
            (Ref::Term(Term::Rule(Rule::Part {..})),Ref::Term(Term::Body(_)))|(Ref::Term(Term::Rule(Rule::Equipment(_))),Ref::Term(Term::Rule(Rule::Species(_)))))
    }

    /// The sheet a thing is folded into: for a term of the rules, where it belongs; for a place, the index of places no one
    /// has been to.
    pub(super) fn fold_parent_of(&self,target:Ref)->Option<Ref> {
        match target {
            Ref::Term(term)=>self.fold_parent(term),
            Ref::Location(place) if self.unvisited(place)=>Some(Ref::Index(IndexPart::Places)),
            _=>None,
        }
    }

    /// A part of the index: its opening line, and then what is folded into it. The places no one has been to are not folded:
    /// they are set down by the level they are hunted at and what kind of place they are.
    pub(super) fn index_entry(&self,part:IndexPart)->Entry {
        let body=match part {
            IndexPart::Places=>self.unvisited_matrix(),
            _=>self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"lede",said=>html(super::escape(part.lede()))}]}),
        };
        Entry {kind:"glossary",eyebrow:"Glossary".into(),title:part.title().into(),tip:String::new(),body,attrs:self.data("size","sheet")}
    }

    /// The places on the floors this tab has reached that no one has been to.
    pub(super) fn unvisited_places(&self)->Vec<&a2_content::LocationDef> {
        self.saved.content.locations.iter().filter(|place|self.reached_location(place.id)&&self.unvisited(place.id)).collect()
    }

    /// The places no one has been to: a row for each level they are hunted at, from the least, and a column for each kind of place.
    /// A place that is hunted across several levels stands at the first, with its span. Each name carries its description in its
    /// tooltip and opens nothing more: nobody has been there, so there is no more to tell. A level with no place in it has no row.
    fn unvisited_matrix(&self)->String {
        use a2_content::LocationKind::{Boss,Field,Labyrinth,Town,Village};
        const KINDS:[a2_content::LocationKind;5]=[Town,Village,Field,Labyrinth,Boss];
        let places=self.unvisited_places();
        // A cell's names: a labyrinth's deeper levels stand with the labyrinth they belong to, each as "Level 2".
        let name_of=|place:&a2_content::LocationDef|super::proper_name(&place.name);
        let mut levels:std::collections::BTreeMap<u16,[Vec<(&a2_content::LocationDef,Vec<String>)>;5]>=std::collections::BTreeMap::new();
        for place in &places {
            let column=KINDS.iter().position(|kind|*kind==place.kind).expect("a place has one of the five kinds");
            let cell=&mut levels.entry(place.level_min).or_default()[column];
            let deeper=name_of(place).rsplit_once(" Level ").filter(|(_,number)|!number.is_empty()&&number.bytes().all(|digit|digit.is_ascii_digit())).map(|(base,number)|(base.to_owned(),number.to_owned()));
            match deeper.and_then(|(base,number)|cell.iter().position(|(first,_)|name_of(first)==base).map(|at|(at,number))) {
                Some((at,number))=>cell[at].1.push(self.mention_as(Ref::Location(place.id),&format!("Level\u{a0}{number}"))),
                None=>cell.push((place,Vec::new())),
            }
        }
        let levels:std::collections::BTreeMap<u16,Vec<Vec<minijinja::Value>>>=levels.into_iter().map(|(level,cells)|(level,cells.into_iter().map(|cell|cell.into_iter().map(|(place,deeper)|{
            let span=(place.level_max>place.level_min).then(||format!("{}–{}",place.level_min,place.level_max));
            context! {name=>html(self.mention(Ref::Location(place.id))),span,levels=>deeper.into_iter().map(html).collect::<Vec<_>>()}
        }).collect()).collect())).collect();
        let said=format!("{} on the floors reached that nobody has stood in yet, by the level they are hunted at.",super::works::plural(i64::try_from(places.len()).expect("a count fits"),"place","places"));
        self.assets.render("places-matrix.html",context! {
            said,
            kinds=>KINDS.iter().map(|kind|super::proper_name(&super::codex::place_name(*kind))).collect::<Vec<_>>(),
            rows=>levels.into_iter().map(|(level,cells)|context! {level,cells}).collect::<Vec<_>>(),
        })
    }

    /// Every entry of a long part of the glossary, whole: the sheet its terms are folded into, which its own sheet opens.
    pub(super) fn listing_entry(&self,part:IndexPart)->Entry {
        let body=self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"lede",said=>html(super::escape(part.lede()))}]});
        Entry {kind:"glossary",eyebrow:"Glossary · every entry".into(),title:part.title().into(),tip:String::new(),body,attrs:self.data("size","sheet")}
    }

    /// The terms folded into one sheet, as the blocks that end it.
    pub(super) fn folded_section(&self,parent:Ref,mut folds:Vec<Fold>)->String {
        if matches!(parent,Ref::Index(_)|Ref::Listing(_)) {return self.glossary_entries(folds);}
        folds.sort_by(|a,b|(&a.eyebrow,&a.title,&a.key).cmp(&(&b.eyebrow,&b.title,&b.key)));
        let mut groups:Vec<(String,Vec<Fold>)>=Vec::new();
        for fold in folds {
            match groups.last_mut().filter(|(eyebrow,_)|*eyebrow==fold.eyebrow) {Some((_,held))=>held.push(fold),None=>groups.push((fold.eyebrow.clone(),vec![fold]))}
        }
        self.assets.render("folded.html",context! {
            groups=>groups.into_iter().map(|(eyebrow,folds)|context! {eyebrow,folds=>folds.into_iter().map(|fold|context! {key=>fold.key,title=>fold.title,body=>html(fold.body)}).collect::<Vec<_>>()}).collect::<Vec<_>>(),
        })
    }

    /// A glossary's terms in full, one after another and not grouped: each a name, what kind of term it is and its gist, then
    /// its facts. A glossary is exhaustive, so nothing is left out and nothing is set apart by kind.
    fn glossary_entries(&self,mut folds:Vec<Fold>)->String {
        folds.sort_by_cached_key(|fold|(fold.title.to_lowercase(),fold.key.clone()));
        let entries:Vec<Value>=folds.into_iter().map(|fold|{
            // Its opening line stands beside its name: the sheet's own where that names something, else the tooltip's words.
            let (gist,rest)=match fold.body.trim_start().strip_prefix("<p class=\"lede\">").and_then(|rest|rest.split_once("</p>")) {
                Some((lede,after))=>(lede.to_owned(),after.to_owned()),
                None=>(super::escape(&fold.tip),fold.body.clone()),
            };
            context! {key=>fold.key,title=>fold.title,kind=>fold.eyebrow.to_lowercase(),gist=>html(gist),body=>html(rest),tone=>fold.row.as_ref().map_or("",|row|super::codex::tone(row.term))}
        }).collect();
        self.assets.render("glossary-list.html",context! {entries,finder=>"Search the glossary"})
    }

    /// The first screen of a long part of the glossary: the one rule that holds for every entry, the kinds of entry it holds, the
    /// first few entries one to a line, and the link that opens them all. Entries that repeat, as the four eyes of a spider do, are one.
    pub(super) fn glossary_overview(&self,part:IndexPart,mut folds:Vec<Fold>)->String {
        folds.sort_by(|a,b|(&a.eyebrow,&a.title,&a.key).cmp(&(&b.eyebrow,&b.title,&b.key)));
        let mut kinds:Vec<(&str,&str)>=Vec::new();
        for fold in &folds {if kinds.last().is_none_or(|(eyebrow,_)|*eyebrow!=fold.eyebrow) {kinds.push((&fold.eyebrow,&fold.key));}}
        let name_of=|fold:&Fold|match &fold.row {Some(row)=>self.mention_as(Ref::Term(row.term),&fold.title),None=>super::escape(&fold.title)};
        let mut groups:Vec<(String,Vec<Value>)>=Vec::new();
        let (mut at,mut rows)=(0,0);
        while rows<FIRST_SCREEN&&at<folds.len() {
            let fold=&folds[at];
            let repeat=|other:&Fold|other.eyebrow==fold.eyebrow&&match (&fold.row,&other.row) {(Some(a),Some(b))=>a.figures==b.figures&&a.note==b.note,_=>false}
                &&numbered(&other.title).is_some_and(|base|numbered(&fold.title).is_some_and(|first|first==base));
            let times=1+folds[at+1..].iter().take_while(|other|repeat(other)).count();
            let row=fold.row.as_ref();
            let (title,note)=if times>1 {
                let base=numbered(&fold.title).expect("a repeated entry is numbered");
                let note=row.map_or(String::new(),|row|if row.note.contains("gives") {format!("{} each",row.note)} else {row.note.clone()});
                (format!("{base} ×{times}"),note)
            } else {(fold.title.clone(),row.map_or_else(||super::escape(&fold.tip),|row|row.note.clone()))};
            let name=if times>1 {super::escape(&title)} else {name_of(fold)};
            if groups.last().is_none_or(|(eyebrow,_)|*eyebrow!=fold.eyebrow) {groups.push((fold.eyebrow.clone(),Vec::new()));}
            groups.last_mut().expect("a group was just made").1.push(context! {name=>html(name),note=>html(note),figures=>html(row.map_or(String::new(),|row|row.figures.clone()))});
            at+=times;rows+=1;
        }
        let more=folds.len()-at;
        self.assets.render("glossary-overview.html",context! {
            rule=>html(self.glossary_rule(part,folds.iter().any(|fold|matches!(fold.row,Some(GlossaryRow {term:Term::Rule(Rule::Part {..}),..}))))),
            kinds=>kinds.iter().map(|(eyebrow,key)|context! {said=>*eyebrow,link=>html(self.assets.render_inline("term-mention.html",&[("key",key),("attrs",""),("label",&super::escape(eyebrow))]))}).collect::<Vec<_>>(),
            groups=>groups.into_iter().map(|(eyebrow,rows)|context! {eyebrow,rows}).collect::<Vec<_>>(),
            rest=>(more>0).then(||context! {said=>format!("and {} more {}",super::grouped(u64::try_from(more).expect("a count fits")),if more==1 {"entry"} else {"entries"}),key=>self.key(Ref::Listing(part))}),
        })
    }

    /// What is true of every entry of a part, said once above them: nothing where there is nothing to say.
    fn glossary_rule(&self,part:IndexPart,parts_listed:bool)->String {
        match part {
            IndexPart::Conditions=>{
                let bodies=&self.pack().bodies;
                let (wounded,crippled)=(bodies.first().map(|plan|plan.wounded_at),bodies.first().map(|plan|plan.crippled_at));
                match (wounded,crippled) {
                    (Some(wounded),Some(crippled)) if bodies.iter().all(|plan|plan.wounded_at==wounded&&plan.crippled_at==crippled)=>
                        format!("Every body part is wounded at {} of its integrity lost and crippled at {}.{}",a2_analysis::scales::percent(i64::from(wounded)),a2_analysis::scales::percent(i64::from(crippled)),
                            if parts_listed {" Parts that repeat are one entry on this screen."} else {""}),
                    _=>String::new(),
                }
            },
            IndexPart::Fight=>{
                let stamina=self.pack().core.stamina.map_or_else(||"stamina".to_owned(),|gauge|self.mention_as(Rule::Gauge(gauge),"stamina"));
                format!("Every action is told as: ticks of startup and recovery, a cooldown, a {stamina} cost. A skill is a named technique or one with a cooldown; a signature is a creature's heavy blow.")
            },
            IndexPart::Lore=>{
                let costs=a2_content::LEVEL_COST.iter().map(i32::to_string).collect::<Vec<_>>();
                let (last,rest)=costs.split_last().expect("a trait has levels");
                format!("A trait comes at level I to V and costs {} or {last} sheet points; its effect is per level. Entries give what it does and how many of the {} hold it.",rest.join(", "),self.saved.world.players.len())
            },
            IndexPart::Stats|IndexPart::Words|IndexPart::Places=>String::new(),
        }
    }
}

/// The name of a part or a repeat that is only numbered: "Eye" of "Eye 3".
fn numbered(title:&str)->Option<&str> {
    let (base,number)=title.rsplit_once(' ')?;
    (!base.is_empty()&&!number.is_empty()&&number.bytes().all(|digit|digit.is_ascii_digit())).then_some(base)
}
