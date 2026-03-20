fn aplicar_dobra<F>(funcao: F, valores: Vec<i32>) -> Vec<i32>
where
    F: Fn(Vec<i32>) -> Vec<i32>,
{
    funcao(valores)
}

fn main() {
    let dobra = | valor: Vec<i32> | {
        let resultado: Vec<i32> = valor.iter().map( | valor: &i32 | { valor * 2}).collect();
        resultado
    };
    let numeros: Vec<i32> = vec![10,20,30,40,50];
    println!("{:?}", aplicar_dobra(dobra, numeros))
}
