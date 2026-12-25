//! Regras de segurança do M4 sem Win32/COM: protocolos externos, decisão de
//! permissões por site e classificação de erros de certificado.
//!
//! A camada Windows só traduz os eventos do WebView2 para estas funções; assim o
//! porte futuro (WebKitGTK) reaproveita as mesmas decisões e os mesmos testes.

use crate::data::AeroStore;
use url::Url;

/// Resultado da análise de um protocolo externo (mailto:, tel:, ms-settings: …).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocoloExterno {
    /// Pode ser aberto, mas **sempre** depois da confirmação do usuário.
    PedirConfirmacao { esquema: String, uri: String },
    /// Nunca é aberto, nem com confirmação (abusos conhecidos ou inválido).
    Proibido { motivo: String },
}

/// Esquemas usados em ataques conhecidos no Windows (execução remota, busca
/// local disfarçada, instaladores) ou que nunca devem sair do navegador.
const ESQUEMAS_PROIBIDOS: &[&str] = &[
    "javascript",
    "vbscript",
    "file",
    "data",
    "blob",
    "about",
    "ms-msdt",
    "search-ms",
    "search",
    "ms-search",
    "ms-officecmd",
    "ms-appinstaller",
    "ms-cxh",
    "ms-cxh-full",
    "hcp",
    "its",
    "mk",
    "ms-its",
    "ms-word",
    "ms-excel",
    "ms-powerpoint",
    "ms-access",
    "ms-visio",
    "ms-project",
    "ms-publisher",
    "ms-infopath",
    "ms-spd",
    "ms-officeapp",
    "shell",
    "res",
    "cmd",
    "powershell",
];

/// Tamanho máximo de URI externa aceita para confirmação (evita payloads gigantes).
pub const MAX_URI_EXTERNA: usize = 2048;

/// Decide o que fazer com um endereço de protocolo externo. Nada é aberto aqui:
/// o chamador mostra a confirmação e só abre após "Abrir" explícito.
pub fn classificar_protocolo_externo(uri: &str) -> ProtocoloExterno {
    let uri = uri.trim();
    if uri.is_empty() || uri.len() > MAX_URI_EXTERNA {
        return ProtocoloExterno::Proibido {
            motivo: "Endereço externo vazio ou longo demais".into(),
        };
    }
    if uri.chars().any(|c| c.is_control()) {
        return ProtocoloExterno::Proibido {
            motivo: "Endereço externo com caracteres de controle".into(),
        };
    }
    let Ok(parsed) = Url::parse(uri) else {
        return ProtocoloExterno::Proibido {
            motivo: "Endereço externo inválido".into(),
        };
    };
    let esquema = parsed.scheme().to_ascii_lowercase();
    if matches!(esquema.as_str(), "http" | "https" | "aero") {
        return ProtocoloExterno::Proibido {
            motivo: "Não é um protocolo externo".into(),
        };
    }
    // Letra de unidade (C:\...) é interpretada pelo `url` como esquema de 1 letra.
    if esquema.len() < 2 || ESQUEMAS_PROIBIDOS.contains(&esquema.as_str()) {
        return ProtocoloExterno::Proibido {
            motivo: format!("O protocolo {esquema}: é bloqueado por segurança"),
        };
    }
    ProtocoloExterno::PedirConfirmacao {
        esquema,
        uri: uri.to_string(),
    }
}

/// Tipos de permissão que o Aero guarda por site (`site_permissions`).
pub const PERMISSOES_PERSISTIDAS: &[&str] = &[
    "camera",
    "microfone",
    "localizacao",
    "notificacoes",
    "reproducao_auto",
];

/// Decisão para um pedido de permissão de uma página.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisaoPermissao {
    Permitir,
    Bloquear,
    Perguntar,
}

/// Nome legível em pt-BR para a confirmação ("… quer usar sua câmera").
pub fn descricao_permissao(tipo: &str) -> &'static str {
    match tipo {
        "camera" => "usar sua câmera",
        "microfone" => "usar seu microfone",
        "localizacao" => "saber sua localização",
        "notificacoes" => "mostrar notificações",
        "reproducao_auto" => "reproduzir mídia automaticamente",
        "area_transferencia" => "ler sua área de transferência",
        "sensores" => "usar sensores do dispositivo",
        "downloads_multiplos" => "baixar vários arquivos automaticamente",
        "arquivos" => "ler e alterar arquivos do computador",
        "fontes_locais" => "ver as fontes instaladas",
        "janelas" => "controlar janelas em outras telas",
        _ => "usar um recurso do computador",
    }
}

/// Decide um pedido de permissão. `tipo` é o nome do Aero (ex.: "camera").
///
/// - Tipos persistidos usam o valor salvo para o site (padrão do Aero:
///   "perguntar" para câmera/microfone/localização/notificações e "bloquear"
///   para reprodução automática).
/// - Tipos não persistidos sempre perguntam (nunca são liberados em silêncio).
/// - Site sem host (página interna, `file:`) é sempre bloqueado.
pub fn decidir_permissao(store: &AeroStore, host: &str, tipo: &str) -> DecisaoPermissao {
    let host = host.trim();
    if host.is_empty() {
        return DecisaoPermissao::Bloquear;
    }
    if !PERMISSOES_PERSISTIDAS.contains(&tipo) {
        return DecisaoPermissao::Perguntar;
    }
    match store.get_site_permission(host).get_permission(tipo) {
        "permitir" => DecisaoPermissao::Permitir,
        "perguntar" => DecisaoPermissao::Perguntar,
        _ => DecisaoPermissao::Bloquear,
    }
}

/// `true` para códigos `COREWEBVIEW2_WEB_ERROR_STATUS_*` que são erro de certificado.
pub fn eh_erro_certificado(status: i32) -> bool {
    matches!(status, 1..=5)
}

/// Texto do aviso bloqueante de certificado, específico por causa.
pub fn mensagem_erro_certificado(status: i32, host: &str) -> (String, String) {
    let alvo = if host.is_empty() { "este site" } else { host };
    let causa = match status {
        1 => format!("O certificado apresentado não pertence a {alvo} (nome não confere)."),
        2 => format!("O certificado de {alvo} está vencido ou com data inválida."),
        3 => "O certificado de cliente enviado contém erros.".to_string(),
        4 => format!("O certificado de {alvo} foi revogado pela autoridade emissora."),
        _ => format!(
            "O certificado de {alvo} não é confiável (autoridade desconhecida ou certificado inválido)."
        ),
    };
    (
        "Conexão não é segura".to_string(),
        format!(
            "{causa} Alguém pode estar tentando interceptar seus dados. O Aero bloqueou a página e não vai preencher senhas aqui."
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocolos_externos_pedem_confirmacao_ou_sao_proibidos() {
        assert_eq!(
            classificar_protocolo_externo("mailto:contato@exemplo.com"),
            ProtocoloExterno::PedirConfirmacao {
                esquema: "mailto".into(),
                uri: "mailto:contato@exemplo.com".into()
            }
        );
        assert!(matches!(
            classificar_protocolo_externo("tel:+5541999999999"),
            ProtocoloExterno::PedirConfirmacao { .. }
        ));
        assert!(matches!(
            classificar_protocolo_externo("ms-settings:privacy"),
            ProtocoloExterno::PedirConfirmacao { .. }
        ));
        for ruim in [
            "ms-msdt:/id PCWDiagnostic",
            "search-ms:query=x",
            "javascript:alert(1)",
            "file:///C:/Windows/System32/calc.exe",
            "MS-OFFICECMD:abc",
            "C:\\Windows\\notepad.exe",
            "https://exemplo.com",
            "",
            "nao e url",
        ] {
            assert!(
                matches!(classificar_protocolo_externo(ruim), ProtocoloExterno::Proibido { .. }),
                "deveria proibir {ruim}"
            );
        }
        let longa = format!("mailto:{}", "a".repeat(MAX_URI_EXTERNA));
        assert!(matches!(
            classificar_protocolo_externo(&longa),
            ProtocoloExterno::Proibido { .. }
        ));
    }

    #[test]
    fn permissoes_respeitam_valor_salvo_e_padrao() {
        let mut store = AeroStore::default();
        assert_eq!(decidir_permissao(&store, "exemplo.com", "camera"), DecisaoPermissao::Perguntar);
        assert_eq!(
            decidir_permissao(&store, "exemplo.com", "reproducao_auto"),
            DecisaoPermissao::Bloquear
        );
        assert_eq!(decidir_permissao(&store, "", "camera"), DecisaoPermissao::Bloquear);
        assert_eq!(
            decidir_permissao(&store, "exemplo.com", "area_transferencia"),
            DecisaoPermissao::Perguntar
        );
        store.set_site_permission("exemplo.com", "camera", "permitir");
        store.set_site_permission("exemplo.com", "microfone", "bloquear");
        assert_eq!(decidir_permissao(&store, "exemplo.com", "camera"), DecisaoPermissao::Permitir);
        assert_eq!(decidir_permissao(&store, "exemplo.com", "microfone"), DecisaoPermissao::Bloquear);
        assert_eq!(decidir_permissao(&store, "outro.com", "camera"), DecisaoPermissao::Perguntar);
        assert!(descricao_permissao("camera").contains("câmera"));
    }

    #[test]
    fn certificado_classificado_com_texto_especifico() {
        assert!(eh_erro_certificado(2) && eh_erro_certificado(5));
        assert!(!eh_erro_certificado(13) && !eh_erro_certificado(0));
        let (t, d) = mensagem_erro_certificado(2, "expired.badssl.com");
        assert_eq!(t, "Conexão não é segura");
        assert!(d.contains("vencido") && d.contains("expired.badssl.com"));
        assert!(mensagem_erro_certificado(1, "a.com").1.contains("nome não confere"));
        assert!(mensagem_erro_certificado(5, "").1.contains("este site"));
    }
}
