pub fn serialize_enum_case(name: &str, wire: serde_json::Value) -> Result<serde_json::Value, String> {
    match name {
        "Act" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Act>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Action" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Action>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ActivityCategory" => {
            let decoded = serde_json::from_value::<a2_protocol::session::ActivityCategory>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "AffairSource" => {
            let decoded = serde_json::from_value::<a2_protocol::romance::AffairSource>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "AttackSituation" => {
            let decoded = serde_json::from_value::<a2_protocol::violence::AttackSituation>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BattleCondition" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::BattleCondition>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BattleOrderKind" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::BattleOrderKind>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BattleOrderScope" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::BattleOrderScope>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BeliefSource" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::BeliefSource>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BoundStep" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::BoundStep>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BribePurpose" => {
            let decoded = serde_json::from_value::<a2_protocol::crime::BribePurpose>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BridgeErrorCategory" => {
            let decoded = serde_json::from_value::<a2_server::bridge::BridgeErrorCategory>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BridgeOperation" => {
            let decoded = serde_json::from_value::<a2_server::bridge::BridgeOperation>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "BridgePayload" => {
            let decoded = serde_json::from_value::<a2_server::bridge::BridgePayload>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Care" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Care>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "CommitmentState" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::CommitmentState>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Condition" => {
            let decoded = serde_json::from_value::<a2_base::condition::Condition>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "CounterKind" => {
            let decoded = serde_json::from_value::<a2_protocol::counter::CounterKind>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "DuelTerms" => {
            let decoded = serde_json::from_value::<a2_protocol::violence::DuelTerms>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "EncounterPolicy" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::EncounterPolicy>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Facing" => {
            let decoded = serde_json::from_value::<a2_base::scene::Facing>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Failure" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Failure>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "FameRung" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::FameRung>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "FightMode" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::FightMode>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GardenWork" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::GardenWork>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GatewayResult" => serialize_gateway_result(wire),
        "Gender" => {
            let decoded = serde_json::from_value::<a2_base::identity::Gender>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Gift" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Gift>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GoalOrigin" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::GoalOrigin>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Good" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Good>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GroupLeaveReason" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::GroupLeaveReason>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GroupLoot" => {
            let decoded = serde_json::from_value::<a2_base::lists::GroupLoot>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildAim" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildAim>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildCombatOrder" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildCombatOrder>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildPower" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildPower>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildRank" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildRank>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildRule" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildRule>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildStance" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildStance>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildStandard" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildStandard>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "GuildWork" => {
            let decoded = serde_json::from_value::<a2_protocol::guilds::GuildWork>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "IncidentSource" => {
            let decoded = serde_json::from_value::<a2_protocol::incident::IncidentSource>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "IncidentStatus" => {
            let decoded = serde_json::from_value::<a2_protocol::incident::IncidentStatus>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "InputStage" => {
            let decoded = serde_json::from_value::<a2_protocol::session::InputStage>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Intent" => {
            let decoded = serde_json::from_value::<a2_server::Intent>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "JoinReceipt" => {
            let decoded = serde_json::from_value::<a2_server::bridge::JoinReceipt>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "JoinRefusal" => {
            let decoded = serde_json::from_value::<a2_server::bridge::JoinRefusal>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "JournalSubject" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::JournalSubject>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "LifecycleInterruption" => {
            let decoded = serde_json::from_value::<a2_protocol::lifecycle::LifecycleInterruption>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "LifecycleOutcome" => {
            let decoded = serde_json::from_value::<a2_protocol::lifecycle::LifecycleOutcome>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "LifecycleRefusal" => {
            let decoded = serde_json::from_value::<a2_protocol::lifecycle::LifecycleRefusal>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Lodging" => {
            let decoded = serde_json::from_value::<a2_base::lists::Lodging>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Mark" => {
            let decoded = serde_json::from_value::<a2_protocol::crime::Mark>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "MarriageEnd" => {
            let decoded = serde_json::from_value::<a2_protocol::romance::MarriageEnd>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "MealMemory" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::MealMemory>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "MessageContent" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::MessageContent>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "NpcService" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::NpcService>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "NpcServiceQuote" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::NpcServiceQuote>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ObligationDuty" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::ObligationDuty>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ObligationState" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::ObligationState>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Part" => {
            let decoded = serde_json::from_value::<a2_base::lists::Part>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "PlanMode" => {
            let decoded = serde_json::from_value::<a2_protocol::session::PlanMode>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "PresumedWhat" => {
            let decoded = serde_json::from_value::<a2_protocol::minds::PresumedWhat>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Proposal" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::Proposal>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ProposalClass" => {
            let decoded = serde_json::from_value::<a2_protocol::minds::ProposalClass>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "PublicationPayload" => {
            let decoded = serde_json::from_value::<a2_server::PublicationPayload>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ReasonRef" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::ReasonRef>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ReceiptState" => {
            let decoded = serde_json::from_value::<a2_server::ReceiptState>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "RomanticPreference" => {
            let decoded = serde_json::from_value::<a2_protocol::romance::RomanticPreference>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "RunEnd" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::RunEnd>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "SessionInput" => {
            let decoded = serde_json::from_value::<a2_protocol::session::SessionInput>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "ShareMode" => {
            let decoded = serde_json::from_value::<a2_protocol::turn::ShareMode>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "SocialKind" => {
            let decoded = serde_json::from_value::<a2_protocol::observation::SocialKind>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Station" => {
            let decoded = serde_json::from_value::<a2_base::lists::Station>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Stock" => {
            let decoded = serde_json::from_value::<a2_base::lists::Stock>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "StoreTarget" => {
            let decoded = serde_json::from_value::<a2_protocol::crime::StoreTarget>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "TheftTarget" => {
            let decoded = serde_json::from_value::<a2_protocol::crime::TheftTarget>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        "Weather" => {
            let decoded = serde_json::from_value::<a2_base::lists::Weather>(wire).map_err(|error| error.to_string())?;
            serde_json::to_value(decoded).map_err(|error| error.to_string())
        },
        _ => Err(format!("no Rust serde oracle for {name}")),
    }
}

fn serialize_gateway_result(wire: serde_json::Value) -> Result<serde_json::Value, String> {
    let variants = wire.as_object().ok_or("gateway result is not an object")?;
    if variants.len() != 1 { return Err("gateway result must have one variant".into()); }
    let (tag, payload) = variants.iter().next().ok_or("gateway result is empty")?;
    let result = match tag.as_str() {
        "ok" => {
            let payload = serde_json::from_value::<a2_server::bridge::BridgePayload>(payload.clone()).map_err(|error| error.to_string())?;
            a2_gateway::GatewayResult::Ok(payload)
        }
        "err" => {
            let category = serde_json::from_value::<a2_server::bridge::BridgeErrorCategory>(payload.get("category").cloned().ok_or("gateway error has no category")?).map_err(|error| error.to_string())?;
            let message = payload.get("message").and_then(serde_json::Value::as_str).ok_or("gateway error has no string message")?;
            if message != "" { return Err("generated gateway error witness did not use the static empty message".into()); }
            a2_gateway::GatewayResult::Err(a2_gateway::GatewayFailure { category, message: "" })
        }
        _ => return Err(format!("unknown gateway result variant {tag}")),
    };
    let encoded = serde_json::to_value(result).map_err(|error| error.to_string())?;
    if encoded == wire { Ok(encoded) } else { Err(format!("Rust serde changed the GatewayResult witness: {encoded}")) }
}
