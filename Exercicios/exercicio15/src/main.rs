struct Livro {
    titulo: String,
    autor: String,
    ano: u16,
}

struct Produto {
    nome: String,
    preco: f32,
}

fn formatar_livro(livro: &Livro) -> String {
    format!("{} - {} - {}", livro.titulo, livro.autor, livro.ano)
}

fn produto(produto: &Produto) -> String {
    format!("{} - {}", produto.nome, produto.preco)
}

fn produto_teste(nome: &str, preco: f32) -> String {
    format!("Produto: {} | Preco: {}", nome, preco)
}

fn main() {
    let livro1 = Livro {
        titulo: String::from("Rust Essencial"),
        autor: String::from("Yan"),
        ano: 2026,
    };
    println!("{}", formatar_livro(&livro1));
    let produto1: Produto = Produto {
        nome: String::from("Monitor"),
        preco: 100.00,
    };
    println!("{}", produto(&produto1));
    let nome_produto: &str = "teclado";
    let preco1: f32 = 10.5;
    println!("{}", produto_teste(nome_produto, preco1))
}
