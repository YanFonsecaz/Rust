
fn conta_vogais(nome: &str) -> usize {
    let mut contador = 0;
    for c in nome.to_lowercase().chars() {
        if c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u' {
            contador += 1;
        }
    }
    contador
}

fn main() {
    let palavra = "teste";
    println!("{}", conta_vogais(palavra));
}
