pub fn validate_enum_case(name: &str, wire: serde_json::Value) -> Result<(), String> {
    match name {
        "Act" => serde_json::from_value::<a2_protocol::turn::Act>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Action" => serde_json::from_value::<a2_protocol::turn::Action>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ActivityCategory" => serde_json::from_value::<a2_protocol::session::ActivityCategory>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "AffairSource" => serde_json::from_value::<a2_protocol::romance::AffairSource>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "AttackSituation" => serde_json::from_value::<a2_protocol::violence::AttackSituation>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BattleCondition" => serde_json::from_value::<a2_protocol::observation::BattleCondition>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BattleOrderKind" => serde_json::from_value::<a2_protocol::observation::BattleOrderKind>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BattleOrderScope" => serde_json::from_value::<a2_protocol::observation::BattleOrderScope>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BeliefSource" => serde_json::from_value::<a2_protocol::observation::BeliefSource>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BoundStep" => serde_json::from_value::<a2_protocol::observation::BoundStep>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BribePurpose" => serde_json::from_value::<a2_protocol::crime::BribePurpose>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BridgeErrorCategory" => serde_json::from_value::<a2_server::bridge::BridgeErrorCategory>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BridgeOperation" => serde_json::from_value::<a2_server::bridge::BridgeOperation>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "BridgePayload" => serde_json::from_value::<a2_server::bridge::BridgePayload>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Care" => serde_json::from_value::<a2_protocol::turn::Care>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "CommitmentState" => serde_json::from_value::<a2_protocol::observation::CommitmentState>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Condition" => serde_json::from_value::<a2_base::condition::Condition>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "CounterKind" => serde_json::from_value::<a2_protocol::counter::CounterKind>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "DuelTerms" => serde_json::from_value::<a2_protocol::violence::DuelTerms>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "EncounterPolicy" => serde_json::from_value::<a2_protocol::turn::EncounterPolicy>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Failure" => serde_json::from_value::<a2_protocol::turn::Failure>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "FameRung" => serde_json::from_value::<a2_protocol::observation::FameRung>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "FightMode" => serde_json::from_value::<a2_protocol::turn::FightMode>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GardenWork" => serde_json::from_value::<a2_protocol::turn::GardenWork>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GatewayResult" => validate_gateway_result(wire),
        "Gender" => serde_json::from_value::<a2_base::identity::Gender>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Gift" => serde_json::from_value::<a2_protocol::turn::Gift>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GoalOrigin" => serde_json::from_value::<a2_protocol::observation::GoalOrigin>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Good" => serde_json::from_value::<a2_protocol::turn::Good>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GroupLeaveReason" => serde_json::from_value::<a2_protocol::turn::GroupLeaveReason>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GroupLoot" => serde_json::from_value::<a2_base::lists::GroupLoot>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildAim" => serde_json::from_value::<a2_protocol::guilds::GuildAim>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildCombatOrder" => serde_json::from_value::<a2_protocol::guilds::GuildCombatOrder>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildPower" => serde_json::from_value::<a2_protocol::guilds::GuildPower>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildRank" => serde_json::from_value::<a2_protocol::guilds::GuildRank>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildRule" => serde_json::from_value::<a2_protocol::guilds::GuildRule>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildStance" => serde_json::from_value::<a2_protocol::guilds::GuildStance>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildStandard" => serde_json::from_value::<a2_protocol::guilds::GuildStandard>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "GuildWork" => serde_json::from_value::<a2_protocol::guilds::GuildWork>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "IncidentSource" => serde_json::from_value::<a2_protocol::incident::IncidentSource>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "IncidentStatus" => serde_json::from_value::<a2_protocol::incident::IncidentStatus>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "InputStage" => serde_json::from_value::<a2_protocol::session::InputStage>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Intent" => serde_json::from_value::<a2_server::Intent>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "JournalSubject" => serde_json::from_value::<a2_protocol::observation::JournalSubject>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Lodging" => serde_json::from_value::<a2_base::lists::Lodging>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Mark" => serde_json::from_value::<a2_protocol::crime::Mark>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "MarriageEnd" => serde_json::from_value::<a2_protocol::romance::MarriageEnd>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "MealMemory" => serde_json::from_value::<a2_protocol::observation::MealMemory>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "MessageContent" => serde_json::from_value::<a2_protocol::observation::MessageContent>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "NpcService" => serde_json::from_value::<a2_protocol::turn::NpcService>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "NpcServiceQuote" => serde_json::from_value::<a2_protocol::observation::NpcServiceQuote>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ObligationDuty" => serde_json::from_value::<a2_protocol::observation::ObligationDuty>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ObligationState" => serde_json::from_value::<a2_protocol::observation::ObligationState>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Part" => serde_json::from_value::<a2_base::lists::Part>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "PlanMode" => serde_json::from_value::<a2_protocol::session::PlanMode>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "PresumedWhat" => serde_json::from_value::<a2_protocol::minds::PresumedWhat>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Proposal" => serde_json::from_value::<a2_protocol::turn::Proposal>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ProposalClass" => serde_json::from_value::<a2_protocol::minds::ProposalClass>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "PublicationPayload" => serde_json::from_value::<a2_server::PublicationPayload>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ReasonRef" => serde_json::from_value::<a2_protocol::observation::ReasonRef>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ReceiptState" => serde_json::from_value::<a2_server::ReceiptState>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "RomanticPreference" => serde_json::from_value::<a2_protocol::romance::RomanticPreference>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "RunEnd" => serde_json::from_value::<a2_protocol::observation::RunEnd>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "SessionInput" => serde_json::from_value::<a2_protocol::session::SessionInput>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "ShareMode" => serde_json::from_value::<a2_protocol::turn::ShareMode>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Station" => serde_json::from_value::<a2_base::lists::Station>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Stock" => serde_json::from_value::<a2_base::lists::Stock>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "StoreTarget" => serde_json::from_value::<a2_protocol::crime::StoreTarget>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "TheftTarget" => serde_json::from_value::<a2_protocol::crime::TheftTarget>(wire).map(|_| ()).map_err(|error| error.to_string()),
        "Weather" => serde_json::from_value::<a2_base::lists::Weather>(wire).map(|_| ()).map_err(|error| error.to_string()),
        _ => Err(format!("no Rust serde oracle for {name}")),
    }
}

fn validate_gateway_result(wire: serde_json::Value) -> Result<(), String> {
    let variants = wire.as_object().ok_or("gateway result is not an object")?;
    if variants.len() != 1 { return Err("gateway result must have one variant".into()); }
    let (tag, payload) = variants.iter().next().ok_or("gateway result is empty")?;
    let (result, category, message) = match tag.as_str() {
        "ok" => {
            let payload = serde_json::from_value::<a2_server::bridge::BridgePayload>(payload.clone()).map_err(|error| error.to_string())?;
            (a2_gateway::GatewayResult::Ok(payload), None, None)
        }
        "err" => {
            let category = serde_json::from_value::<a2_server::bridge::BridgeErrorCategory>(payload.get("category").cloned().ok_or("gateway error has no category")?).map_err(|error| error.to_string())?;
            let message = payload.get("message").and_then(serde_json::Value::as_str).ok_or("gateway error has no string message")?;
            (a2_gateway::GatewayResult::Err(a2_gateway::GatewayFailure { category, message: "" }), Some(category), Some(message))
        }
        _ => return Err(format!("unknown gateway result variant {tag}")),
    };
    let encoded = serde_json::to_value(result).map_err(|error| error.to_string())?;
    if encoded.get(tag).is_none() { return Err(format!("gateway result serialized with a different tag: {encoded}")); }
    if let Some(category) = category {
        let expected = serde_json::to_value(category).map_err(|error| error.to_string())?;
        if encoded.get("err").and_then(|value| value.get("category")) != Some(&expected) { return Err("gateway error category changed during Rust serialization".into()); }
        if message != Some("") { return Err("generated gateway error witness did not use the static empty message".into()); }
    }
    Ok(())
}
