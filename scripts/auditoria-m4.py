"""Auditoria M4 do Aero: zero telemetria e acessibilidade básica da casca.

Uso: python -I scripts/auditoria-m4.py  (gera docs/auditoria-m4-dados.json)
Análise estática: não substitui teste com leitor de tela, e o relatório diz isso.
"""
import json
import pathlib
import re

RAIZ = pathlib.Path(__file__).resolve().parent.parent
ASSETS = RAIZ / "crates" / "aero" / "assets"

# Crates que indicariam cliente de rede próprio do Aero (telemetria/atualização escondida).
CRATES_REDE = ["reqwest", "hyper", "ureq", "curl", "isahc", "surf", "attohttpc", "sentry",
               "opentelemetry", "tokio-tungstenite", "tungstenite", "native-tls", "rustls"]

# Hosts externos aceitos no código (motores de busca escolhidos pelo usuário,
# exemplos em testes/comentários, documentação). Qualquer outro é listado.
HOSTS_ACEITOS = re.compile(
    r"^(localhost|127\.0\.0\.1|aero(-shell)?\.localhost|www\.w3\.org|"
    r"(www\.)?(google|bing|duckduckgo|startpage|ecosia|search\.brave)\.com|"
    r"(.+\.)?(exemplo|example)\.(com|com\.br|org)|site-inexistente-aero\.invalid|"
    r"github\.com|docs\.rs|crates\.io|learn\.microsoft\.com)$")


def cargo_lock():
    txt = (RAIZ / "Cargo.lock").read_text(encoding="utf-8")
    nomes = set(re.findall(r'^name = "([^"]+)"', txt, re.M))
    return sorted(n for n in nomes if n in CRATES_REDE)


def urls_externas():
    achados = []
    arquivos = list((RAIZ / "crates").rglob("*.rs")) + list(ASSETS.glob("*.js")) + list(ASSETS.glob("*.html"))
    for arq in arquivos:
        for n, linha in enumerate(arq.read_text(encoding="utf-8").splitlines(), 1):
            for m in re.finditer(r"https?://([A-Za-z0-9.\-]+)", linha):
                host = m.group(1).lower().rstrip(".")
                if not HOSTS_ACEITOS.match(host):
                    achados.append({"arquivo": str(arq.relative_to(RAIZ)), "linha": n, "host": host})
    return achados


def apis_rede_na_casca():
    js = (ASSETS / "shell.js").read_text(encoding="utf-8")
    html = (ASSETS / "nova-aba.html").read_text(encoding="utf-8")
    achados = []
    for nome, txt in (("shell.js", js), ("nova-aba.html", html)):
        for api in ("fetch(", "XMLHttpRequest", "sendBeacon", "new WebSocket", "EventSource", "navigator.geolocation"):
            if api in txt:
                achados.append({"arquivo": nome, "api": api})
    return achados


def botoes_sem_nome():
    """Botões sem texto visível, aria-label ou title (estático + templates do shell.js)."""
    problemas = []
    for arq in (ASSETS / "shell.html", ASSETS / "shell.js", ASSETS / "nova-aba.html"):
        txt = arq.read_text(encoding="utf-8")
        for m in re.finditer(r"<button\b([^>]*)>(.*?)</button>", txt, re.S):
            attrs, corpo = m.group(1), m.group(2)
            if "aria-label" in attrs or "title=" in attrs:
                continue
            texto = re.sub(r"<svg.*?</svg>", "", corpo, flags=re.S)
            texto = re.sub(r"<[^>]+>", "", texto)
            texto = re.sub(r"\$\{ICONS\.[a-zA-Z]+\}", "", texto).strip()
            if not texto:
                linha = txt[: m.start()].count("\n") + 1
                problemas.append({"arquivo": arq.name, "linha": linha, "trecho": m.group(0)[:120]})
    return problemas


def campos_sem_rotulo():
    problemas = []
    for arq in (ASSETS / "shell.html", ASSETS / "shell.js"):
        txt = arq.read_text(encoding="utf-8")
        for m in re.finditer(r"<(input|select|textarea)\b([^>]*)>", txt):
            attrs = m.group(2)
            if 'type="checkbox"' in attrs and "<label" in txt[max(0, m.start() - 120): m.start()]:
                continue
            if 'type="hidden"' in attrs:
                continue
            if any(k in attrs for k in ("aria-label", "placeholder", "aria-labelledby", "id=\"sp-")):
                continue
            # select de configurações fica dentro de group-row com rótulo visível ao lado
            contexto = txt[max(0, m.start() - 260): m.start()]
            if "group-row-label" in contexto:
                continue
            linha = txt[: m.start()].count("\n") + 1
            problemas.append({"arquivo": arq.name, "linha": linha, "trecho": m.group(0)[:120]})
    return problemas


def switches_sem_estado():
    js = (ASSETS / "shell.js").read_text(encoding="utf-8") + (ASSETS / "shell.html").read_text(encoding="utf-8")
    return [m.group(0)[:120] for m in re.finditer(r'<[^>]*role="switch"[^>]*>', js) if "aria-checked" not in m.group(0)]


def outros_checks():
    css = (ASSETS / "shell.css").read_text(encoding="utf-8")
    html = (ASSETS / "shell.html").read_text(encoding="utf-8")
    return {
        "prefers_reduced_motion": "prefers-reduced-motion" in css,
        "focus_visible_no_css": ":focus-visible" in css,
        "html_lang_pt_br": 'lang="pt-BR"' in html,
        "dialogo_com_aria_labelledby": 'aria-labelledby="modal-title"' in html,
        "painel_erro_aria_live": 'aria-live="assertive"' in html,
    }


def main():
    dados = {
        "telemetria": {
            "crates_de_rede_no_cargo_lock": cargo_lock(),
            "urls_externas_nao_previstas": urls_externas(),
            "apis_de_rede_na_casca": apis_rede_na_casca(),
        },
        "acessibilidade": {
            "botoes_sem_nome_acessivel": botoes_sem_nome(),
            "campos_sem_rotulo": campos_sem_rotulo(),
            "switches_sem_aria_checked": switches_sem_estado(),
            "verificacoes": outros_checks(),
        },
        "observacao": "Análise estática. Não substitui teste manual com Narrador/NVDA e teclado.",
    }
    saida = RAIZ / "docs" / "auditoria-m4-dados.json"
    saida.write_text(json.dumps(dados, ensure_ascii=False, indent=2), encoding="utf-8")
    t, a = dados["telemetria"], dados["acessibilidade"]
    print("crates de rede:", t["crates_de_rede_no_cargo_lock"])
    print("urls externas nao previstas:", len(t["urls_externas_nao_previstas"]))
    for u in t["urls_externas_nao_previstas"][:20]:
        print("   ", u)
    print("apis de rede na casca:", t["apis_de_rede_na_casca"])
    print("botoes sem nome:", len(a["botoes_sem_nome_acessivel"]))
    for b in a["botoes_sem_nome_acessivel"][:30]:
        print("   ", b)
    print("campos sem rotulo:", len(a["campos_sem_rotulo"]))
    for b in a["campos_sem_rotulo"][:30]:
        print("   ", b)
    print("switches sem aria-checked:", a["switches_sem_aria_checked"])
    print("verificacoes:", a["verificacoes"])


if __name__ == "__main__":
    main()
