fn incrementa_com_shadowing(valores: &[i32]) -> i32 {
    let mut total = 0;
    for &valor in valores {
        total += valor;
    }
    total
}

fn main() {
    let valores1: Vec<i32> = vec![10, 20, 30, 40, 50];

    println!("{:?}", incrementa_com_shadowing(&valores1))
}
