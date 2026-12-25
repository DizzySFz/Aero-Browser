"""Gera THIRD_PARTY_NOTICES.md a partir do Cargo.lock (cargo metadata) e dos
arquivos de licença que vêm dentro de cada crate. Uso: python -I scripts/gerar-avisos-terceiros.py
"""
import hashlib
import json
import os
import subprocess
import sys

raiz = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
meta = json.loads(
    subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"]
        + sys.argv[1:],
        cwd=raiz,
    )
)
ws = set(meta["workspace_members"])
usados = {n["id"] for n in meta["resolve"]["nodes"]}
pacotes = sorted(
    (p for p in meta["packages"] if p["id"] in usados and p["id"] not in ws),
    key=lambda p: (p["name"].lower(), p["version"]),
)

textos = {}  # hash -> (texto, [crates])
sem_texto = []
for p in pacotes:
    pasta = os.path.dirname(p["manifest_path"])
    achou = False
    for nome in sorted(os.listdir(pasta)):
        n = nome.upper()
        if n.startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE", "NOTICE")) and os.path.isfile(os.path.join(pasta, nome)):
            with open(os.path.join(pasta, nome), encoding="utf-8", errors="replace") as f:
                t = f.read().strip()
            h = hashlib.sha256(t.encode()).hexdigest()
            textos.setdefault(h, [t, []])[1].append(f"{p['name']} {p['version']} ({nome})")
            achou = True
    if not achou:
        sem_texto.append(p)

out = []
out.append("# Avisos de terceiros (THIRD_PARTY_NOTICES)\n")
out.append(
    "O código próprio do Aero é MIT (veja `LICENSE`). O executável do Aero inclui os componentes "
    "de terceiros abaixo, compilados a partir do `Cargo.lock` deste repositório para Windows x64. "
    "Este arquivo é gerado por `scripts/gerar-avisos-terceiros.py`; não edite à mão.\n"
)
out.append("## Componentes que merecem destaque\n")
out.append(
    "- **adblock (adblock-rust) 0.14.0** — motor de bloqueio de anúncios e rastreadores, criado pela Brave Software, "
    "licença **MPL-2.0**. Usado sem modificações; o código-fonte está em https://crates.io/crates/adblock e "
    "https://github.com/brave/adblock-rust. A MPL-2.0 vale arquivo por arquivo: quem modificar arquivos desse "
    "componente deve disponibilizar o código desses arquivos sob a MPL-2.0.\n"
    "- **Lista de filtros embutida** (`crates/aero-core/src/adblock-offline.txt`): regras escritas para o Aero "
    "(não é cópia da EasyList nem de outra lista de terceiros); MIT como o resto do código próprio.\n"
    "- **SQLite** (via `libsqlite3-sys`, recurso `bundled`) — domínio público (https://sqlite.org/copyright.html).\n"
    "- **Microsoft Edge WebView2** — o motor web é o WebView2 Runtime **do sistema**, instalado pela Microsoft; o Aero "
    "não o redistribui. O crate `webview2-com-sys` (MIT) inclui bibliotecas do WebView2 SDK da Microsoft "
    "(`WebView2LoaderStatic.lib`), distribuídas pela Microsoft sob a licença do WebView2 SDK "
    "(https://www.nuget.org/packages/Microsoft.Web.WebView2/ — licença BSD-3-Clause da Microsoft Corporation).\n"
    "- **Inno Setup** — usado só para gerar o instalador (não faz parte do executável do navegador); licença em "
    "https://jrsoftware.org/files/is/license.txt.\n"
)
out.append(f"## Lista completa ({len(pacotes)} crates)\n")
out.append("| Crate | Versão | Licença | Fonte |\n|---|---|---|---|")
for p in pacotes:
    fonte = p.get("repository") or f"https://crates.io/crates/{p['name']}"
    out.append(f"| {p['name']} | {p['version']} | {p.get('license') or p.get('license_file') or '?'} | {fonte} |")
out.append("")
if sem_texto:
    out.append(
        "Crates sem arquivo de licença no pacote publicado (valem os termos SPDX declarados acima; textos-padrão das "
        "licenças em https://spdx.org/licenses/): " + ", ".join(f"{p['name']} {p['version']}" for p in sem_texto) + ".\n"
    )
out.append("## Textos das licenças, como vêm em cada pacote\n")
for t, crates in sorted(textos.values(), key=lambda v: v[1][0].lower()):
    out.append("### " + "; ".join(crates) + "\n")
    out.append("```text\n" + t.replace("```", "'''") + "\n```\n")

with open(os.path.join(raiz, "THIRD_PARTY_NOTICES.md"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(out))
print(f"{len(pacotes)} crates, {len(textos)} textos de licença distintos, {len(sem_texto)} sem arquivo")
