//! The store's PostgreSQL client against a real server supplied by the operator.
use std::time::Duration;
use a2_server::pg::{Client, Error};

fn url() -> String { std::env::var("A2_SERVER_TEST_DATABASE").expect("set A2_SERVER_TEST_DATABASE to a disposable local PostgreSQL database") }
fn connect(url: &str, io_timeout: Duration) -> Client { Client::connect(url, Duration::from_secs(5), io_timeout).unwrap() }
fn server_code(error: Error) -> String { match error { Error::Server(error) => error.code, other => panic!("expected a server error, got {other}") } }

#[test]
#[ignore = "requires explicit local PostgreSQL"]
fn every_bound_type_round_trips_with_nulls() {
    let mut client = connect(&url(), Duration::from_secs(15));
    client.batch_execute("CREATE TEMP TABLE kinds (t text, v varchar(8), b bigint, i integer, f boolean, y bytea, n text, nb bigint, ny bytea)").unwrap();
    let text = String::from("é\u{1F5E1}");
    let inserted = client.execute("INSERT INTO kinds VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)", &[&text, &"short", &i64::MIN, &-7i32, &true, &vec![0u8, 255, 0], &None::<String>, &Some(5i64), &None::<Vec<u8>>]).unwrap();
    assert_eq!(inserted, 1);
    let row = client.query_one("SELECT t,v,b,i,f,y,n,nb,ny FROM kinds WHERE t=$1 AND b=$2", &[&text.as_str(), &i64::MIN]).unwrap();
    assert_eq!(row.get::<String>(0), text);
    assert_eq!(row.get::<String>(1), "short");
    assert_eq!(row.get::<i64>(2), i64::MIN);
    assert_eq!(row.get::<i32>(3), -7);
    assert!(row.get::<bool>(4));
    assert_eq!(row.get::<Vec<u8>>(5), vec![0, 255, 0]);
    assert_eq!(row.get::<Option<String>>(6), None);
    assert_eq!(row.get::<Option<i64>>(7), Some(5));
    assert_eq!(row.get::<Option<Vec<u8>>>(8), None);
    let big = vec![7u8; 3 * 1024 * 1024];
    let back = client.query_one("SELECT $1::bytea", &[&big]).unwrap().get::<Vec<u8>>(0);
    assert_eq!(back, big, "multi-megabyte values cross in both directions");
    assert_eq!(client.query_one("SELECT count(*), current_user::name FROM kinds", &[]).unwrap().get::<i64>(0), 1);
    assert_eq!(client.execute("UPDATE kinds SET i=i+1", &[]).unwrap(), 1);
    assert!(client.query_opt("SELECT 1::integer FROM kinds WHERE false", &[]).unwrap().is_none());
}

#[test]
#[ignore = "requires explicit local PostgreSQL"]
fn errors_name_their_sqlstate_and_leave_the_connection_usable() {
    let mut client = connect(&url(), Duration::from_secs(15));
    client.batch_execute("CREATE TEMP TABLE once (id bigint PRIMARY KEY)").unwrap();
    client.execute("INSERT INTO once VALUES ($1)", &[&1i64]).unwrap();
    assert_eq!(server_code(client.execute("INSERT INTO once VALUES ($1)", &[&1i64]).unwrap_err()), "23505");
    assert_eq!(server_code(client.query("SELECT * FROM no_such_table", &[]).unwrap_err()), "42P01");
    {
        let mut transaction = client.transaction().unwrap();
        transaction.execute("INSERT INTO once VALUES ($1)", &[&2i64]).unwrap();
        assert_eq!(server_code(transaction.execute("INSERT INTO once VALUES ($1)", &[&1i64]).unwrap_err()), "23505");
        assert_eq!(server_code(transaction.query("SELECT 1", &[]).unwrap_err()), "25P02", "an aborted transaction accepts only a rollback");
    }
    assert_eq!(client.query_one("SELECT count(*) FROM once", &[]).unwrap().get::<i64>(0), 1, "dropping the guard rolled back");
    let mut transaction = client.transaction().unwrap();
    assert!(transaction.execute("INSERT INTO once VALUES ($1)", &[&1i64]).is_err());
    match transaction.commit().unwrap_err() { Error::Usage(message) => assert!(message.contains("rolled back"), "{message}"), other => panic!("{other}") }
    let mut transaction = client.transaction().unwrap();
    transaction.execute("INSERT INTO once VALUES ($1)", &[&3i64]).unwrap();
    transaction.commit().unwrap();
    assert_eq!(client.query_one("SELECT count(*) FROM once", &[]).unwrap().get::<i64>(0), 2);
    assert_eq!(server_code(client.batch_execute("SELECT 1; SELECT 1/0; SELECT 2").unwrap_err()), "22012");
    client.batch_execute("SET statement_timeout=200").unwrap();
    assert_eq!(server_code(client.query("SELECT pg_sleep(1)", &[]).unwrap_err()), "57014");
    assert_eq!(client.query_one("SELECT 1::bigint", &[]).unwrap().get::<i64>(0), 1);
}

#[test]
#[ignore = "requires explicit local PostgreSQL"]
fn caller_mistakes_fail_before_the_statement_runs() {
    let mut client = connect(&url(), Duration::from_secs(15));
    client.batch_execute("CREATE TEMP TABLE narrow (n integer, t text)").unwrap();
    for (result, expected) in [
        (client.execute("INSERT INTO narrow VALUES ($1,$2)", &[&1i32]).map(|_| ()), "takes 2 parameters"),
        (client.execute("INSERT INTO narrow VALUES ($1,$2)", &[&1i64, &"x"]).map(|_| ()), "$1"),
        (client.query("SELECT $1::bigint", &[&1i32]).map(|_| ()), "bigint"),
        (client.query_one("SELECT n FROM narrow", &[]).map(|_| ()), "exactly one"),
        (client.query_opt("SELECT 1 UNION ALL SELECT 2", &[]).map(|_| ()), "at most one"),
    ] {
        match result { Err(Error::Usage(message)) => assert!(message.contains(expected), "{message}"), other => panic!("{expected}: {other:?}") }
    }
    assert_eq!(client.query_one("SELECT count(*) FROM narrow", &[]).unwrap().get::<i64>(0), 0, "no mistaken row was written");
}

#[test]
#[ignore = "requires explicit local PostgreSQL"]
fn sessions_carry_their_name_and_fail_loudly_when_ended_or_stalled() {
    let url = url();
    let separator = if url.contains('?') { '&' } else { '?' };
    let tag = format!("a2-pg-client-{}", std::process::id());
    let mut named = connect(&format!("{url}{separator}application_name={tag}"), Duration::from_secs(15));
    assert_eq!(named.parameter("application_name"), Some(tag.as_str()));
    assert!(named.parameter("server_version").is_some());
    let mut observer = connect(&url, Duration::from_secs(15));
    let pid: i32 = observer.query_one("SELECT pid FROM pg_stat_activity WHERE application_name=$1", &[&tag]).unwrap().get(0);
    assert!(observer.query_one("SELECT pg_terminate_backend($1)", &[&pid]).unwrap().get::<bool>(0));
    let ended = named.query("SELECT 1", &[]).unwrap_err();
    assert!(matches!(&ended, Error::Connection(_)) || matches!(&ended, Error::Server(error) if error.severity == "FATAL"), "{ended}");
    assert!(matches!(named.query("SELECT 1", &[]).unwrap_err(), Error::Connection(message) if message.contains("unusable")));
    let mut stalled = connect(&url, Duration::from_millis(300));
    match stalled.query("SELECT pg_sleep(2)", &[]).unwrap_err() { Error::Connection(message) => assert!(message.contains("I/O timeout"), "{message}"), other => panic!("{other}") }
    assert!(stalled.batch_execute("SELECT 1").is_err(), "a timed-out connection is not reused");
}
