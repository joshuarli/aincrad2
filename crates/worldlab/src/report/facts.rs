//! A fact in words: what it is of, and what a value of it says. One place, so that a
//! belief reads the same on a why, a death, a fact's own sheet and a person's.
use a2_base::ids::{BossId,CareerId,ItemKindId,LocationId,MonsterId,PatternId,PlayerId,SkillId};
use a2_content::FactType;
use a2_sim::state::FactKey;
use super::codex::Term;
use super::sheets::{Ctx,Ref};
use super::{escape,proper_name,readable};

impl Ctx<'_> {
    /// One argument or value of a fact as its type says to read it: a link where the page
    /// has a sheet for the thing, its name where it has none, and the figure otherwise.
    fn fact_part(&self,of:FactType,raw:i64)->Option<String> {
        let content=&self.saved.content;
        let index=usize::try_from(raw).ok();
        let id=u16::try_from(raw).ok();
        Some(match of {
            FactType::Location=>self.mention(Ref::Location(LocationId(id.filter(|id|usize::from(*id)<content.locations.len())?))),
            FactType::Boss=>self.mention(Ref::Boss(BossId(id.filter(|id|usize::from(*id)<content.bosses.len())?))),
            FactType::Monster=>self.mention(Ref::Monster(MonsterId(id.filter(|id|usize::from(*id)<content.monsters.len())?))),
            FactType::Item=>self.mention(Ref::Kind(ItemKindId(id.filter(|id|usize::from(*id)<content.items.len())?))),
            FactType::Player=>self.mention(Ref::Player(PlayerId(u32::try_from(raw).ok().filter(|id|(*id as usize)<self.saved.world.players.len())?))),
            FactType::Skill=>self.mention(Term::Skill(SkillId(id.filter(|id|usize::from(*id)<content.skills.len())?))),
            FactType::Occupation=>self.mention(Term::Career(CareerId(id.filter(|id|usize::from(*id)<content.careers.len())?))),
            FactType::Pattern=>self.mention(Term::Pattern(PatternId(id.filter(|id|usize::from(*id)<content.patterns.len())?))),
            FactType::Water=>escape(&proper_name(&content.waters.get(index?)?.name)),
            FactType::Chest=>escape(&proper_name(&content.chests.get(index?)?.name)),
            FactType::Dwelling=>escape(&proper_name(&content.dwellings.get(index?)?.name)),
            FactType::Quest=>escape(&readable(&content.quests.get(index?)?.name)),
            FactType::Phase=>format!("phase {raw}"),
            FactType::Bool=>if raw!=0 {"so".into()} else {"not so".into()},
            FactType::Level=>format!("level {raw}"),
            FactType::Minutes=>format!("{raw} minutes"),
            FactType::Col=>format!("{raw} col"),
            FactType::Time=>format!("day {}",a2_base::SimTime(u32::try_from(raw).ok()?).day()),
            _=>raw.to_string(),
        })
    }
    /// What a fact is of: its kind, as a term, and whatever it is about ("zone danger of West Field").
    pub(super) fn fact_said(&self,key:FactKey)->String {
        let def=&self.saved.content.facts[key.kind.index()];
        let about:Vec<String>=def.args.iter().zip([key.a,key.b]).filter_map(|(of,raw)|self.fact_part(*of,i64::from(raw))).collect();
        let kind=self.mention(Term::Fact(key.kind));
        if about.is_empty() {kind} else {format!("{kind} of {}",about.join(", "))}
    }
    /// What one value of a fact says ("level 5", "so", a place).
    pub(super) fn fact_value(&self,key:FactKey,value:i32)->String {
        self.fact_part(self.saved.content.facts[key.kind.index()].value,i64::from(value)).unwrap_or_else(||value.to_string())
    }
}
