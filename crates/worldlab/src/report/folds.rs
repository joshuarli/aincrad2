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
use super::sheets::{Ctx,Entry,IndexPart,Ref};

/// One term's explanation, ready to stand in the sheet it is folded into.
#[derive(Clone)]
pub(super) struct Fold {pub(super) key:String,pub(super) title:String,pub(super) eyebrow:String,pub(super) body:String}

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
    fn lede(self)->&'static str {
        match self {
            Self::Conditions=>"What the fight rules call a state a combatant can be in, a hurt it can carry and a pool it spends, with what each does.",
            Self::Stats=>"The figures a person and a fighter are made of, and what moves each.",
            Self::Words=>"The words the rules use, and what each one means in a fight and out of it.",
            Self::Lore=>"What a person can be: their gifts and flaws, their careers and backgrounds, and the kinds of fact they can hold.",
            Self::Fight=>"The techniques, gear and creatures of the fight rules that belong to no one sheet.",
            Self::Places=>"The places of the floors reached that nobody has stood in yet: what is known of each from the world as it was made.",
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
                .or_else(||pack.items.iter().position(|piece|piece.ability==id).map(|at|ItemRef(u16::try_from(at).expect("an item fits"))).filter(|drink|drunk(*drink)).map(|drink|Ref::Term(Term::Consumable(drink))))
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
        parent.or_else(||Some(Ref::Index(match term.kind() {
            "status"|"wound"|"gauge"|"channel"|"part"=>IndexPart::Conditions,
            "stat"=>IndexPart::Stats,
            "rule"|"word"=>IndexPart::Words,
            "lore"=>IndexPart::Lore,
            _=>IndexPart::Fight,
        })))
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

    /// A part of the index: its opening line, and then what is folded into it.
    pub(super) fn index_entry(&self,part:IndexPart)->Entry {
        let body=self.assets.render("blocks.html",context! {blocks=>vec![context! {is=>"lede",said=>html(super::escape(part.lede()))}]});
        Entry {kind:"glossary",eyebrow:"Glossary".into(),title:part.title().into(),tip:String::new(),body,attrs:self.data("size","sheet")}
    }

    /// The terms folded into one sheet, as the blocks that end it.
    pub(super) fn folded_section(&self,parent:Ref,mut folds:Vec<Fold>)->String {
        folds.sort_by(|a,b|(&a.eyebrow,&a.title,&a.key).cmp(&(&b.eyebrow,&b.title,&b.key)));
        let mut groups:Vec<(String,Vec<Fold>)>=Vec::new();
        for fold in folds {
            match groups.last_mut().filter(|(eyebrow,_)|*eyebrow==fold.eyebrow) {Some((_,held))=>held.push(fold),None=>groups.push((fold.eyebrow.clone(),vec![fold]))}
        }
        let glossary=matches!(parent,Ref::Index(_));
        self.assets.render("folded.html",context! {
            glossary,
            groups=>groups.into_iter().map(|(eyebrow,folds)|context! {eyebrow,folds=>folds.into_iter().map(|fold|context! {key=>fold.key,title=>fold.title,body=>html(fold.body)}).collect::<Vec<_>>()}).collect::<Vec<_>>(),
        })
    }
}
