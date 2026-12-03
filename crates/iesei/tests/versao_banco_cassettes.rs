use iesei::banco_cassettes::iniciar;
use rusqlite::Connection;

include!("support/versao_banco_cassettes.rs");

#[test]
fn versao_nominal_do_banco_descartavel() {
    let banco = Connection::open_in_memory().unwrap();
    iniciar(&banco).unwrap();
    assert!(banco.is_autocommit());
    let versao: i64 = banco
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(versao, EXPECTED_USER_VERSION);
}
