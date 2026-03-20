fn main() {
    let valor_absoluto = |valor: i32 | {
        if valor < 0 {
            - valor
        } else {
            valor
        }
    };

    let numero = -5;
    println!("{}", valor_absoluto(numero));
}
