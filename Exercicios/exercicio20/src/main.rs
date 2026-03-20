#[derive(Debug)]
enum Progresso {
    NaoIniciado,
    EmAndamento { modulo_atual: u8, aula: u8 },
    Concluido(Option<String>),
}

fn relatorio(progresso: &Progresso) -> String {
    match progresso {
        Progresso::NaoIniciado => "Ainda não comecei".into(),
        Progresso::EmAndamento { modulo_atual, aula } => {
            format!("No modulo {}, aula {}", modulo_atual, aula)
        }
        Progresso::Concluido(valor) => {
            if let Some(nome) = valor {
                format!("Concluido com o instrutor {}", nome)
            } else {
                "Concluido sem instrutor".into()
            }
        }
    }
}

fn main() {
    let aluno1 = Progresso::NaoIniciado;
    let aluno2 = Progresso::EmAndamento {
        modulo_atual: 2,
        aula: 3,
    };
    let aluno3 = Progresso::Concluido(Some("Yan".to_string()));

    println!("{}", relatorio(&aluno1));
    println!("{}", relatorio(&aluno2));
    println!("{}", relatorio(&aluno3));
}
