fn incrementa(valor: &mut i32) {
    *valor += 1;
}

fn multiplica(valor:i32) -> i32{
    let result = valor * 2;
    result
}
 fn mostra(valor: i32) {
     println!("{valor}")
 }

fn main() {
    let mut number: i32 = 41;
    incrementa(&mut number);
    println!("{}",number);
    println!("{}", multiplica(number));
    mostra(number);
}
