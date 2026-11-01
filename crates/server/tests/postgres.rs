//! These drills use the compiled release and real database explicitly supplied by the operator.
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command as Process, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use a2_base::ids::PlayerId;
use a2_base::SimTime;
use a2_protocol::{Action, Turn};
use a2_runtime::{AuthorityGeneration, SimInstant};
use a2_server::{bridge::{BridgeErrorCategory, BridgeOperation, BridgeRequest, BridgePayload, JoinReceipt, JoinRefusal, BRIDGE_PROTOCOL}, Command, Intent, PublicationPayload, RealmWriter, ReceiptState, Store};
static NEXT:AtomicU32=AtomicU32::new(0);
fn test_binary()->&'static std::path::Path {
    static BINARY:std::sync::LazyLock<PathBuf>=std::sync::LazyLock::new(||std::env::var_os("A2_SERVER_TEST_BINARY").map(PathBuf::from).unwrap_or_else(||PathBuf::from(env!("CARGO_BIN_EXE_a2-server"))));
    BINARY.as_path()
}
fn fixture()->(String,String,PathBuf) {
    let url=std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE to a disposable local PostgreSQL database");
    let release=PathBuf::from(std::env::var("A2_SERVER_TEST_RELEASE").expect("set A2_SERVER_TEST_RELEASE to a compiled release directory"));
    let realm=format!("test-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::SeqCst));
    let mut store=Store::connect_nominated_build(&url,test_binary()).unwrap();store.migrate().unwrap();store.initialize(&realm,&release,17).unwrap();
    (url,realm,release)
}
fn database(url:&str)->a2_server::pg::Client {
    a2_server::pg::Client::connect(url,std::time::Duration::from_millis(a2_server::MAX_DATABASE_WAIT_MILLIS),std::time::Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS)).unwrap()
}
fn command(at:u32,generation:AuthorityGeneration,opportunity:u32)->Vec<u8> {
    a2_release::canonical_json(&Command{actor:PlayerId(0),generation,not_before:SimTime(at).into(),expires:None,intent:Intent::Act{opportunity,turn:Turn{acts:vec![],action:Action::Wait{minutes:2}}}}).unwrap()
}
fn advance_exact(writer:&mut RealmWriter,url:&str,realm:&str,binary:&std::path::Path,target:SimInstant) {
    while writer.now().unwrap()<target {
        let now=writer.now().unwrap();let through=now.checked_add_millis(300_000).map_or(target,|candidate|candidate.min(target));
        match writer.advance(through) {
            Ok(())=>assert_eq!(writer.now().unwrap(),through),
            Err(error)=>{
                assert!(error.contains("simulation work budget exhausted"),"{error}");
                let mut store=Store::connect_nominated_build(url,binary).unwrap();
                let health=store.health(realm).unwrap();assert_eq!(health.mode,"paused");
                *writer=RealmWriter::take_over(store,realm).unwrap();
                let recovered=writer.now().unwrap();assert!(recovered>now&&recovered<=through);
                writer.resume().unwrap();
            }
        }
        loop {
            let publications=writer.publications().unwrap();
            if publications.is_empty() {break;}
            for publication in publications {writer.acknowledge_publication(&publication).unwrap();}
        }
    }
    assert_eq!(writer.now().unwrap(),target);
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn durable_dedupe_conflicts_receipts_outbox_replay_and_revoke() {
    let (url,realm,_)=fixture();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();
    let generation=writer.control("alice",PlayerId(0),true).unwrap();
    let mut ingress=Store::connect_nominated_build(&url,test_binary()).unwrap();
    let payload=command(10,generation,u32::MAX);
    let first=ingress.submit(&realm,"alice","request1",&payload).unwrap();assert_eq!(first.state,ReceiptState::Received);
    let value:serde_json::Value=serde_json::from_slice(&payload).unwrap();let differently_spaced=serde_json::to_vec_pretty(&value).unwrap();
    assert_eq!(ingress.submit(&realm,"alice","request1",&differently_spaced).unwrap().state,ReceiptState::Received);
    assert!(ingress.submit(&realm,"alice","request1",&command(11,generation,u32::MAX)).unwrap_err().contains("conflict"));
    writer.advance(SimInstant::ZERO).unwrap();
    let accepted=ingress.receipt(&realm,"alice","request1").unwrap();assert_eq!(accepted.state,ReceiptState::Accepted);assert_eq!(accepted.normalized_order,Some(2));
    writer.control("alice",PlayerId(0),false).unwrap();
    writer.advance(SimTime(10).into()).unwrap();
    let rejected=ingress.receipt(&realm,"alice","request1").unwrap();assert_eq!(rejected.state,ReceiptState::Rejected);assert_eq!(rejected.normalized_order,Some(2));
    let digest=writer.digest().unwrap();let position=writer.position();
    drop(writer);
    let recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();
    assert_eq!(recovered.digest().unwrap(),digest);assert_eq!(recovered.position(),position);assert_eq!(recovered.now().unwrap(),SimTime(10).into());
    assert_eq!(ingress.submit(&realm,"alice","request1",&payload).unwrap().state,ReceiptState::Rejected);
    assert!(ingress.submit(&realm,"alice","request1",&command(11,generation,u32::MAX)).unwrap_err().contains("conflict"));
    assert!(ingress.receipt(&realm,"bob","request1").is_err());
    let events=ingress.events(&realm,"alice",64).unwrap();assert!(!events.is_empty());
    assert_eq!(events[0].id,ingress.events(&realm,"alice",64).unwrap()[0].id);
    let fields:Vec<_>=events[0].id.split(':').collect();ingress.acknowledge(&realm,"alice",fields[1].parse().unwrap(),fields[2].parse().unwrap()).unwrap();
    assert!(ingress.events(&realm,"alice",64).unwrap().iter().all(|event|event.id!=events[0].id));
    assert!(ingress.events_since(&realm,"alice",0,-1,64).unwrap().iter().any(|event|event.id==events[0].id));
    assert!(ingress.submit(&realm,"alice","after-revoke",&payload).is_err());
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn late_join_is_exactly_once() {
    let (url,realm,release_path)=fixture();
    let executable=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,executable).unwrap(),&realm).unwrap();
    let existing=writer.claim_profile("first",PlayerId(0)).unwrap();
    advance_exact(&mut writer,&url,&realm,executable,SimTime(3*1440).into());
    let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"late".into(),request_id:"enroll-1".into()}};
    let response=writer.execute_bridge(request.clone());
    let receipt=match response.result.unwrap() {BridgePayload::Join {receipt}=>receipt,_=>panic!("join returned another payload")};
    let (actor,generation,position)=match &receipt {JoinReceipt::Admitted {identity,request_id}=>{assert_eq!(request_id,"enroll-1");(identity.actor,identity.generation,identity.position.clone())},JoinReceipt::Refused {reason,..}=>panic!("join unexpectedly refused: {reason:?}")};
    assert_eq!(generation,AuthorityGeneration(1));assert_eq!(position,writer.position().to_string());
    let events=match writer.execute_bridge(BridgeRequest {operation:BridgeOperation::Events {profile:"late".into(),cursor:None,limit:64},..request.clone()}).result.unwrap() {BridgePayload::Events {events,..}=>events,_=>panic!("events returned another payload")};
    assert!(events.iter().any(|event|matches!(&event.payload,PublicationPayload::Join(held) if held==&receipt)));
    writer.pause().unwrap();
    let paused_retry=match writer.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt}=>receipt,_=>panic!("paused join retry returned another payload")};
    assert_eq!(paused_retry,receipt);
    let new_join=writer.execute_bridge(BridgeRequest {operation:BridgeOperation::Join {profile:"another".into(),request_id:"enroll-new".into()},..request.clone()}).result.unwrap_err();
    assert_eq!(new_join.category,BridgeErrorCategory::Busy);
    writer.resume().unwrap();
    let digest=writer.digest().unwrap();let committed_position=writer.position();writer.checkpoint().unwrap();
    drop(writer);
    let mut recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,executable).unwrap(),&realm).unwrap();
    assert_eq!(recovered.digest().unwrap(),digest);assert_eq!(recovered.position(),committed_position);
    let retried=match recovered.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt}=>receipt,_=>panic!("join retry returned another payload")};
    assert_eq!(retried,receipt);
    let mut commands=Vec::new();let mut completion_horizon=recovered.now().unwrap();let wait_minutes=2;
    for (profile,controlled,generation) in [("first",PlayerId(0),existing),("late",actor,generation)] {
        let opportunity=recovered.opportunities(profile,controlled,generation).unwrap().into_iter().find(|opportunity|opportunity.encounter.is_none()).expect("idle controller has an ordinary decision opportunity");
        let command=Command {actor:controlled,generation,not_before:recovered.now().unwrap(),expires:None,intent:Intent::Act {opportunity:opportunity.id,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:wait_minutes}}}};
        completion_horizon=completion_horizon.max(opportunity.cutoff.checked_add_millis(u32::from(wait_minutes)*60_000).unwrap());
        let submitted=recovered.execute_bridge(BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::SubmitTurn {profile:profile.into(),request_id:"controller-progress".into(),command}}).result.unwrap();
        assert!(matches!(submitted,BridgePayload::Receipt {receipt:a2_server::Receipt {state:ReceiptState::Received,..},..}));
        commands.push((profile,controlled,opportunity.id));
    }
    recovered.advance(recovered.now().unwrap()).unwrap();
    advance_exact(&mut recovered,&url,&realm,executable,completion_horizon);
    let mut ingress=Store::connect_nominated_build(&url,executable).unwrap();
    for (profile,controlled,opportunity) in commands {
        let receipt=ingress.receipt(&realm,profile,"controller-progress").unwrap();
        assert_eq!(receipt.state,ReceiptState::Applied,"{profile}");
        let events=ingress.events_since(&realm,profile,position.parse().unwrap(),-1,64).unwrap();
        assert!(events.iter().any(|event|matches!(&event.payload,PublicationPayload::Lifecycle(held) if held.actor==controlled&&held.opportunity==opportunity&&Some(held.normalized_order)==receipt.normalized_order&&matches!(held.outcome,a2_protocol::LifecycleOutcome::Started {..}))),"{profile} command never started an episode");
        assert!(events.iter().any(|event|matches!(&event.payload,PublicationPayload::Lifecycle(held) if held.actor==controlled&&held.opportunity==opportunity&&Some(held.normalized_order)==receipt.normalized_order&&matches!(held.outcome,a2_protocol::LifecycleOutcome::Completed {..}))),"{profile} command never completed its episode");
    }
    #[derive(serde::Deserialize)] struct RecordedBatch {inputs:Vec<a2_runtime::NormalizedInput>,through:SimInstant,budget:u32}
    let release=a2_release::load(&release_path,&a2_release::EngineDescriptor::current()).unwrap();
    let mut replay=a2_runtime::GameSession::new(a2_sim::World::new_shared(release.packs().content().clone(),release.packs().battle().clone(),17).told_in(release.packs().telling().clone()));
    let mut database=database(&url);
    for row in database.query("SELECT payload,execution_digest FROM journal_batches WHERE realm=$1 ORDER BY position",&[&realm]).unwrap() {
        let batch:RecordedBatch=postcard::from_bytes(&row.get::<Vec<u8>>(0)).unwrap();
        for input in batch.inputs {replay.submit_normalized(input).unwrap();}
        replay.advance_through(batch.through,batch.budget).unwrap();
        assert_eq!(replay.digest().as_slice(),row.get::<Vec<u8>>(1));
    }
    assert_eq!(replay.digest(),recovered.digest().unwrap());
    recovered.checkpoint().unwrap();let checkpoint_digest=recovered.digest().unwrap();let checkpoint_position=recovered.position();drop(recovered);
    let mut recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,executable).unwrap(),&realm).unwrap();
    assert_eq!(recovered.digest().unwrap(),checkpoint_digest);assert_eq!(recovered.position(),checkpoint_position);
    println!("complete replay/checkpoint digest={}",a2_release::Digest::from(checkpoint_digest).hex());
    assert!(recovered.observe("first",PlayerId(0),existing).is_ok());
    assert!(recovered.observe("late",actor,generation).is_ok());
    let refusal=match recovered.execute_bridge(BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"late".into(),request_id:"enroll-2".into()}}).result.unwrap() {BridgePayload::Join {receipt:JoinReceipt::Refused {request_id,reason}}=>{assert_eq!(request_id,"enroll-2");reason},_=>panic!("used profile was not refused")};
    assert_eq!(refusal,JoinRefusal::ProfileUsed);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn committed_reads_survive_takeover() {
    let (url,realm,_)=fixture();
    let binary=test_binary();
    let mut first=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    let generation=first.claim_profile("alice",PlayerId(0)).unwrap();
    let digest=first.digest().unwrap();
    assert!(first.claim_profile("bob",PlayerId(0)).is_err());
    assert_eq!(first.digest().unwrap(),digest,"a rejected claim leaves the writer usable");
    let now=SimInstant::new(SimTime::ZERO,2048).unwrap();first.advance(now).unwrap();
    let request=|operation|BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation};
    let observed=first.execute_bridge(request(BridgeOperation::Observe {profile:"alice".into()})).result.unwrap();
    let opportunities=first.execute_bridge(request(BridgeOperation::Opportunities {profile:"alice".into()})).result.unwrap();
    match (&observed,&opportunities) {
        (BridgePayload::Observation {identity:observed_identity,now:observed_now,opportunities:observed_opportunities,..},BridgePayload::Opportunities {identity,opportunities})=>{assert_eq!(observed_identity,identity);assert_eq!(*observed_now,now);assert_eq!(observed_opportunities,opportunities);},
        _=>panic!("coherent observation did not include its opportunities"),
    }
    let position=first.position().to_string();
    for payload in [&observed,&opportunities] {
        let identity=match payload {BridgePayload::Observation {identity,..}|BridgePayload::Opportunities {identity,..}=>identity,_=>panic!("unexpected bridge payload")};
        assert_eq!(identity.actor,PlayerId(0));
        assert_eq!(identity.generation,generation);
        assert_eq!(identity.position,position);
    }
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();
    let profile=store.profile(&realm,"alice").unwrap().unwrap();
    assert_eq!(profile.actor,PlayerId(0));
    assert_eq!(profile.generation,Some(generation));
    assert!(profile.active);

    let mut second=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    let fenced=first.execute_bridge(request(BridgeOperation::Observe {profile:"alice".into()})).result.unwrap_err();
    assert_eq!(fenced.category,BridgeErrorCategory::UnavailableWriter);
    for operation in [
        BridgeOperation::Profile {profile:"alice".into()},
        BridgeOperation::GetReceipt {profile:"alice".into(),request_id:"missing".into()},
        BridgeOperation::Events {profile:"alice".into(),cursor:None,limit:1},
    ] {
        let error=first.execute_bridge(request(operation)).result.unwrap_err();
        assert_eq!(error.category,BridgeErrorCategory::UnavailableWriter);
    }
    let restored=second.execute_bridge(request(BridgeOperation::Observe {profile:"alice".into()})).result.unwrap();
    assert!(matches!(restored,BridgePayload::Observation {identity,..} if identity.actor==PlayerId(0)&&identity.generation==generation&&identity.position==second.position().to_string()));

    let replacement=second.control("alice",PlayerId(0),true).unwrap();
    assert!(replacement>generation);
    let stale_command=Command {actor:PlayerId(0),generation,not_before:second.now().unwrap(),expires:None,intent:Intent::Act {opportunity:u32::MAX,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:2}}}};
    let stale=second.execute_bridge(request(BridgeOperation::SubmitTurn {profile:"alice".into(),request_id:"stale-generation".into(),command:stale_command})).result.unwrap_err();
    assert_eq!(stale.category,BridgeErrorCategory::StaleControl);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn bridge_submission_is_idempotent_across_control_generation() {
    let (url,realm,_)=fixture();
    let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    let generation=writer.claim_profile("alice",PlayerId(0)).unwrap();
    let command=Command {actor:PlayerId(0),generation,not_before:writer.now().unwrap(),expires:None,intent:Intent::Act {opportunity:u32::MAX,turn:Turn {acts:Vec::new(),action:Action::Wait {minutes:2}}}};
    let request=|request_id:&str|BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::SubmitTurn {profile:"alice".into(),request_id:request_id.into(),command:command.clone()}};
    let first=writer.execute_bridge(request("stable-id")).result.unwrap();
    let first=match first {BridgePayload::Receipt {receipt,..}=>receipt,_=>panic!("unexpected bridge payload")};
    writer.control("alice",PlayerId(0),false).unwrap();
    let replacement=writer.control("alice",PlayerId(0),true).unwrap();
    let replayed=writer.execute_bridge(request("stable-id")).result.unwrap();
    match replayed {
        BridgePayload::Receipt {identity,receipt}=>{
            assert_eq!(identity.generation,replacement);
            assert_eq!(receipt.request_id,first.request_id);
            assert_eq!(receipt.state,first.state);
        }
        _=>panic!("unexpected bridge payload"),
    }
    let stale=writer.execute_bridge(request("new-stale-id")).result.unwrap_err();
    assert_eq!(stale.category,BridgeErrorCategory::StaleControl);
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn old_writer_process_is_fenced_while_it_remains_alive() {
    let (url,realm,_)=fixture();
    let mut old=Process::new(test_binary()).args(["writer",&url,&realm]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut output=BufReader::new(old.stdout.take().unwrap());let mut line=String::new();output.read_line(&mut line).unwrap();assert!(line.contains("ready"));
    let new=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();assert!(old.try_wait().unwrap().is_none());
    writeln!(old.stdin.as_mut().unwrap(),"advance 1").unwrap();
    line.clear();output.read_line(&mut line).unwrap();assert!(line.contains("fenced"),"{line}");
    assert!(!old.wait().unwrap().success());assert_eq!(new.now().unwrap(),SimInstant::ZERO);
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn terminated_process_restores_committed_head_without_wall_catchup() {
    let (url,realm,_)=fixture();
    let mut process=Process::new(test_binary()).args(["writer",&url,&realm]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut output=BufReader::new(process.stdout.take().unwrap());let mut line=String::new();output.read_line(&mut line).unwrap();assert!(line.contains("ready"));
    writeln!(process.stdin.as_mut().unwrap(),"advance 2").unwrap();line.clear();output.read_line(&mut line).unwrap();assert!(line.contains("ok"),"{line}");
    let mut store=Store::connect_nominated_build(&url,test_binary()).unwrap();let head=store.health(&realm).unwrap();
    process.kill().unwrap();assert!(!process.wait().unwrap().success());
    let recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();assert_eq!(recovered.now().unwrap(),head.horizon);assert_eq!(recovered.position().to_string(),head.position);
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn failed_transaction_quarantines_speculative_session_and_replays_original_head() {
    let (url,realm,_)=fixture();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();let digest=writer.digest().unwrap();
    let mut database=database(&url);
    database.batch_execute("CREATE OR REPLACE FUNCTION reject_test_batch() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected journal failure'; END $$;").unwrap();
    let trigger=format!("CREATE TRIGGER reject_batch_{} BEFORE INSERT ON journal_batches FOR EACH ROW WHEN (NEW.realm = '{}') EXECUTE FUNCTION reject_test_batch()",std::process::id(),realm);
    database.batch_execute(&trigger).unwrap();
    assert!(writer.advance(SimTime(1).into()).unwrap_err().contains("injected journal failure"));
    assert!(writer.digest().unwrap_err().contains("recovery"));assert!(writer.resume().is_err());
    database.batch_execute(&format!("DROP TRIGGER reject_batch_{} ON journal_batches",std::process::id())).unwrap();
    let recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,test_binary()).unwrap(),&realm).unwrap();assert_eq!(recovered.digest().unwrap(),digest);assert_eq!(recovered.position(),0);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn lost_database_commit_acknowledgement_reconciles_the_committed_batch_once() {
    use std::io::{Read, Write};
    use std::net::{Shutdown,TcpListener,TcpStream};
    use std::sync::{Arc,atomic::AtomicBool};
    let (url,realm,_)=fixture();
    let config=a2_server::pg::Config::parse(&url).unwrap();
    let host=config.host.clone();let port=config.port;
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();let proxy_port=listener.local_addr().unwrap().port();
    let drop_ack=Arc::new(AtomicBool::new(false));let control=drop_ack.clone();
    let proxy=std::thread::spawn(move|| {
        let (mut caller,_)=listener.accept().unwrap();let mut backend=TcpStream::connect((host.as_str(),port)).unwrap();
        let mut request=caller.try_clone().unwrap();let mut upstream=backend.try_clone().unwrap();
        let sender=std::thread::spawn(move|| {let _=std::io::copy(&mut request,&mut upstream);});
        loop {
            let mut header=[0u8;5];if backend.read_exact(&mut header).is_err(){break;}
            let length=u32::from_be_bytes(header[1..].try_into().unwrap());assert!((4..=16*1024*1024).contains(&length));
            let mut payload=vec![0u8;(length-4) as usize];backend.read_exact(&mut payload).unwrap();
            if header[0]==b'C' && payload==b"COMMIT\0" && control.load(Ordering::SeqCst) {
                // PostgreSQL has committed. Drop its actual protocol acknowledgement,
                // making the synchronous client's COMMIT outcome uncertain.
                backend.shutdown(Shutdown::Both).unwrap();caller.shutdown(Shutdown::Both).unwrap();break;
            }
            if caller.write_all(&header).and_then(|()|caller.write_all(&payload)).is_err(){break;}
        }
        let _=backend.shutdown(Shutdown::Both);let _=caller.shutdown(Shutdown::Both);sender.join().unwrap();
    });
    let proxy_url=format!("postgres://{}@127.0.0.1:{}/{}",config.user,proxy_port,config.dbname.as_deref().unwrap_or(""));
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&proxy_url,test_binary()).unwrap(),&realm).unwrap();
    let position=writer.position();drop_ack.store(true,Ordering::SeqCst);
    assert!(writer.advance(SimTime(1).into()).unwrap_err().contains("uncertain"));assert!(writer.digest().is_err());
    drop(writer);proxy.join().unwrap();
    let mut store=Store::connect_nominated_build(&url,test_binary()).unwrap();assert_eq!(store.health(&realm).unwrap().position,(position+1).to_string());
    let mut restored=RealmWriter::take_over(store,&realm).unwrap();assert_eq!(restored.position(),position+1);assert_eq!(restored.now().unwrap(),SimTime(1).into());
    restored.advance(SimTime(1).into()).unwrap();assert_eq!(restored.position(),position+2);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn authoritative_transaction_failpoints_leave_receipts_head_and_outbox_atomic() {
    for (table,operation) in [("journal_batches","INSERT"),("realm_head","UPDATE"),("command_requests","UPDATE"),("outbox","INSERT")] {
        let (url,realm,_)=fixture();
        let binary=test_binary();
        let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
        let generation=writer.control("alice",PlayerId(0),true).unwrap();let digest=writer.digest().unwrap();let position=writer.position();
        let mut ingress=Store::connect_nominated_build(&url,binary).unwrap();let existing_events=ingress.events(&realm,"alice",64).unwrap().len();ingress.submit(&realm,"alice","atomic",&command(10,generation,u32::MAX)).unwrap();
        let mut database=database(&url);
        database.batch_execute("CREATE OR REPLACE FUNCTION reject_test_batch() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected transaction failure'; END $$;").unwrap();
        let name=format!("fail_{}_{}",std::process::id(),NEXT.fetch_add(1,Ordering::SeqCst));
        database.batch_execute(&format!("CREATE TRIGGER {name} BEFORE {operation} ON {table} FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION reject_test_batch()")).unwrap();
        assert!(writer.advance(SimInstant::ZERO).is_err(),"{table}");assert!(writer.digest().is_err(),"{table}");
        database.batch_execute(&format!("DROP TRIGGER {name} ON {table}")).unwrap();
        assert_eq!(ingress.health(&realm).unwrap().position,position.to_string(),"{table}");
        assert_eq!(ingress.receipt(&realm,"alice","atomic").unwrap().state,ReceiptState::Received,"{table}");assert_eq!(ingress.events(&realm,"alice",64).unwrap().len(),existing_events,"{table}");
        let restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();assert_eq!(restored.digest().unwrap(),digest,"{table}");
    }
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn checkpoint_write_failure_and_missing_journal_fail_closed() {
    let (url,realm,_)=fixture();let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    writer.advance(SimTime(1).into()).unwrap();let digest=writer.digest().unwrap();
    let mut database=database(&url);
    let before:i64=database.query_one("SELECT checkpoint FROM realm_head WHERE realm=$1",&[&realm]).unwrap().get(0);
    database.batch_execute("CREATE OR REPLACE FUNCTION reject_test_checkpoint() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected checkpoint write failure'; END $$;").unwrap();
    let name=format!("checkpoint_fail_{}",std::process::id());
    database.batch_execute(&format!("CREATE TRIGGER {name} BEFORE INSERT ON checkpoints FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION reject_test_checkpoint()")).unwrap();
    assert!(writer.checkpoint().unwrap_err().contains("checkpoint write failure"));assert_eq!(writer.digest().unwrap(),digest);
    database.batch_execute(&format!("DROP TRIGGER {name} ON checkpoints")).unwrap();
    assert_eq!(database.query_one("SELECT checkpoint FROM realm_head WHERE realm=$1",&[&realm]).unwrap().get::<i64>(0),before);
    database.execute("DELETE FROM journal_batches WHERE realm=$1 AND position=1",&[&realm]).unwrap();
    let error=match RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm) {Ok(_)=>panic!("missing journal unexpectedly recovered"),Err(error)=>error};assert!(error.contains("missing journal"),"{error}");
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();assert_eq!(store.health(&realm).unwrap().mode,"recovering");
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn corrupt_checkpoint_and_wrong_runtime_build_refuse_readiness() {
    let (url,realm,_)=fixture();let binary=test_binary();let mut database=database(&url);
    database.execute("UPDATE checkpoints SET snapshot_digest=$2 WHERE realm=$1",&[&realm,&vec![0u8;32]]).unwrap();
    let error=match RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm) {Ok(_)=>panic!("corrupt checkpoint recovered"),Err(error)=>error};assert!(error.contains("checkpoint byte digest mismatch"),"{error}");
    let (_,other,_)=fixture();let bogus="0".repeat(64);
    database.execute("INSERT INTO runtime_builds (build_id,engine_identity,executable_path) VALUES ($1,'test','missing-server') ON CONFLICT DO NOTHING",&[&bogus]).unwrap();
    database.execute("UPDATE realm_head SET runtime_build_id=$2 WHERE realm=$1",&[&other,&bogus]).unwrap();
    let error=match RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&other) {Ok(_)=>panic!("different build recovered"),Err(error)=>error};assert!(error.contains("runtime build mismatch"),"{error}");
    let (_,projection_realm,_)=fixture();
    database.execute("INSERT INTO control_grants (realm,actor,principal,generation,active) VALUES ($1,4294967295,'alice',1,true)",&[&projection_realm]).unwrap();
    let error=match RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&projection_realm) {Ok(_)=>panic!("corrupt projection authority unexpectedly ready"),Err(error)=>error};assert!(error.contains("unknown actor"),"{error}");
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();assert_eq!(store.health(&projection_realm).unwrap().mode,"recovering");
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn queue_backpressure_and_drain_preserve_future_accepted_positions() {
    let (url,realm,_)=fixture();let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    let generation=writer.control("alice",PlayerId(0),true).unwrap();
    let payload=command(1000,generation,u32::MAX);let digest=a2_release::Digest::of(&payload).bytes().to_vec();
    let mut database=database(&url);
    database.execute("INSERT INTO command_requests (realm,principal,request_id,payload_digest,payload,state) SELECT $1,'alice','load-'||number,$2,$3,'received' FROM generate_series(1::bigint,$4) number",&[&realm,&digest,&payload,&a2_server::MAX_PENDING]).unwrap();
    let mut ingress=Store::connect_nominated_build(&url,binary).unwrap();
    assert!(ingress.submit(&realm,"alice","overflow",&payload).unwrap_err().contains("full"));
    assert_eq!(ingress.submit(&realm,"alice","load-1",&payload).unwrap().state,ReceiptState::Received);
    writer.drain().unwrap();assert_eq!(ingress.health(&realm).unwrap().mode,"paused");assert_eq!(ingress.health(&realm).unwrap().pending,a2_server::MAX_PENDING);
    assert_eq!(ingress.receipt(&realm,"alice","load-1").unwrap().state,ReceiptState::Accepted);
    let digest=writer.digest().unwrap();let restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();assert_eq!(restored.digest().unwrap(),digest);assert_eq!(restored.now().unwrap(),SimInstant::ZERO);
    assert_eq!(ingress.health(&realm).unwrap().mode,"paused");
}
#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn expired_admission_and_superseded_intention_are_terminal_receipts() {
    let (url,realm,_)=fixture();let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();let generation=writer.control("alice",PlayerId(0),true).unwrap();let mut ingress=Store::connect_nominated_build(&url,binary).unwrap();
    let mut expired:serde_json::Value=serde_json::from_slice(&command(10,generation,u32::MAX)).unwrap();expired["expires"]=serde_json::to_value(SimInstant::ZERO).unwrap();
    ingress.submit(&realm,"alice","expired",&serde_json::to_vec(&expired).unwrap()).unwrap();writer.advance(SimInstant::ZERO).unwrap();assert_eq!(ingress.receipt(&realm,"alice","expired").unwrap().state,ReceiptState::Expired);
    let slot=writer.opportunities("alice",PlayerId(0),generation).unwrap().into_iter().find(|slot|slot.cutoff>SimInstant::ZERO).expect("external fallback schedules a future opportunity");
    let payload=command(0,generation,slot.id);
    ingress.submit(&realm,"alice","old-intention",&payload).unwrap();writer.advance(SimInstant::ZERO).unwrap();assert_eq!(ingress.receipt(&realm,"alice","old-intention").unwrap().state,ReceiptState::Accepted);
    ingress.submit(&realm,"alice","new-intention",&payload).unwrap();writer.advance(SimInstant::ZERO).unwrap();assert_eq!(ingress.receipt(&realm,"alice","old-intention").unwrap().state,ReceiptState::Superseded);
    writer.advance(slot.cutoff).unwrap();assert_eq!(ingress.receipt(&realm,"alice","new-intention").unwrap().state,ReceiptState::Applied);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn missing_release_archive_reports_required_identity_and_path() {
    let (url,realm,_)=fixture();let binary=test_binary();
    let mut database=database(&url);
    let row=database.query_one("SELECT r.release_id,r.artifact_path FROM realm_head h JOIN releases r USING(release_id) WHERE h.realm=$1",&[&realm]).unwrap();let release_id:String=row.get(0);let original:String=row.get(1);
    let missing=format!("/tmp/aincrad2-deliberately-missing-{}",realm);
    database.execute("UPDATE releases SET artifact_path=$2 WHERE release_id=$1",&[&release_id,&missing]).unwrap();
    let result=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm);
    database.execute("UPDATE releases SET artifact_path=$2 WHERE release_id=$1",&[&release_id,&original]).unwrap();
    let error=match result {Ok(_)=>panic!("missing archive unexpectedly recovered"),Err(error)=>error};
    assert!(error.contains("archived release")&&error.contains(&release_id)&&error.contains(&missing),"{error}");
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();assert_eq!(store.health(&realm).unwrap().mode,"recovering");
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn durable_ingress_and_transaction_start_connection_failure_reconcile_safely() {
    let (url,realm,_)=fixture();let binary=test_binary();
    assert!(url.starts_with("postgres://")||url.starts_with("postgresql://"),"this drill requires a PostgreSQL URL");
    let tag=format!("a2-drill-{}",realm);let tagged=format!("{}{}application_name={}",url,if url.contains('?'){"&"}else{"?"},tag);
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&tagged,binary).unwrap(),&realm).unwrap();let generation=writer.control("alice",PlayerId(0),true).unwrap();let digest=writer.digest().unwrap();let position=writer.position();
    let mut ingress=Store::connect_nominated_build(&url,binary).unwrap();let mut database=database(&url);
    database.batch_execute("CREATE OR REPLACE FUNCTION reject_test_ingress() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected ingress write failure'; END $$;").unwrap();
    let name=format!("ingress_fail_{}",std::process::id());
    database.batch_execute(&format!("CREATE TRIGGER {name} BEFORE INSERT ON command_requests FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION reject_test_ingress()")).unwrap();
    let payload=command(10,generation,u32::MAX);assert!(ingress.submit(&realm,"alice","retry",&payload).unwrap_err().contains("ingress write failure"));assert!(ingress.receipt(&realm,"alice","retry").is_err());
    database.batch_execute(&format!("DROP TRIGGER {name} ON command_requests")).unwrap();assert_eq!(ingress.submit(&realm,"alice","retry",&payload).unwrap().state,ReceiptState::Received);
    let pid:i32=database.query_one("SELECT pid FROM pg_stat_activity WHERE application_name=$1",&[&tag]).unwrap().get(0);assert!(database.query_one("SELECT pg_terminate_backend($1)",&[&pid]).unwrap().get::<bool>(0));
    assert!(writer.advance(SimInstant::ZERO).is_err());assert!(writer.digest().is_err());
    let restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();assert_eq!(restored.position(),position);assert_eq!(restored.digest().unwrap(),digest);assert_eq!(ingress.receipt(&realm,"alice","retry").unwrap().state,ReceiptState::Received);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn slow_database_pacing_records_pause_and_stops_instead_of_catching_up() {
    use std::time::{Duration,Instant};
    let (url,realm,_)=fixture();let binary=test_binary();let mut database=database(&url);
    database.batch_execute("CREATE OR REPLACE FUNCTION delay_test_journal() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN PERFORM pg_sleep(0.4); RETURN NEW; END $$;").unwrap();let name=format!("delay_{}",std::process::id());
    database.batch_execute(&format!("CREATE TRIGGER {name} BEFORE INSERT ON journal_batches FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION delay_test_journal()")).unwrap();
    let mut process=Process::new(binary).args(["serve",&url,&realm,"250"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut output=BufReader::new(process.stdout.take().unwrap());let mut line=String::new();output.read_line(&mut line).unwrap();assert!(line.contains("ready"),"{line}");
    let deadline=Instant::now()+Duration::from_secs(10);let mut status=None;
    while Instant::now()<deadline {status=process.try_wait().unwrap();if status.is_some(){break;}std::thread::sleep(Duration::from_millis(10));}
    if status.is_none(){process.kill().unwrap();process.wait().unwrap();}
    database.batch_execute(&format!("DROP TRIGGER {name} ON journal_batches")).unwrap();
    assert!(status.is_some(),"paced process did not stop under stalled persistence");assert!(!status.unwrap().success());
    let mut error=String::new();use std::io::Read;process.stderr.take().unwrap().read_to_string(&mut error).unwrap();assert!(error.contains("pacing lag"),"{error}");
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();let health=store.health(&realm).unwrap();assert_eq!(health.mode,"paused");assert!(health.horizon<SimTime(1).into());
    let recovered=RealmWriter::take_over(store,&realm).unwrap();assert_eq!(recovered.now().unwrap(),health.horizon);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn autonomous_progress_publishes_only_authorized_committed_projection_references() {
    let (url,realm,_)=fixture();let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();let generation=writer.control("alice",PlayerId(0),true).unwrap();
    for publication in writer.publications().unwrap(){writer.acknowledge_publication(&publication).unwrap();}
    let before=writer.observe("alice",PlayerId(0),generation).unwrap().clone();
    writer.advance(SimTime(1).into()).unwrap();assert_ne!(writer.observe("alice",PlayerId(0),generation).unwrap(),&before);
    let position=writer.position();let digest=writer.digest().unwrap();drop(writer);
    let mut store=Store::connect_nominated_build(&url,binary).unwrap();
    let events=store.events(&realm,"alice",64).unwrap();assert_eq!(events.len(),1);
    match &events[0].payload {PublicationPayload::ProjectionRef{actor,generation:recorded,position:recorded_position,..}=>{assert_eq!(*actor,PlayerId(0));assert_eq!(*recorded,generation);assert_eq!(*recorded_position,position.to_string());},other=>panic!("expected projection reference, got {other:?}")}
    assert!(store.events_since(&realm,"bob",0,-1,64).unwrap().is_empty());
    let mut restored=RealmWriter::take_over(store,&realm).unwrap();assert_eq!(restored.digest().unwrap(),digest);
    assert_eq!(restored.publications().unwrap()[0].event.id,events[0].id);
    let payload=serde_json::to_value(&events[0].payload).unwrap();let fields=payload["projection-ref"].as_object().unwrap();assert_eq!(fields.len(),4);assert!(fields.contains_key("actor")&&fields.contains_key("generation")&&fields.contains_key("position")&&fields.contains_key("release"));
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn delayed_received_input_cannot_backdate_a_cutoff_and_recorded_trace_matches_virtual_host() {
    use a2_runtime::{GameSession,NormalizedInput};
    #[derive(serde::Deserialize)] struct RecordedBatch {inputs:Vec<NormalizedInput>,through:SimInstant,budget:u32}
    let (url,realm,release_path)=fixture();let binary=test_binary();
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();let generation=writer.control("alice",PlayerId(0),true).unwrap();
    let opportunity=writer.opportunities("alice",PlayerId(0),generation).unwrap().into_iter().next().expect("external actor has a decision opportunity");
    let before_cutoff=if opportunity.cutoff.subminute_millis>0 {SimInstant::new(opportunity.cutoff.minute,opportunity.cutoff.subminute_millis-1).unwrap()}else{SimInstant::new(SimTime(opportunity.cutoff.minute.0.checked_sub(1).expect("future cutoff")),59_999).unwrap()};
    while writer.now().unwrap()<before_cutoff {let next=writer.now().unwrap().checked_add_millis(60_000).unwrap().min(before_cutoff);writer.advance(next).unwrap();}
    let mut ingress=Store::connect_nominated_build(&url,binary).unwrap();let body=command(0,generation,opportunity.id);assert_eq!(ingress.submit(&realm,"alice","delayed",&body).unwrap().state,ReceiptState::Received);
    let mut expires:serde_json::Value=serde_json::from_slice(&body).unwrap();expires["expires"]=serde_json::to_value(opportunity.cutoff).unwrap();
    assert_eq!(ingress.submit(&realm,"alice","expired-delayed",&serde_json::to_vec(&expires).unwrap()).unwrap().state,ReceiptState::Received);
    let after_cutoff=opportunity.cutoff.checked_add_millis(1).unwrap();writer.advance(after_cutoff).unwrap();assert_eq!(ingress.receipt(&realm,"alice","delayed").unwrap().state,ReceiptState::Rejected);
    assert_eq!(ingress.receipt(&realm,"alice","expired-delayed").unwrap().state,ReceiptState::Expired);
    let release=a2_release::load(&release_path,&a2_release::EngineDescriptor::current()).unwrap();let mut virtual_host=GameSession::new(a2_sim::World::new_shared(release.packs().content().clone(),release.packs().battle().clone(),17).told_in(release.packs().telling().clone()));
    let mut database=database(&url);
    let mut assigned=None;
    for row in database.query("SELECT payload,execution_digest FROM journal_batches WHERE realm=$1 ORDER BY position",&[&realm]).unwrap() {
        let batch:RecordedBatch=postcard::from_bytes(&row.get::<Vec<u8>>(0)).unwrap();assert!(batch.budget>0);
        for input in batch.inputs {if let a2_runtime::SessionInput::Act{..}=&input.input {assigned=Some(input.at);}virtual_host.submit_normalized(input).unwrap();}
        loop {let result=virtual_host.advance_through(batch.through,1).unwrap();if !result.more_due{break;}}
        assert_eq!(virtual_host.digest().as_slice(),row.get::<Vec<u8>>(1));
    }
    assert_eq!(assigned,Some(after_cutoff));assert_eq!(virtual_host.digest(),writer.digest().unwrap());
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn admission_refusal_is_atomic() {
    let binary=test_binary();
    for (table,operation) in [("controller_profiles","INSERT"),("control_grants","INSERT"),("profile_join_requests","INSERT"),("journal_batches","INSERT"),("outbox","INSERT"),("realm_head","UPDATE")] {
        let (url,realm,_)=fixture();
        let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
        let digest=writer.digest().unwrap();let position=writer.position();
        let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"entrant".into(),request_id:"atomic-enrollment".into()}};
        let mut database=database(&url);
        database.batch_execute("CREATE OR REPLACE FUNCTION reject_test_admission() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'injected admission failure'; END $$;").unwrap();
        let trigger=format!("admission_{}_{}",std::process::id(),NEXT.fetch_add(1,Ordering::SeqCst));
        database.batch_execute(&format!("CREATE TRIGGER {trigger} BEFORE {operation} ON {table} FOR EACH ROW WHEN (NEW.realm = '{realm}') EXECUTE FUNCTION reject_test_admission()")).unwrap();
        assert!(writer.execute_bridge(request.clone()).result.unwrap_err().message.contains("injected admission failure"),"{table}");
        assert!(writer.digest().is_err(),"{table}");
        database.batch_execute(&format!("DROP TRIGGER {trigger} ON {table}")).unwrap();
        let mut store=Store::connect_nominated_build(&url,binary).unwrap();
        assert_eq!(store.health(&realm).unwrap().position,position.to_string(),"{table}");
        for held in ["controller_profiles","control_grants","profile_join_requests","journal_batches","outbox"] {
            assert_eq!(database.query_one(&format!("SELECT count(*) FROM {held} WHERE realm=$1"),&[&realm]).unwrap().get::<i64>(0),0,"{table} left rows in {held}");
        }
        let mut recovered=RealmWriter::take_over(store,&realm).unwrap();
        assert_eq!(recovered.digest().unwrap(),digest,"{table}");
        let admitted=match recovered.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt:receipt@JoinReceipt::Admitted {..}}=>receipt,_=>panic!("retry did not admit after {table} rollback")};
        let committed_digest=recovered.digest().unwrap();let committed_position=recovered.position();
        match recovered.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt}=>assert_eq!(receipt,admitted),_=>panic!("retry returned another payload")};
        assert_eq!(recovered.digest().unwrap(),committed_digest);assert_eq!(recovered.position(),committed_position);
        let refusal=BridgeRequest {operation:BridgeOperation::Join {profile:"entrant".into(),request_id:"another-enrollment".into()},..request};
        match recovered.execute_bridge(refusal.clone()).result.unwrap() {BridgePayload::Join {receipt:JoinReceipt::Refused {reason:JoinRefusal::ProfileUsed,..}}=>{},_=>panic!("profile reuse was not refused")};
        assert_eq!(recovered.digest().unwrap(),committed_digest);assert_eq!(recovered.position(),committed_position);
        drop(recovered);
        let mut restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
        match restored.execute_bridge(refusal).result.unwrap() {BridgePayload::Join {receipt:JoinReceipt::Refused {reason:JoinRefusal::ProfileUsed,..}}=>{},_=>panic!("refusal did not survive recovery")};
        assert_eq!(restored.digest().unwrap(),committed_digest);
    }
}

fn edit_disposable_checkpoint(url:&str,realm:&str,release:&std::path::Path,edit:impl FnOnce(&mut a2_runtime::GameSession)) {
    let release=a2_release::load(release,&a2_release::EngineDescriptor::current()).unwrap();
    let mut database=database(url);
    let row=database.query_one("SELECT c.id,c.snapshot FROM checkpoints c JOIN realm_head h ON h.realm=c.realm AND h.checkpoint=c.id WHERE h.realm=$1",&[&realm]).unwrap();
    let id:i64=row.get(0);
    let mut session=a2_runtime::GameSession::restore(release.packs().content(),release.packs().battle(),&row.get::<Vec<u8>>(1)).unwrap();
    edit(&mut session);
    let snapshot=session.checkpoint();let digest=session.digest().to_vec();let checksum=a2_release::Digest::of(&snapshot).bytes().to_vec();
    a2_runtime::GameSession::restore(release.packs().content(),release.packs().battle(),&snapshot).unwrap();
    let next_order=i64::from(session.last_order())+1;
    let mut tx=database.transaction().unwrap();
    tx.execute("UPDATE checkpoints SET snapshot=$2,snapshot_digest=$3,execution_digest=$4 WHERE id=$1",&[&id,&snapshot,&checksum,&digest]).unwrap();
    tx.execute("UPDATE realm_head SET execution_digest=$2,next_order=$3 WHERE realm=$1",&[&realm,&digest,&next_order]).unwrap();
    tx.commit().unwrap();
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn admission_limits_dead_profile_and_ended_realm_survive_recovery() {
    let binary=test_binary();
    for scenario in ["capacity","names","dead-profile","ended"] {
        let (url,realm,release)=fixture();
        if scenario=="dead-profile" {
            let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
            writer.claim_profile("entrant",PlayerId(0)).unwrap();writer.checkpoint().unwrap();
        }
        edit_disposable_checkpoint(&url,&realm,&release,|session| {
            match scenario {
                "capacity"|"names"=>{
                    if scenario=="names" {
                        let eligible:std::collections::BTreeSet<_>=(0..session.world.content.names.len()).map(|index|a2_base::ids::NameId(u16::try_from(index).unwrap())).filter(|name|!session.world.content.is_retired(*name)&&!session.world.content.cast.iter().any(|member|member.handle==*name)).collect();
                        let used:std::collections::BTreeSet<_>=session.world.players.iter().map(|player|player.name).collect();
                        let mut replacements=eligible.difference(&used).copied();
                        for player in &mut session.world.players {if !eligible.contains(&player.name) {player.name=replacements.next().expect("fixture has unused eligible names");}}
                    }
                    loop {
                    if scenario=="capacity"&&session.world.players.len()>=usize::from(a2_server::MAX_ADMISSION_POPULATION) {break;}
                    let candidate=match session.world.admission_candidate(u16::MAX) {Ok(candidate)=>candidate,Err(a2_sim::world::AdmissionRefusal::NoName)=>break,Err(reason)=>panic!("unexpected fixture refusal: {reason:?}")};
                    let order=session.last_order()+1;
                    session.submit_normalized(a2_runtime::NormalizedInput {after:session.position(),at:session.now(),order,input:a2_runtime::SessionInput::Admit {actor:candidate.actor,name:candidate.name,population_limit:u16::MAX}}).unwrap();
                    let result=session.advance_through(session.now(),1).unwrap();
                    assert!(result.outcomes.iter().any(|outcome|outcome.order==order&&outcome.stage==a2_runtime::InputStage::Applied));
                    }
                },
                "dead-profile"=>{let player=&mut session.world.players[0];player.body.hp=0;player.life=a2_sim::Life::Dead {at:SimTime::ZERO,event:a2_base::ids::EventId(0)};},
                "ended"=>session.world.finish_stalled(),
                _=>unreachable!(),
            }
        });
        let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
        let digest=writer.digest().unwrap();let position=writer.position();
        let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"entrant".into(),request_id:"refused".into()}};
        let receipt=match writer.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt:receipt@JoinReceipt::Refused {..}}=>receipt,_=>panic!("{scenario} was admitted")};
        let expected=match scenario {"capacity"=>JoinRefusal::Capacity,"names"=>JoinRefusal::NoName,"dead-profile"=>JoinRefusal::ProfileUsed,"ended"=>JoinRefusal::RealmEnded,_=>unreachable!()};
        if let JoinReceipt::Refused {reason,..}=&receipt {
            assert_eq!(*reason,expected,"{scenario}");
        }
        assert_eq!(writer.digest().unwrap(),digest);assert_eq!(writer.position(),position);
        drop(writer);
        let mut restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
        match restored.execute_bridge(request).result.unwrap() {BridgePayload::Join {receipt:held}=>assert_eq!(held,receipt),_=>panic!("refusal retry returned another payload")};
        assert_eq!(restored.digest().unwrap(),digest);assert_eq!(restored.position(),position);
    }
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn concurrent_profile_joins_preserve_dense_actors_and_exactly_once_receipts() {
    let (url,realm,_)=fixture();
    let binary=test_binary();
    let writer=std::sync::Arc::new(std::sync::Mutex::new(RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap()));
    let start=std::sync::Arc::new(std::sync::Barrier::new(4));
    let joined=std::thread::scope(|scope| {
    let workers:Vec<_>=["one","two","one","two"].into_iter().map(|profile| {
        let writer=writer.clone();let start=start.clone();let realm=realm.clone();
        scope.spawn(move|| {
            start.wait();
            let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm,operation:BridgeOperation::Join {profile:profile.into(),request_id:"same-enrollment".into()}};
            let receipt=match writer.lock().unwrap().execute_bridge(request).result.unwrap() {BridgePayload::Join {receipt}=>receipt,_=>panic!("join returned another payload")};
            (profile,receipt)
        })
    }).collect();
    workers.into_iter().map(|worker|worker.join().unwrap()).collect::<Vec<_>>()
    });
    let receipt_for=|profile|joined.iter().filter(|(held,_)|*held==profile).map(|(_,receipt)|receipt.clone()).collect::<Vec<_>>();
    let first=receipt_for("one");let second=receipt_for("two");
    assert_eq!(first[0],first[1]);assert_eq!(second[0],second[1]);
    let mut actors:Vec<_>=[&first[0],&second[0]].into_iter().map(|receipt|match receipt {JoinReceipt::Admitted {identity,..}=>identity.actor,_=>panic!("concurrent join was refused")}).collect();actors.sort();
    assert_eq!(actors[1].0,actors[0].0+1);
    let mut database=database(&url);
    for table in ["controller_profiles","control_grants","profile_join_requests","journal_batches"] {
        assert_eq!(database.query_one(&format!("SELECT count(*) FROM {table} WHERE realm=$1"),&[&realm]).unwrap().get::<i64>(0),2,"{table}");
    }
    let digest=writer.lock().unwrap().digest().unwrap();drop(writer);
    let restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();assert_eq!(restored.digest().unwrap(),digest);
}

#[test]
#[ignore="requires explicit local PostgreSQL and compiled release"]
fn admission_lost_commit_ack_recovers_the_original_join_receipt() {
    use std::io::{Read,Write};use std::net::{TcpListener,TcpStream,Shutdown};use std::sync::{Arc,atomic::AtomicBool};
    let (url,realm,_)=fixture();
    let binary=test_binary();
    let config=a2_server::pg::Config::parse(&url).unwrap();
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();let port=listener.local_addr().unwrap().port();
    let drop_ack=Arc::new(AtomicBool::new(false));let control=drop_ack.clone();
    std::thread::scope(|scope| {
    let proxy=scope.spawn(move|| {
        let (mut caller,_)=listener.accept().unwrap();let mut backend=TcpStream::connect((config.host.as_str(),config.port)).unwrap();
        caller.set_read_timeout(Some(std::time::Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS))).unwrap();
        backend.set_read_timeout(Some(std::time::Duration::from_millis(a2_server::MAX_DATABASE_SILENCE_MILLIS))).unwrap();
        let mut request=caller.try_clone().unwrap();let mut upstream=backend.try_clone().unwrap();
        std::thread::scope(|scope| {
        let sender=scope.spawn(move||{let _=std::io::copy(&mut request,&mut upstream);});
        loop {
            let mut header=[0u8;5];if backend.read_exact(&mut header).is_err(){break;}
            let length=u32::from_be_bytes(header[1..].try_into().unwrap());assert!((4..=16*1024*1024).contains(&length));
            let mut payload=vec![0u8;(length-4) as usize];backend.read_exact(&mut payload).unwrap();
            if header[0]==b'C'&&payload==b"COMMIT\0"&&control.load(Ordering::SeqCst) {backend.shutdown(Shutdown::Both).unwrap();caller.shutdown(Shutdown::Both).unwrap();break;}
            if caller.write_all(&header).and_then(|()|caller.write_all(&payload)).is_err(){break;}
        }
        let _=backend.shutdown(Shutdown::Both);let _=caller.shutdown(Shutdown::Both);sender.join().unwrap();
        });
    });
    let config=a2_server::pg::Config::parse(&url).unwrap();
    let proxy_url=format!("postgres://{}@127.0.0.1:{}/{}",config.user,port,config.dbname.as_deref().unwrap_or(""));
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&proxy_url,binary).unwrap(),&realm).unwrap();
    let position=writer.position();
    let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"entrant".into(),request_id:"uncertain-enrollment".into()}};
    drop_ack.store(true,Ordering::SeqCst);
    assert_eq!(writer.execute_bridge(request.clone()).result.unwrap_err().category,BridgeErrorCategory::UnavailableWriter);assert!(writer.digest().is_err());
    drop(writer);proxy.join().unwrap();
    let mut restored=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    assert_eq!(restored.position(),position+1);let digest=restored.digest().unwrap();
    let receipt=match restored.execute_bridge(request.clone()).result.unwrap() {BridgePayload::Join {receipt:receipt@JoinReceipt::Admitted {..}}=>receipt,_=>panic!("committed admission did not survive lost acknowledgement")};
    assert_eq!(restored.position(),position+1);assert_eq!(restored.digest().unwrap(),digest);
    drop(restored);
    let mut recovered=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    match recovered.execute_bridge(request).result.unwrap() {BridgePayload::Join {receipt:held}=>assert_eq!(held,receipt),_=>panic!("retry returned another payload")};
    assert_eq!(recovered.digest().unwrap(),digest);
    });
}

#[test]
#[ignore="requires explicit local PostgreSQL and the twenty-person MVP release"]
fn the_mvp_population_refuses_a_twenty_first_actor() {
    let (url,realm,_)=fixture();
    let binary=test_binary();
    let before=Store::connect_nominated_build(&url,binary).unwrap().roster(&realm).unwrap();
    assert_eq!(before.players.len(),20,"run this drill against the twenty-person MVP release");
    let mut writer=RealmWriter::take_over(Store::connect_nominated_build(&url,binary).unwrap(),&realm).unwrap();
    let digest=writer.digest().unwrap();let position=writer.position();
    let request=BridgeRequest {protocol:BRIDGE_PROTOCOL,realm:realm.clone(),operation:BridgeOperation::Join {profile:"entrant".into(),request_id:"full-population".into()}};
    let receipt=match writer.execute_bridge(request).result.unwrap() {BridgePayload::Join {receipt}=>receipt,_=>panic!("join did not answer with a receipt")};
    assert_eq!(receipt,JoinReceipt::Refused {request_id:"full-population".into(),reason:JoinRefusal::Capacity});
    assert_eq!(writer.digest().unwrap(),digest,"a refusal leaves the world unchanged");
    assert_eq!(writer.position(),position,"a refusal commits no input");
    drop(writer);
    let after=Store::connect_nominated_build(&url,binary).unwrap().roster(&realm).unwrap();
    assert_eq!(after.players.len(),20,"the refusal left the canonical population at twenty");
    assert!(after.players.iter().all(|player|player.controller=="heuristic"),"no extra actor was admitted");
}
