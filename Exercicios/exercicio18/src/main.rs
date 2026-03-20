#[derive(Debug)]
struct Cliente {
    nome: String,
    pontos: u32,
    ativo: bool,
}

fn dar_bonus(cliente: Cliente, bonus: u32) -> Cliente {
    Cliente {
        pontos: cliente.pontos + bonus,
        ..cliente
    }
}

fn main() {
    let cliente1: Cliente = Cliente {
        nome: "Ana".into(),
        pontos: 120,
        ativo: true,
    };
    let cliente2: Cliente = Cliente {
        nome: "Beto".into(),
        pontos: 0,
        ativo: true,
    };

    let cliente1 = dar_bonus(cliente1, 30);
    println!("{:?}", cliente1);
    let cliente2 = dar_bonus(cliente2, 10);
    println!("{:?}", cliente2);
}
