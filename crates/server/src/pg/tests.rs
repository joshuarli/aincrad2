use super::*;
use std::net::TcpListener;
use std::thread::{self, JoinHandle};

fn frame(tag: u8, body: &[u8]) -> Vec<u8> {
    let mut bytes = vec![tag];
    bytes.extend_from_slice(&(u32::try_from(body.len() + 4).unwrap()).to_be_bytes());
    bytes.extend_from_slice(body);
    bytes
}
fn cstr(text: &str) -> Vec<u8> { let mut bytes = text.as_bytes().to_vec(); bytes.push(0); bytes }
fn error_body(fields: &[(u8, &str)]) -> Vec<u8> {
    let mut body = Vec::new();
    for (field, value) in fields { body.push(*field); body.extend(cstr(value)); }
    body.push(0);
    body
}
fn decoded(tag: u8, body: &[u8]) -> Result<Backend, String> { decode(tag, body.to_vec()) }

#[test]
fn url_names_endpoint_user_database_and_application_but_drops_the_password() {
    let config = Config::parse("postgresql://real%20user:secret@db.local:6543/realm%2Fone?application_name=a2-drill%3Dx").unwrap();
    assert_eq!(config, Config { host: "db.local".into(), port: 6543, user: "real user".into(), dbname: Some("realm/one".into()), application_name: Some("a2-drill=x".into()) });
    let config = Config::parse("postgres://aincrad@127.0.0.1").unwrap();
    assert_eq!((config.port, config.dbname, config.application_name), (5432, None, None));
    let config = Config::parse("postgres://aincrad@[::1]:5433/").unwrap();
    assert_eq!((config.host.as_str(), config.port, config.dbname), ("::1", 5433, None));
}

#[test]
fn url_outside_the_supported_shape_is_refused() {
    for (url, expected) in [
        ("mysql://aincrad@host/db", "postgres://"),
        ("postgres://host/db", "user"),
        ("postgres://:pw@host/db", "user"),
        ("postgres://aincrad@/db", "Unix sockets"),
        ("postgres://aincrad@a,b/db", "several hosts"),
        ("postgres://aincrad@host:99999/db", "port"),
        ("postgres://aincrad@host/db?sslmode=require", "sslmode"),
        ("postgres://aincrad@host/db?application_name", "no value"),
        ("postgres://aincrad@host/db?application_name=a&application_name=b", "repeats"),
        ("postgres://ainc%2@host/db", "percent escape"),
        ("postgres://aincrad@[::1/db", "unclosed"),
    ] {
        match Config::parse(url) { Err(Error::Usage(message)) => assert!(message.contains(expected), "{url}: {message}"), other => panic!("{url}: {other:?}") }
    }
}

#[test]
fn frames_carry_their_tag_and_a_length_that_counts_itself() {
    let bytes = [frame(b'Z', b"I"), frame(b'1', b"")].concat();
    let mut reader = bytes.as_slice();
    assert_eq!(read_frame(&mut reader).unwrap(), (b'Z', b"I".to_vec()));
    assert_eq!(read_frame(&mut reader).unwrap(), (b'1', Vec::new()));
    assert_eq!(read_frame(&mut reader).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(read_frame(&mut [b'Z', 0, 0, 0, 3].as_slice()).unwrap_err().kind(), io::ErrorKind::InvalidData);
    assert_eq!(read_frame(&mut [b'D', 0x7f, 0xff, 0xff, 0xff].as_slice()).unwrap_err().kind(), io::ErrorKind::InvalidData, "a corrupt length must not allocate");
    assert_eq!(read_frame(&mut [b'Z', 0, 0, 0, 6, b'I'].as_slice()).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn data_rows_keep_nulls_apart_from_empty_values() {
    let mut body = 3u16.to_be_bytes().to_vec();
    body.extend((-1i32).to_be_bytes());
    body.extend(0i32.to_be_bytes());
    body.extend(2i32.to_be_bytes());
    body.extend(b"ab");
    let Backend::DataRow { body: stored, fields } = decoded(b'D', &body).unwrap() else { panic!("not a data row") };
    assert_eq!(fields, vec![None, Some(10..10), Some(14..16)]);
    assert_eq!(&stored[14..16], b"ab");
    let mut long = body.clone();
    long.push(0);
    assert!(decoded(b'D', &long).unwrap_err().contains("trailing"));
    assert!(decoded(b'D', &body[..body.len() - 1]).unwrap_err().contains("ends early"));
}

#[test]
fn server_errors_keep_sqlstate_message_and_unlocalized_severity() {
    let body = error_body(&[(b'S', "FEHLER"), (b'V', "ERROR"), (b'C', "23505"), (b'M', "duplicate key value violates unique constraint"), (b'D', "Key (id)=(1) already exists."), (b'R', "_bt_check_unique")]);
    let Backend::ErrorResponse(error) = decoded(b'E', &body).unwrap() else { panic!("not an error") };
    assert_eq!(error, ServerError { severity: "ERROR".into(), code: "23505".into(), message: "duplicate key value violates unique constraint".into(), detail: Some("Key (id)=(1) already exists.".into()), hint: None });
    assert_eq!(Error::Server(error).to_string(), "PostgreSQL 23505: duplicate key value violates unique constraint");
    let localized_only = error_body(&[(b'S', "ERROR"), (b'C', "40001"), (b'M', "could not serialize access")]);
    assert!(matches!(decoded(b'E', &localized_only).unwrap(), Backend::ErrorResponse(ServerError { severity, .. }) if severity == "ERROR"));
    assert!(decoded(b'E', &error_body(&[(b'V', "ERROR"), (b'M', "no code")])).unwrap_err().contains("SQLSTATE"));
    assert_eq!(decoded(b'N', &error_body(&[(b'V', "NOTICE"), (b'C', "42P07"), (b'M', "relation exists, skipping")])).unwrap(), Backend::Notice);
}

#[test]
fn descriptions_yield_parameter_and_column_types_in_order() {
    let mut parameters = 2u16.to_be_bytes().to_vec();
    parameters.extend(TEXT.to_be_bytes());
    parameters.extend(INT8.to_be_bytes());
    assert_eq!(decoded(b't', &parameters).unwrap(), Backend::ParameterDescription(vec![TEXT, INT8]));
    let mut columns = 1u16.to_be_bytes().to_vec();
    columns.extend(cstr("count"));
    columns.extend(0u32.to_be_bytes());
    columns.extend(0u16.to_be_bytes());
    columns.extend(INT8.to_be_bytes());
    columns.extend(8u16.to_be_bytes());
    columns.extend((-1i32).to_be_bytes());
    columns.extend(0u16.to_be_bytes());
    assert_eq!(decoded(b'T', &columns).unwrap(), Backend::RowDescription(vec![INT8]));
    assert_eq!(decoded(b'C', &cstr("INSERT 0 3")).unwrap(), Backend::CommandComplete("INSERT 0 3".into()));
    assert_eq!(decoded(b'S', &[cstr("client_encoding"), cstr("UTF8")].concat()).unwrap(), Backend::ParameterStatus { name: "client_encoding".into(), value: "UTF8".into() });
}

#[test]
fn messages_outside_the_supported_protocol_are_refused() {
    assert!(decoded(b'Z', b"X").unwrap_err().contains("transaction status"));
    assert!(decoded(b'Z', b"II").unwrap_err().contains("trailing"));
    assert!(decoded(b'G', &[0, 0, 0]).unwrap_err().contains("COPY"));
    assert!(decoded(b's', b"").unwrap_err().contains("portal suspended"));
    assert!(decoded(b'?', b"").unwrap_err().contains("unknown backend message"));
    assert!(decoded(b'C', b"SELECT 1").unwrap_err().contains("terminator"));
}

#[test]
fn command_tags_report_affected_rows() {
    assert_eq!(affected_rows("INSERT 0 3"), 3);
    assert_eq!(affected_rows("UPDATE 1"), 1);
    assert_eq!(affected_rows("SELECT 0"), 0);
    assert_eq!(affected_rows("BEGIN"), 0);
}

#[test]
fn parameters_encode_only_for_the_server_type_they_match() {
    assert_eq!(7i64.to_sql(INT8).unwrap(), Some(vec![0, 0, 0, 0, 0, 0, 0, 7]));
    assert_eq!((-2i32).to_sql(INT4).unwrap(), Some(vec![0xff, 0xff, 0xff, 0xfe]));
    assert_eq!(true.to_sql(BOOL).unwrap(), Some(vec![1]));
    assert_eq!("realm".to_sql(NAME).unwrap(), Some(b"realm".to_vec()));
    assert_eq!(String::from("é").to_sql(TEXT).unwrap(), Some("é".as_bytes().to_vec()));
    assert_eq!(vec![0u8, 1].to_sql(BYTEA).unwrap(), Some(vec![0, 1]));
    assert_eq!(None::<String>.to_sql(TEXT).unwrap(), None);
    assert!(7i32.to_sql(INT8).unwrap_err().contains("bigint"), "an integer is not silently widened");
    assert!(7i64.to_sql(TEXT).unwrap_err().contains("i64"));
    assert!(None::<i64>.to_sql(TEXT).unwrap_err().contains("text"), "NULL is still typed");
    assert!("x".to_sql(705).unwrap_err().contains("type oid 705"), "untyped placeholders need a cast");
}

#[test]
fn columns_decode_only_from_the_server_type_they_match() {
    let row = Row { columns: vec![INT8, INT4, BOOL, TEXT, BYTEA, TEXT].into(), body: [&5i64.to_be_bytes()[..], &(-3i32).to_be_bytes(), &[1], b"name", &[9, 8]].concat(), fields: vec![Some(0..8), Some(8..12), Some(12..13), Some(13..17), Some(17..19), None] };
    assert_eq!(row.get::<i64>(0), 5);
    assert_eq!(row.get::<i32>(1), -3);
    assert!(row.get::<bool>(2));
    assert_eq!(row.get::<String>(3), "name");
    assert_eq!(row.get::<Vec<u8>>(4), vec![9, 8]);
    assert_eq!(row.get::<Option<String>>(5), None);
    assert_eq!(row.get::<Option<i64>>(0), Some(5));
    assert!(row.try_get::<String>(5).unwrap_err().to_string().contains("NULL"));
    assert!(row.try_get::<i32>(0).unwrap_err().to_string().contains("bigint"));
    assert!(row.try_get::<Option<i64>>(5).unwrap_err().to_string().contains("text"));
    assert!(row.try_get::<i64>(6).unwrap_err().to_string().contains("does not exist"));
}

/// Serves one connection with the given script, returning a URL for it.
fn fake_server(script: impl FnOnce(TcpStream) + Send + 'static) -> (String, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = thread::spawn(move || { let (stream, _) = listener.accept().unwrap(); script(stream); });
    (format!("postgres://tester:ignored@127.0.0.1:{port}/db"), handle)
}
fn read_startup(stream: &mut TcpStream) -> Vec<u8> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).unwrap();
    let mut body = vec![0; usize::try_from(u32::from_be_bytes(length)).unwrap() - 4];
    stream.read_exact(&mut body).unwrap();
    body
}
fn read_until_sync(stream: &mut TcpStream) -> Vec<(u8, Vec<u8>)> {
    let mut frames = Vec::new();
    loop { let (tag, body) = read_frame(stream).unwrap(); frames.push((tag, body)); if tag == b'S' { return frames; } }
}
fn connect(url: &str) -> Result<Client, Error> { Client::connect(url, Duration::from_secs(5), Duration::from_secs(5)) }

#[test]
fn password_authentication_is_refused_by_name() {
    for (request, method) in [([&10i32.to_be_bytes()[..], b"SCRAM-SHA-256\0\0"].concat(), "SASL (SCRAM-SHA-256)"), ([&5i32.to_be_bytes()[..], b"salt"].concat(), "MD5 password"), (3i32.to_be_bytes().to_vec(), "cleartext password")] {
        let (url, server) = fake_server(move |mut stream| {
            let startup = read_startup(&mut stream);
            let startup = String::from_utf8_lossy(&startup);
            assert!(startup.contains("user\0tester\0") && startup.contains("database\0db\0") && startup.contains("client_encoding\0UTF8\0"), "{startup:?}");
            assert!(!startup.contains("ignored"), "the password never leaves the client");
            stream.write_all(&frame(b'R', &request)).unwrap();
        });
        match connect(&url) { Err(Error::Connection(message)) => assert!(message.contains(method) && message.contains("trust authentication only"), "{message}"), Err(other) => panic!("{other}"), Ok(_) => panic!("{method} accepted") }
        server.join().unwrap();
    }
}

#[test]
fn a_server_error_leaves_the_connection_ready_for_the_next_statement() {
    let (url, server) = fake_server(|mut stream| {
        read_startup(&mut stream);
        let startup = [frame(b'R', &0i32.to_be_bytes()), frame(b'S', &[cstr("client_encoding"), cstr("UTF8")].concat()), frame(b'K', &[0; 8]), frame(b'Z', b"I")].concat();
        stream.write_all(&startup).unwrap();
        let prepare = read_until_sync(&mut stream);
        assert_eq!(prepare.iter().map(|(tag, _)| *tag).collect::<Vec<_>>(), vec![b'P', b'D', b'S']);
        let mut parameters = 1u16.to_be_bytes().to_vec();
        parameters.extend(INT8.to_be_bytes());
        let mut columns = 1u16.to_be_bytes().to_vec();
        columns.extend([cstr("value"), 0u32.to_be_bytes().to_vec(), 0u16.to_be_bytes().to_vec(), INT8.to_be_bytes().to_vec(), 8u16.to_be_bytes().to_vec(), (-1i32).to_be_bytes().to_vec(), 0u16.to_be_bytes().to_vec()].concat());
        let notice = frame(b'N', &error_body(&[(b'V', "NOTICE"), (b'C', "00000"), (b'M', "informational")]));
        stream.write_all(&[frame(b'1', b""), notice, frame(b't', &parameters), frame(b'T', &columns), frame(b'Z', b"I")].concat()).unwrap();
        let execute = read_until_sync(&mut stream);
        assert_eq!(execute.iter().map(|(tag, _)| *tag).collect::<Vec<_>>(), vec![b'B', b'E', b'S']);
        assert!(execute[0].1.windows(12).any(|window| window == [0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 42]), "binary bigint parameter");
        let mut row = 1u16.to_be_bytes().to_vec();
        row.extend(8i32.to_be_bytes());
        row.extend(7i64.to_be_bytes());
        stream.write_all(&[frame(b'2', b""), frame(b'D', &row), frame(b'C', &cstr("SELECT 1")), frame(b'Z', b"I")].concat()).unwrap();
        read_until_sync(&mut stream);
        stream.write_all(&[frame(b'E', &error_body(&[(b'V', "ERROR"), (b'C', "42P01"), (b'M', "relation \"missing\" does not exist")])), frame(b'Z', b"I")].concat()).unwrap();
        let (tag, _) = read_frame(&mut stream).unwrap();
        assert_eq!(tag, b'Q');
        stream.write_all(&[frame(b'C', &cstr("SET")), frame(b'Z', b"I")].concat()).unwrap();
        assert_eq!(read_frame(&mut stream).unwrap().0, b'X', "a dropped client says goodbye");
    });
    let mut client = connect(&url).unwrap();
    assert_eq!(client.parameter("client_encoding"), Some("UTF8"));
    assert_eq!(client.query_one("SELECT $1 - 35", &[&42i64]).unwrap().get::<i64>(0), 7);
    match client.query("SELECT * FROM missing", &[]) { Err(Error::Server(error)) => assert_eq!(error.code, "42P01"), other => panic!("{:?}", other.map(|rows| rows.len())) }
    client.batch_execute("SET lock_timeout=5000").unwrap();
    drop(client);
    server.join().unwrap();
}
