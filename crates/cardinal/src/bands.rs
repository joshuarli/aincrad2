//! Terms shared by every travelling band.
use super::*;
pub(super) fn owns(category:&str)->bool {category=="bands"}
pub(super) fn compile(source:&SourceNode,pack:&mut Content)->Result<()> {
    if !source.node.entries().is_empty(){return Err(source.error("bands takes no name"));}
    check_fields(source,&source.node,&["default-loot","names","epithets","dues","store-places","invitation-affinity","leave-affinity","reserve-col"],&[])?;
    fn number<T:TryFrom<i64>>(source:&SourceNode,name:&str)->Result<T> {
        let found=children(&source.node).iter().filter(|child|child.name()==name).collect::<Vec<_>>();
        if found.len()!=1||found[0].entries().len()!=1||found[0].children().is_some(){return Err(source.error(format!("{name} requires one integer")));}
        integer(found[0],0).and_then(|value|T::try_from(value).ok()).ok_or_else(||source.error(format!("invalid {name}")))
    }
    if children(&source.node).iter().filter(|child|child.name()=="default-loot").count()!=1 {return Err(source.error("bands requires one default-loot"));}
    fn bank(source:&SourceNode,field:&str)->Result<Vec<String>> {
        let rows=children(&source.node).iter().filter(|child|child.name()==field).collect::<Vec<_>>();
        if rows.len()!=1 {return Err(source.error(format!("bands requires one {field} bank")));}
        rows[0].entries().iter().map(|entry|entry.value().as_string().filter(|word|!word.is_empty()&&entry.name().is_none()).map(str::to_owned).ok_or_else(||source.error(format!("{field} requires nonempty strings")))).collect()
    }
    let names=bank(source,"names")?;
    let epithets=bank(source,"epithets")?;
    pack.bands=BandRules {epithets,loot:a2_base::GroupLoot::parse(text(&source.node,"default-loot").as_deref().ok_or_else(||source.error("missing default-loot"))?).ok_or_else(||source.error("unknown loot policy"))?,names,dues:number(source,"dues")?,store_places:number(source,"store-places")?,invitation_affinity:number(source,"invitation-affinity")?,leave_affinity:number(source,"leave-affinity")?,reserve_col:number(source,"reserve-col")?};
    if pack.bands.names.is_empty()||pack.bands.epithets.is_empty()||pack.bands.names.len()>u16::MAX as usize||pack.bands.dues>10||pack.bands.store_places==0 {return Err(source.error("invalid band bounds"));}Ok(())
}
pub(super) fn validate(nodes:&[SourceNode],_pack:&Content)->Result<()> {
    if let Some(second)=nodes.iter().filter(|source|owns(source.category())).nth(1){return Err(second.error("a pack has one bands block"));}Ok(())
}
#[cfg(test)] mod tests {
    #[test] fn authored_band_terms_are_required_and_bounded() {
        let fixture=crate::tests::Fixture::new();
        let file=fixture.dir.join("rules/world/bands.kdl");
        let source="pack \"world\"\nbands { names \"A\" \"B\"; epithets \"of C\"; default-loot \"by-claim\"; dues 2; store-places 120; invitation-affinity 100; leave-affinity -350; reserve-col 60; }\n";
        std::fs::write(&file,source).unwrap();let pack=crate::compile(&fixture.dir).unwrap();
        assert_eq!((pack.bands.dues,pack.bands.loot,pack.bands.names.len()),(2,a2_base::GroupLoot::ByClaim,2));
        for (from,to) in [("dues 2","dues 11"),("by-claim","unknown"),("store-places 120","store-places 0"),("default-loot \"by-claim\"","default-loot \"by-claim\"; default-loot \"by-turn\"")] {
            std::fs::write(&file,source.replace(from,to)).unwrap();assert!(crate::compile(&fixture.dir).is_err(),"{to}");
        }
    }
}
