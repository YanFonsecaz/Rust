struct Livro {
    titulo: String,
    autor: String,
    ano: u32,
}

impl Livro {
    fn resumo(&self) -> String {
        format!("{} ({}) por {}", self.titulo, self.ano, self.autor)
    }

    fn detalhes(&self) -> String {
        format!("{} escrito por {} em {}", self.titulo, self.autor, self.ano)
    }
}

fn main() {
    let livro: Livro = Livro {
        titulo: String::from("Rust"),
        autor: String::from("Ana"),
        ano: 2025,
    };
    let livro2: Livro = Livro {
        titulo: String::from("Logica"),
        autor: String::from("Beto"),
        ano: 2020,
    };
    println!("{} \n{}", livro.resumo(), livro.detalhes());
    println!("{} \n{}", livro2.resumo(), livro2.detalhes());
}
