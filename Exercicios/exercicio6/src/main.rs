
fn main() {
    let quadrado = | valor: i32 | {
        valor * valor
    };
    let numero = 15;
    println!("O quadrado do valor {} é", quadrado(numero));

    let vetor: Vec<i32> = vec![3,4,5,6,7];
    let novo_vetor: Vec<i32> = vetor.iter().map( |&valor| { valor * 2}).collect();
    println!("{:?}", novo_vetor);
}
