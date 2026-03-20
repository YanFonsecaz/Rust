fn soma_tres(valor: i32) -> i32{
    valor + 3
}

fn tamanho(nome: &str) -> usize {
    nome.len()
}

fn maior_que_cinco(nome: &str) -> bool{
    nome.len() > 5
}

fn esta_vazia(nome: &str) -> bool{
    nome.len() == 0
}

fn termina_com_s(nome: &str) -> bool {
    nome.ends_with("s")
}

fn main() {
    let number: i32 = 7;
    println!("{}", soma_tres(number));
    let palavra: &str = "Yan Carlos";
    println!("{}",tamanho(palavra));
    println!("{}", maior_que_cinco(palavra));
    println!("{}", esta_vazia(palavra));
    println!("{}", termina_com_s(palavra));
}
