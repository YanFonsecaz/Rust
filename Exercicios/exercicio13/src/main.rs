use std::io;
fn multiplicador<F>(funcao: F, valores: Vec<i32>) -> Vec<i32>
where
    F: Fn(Vec<i32>) -> Vec<i32>,
{
    funcao(valores)
}
fn main() {
    let mut mensagem: String = String::new();
    let mut contador = 0;
    let mut values: Vec<i32> = Vec::new();
    while contador < 5 {
        println!("Digite o {} valor", contador + 1);
        io::stdin()
            .read_line(&mut mensagem)
            .expect("valor invalido");
        let valor: i32 = mensagem.trim().parse().expect("Valor digitado invalido");
        values.push(valor);
        mensagem.clear();
        contador += 1
    }
    let multiplica = |valor: Vec<i32>| {
        let resultado: Vec<i32> = valor.iter().map(|valor: &i32| valor * 2).collect();

        resultado
    };
    println!("{:?}", multiplicador(multiplica, values))
}
