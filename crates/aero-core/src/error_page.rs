//! Mensagens de erro de navegação em pt-BR (M1).
//!
//! Os códigos seguem `COREWEBVIEW2_WEB_ERROR_STATUS_*` do WebView2. A tabela vive
//! aqui, sem Win32/COM, para ser reutilizada no porte futuro e testada isoladamente.

/// Traduz o código de erro de navegação do WebView2 em (título, descrição) para o usuário.
pub fn mensagem_erro_navegacao(status: i32) -> (String, String) {
    let (titulo, desc) = match status {
        1 | 2 | 3 | 4 | 5 | 8 | 17 => (
            "Conexão não é segura",
            "O certificado HTTPS deste site é inválido ou não pôde ser verificado. O Aero bloqueou o acesso para proteger seus dados. Nenhuma senha será preenchida nesta página.",
        ),
        12 => (
            "Não foi possível conectar",
            "O site demorou ou recusou a conexão. Verifique sua internet, o endereço digitado e tente novamente.",
        ),
        13 => (
            "Site não encontrado",
            "Não encontramos esse endereço (DNS). Confira se o endereço está correto e se sua conexão está ativa.",
        ),
        6 => (
            "Servidor indisponível",
            "O servidor desse site parece estar fora do ar ou inacessível no momento. Tente novamente em instantes.",
        ),
        7 => (
            "Tempo esgotado",
            "O site demorou demais para responder. Verifique sua conexão e tente novamente.",
        ),
        9 | 10 | 11 => (
            "Conexão interrompida",
            "A conexão com o site foi encerrada antes da página terminar de carregar. Recarregue para tentar de novo.",
        ),
        15 => (
            "Redirecionamento inválido",
            "O site tentou redirecionar para um endereço inválido. O Aero interrompeu a navegação.",
        ),
        14 => (
            "Navegação cancelada",
            "O carregamento desta página foi cancelado.",
        ),
        _ => (
            "Não foi possível abrir a página",
            "Ocorreu um erro inesperado ao carregar este site. Recarregue ou tente novamente.",
        ),
    };
    (titulo.to_string(), desc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mensagens_em_pt_br_por_codigo() {
        assert!(mensagem_erro_navegacao(13).0.contains("não encontrado"));
        assert!(mensagem_erro_navegacao(12).0.contains("conectar"));
        assert!(mensagem_erro_navegacao(5).0.contains("não é segura"));
        assert!(mensagem_erro_navegacao(7).1.contains("demorou"));
        assert!(!mensagem_erro_navegacao(999).0.is_empty());
        let (t, d) = mensagem_erro_navegacao(999);
        assert!(!t.is_empty() && d.contains("inesperado"));
    }
}
