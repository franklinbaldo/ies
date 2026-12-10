pub(super) fn acao_do_pedido(cab: &[u8]) -> String {
    let primeira = std::str::from_utf8(cab).unwrap().lines().next().unwrap();
    let metodo = primeira.split_whitespace().next().unwrap();
    let acao = primeira
        .split("acao=")
        .nth(1)
        .and_then(|s| s.split(&['&', ' '][..]).next())
        .unwrap_or("sem_acao");
    if acao == "documento_gerar_multiplo" {
        let etapa = if primeira.contains("acao_origem=documento_gerar_multiplo") {
            "geração"
        } else {
            "seleção"
        };
        return format!("{metodo} {acao} {etapa}");
    }
    format!("{metodo} {acao}")
}
