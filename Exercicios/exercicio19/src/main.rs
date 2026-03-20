#[derive(Debug)]
struct Usuario {
    nome: String,
    email: Option<String>,
}

fn contato(usuario: &Usuario) -> String {
    match usuario {
        Usuario {
            nome: _,
            email: Some(e),
        } => format!("Enviar e-mail para {}", e),

        Usuario { nome, email: None } => format!("Usar telefone para {}", nome),
    }
}

fn main() {
    let usuario1: Usuario = Usuario {
        nome: "Yan".into(),
        email: Some("yan@gmail.com".to_string()),
    };
    let usuario2: Usuario = Usuario {
        nome: "Beto".into(),
        email: None,
    };

    println!("{}", contato(&usuario1));
    println!("{}", contato(&usuario2));
}
