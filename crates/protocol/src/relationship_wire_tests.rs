//! Reference wire examples preserve identity, consent and claim polarity.
use crate::*;
use a2_base::{Gender,Permille,Lodging};
use a2_base::ids::*;

fn fixture()->serde_json::Value {
    serde_json::from_str(include_str!("../../../tests/conformance/relationships.json")).unwrap()
}

#[test]
fn relationship_identity_and_evidence_roundtrip_without_implicit_identity() {
    let json=fixture();
    let genders:Vec<Gender>=serde_json::from_value(json["genders"].clone()).unwrap();
    assert_eq!(genders,vec![Gender::Man,Gender::Woman]);
    assert_eq!(serde_json::to_value(&genders).unwrap(),json["genders"]);
    assert!(serde_json::from_str::<Gender>("\"unknown\"").is_err());
    let present:PerceivedPlayer=serde_json::from_value(json["present"].clone()).unwrap();
    assert_eq!((present.gender,present.age,present.spouse),(Gender::Woman,22,Some(PlayerId(1))));
    assert_eq!(present.joining_party,Some(PartyId(4)));
    assert_eq!(serde_json::to_value(&present).unwrap(),json["present"]);
    let mut older=json["present"].clone();older.as_object_mut().unwrap().remove("joining_party");
    assert_eq!(serde_json::from_value::<PerceivedPlayer>(older).unwrap().joining_party,None);
    for field in ["gender","age"] {
        let mut missing=json["present"].clone();missing.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<PerceivedPlayer>(missing).is_err(),"{field}");
    }
    let romance:RomanceStatus=serde_json::from_value(json["own_identity"]["romance"].clone()).unwrap();
    assert_eq!(romance.marriage.as_ref().unwrap().other(PlayerId(1)),Some(PlayerId(2)));
    assert_eq!(romance.previous[0].ended.as_ref().unwrap().1,MarriageEnd::Death);
    assert!(!romance.evidence[0].claim);
    assert!(matches!(romance.evidence[0].source,AffairSource::Rumor {speaker:PlayerId(6),event:EventId(9)}));
    assert_eq!(serde_json::to_value(&romance).unwrap(),json["own_identity"]["romance"]);
    let me=SelfStatus {incidents:Vec::new(),impressions:Vec::new(),keeps:None,gender:genders[0],romance,nerve:Default::default(),fame_rung:FameRung::Unknown,registry:None,mark:Mark::Clear,whimsy:Default::default(),counter:None,group:None,medicine:Default::default(),id:PlayerId(1),name:"one".into(),alive:true,level:3,xp:0,xp_next:100,hp:100,hp_max:100,fatigue:0,col:100,location:LocationId(2),knowledge_sales_this_week:0,quests:Vec::new(),explored_locations:Vec::new(),weapon:None,armor:Default::default(),injuries:Vec::new(),stress:0,stress_shaken:u16::MAX,conditions:Vec::new(),habits:Vec::new(),sheet:SheetStatus {background:BackgroundId(0),age:24,comfort_food:ComfortFoodId(0),budget:0,traits:Vec::new()},raid:None,making:Default::default(),larder:Default::default(),pack:Default::default(),home:None,heir:None,leisure:Default::default(),skills:Vec::new(),inventory:Vec::new(),party:None,
        policy:Policy {potion_below:Permille::new(300),retreat_below:Permille::new(200),tavern_talk:1,share:ShareMode::Open,fights:FightMode::Habit,encounters:EncounterPolicy::AvoidStronger,lodging:Lodging::Bunk}};
    let own=serde_json::to_value(&me).unwrap();
    assert_eq!(serde_json::from_value::<SelfStatus>(own.clone()).unwrap(),me);
    for field in ["gender","romance","incidents","impressions"] {
        let mut missing=own.clone();missing.as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<SelfStatus>(missing).is_err(),"{field}");
    }
}

#[test]
fn relationship_proposals_actions_and_claim_flags_roundtrip() {
    let json=fixture();
    let proposals:Vec<Proposal>=serde_json::from_value(json["proposals"].clone()).unwrap();
    let actions:Vec<Action>=serde_json::from_value(json["actions"].clone()).unwrap();
    let acts:Vec<Act>=serde_json::from_value(json["acts"].clone()).unwrap();
    assert_eq!(serde_json::to_value(&proposals).unwrap(),json["proposals"]);
    assert_eq!(serde_json::to_value(&actions).unwrap(),json["actions"]);
    assert_eq!(serde_json::to_value(&acts).unwrap(),json["acts"]);
    assert!(matches!(proposals[0],Proposal::Date {..}));
    assert!(matches!(proposals[1],Proposal::Marriage {..}));
    assert!(matches!(proposals[2],Proposal::Intimacy {..}));
    assert!(matches!(proposals[3],Proposal::Reconcile {..}));
    assert!(matches!(acts[1],Act::TellAffair {claim:false,..}));
    assert!(matches!(acts[3],Act::AnswerAccusation {confess:false,..}));
    assert!(matches!(acts[4],Act::AnswerAccusation {confess:true,..}));
    for (index,field) in [(1,"claim"),(3,"confess")] {
        let mut missing=json["acts"][index].clone();
        missing.as_object_mut().unwrap().values_mut().next().unwrap().as_object_mut().unwrap().remove(field);
        assert!(serde_json::from_value::<Act>(missing).is_err(),"{field}");
    }
}
