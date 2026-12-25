---
name: arquitetura-rust-workspace
description: Define a organização do workspace Cargo do Aero, separando núcleo multiplataforma (aero-core), abstração de motor (aero-platform) e camada Windows (aero-win). Use ao criar crates, módulos, traits ou revisar acoplamento entre regras de negócio e Win32/COM.
---

# Arquitetura Rust e Workspace Cargo (Skill Local do Aero)

**Origem:** local (criada para o projeto Aero; sem skill oficial correspondente no Marketplace/GitHub).

## Regras
1. `crates/aero-core`: **proibido** importar `windows`, `webview2-com`, `tao` ou `wry`. Apenas lógica pura e multiplataforma (abas, janelas, suspensão, histórico, favoritos, bloqueio, configurações, migrações, sessão).
2. `crates/aero-platform`: define traits de janela, webview, armazenamento seguro e motor (`EngineKind::WebView2`, placeholder para `WebKitGtk` e `Servo` atrás de feature flag).
3. `crates/aero-win`: implementa `aero-platform` usando `tao`, `wry`, `webview2-com` e `windows`.
4. `crates/aero`: binário principal enxuto; liga `aero-core` e `aero-win`.
5. Sempre fixar versões compatíveis no `Cargo.toml` e manter `Cargo.lock` versionado no git.
6. Evitar `tokio` no loop principal; se precisar de thread de fundo (ex.: atualização de lista), usar `std::thread` leve antes de puxar runtime assíncrono pesado.
7. Rodar `cargo test --workspace` ao fim de cada alteração estrutural.
