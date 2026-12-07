"""Resumo estrutural de grupos de contatos, sem valores de campos ou URLs."""

import base64
from html.parser import HTMLParser
from urllib.parse import parse_qs, urlsplit

ACOES = {"grupo_contato_listar", "grupo_contato_cadastrar", "grupo_contato_alterar",
         "grupo_contato_excluir", "grupo_contato_consultar"}
FORM_LISTA = "frmGrupoContatoLista"
FORM_CADASTRO = "frmGrupoContatoCadastro"
CAMPOS = {"hdnInfraTipoPagina", "hdnInfraNroItens", "hdnInfraItens",
          "hdnInfraItensSelecionados", "hdnInfraItemId", "hdnIdGrupoContato",
          "txtNome", "txaDescricao", "selContatos", "hdnContatos", "hdnIdContato",
          "sbmCadastrarGrupoContato", "sbmAlterarGrupoContato", "hdnInfraItensHash",
          "hdnInfraSelecoes", "hdnInfraCampoOrd", "hdnInfraTipoOrd"}
VAZIOS = {"area_ausente", "area_ambigua", "area_preenchida", "area_vazia"}


class Estrutura(HTMLParser):
    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.form = None
        self.forms = []
        self.campos = []
        self.areas = []
        self.area = None
        self.divs = 0

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag == "form":
            self.form = a.get("id")
            self.forms.append(self.form)
        if self.area is not None:
            self.areas[self.area] = False
            if tag == "div":
                self.divs += 1
        if self.form == FORM_LISTA and tag == "div" and a.get("id") == "divInfraAreaTabela":
            self.areas.append(True)
            if self.area is None:
                self.area = len(self.areas) - 1
                self.divs = 1
        if self.form in (FORM_LISTA, FORM_CADASTRO) and tag in ("input", "textarea", "select", "button"):
            nome = a.get("name") or a.get("id")
            if nome in CAMPOS:
                zero = tag == "input" and a.get("type") == "hidden" and a.get("value") == "0" and "disabled" not in a
                self.campos.append((self.form, nome, zero))

    def handle_endtag(self, tag):
        if tag == "div" and self.area is not None:
            self.divs -= 1
            if not self.divs:
                self.area = None
        if tag == "form":
            self.form = None

    def handle_data(self, data):
        if self.area is not None and data.strip():
            self.areas[self.area] = False

    def resumo(self):
        area = "area_ausente" if not self.areas else "area_ambigua" if len(self.areas) != 1 else "area_vazia" if self.areas[0] and self.area is None else "area_preenchida"
        contadores = [z for f, n, z in self.campos if f == FORM_LISTA and n == "hdnInfraNroItens"]
        return {"form_lista": self.forms.count(FORM_LISTA), "form_cadastro": self.forms.count(FORM_CADASTRO),
                "area": area, "contador": "ausente" if not contadores else "ambiguo" if len(contadores) != 1 else "zero_oculto" if contadores[0] else "outro",
                "campos_lista": sorted(n for f, n, _ in self.campos if f == FORM_LISTA),
                "campos_cadastro": sorted(n for f, n, _ in self.campos if f == FORM_CADASTRO)}


def resumir(interacoes):
    saida = []
    for passo, interacao in enumerate(interacoes):
        req = interacao.get("request") or {}
        acao = req.get("operation")
        metodo = req.get("method")
        if acao not in ACOES or metodo not in ("GET", "POST"):
            continue
        resp = interacao.get("response") or {}
        status = resp.get("status_code")
        item = {"passo": passo, "acao": acao, "metodo": metodo,
                "status": status if type(status) is int else None}
        if metodo == "GET" and status == 200 and resp.get("body_base64") is not None:
            parser = Estrutura()
            parser.feed(base64.b64decode(resp["body_base64"], validate=True).decode("latin-1"))
            parser.close()
            item.update(parser.resumo())
        if metodo == "POST" and status == 302:
            headers = resp.get("headers") or {}
            destino = next((v for k, v in headers.items() if k.lower() == "location" and isinstance(v, str)), "")
            args = parse_qs(urlsplit(destino).query, keep_blank_values=True)
            a = args.get("acao", [])
            item["destino"] = a[0] if len(a) == 1 and a[0] in ACOES else "outro_ou_ausente"
            ids = args.get("id_grupo_contato", [])
            item["id_grupo_contato"] = ("ausente" if not ids else "ambiguo" if len(ids) != 1
                                        else "vazio" if not ids[0] else "presente")
            item["ancora_presente"] = bool(urlsplit(destino).fragment)
        saida.append(item)
    return saida
