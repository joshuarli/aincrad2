//! Institutions require authored costs and explicit level limits.
use super::*;
use a2_content::guilds::*;
pub(super) fn owns(category:&str)->bool {category=="guilds"}
fn whole<T:TryFrom<i64>>(source:&SourceNode,node:&crate::kdl::Node,key:&str)->Result<T> {
    let rows:Vec<_>=children(node).iter().filter(|child|child.name()==key).collect();
    if rows.len()!=1||rows[0].entries().len()!=1||rows[0].children().is_some(){return Err(source.error(format!("{key} requires one integer")));}
    integer(rows[0],0).and_then(|value|T::try_from(value).ok()).ok_or_else(||source.error(format!("invalid {key}")))
}
pub(super) fn compile(source:&SourceNode,pack:&mut Content)->Result<()> {
    let node=&source.node;
    if !node.entries().is_empty(){return Err(source.error("guilds takes no name"));}
    check_fields(source,node,&["dismissal-cost","registration-members","registration-fame","registration-fee","probation-days","mess-minute","aim-weight","member-weight","standing-benefit","standing-cost","grievance-weight","leave-standing","meeting-minutes","backing-threshold","prestige-shelter-penalty","pool-capacity","level","work","standard"],&["level","work","standard"])?;
    let mut rules=GuildRules {dismissal_cost:whole(source,node,"dismissal-cost")?,registration_members:whole(source,node,"registration-members")?,registration_fame:whole(source,node,"registration-fame")?,registration_fee:whole(source,node,"registration-fee")?,probation_days:whole(source,node,"probation-days")?,mess_minute:whole(source,node,"mess-minute")?,aim_weight:whole(source,node,"aim-weight")?,member_weight:whole(source,node,"member-weight")?,standing_benefit:whole(source,node,"standing-benefit")?,standing_cost:whole(source,node,"standing-cost")?,grievance_weight:whole(source,node,"grievance-weight")?,leave_standing:whole(source,node,"leave-standing")?,meeting_minutes:whole(source,node,"meeting-minutes")?,backing_threshold:whole(source,node,"backing-threshold")?,prestige_shelter_penalty:whole(source,node,"prestige-shelter-penalty")?,pool_capacity:whole(source,node,"pool-capacity")?,levels:Vec::new(),works:Vec::new(),standards:Vec::new()};
    for row in children(node) {
        match row.name() {
            "level"=>{
                check_fields(source,row,&["members","officers","standards","works","prestige","fee","weekly"],&[])?;
                let level=i64::try_from(rules.levels.len()).map_err(|_|source.error("too many guild levels"))?;
                if integer(row,0)!=Some(level)||row.entries().len()!=1 {return Err(source.error("guild levels are dense from zero"));}
                rules.levels.push(GuildLevel {members:whole(source,row,"members")?,officers:whole(source,row,"officers")?,standards:whole(source,row,"standards")?,works:whole(source,row,"works")?,prestige:whole(source,row,"prestige")?,fee:whole(source,row,"fee")?,weekly:whole(source,row,"weekly")?});
            },
            "work"=>{
                check_fields(source,row,&["cost","upkeep","effect","station"],&[])?;
                let name=string(row,0).filter(|_|row.entries().len()==1).ok_or_else(||source.error("a work needs a name"))?.to_owned();
                let station=text(row,"station").map(|name|a2_base::Station::parse(&name).ok_or_else(||source.error("unknown guild work station"))).transpose()?;
                rules.works.push(GuildWorkDef {name,cost:whole(source,row,"cost")?,upkeep:whole(source,row,"upkeep")?,effect:whole(source,row,"effect")?,station});
            },
            "standard"=>{
                check_fields(source,row,&["cost","cooldown-days","effect","condition"],&[])?;
                let name=string(row,0).filter(|_|row.entries().len()==1).ok_or_else(||source.error("a standard needs a name"))?.to_owned();
                let condition=text(row,"condition").map(|name|pack.conditions.iter().find(|def|def.name==name).map(|def|def.id).ok_or_else(||source.error("unknown guild standard condition"))).transpose()?;
                rules.standards.push(GuildStandardDef {name,cost:whole(source,row,"cost")?,cooldown_days:whole(source,row,"cooldown-days")?,effect:whole(source,row,"effect")?,condition});
            },_=>{},
        }
    }
    pack.guilds=rules;Ok(())
}
pub(super) fn validate(nodes:&[SourceNode],pack:&Content)->Result<()> {
    if let Some(second)=nodes.iter().filter(|source|owns(source.category())).nth(1){return Err(second.error("a pack has one guilds block"));}
    let Some(source)=nodes.iter().find(|source|owns(source.category())) else{return Ok(());};
    let rules=&pack.guilds;
    let work_names=["mess","dormitory","bathhouse","infirmary","forge","workshop","kitchen","still-room","library","yard","vault","war-room","memorial","trophy-hall","cellar","soup-kitchen"];
    let standard_names=["shield-wall","switch-drill","no-one-left-behind","scouts-eyes","one-voice","quartermaster","iron-discipline","fellowship","hunters","long-road","open-hand","blood-oath"];
    if rules.levels.len()!=6||rules.levels.iter().enumerate().any(|(level,row)|row.members==0||row.members>48||row.officers>6||row.standards>5||row.works>10||level==0&&(row.members!=6||row.officers!=0||row.standards!=0||row.works!=0))||rules.levels.windows(2).any(|rows|rows[0].members>=rows[1].members||rows[0].prestige>rows[1].prestige)||rules.registration_members<2||rules.registration_members>6||rules.pool_capacity==0||rules.pool_capacity>64||rules.meeting_minutes==0||rules.mess_minute>=1440 {return Err(source.error("invalid guild bounds"));}
    if rules.works.iter().map(|row|row.name.as_str()).collect::<Vec<_>>()!=work_names||rules.standards.iter().map(|row|row.name.as_str()).collect::<Vec<_>>()!=standard_names {return Err(source.error("guild works and standards require the domain declaration order"));}
    if rules.standards.iter().any(|row|row.cooldown_days==0)||rules.works.iter().any(|row|row.effect<=0){return Err(source.error("guild effects and standard cooldowns are positive"));}
    Ok(())
}
