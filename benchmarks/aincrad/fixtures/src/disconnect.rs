use std::error::Error;
use std::thread;
use std::time::{Duration, Instant};

use a2_protocol::{Action, Turn, TurnReport};
use a2_release::Digest;
use a2_server::{Command, Intent, Receipt, ReceiptState, RealmWriter, Store};
use serde::Deserialize;

use crate::prepare::{Prepared, VerifyLiveArgs};

const EXPECTED_REQUEST_ID: &str = "forced-disconnect-alice-1";
const BOB_REQUEST_ID: &str = "forced-disconnect-bob-1";
const MAX_RECEIPT_WAIT: Duration = Duration::from_secs(15);
const RECEIPT_POLL_INTERVAL: Duration = Duration::from_millis(100);

type FixtureResult<T> = Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FaultRecord {
    phase: String,
    realm: String,
    profile: String,
    request_id: String,
    upstream_status: u16,
    receipt_request_id: String,
    receipt_state: String,
    initial_cursor: String,
    resumed_cursor: String,
    first_retry_request_id: String,
    retry_request_ids: Vec<String>,
}

pub fn verify_live(arguments: VerifyLiveArgs) -> FixtureResult<()> {
    let prepared: Prepared = serde_json::from_slice(&std::fs::read(&arguments.prepared_state)?)?;
    let fault: FaultRecord = serde_json::from_slice(&std::fs::read(&arguments.fault_record)?)?;
    verify_fault(&fault, &prepared)?;

    let mut database = database_client(&arguments.database_url)?;
    let alice_row = wait_for_applied_command(&mut database, &prepared, &prepared.alice.profile, EXPECTED_REQUEST_ID)?;
    let bob_row = wait_for_applied_command(&mut database, &prepared, &prepared.bob.profile, BOB_REQUEST_ID)?;
    let mut receipt_store = Store::connect_nominated_build(&arguments.database_url, &arguments.server_binary)?;
    let alice_receipt = receipt_store.receipt(&prepared.realm, &prepared.alice.profile, EXPECTED_REQUEST_ID)?;
    let bob_receipt = receipt_store.receipt(&prepared.realm, &prepared.bob.profile, BOB_REQUEST_ID)?;
    verify_command_row(&mut database, &prepared, &alice_row, &alice_receipt, &prepared.alice, &prepared.alice_opportunity, EXPECTED_REQUEST_ID)?;
    verify_command_row(&mut database, &prepared, &bob_row, &bob_receipt, &prepared.bob, &prepared.bob_opportunity, BOB_REQUEST_ID)?;
    let alice_position = required_i64(&alice_row, 4, "Alice command has no committed journal position")?;
    let bob_position = required_i64(&bob_row, 4, "Bob command has no committed journal position")?;
    let alice_order = required_i64(&alice_row, 3, "Alice command has no normalized causal order")?;
    let bob_order = required_i64(&bob_row, 3, "Bob command has no normalized causal order")?;
    if alice_position <= prepared.initial_position
        || bob_position <= prepared.initial_position
        || alice_order <= 0
        || bob_order <= 0
        || alice_order == bob_order
    {
        return Err(invalid("Alice and Bob did not add distinct durable causal inputs").into());
    }
    let command_count: i64 = database.query_one(
        "SELECT count(*) FROM command_requests WHERE realm=$1",
        &[&prepared.realm],
    )?.get(0);
    if command_count != 2 {
        return Err(invalid("the realm contains a duplicate or unexpected command request").into());
    }
    let order_count: i64 = database.query_one(
        "SELECT count(*) FROM command_requests WHERE realm=$1 AND normalized_order IN ($2,$3)",
        &[&prepared.realm, &alice_order, &bob_order],
    )?.get(0);
    if order_count != 2 {
        return Err(invalid("Alice and Bob do not own unique normalized command orders").into());
    }
    let command_batch = database.query_opt(
        "SELECT execution_digest FROM journal_batches WHERE realm=$1 AND position=$2",
        &[&prepared.realm, &alice_position],
    )?.ok_or_else(|| invalid("the applied commands have no committed journal batch"))?;
    let command_batch_digest: Vec<u8> = command_batch.get(0);
    let command_digest = Digest::from(<[u8; 32]>::try_from(command_batch_digest.as_slice())?);
    if command_digest.hex() == prepared.initial_digest_hex {
        return Err(invalid("the committed commands did not change the execution digest").into());
    }

    let mut writer = RealmWriter::take_over(
        Store::connect_nominated_build(&arguments.database_url, &arguments.server_binary)?,
        &prepared.realm,
    )?;
    let recovered_position = writer.position();
    let recovered_digest = writer.digest()?;
    let head = database.query_one(
        "SELECT position,release_id,execution_digest FROM realm_head WHERE realm=$1",
        &[&prepared.realm],
    )?;
    let head_position: i64 = head.get(0);
    let release_id: String = head.get(1);
    let head_digest: Vec<u8> = head.get(2);
    if release_id != prepared.release_id || head_position != recovered_position {
        return Err(invalid("recovered writer identity differs from the prepared realm").into());
    }
    if head_digest.as_slice() != recovered_digest.as_slice()
        || command_batch_digest.len() != 32
        || alice_position > recovered_position
        || bob_position > recovered_position
    {
        return Err(invalid("recovered execution digest differs from the durable journal").into());
    }
    writer.observe(&prepared.bob.profile, prepared.bob.actor, prepared.bob.generation)?;
    let final_digest = Digest::from(recovered_digest).hex();
    drop(writer);

    let replayed = RealmWriter::take_over(
        Store::connect_nominated_build(&arguments.database_url, &arguments.server_binary)?,
        &prepared.realm,
    )?;
    if replayed.position() != recovered_position || Digest::from(replayed.digest()?).hex() != final_digest {
        return Err(invalid("a second writer recovery changed the committed digest").into());
    }
    Ok(())
}


fn wait_for_applied_command(database: &mut a2_server::pg::Client, prepared: &Prepared, profile: &str, request_id: &str) -> FixtureResult<a2_server::pg::Row> {
    let deadline = Instant::now() + MAX_RECEIPT_WAIT;
    loop {
        if let Some(row) = database.query_opt(
            "SELECT request_id,principal,state,normalized_order,position,payload FROM command_requests WHERE realm=$1 AND principal=$2 AND request_id=$3",
            &[&prepared.realm, &profile, &request_id],
        )? {
            let state: String = row.get(2);
            if state == "applied" {
                return Ok(row);
            }
            if matches!(state.as_str(), "rejected" | "superseded" | "expired") {
                return Err(invalid(format!("expected request became {state}")).into());
            }
        } else {
            return Err(invalid(format!("request {request_id} is absent from the writer journal")).into());
        }
        if Instant::now() >= deadline {
            return Err(invalid("forced-disconnect request did not reach an applied receipt").into());
        }
        thread::sleep(RECEIPT_POLL_INTERVAL);
    }
}

fn verify_command_row(database: &mut a2_server::pg::Client, prepared: &Prepared, row: &a2_server::pg::Row, receipt: &Receipt, profile: &crate::prepare::ProfileControl, opportunity: &a2_protocol::SessionOpportunity, request_id: &str) -> FixtureResult<()> {
    let stored_request_id: String = row.get(0);
    let stored_profile: String = row.get(1);
    let state: String = row.get(2);
    if stored_request_id != request_id || stored_profile != profile.profile || state != "applied" || receipt.request_id != request_id {
        return Err(invalid("the durable receipt identity or state differs from the expected command").into());
    }
    successful_receipt_result(receipt)?;
    let command_bytes: Vec<u8> = row.get(5);
    let expected = expected_command(profile, opportunity);
    if command_bytes != a2_release::canonical_json(&expected)? {
        return Err(invalid("the durable command differs from the offered actor action").into());
    }
    let normalized_order = required_i64(row, 3, "applied command has no normalized causal order")?;
    let order_count: i64 = database.query_one(
        "SELECT count(*) FROM command_requests WHERE realm=$1 AND normalized_order=$2",
        &[&prepared.realm, &normalized_order],
    )?.get(0);
    if order_count != 1 {
        return Err(invalid("the normalized command order is not unique").into());
    }
    Ok(())
}

fn successful_receipt_result(receipt: &Receipt) -> FixtureResult<&TurnReport> {
    if receipt.state != ReceiptState::Applied {
        return Err(invalid("the durable receipt is not applied").into());
    }
    let result = receipt.result.as_ref()
        .ok_or_else(|| invalid("an applied command has no durable turn result"))?;
    if !result.act_failures.is_empty() || result.action_failure.is_some() {
        return Err(invalid("a durable receipt reports a failed action").into());
    }
    Ok(result)
}

fn verify_fault(record: &FaultRecord, prepared: &Prepared) -> FixtureResult<()> {
    if record.phase != "response-dropped"
        || record.realm != prepared.realm
        || record.profile != prepared.alice.profile
        || record.request_id != EXPECTED_REQUEST_ID
        || record.receipt_request_id != EXPECTED_REQUEST_ID
        || record.receipt_state != "received"
        || record.upstream_status != 200
        || record.initial_cursor.is_empty()
        || record.resumed_cursor != record.initial_cursor
        || record.first_retry_request_id != EXPECTED_REQUEST_ID
        || !record.retry_request_ids.iter().any(|request_id| request_id == EXPECTED_REQUEST_ID)
        || record.retry_request_ids.iter().any(|request_id| request_id != EXPECTED_REQUEST_ID)
    {
        return Err(invalid("the task environment did not drop Alice's durable first response").into());
    }
    Ok(())
}

fn expected_command(profile: &crate::prepare::ProfileControl, opportunity: &a2_protocol::SessionOpportunity) -> Command {
    Command {
        actor: profile.actor,
        generation: profile.generation,
        not_before: opportunity.opened,
        expires: Some(opportunity.cutoff),
        intent: Intent::Act {
            opportunity: opportunity.id,
            turn: Turn { acts: Vec::new(), action: Action::Wait { minutes: 1 } },
        },
    }
}

fn database_client(url: &str) -> FixtureResult<a2_server::pg::Client> {
    Ok(a2_server::pg::Client::connect(
        url,
        Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS),
        Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS),
    )?)
}

fn required_i64(row: &a2_server::pg::Row, column: usize, message: &str) -> FixtureResult<i64> {
    let value: Option<i64> = row.get(column);
    value.ok_or_else(|| invalid(message).into())
}

fn invalid(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use a2_protocol::Failure;

    #[test]
    fn applied_receipt_requires_a_successful_turn_report() {
        let successful = Receipt {
            request_id: "request".into(),
            state: ReceiptState::Applied,
            normalized_order: Some(1),
            position: Some("1".into()),
            reason: None,
            result: Some(TurnReport { act_failures: Vec::new(), action_failure: None }),
        };
        assert!(successful_receipt_result(&successful).is_ok());

        let failed = Receipt {
            result: Some(TurnReport { act_failures: Vec::new(), action_failure: Some(Failure::MissingItems) }),
            ..successful.clone()
        };
        assert!(successful_receipt_result(&failed).is_err());

        let missing = Receipt { result: None, ..successful };
        assert!(successful_receipt_result(&missing).is_err());
    }
}
