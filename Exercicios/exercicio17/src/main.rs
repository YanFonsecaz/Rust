#[derive(Debug)]
struct Livro {
    titulo: String,
    ano: u32,
}

impl Livro {
    fn novos(titulo: String, ano: u32) -> Self {
        Self { titulo, ano }
    }

    fn padrao() -> Self {
        Self {
            titulo: "Rust Base".into(),
            ano: 2025,
        }
    }

    fn resumo(&self) -> String {
        format!("{} ({})", self.titulo, self.ano)
    }
}

fn main() {
    let novo = Livro::novos("Rust".to_string(), 2025);
    println!("{}", novo.resumo());
    println!("{:?}", Livro::padrao());
}
