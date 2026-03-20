fn filtrar_impares<F>(funcao: F, valores: Vec<i32>) -> Vec<i32>
where
    F: Fn(&i32) -> bool,
{
    valores.into_iter().filter(funcao).collect()
}
fn main() {
    let valores: Vec<i32> = vec![10, 23, 34, 33, 11, 25, 20];
    let guardar_impares = |valor: &i32| valor % 2 != 0;
    let impares = filtrar_impares(guardar_impares, valores);
    println!("{:?}", impares)
}
