fn main() {
    let valores: Vec<i32> = vec![1, 2, 3, 4, 5, 7, 8, 9];

    let pares: Vec<&i32> = valores.iter().filter(|&valor| valor % 2 == 0).collect();

    println!("{:?}", pares);
}
