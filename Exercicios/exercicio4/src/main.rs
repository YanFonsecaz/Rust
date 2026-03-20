fn media(numeros: &[i32]) -> f64 {
    let mut acumalador:f64 = 0.0;
    for &valor in numeros.iter(){
        acumalador += valor as f64;
    }
    acumalador / numeros.len() as f64
}
fn main() {
    let valores: Vec<i32> = vec![1,25,3,4];
    println!("{}", media(&valores));
}
