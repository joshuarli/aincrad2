//! A fact in words: what it is of, and what a value of it says. One place, so that a
//! belief reads the same on a why, a death, a fact's own sheet and a person's.
use a2_base::ids::{BossId,CareerId,GroupId,ItemKindId,LocationId,MonsterId,PatternId,PlayerId,SkillId};
use a2_content::FactType;
use a2_sim::state::FactKey;
use super::codex::Term;
use super::sheets::{Ctx,Ref};
use super::{escape,proper_name,readable};

/// One argument or value of a fact as its type says to read it: something the page has a
/// sheet for, or plain words.
enum Part {Thing(Ref),Words(String)}

impl Ctx<'_> {
    fn fact_part(&self,of:FactType,raw:i64)->Option<Part> {
        let content=&self.saved.content;
        let index=usize::try_from(raw).ok();
        let id=u16::try_from(raw).ok();
        let within=|len:usize|id.filter(|id|usize::from(*id)<len);
        Some(match of {
            FactType::Location=>Part::Thing(Ref::Location(LocationId(within(content.locations.len())?))),
            FactType::Boss=>Part::Thing(Ref::Boss(BossId(within(content.bosses.len())?))),
            FactType::Monster=>Part::Thing(Ref::Monster(MonsterId(within(content.monsters.len())?))),
            FactType::Item=>Part::Thing(Ref::Kind(ItemKindId(within(content.items.len())?))),
            FactType::Player=>Part::Thing(Ref::Player(PlayerId(u32::try_from(raw).ok().filter(|id|(*id as usize)<self.saved.world.players.len())?))),
            FactType::Skill=>Part::Thing(Ref::Term(Term::Skill(SkillId(within(content.skills.len())?)))),
            FactType::Occupation=>Part::Thing(Ref::Term(Term::Career(CareerId(within(content.careers.len())?)))),
            FactType::Pattern=>Part::Thing(Ref::Term(Term::Pattern(PatternId(within(content.patterns.len())?)))),
            FactType::Water=>Part::Words(proper_name(&content.waters.get(index?)?.name)),
            FactType::Chest=>Part::Words(proper_name(&content.chests.get(index?)?.name)),
            FactType::Dwelling=>Part::Words(proper_name(&content.dwellings.get(index?)?.name)),
            FactType::Quest=>Part::Words(readable(&content.quests.get(index?)?.name)),
            // A trap or a hidden room is named by what it is and where, never by its number.
            FactType::Trap=>{let trap=content.traps.get(index?)?;Part::Words(format!("the {} at {}",a2_analysis::expeditions::trap_words(content,i32::try_from(raw).ok()?),self.label(Ref::Location(trap.location))))},
            FactType::Room=>{let room=content.hidden_rooms.get(index?)?;Part::Words(format!("the {} at {}",a2_analysis::expeditions::room_words(content,i32::try_from(raw).ok()?),self.label(Ref::Location(room.location))))},
            FactType::Stock=>Part::Words(a2_base::Stock::ALL.get(index?)?.name().to_owned()),
            FactType::Phase=>Part::Words(format!("phase {raw}")),
            FactType::Bool=>Part::Words(if raw!=0 {"so".into()} else {"not so".into()}),
            FactType::Level=>Part::Words(format!("level {raw}")),
            FactType::Minutes=>Part::Words(format!("{raw} minutes")),
            FactType::Col=>Part::Words(format!("{raw} col")),
            // A deed and a small wonder are said in the pack's own words for them, without the sentence's full stop.
            FactType::Deed=>Part::Words(content.deeds.get(index?)?.describe.trim_end_matches('.').to_owned()),
            FactType::Group=>Part::Thing(Ref::Group(GroupId(u32::try_from(raw).ok().filter(|id|(*id as usize)<self.saved.world.groups.len())?))),
            FactType::Moment=>Part::Words(content.moments.get(index?)?.title.clone()),
            FactType::Time=>Part::Words(format!("day {}",a2_base::SimTime(u32::try_from(raw).ok()?).day())),
            _=>Part::Words(raw.to_string()),
        })
    }
    fn linked(&self,part:Part)->String {match part {Part::Thing(thing)=>self.mention(thing),Part::Words(words)=>escape(&words)}}
    fn plain(&self,part:Part)->String {match part {Part::Thing(thing)=>self.label(thing),Part::Words(words)=>words}}
    /// What a fact is of, in the telling pack's words for its kind ("the way to Hidden Hollow"), with what it is about linked
    /// where the page has a sheet for it. The plain history and the chronicle's linked form say it the same way.
    pub(super) fn fact_said(&self,key:FactKey)->String {
        self.saved.world.fact_words_by(key,escape,|of,raw,plain|match self.fact_part(of,i64::from(raw)) {
            Some(Part::Thing(thing))=>self.mention(thing),
            _=>escape(plain),
        })
    }
    /// A chronicle's noun phrase comes from its telling template. Its argument links
    /// use the world's words so removing markup preserves the plain sentence exactly.
    pub(super) fn promise_told(&self,id:a2_base::ids::CommitmentId)->String {
        let world=&self.saved.world;
        let kinds=world.standing.commitments.get(id.index()).map_or_else(Vec::new,|promise|self.promised_kinds(&promise.proposal));
        world.promise_words_by(id,|name,words|if matches!(name,"dish"|"give"|"want"|"made"|"materials"|"payment"|"item") {self.kinds_linked(&words,&kinds)} else {escape(&words)})
    }
    /// Every kind of thing a promise names: what changes hands, what is made and what is eaten.
    fn promised_kinds(&self,proposal:&a2_protocol::Proposal)->Vec<ItemKindId> {
        use a2_protocol::{Good,Proposal};
        let held=|item:a2_base::ids::ItemId|self.saved.world.items[item.index()].kind;
        let made=|recipe:a2_base::ids::RecipeId|match self.saved.content.recipes[recipe.index()].makes {a2_content::Made::Item(kind)=>Some(kind),_=>None};
        let goods=|bundle:&a2_protocol::Bundle|bundle.goods.iter().filter_map(|good|match good {Good::Items {kind,..}|Good::Graded {kind,..}=>Some(*kind),Good::Item {item}=>Some(held(*item)),_=>None}).collect::<Vec<_>>();
        match proposal {
            Proposal::Exchange {give,want,..}=>[goods(give),goods(want)].concat(),
            Proposal::Commission {recipe,materials,payment,..}=>[made(*recipe).into_iter().collect(),goods(materials),goods(payment)].concat(),
            Proposal::Escort {payment,..}=>goods(payment),
            Proposal::Lesson {recipe,..}=>made(*recipe).into_iter().collect(),
            Proposal::Loan {item,..}=>vec![held(*item)],
            Proposal::Meal {dish,..}=>vec![*dish],
            _=>Vec::new(),
        }
    }
    /// Plain words with each of `kinds` linked where it is named, the longer name before one inside it.
    fn kinds_linked(&self,words:&str,kinds:&[ItemKindId])->String {
        let mut names:Vec<(&str,ItemKindId)>=kinds.iter().map(|kind|(self.saved.content.items[kind.index()].name.as_str(),*kind)).filter(|(name,_)|!name.is_empty()).collect();
        names.sort_by_key(|(name,kind)|(std::cmp::Reverse(name.len()),*kind));
        let (mut out,mut rest)=(String::new(),words);
        while let Some((at,name,kind))=names.iter().filter_map(|(name,kind)|rest.find(name).map(|at|(at,*name,*kind))).min_by_key(|(at,name,_)|(*at,std::cmp::Reverse(name.len()))) {
            out.push_str(&escape(&rest[..at]));out.push_str(&self.mention_as(Ref::Kind(kind),name));rest=&rest[at+name.len()..];
        }
        out+&escape(rest)
    }
    pub(super) fn fact_told(&self,key:FactKey)->String {
        let world=&self.saved.world;let def=&self.saved.content.facts[key.kind.index()];
        let template=format!("fact-{}",def.name);
        if world.told_word(&template).is_none() {return escape(&world.fact_words(key));}
        let about:Vec<String>=def.args.iter().zip([key.a,key.b]).map(|(of,raw)|{
            let words=of.domain().and_then(|domain|i32::try_from(raw).ok().and_then(|id|world.domain_words(domain,id))).unwrap_or_else(||raw.to_string());
            match self.fact_part(*of,i64::from(raw)) {Some(Part::Thing(thing))=>self.mention_as(thing,&words),_=>escape(&words)}
        }).collect();
        self.say_html(&template,&[("{a}",about.first().cloned().unwrap_or_default()),("{b}",about.get(1).cloned().unwrap_or_default())])
    }
    /// The same as plain words, for a title or a link's own name.
    pub(super) fn fact_name(&self,key:FactKey)->String {
        self.saved.world.fact_words_by(key,str::to_owned,|of,raw,plain|match self.fact_part(of,i64::from(raw)) {
            Some(Part::Thing(thing))=>self.label(thing),
            _=>plain.to_owned(),
        })
    }
    /// The same value as plain words, for a tooltip.
    pub(super) fn fact_value_name(&self,key:FactKey,value:i32)->String {
        match self.fact_part(self.saved.content.facts[key.kind.index()].value,i64::from(value)) {Some(part)=>self.plain(part),None=>value.to_string()}
    }
    /// What one value of a fact says ("level 5", "so", a place).
    pub(super) fn fact_value(&self,key:FactKey,value:i32)->String {
        match self.fact_part(self.saved.content.facts[key.kind.index()].value,i64::from(value)) {Some(part)=>self.linked(part),None=>value.to_string()}
    }
}
