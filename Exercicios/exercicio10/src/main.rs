fn main() {
    let funcao = | n1: String, n2: &String | {
        let resultado: String = n1 + n2;
        resultado
    };
    let nome: String = String::from("Yan ");
    let sobrenome: String = String::from("Carlos");

    println!("{:?}",funcao(nome, &sobrenome))
}
