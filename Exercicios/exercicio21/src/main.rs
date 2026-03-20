struct Configuracao {
    nome: String,
    parametro: Option<String>,
}

fn relatorio_config(config: &Configuracao) -> String {
    match config {
        Configuracao {
            nome,
            parametro: None,
        } => format!("Configuração {} sem parâmetro", nome),

        Configuracao {
            nome,
            parametro: Some(valor),
        } => format!("Configuração {} com parâmetro {}", nome, valor),
    }
}

fn main() {
    let config1: &Configuracao = &Configuracao {
        nome: "Cache".to_string(),
        parametro: None,
    };
    let config2: &Configuracao = &Configuracao {
        nome: "Thread".to_string(),
        parametro: Some("8".to_string()),
    };
    println!("{}", relatorio_config(config1));
    println!("{}", relatorio_config(config2));
}
