fn aplicar<F> (funcao_closure: F, numero: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    funcao_closure(numero)
}
fn main() {
    let adiciona = | v1:i32 | { v1 + 10 };

    let resultado = aplicar(adiciona, 5
    );
    println!("{}", resultado);
}
