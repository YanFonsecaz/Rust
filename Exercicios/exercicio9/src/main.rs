fn deixa_grande<F>(funcao_grande: F, nomes: Vec<String>) -> Vec<String>
where
    F: Fn(&mut Vec<String>),
{
    let mut nomes_editados = nomes; // Faz uma cópia do vetor
    funcao_grande(&mut nomes_editados); // Passa a referência mutável
    nomes_editados // Retorna o vetor modificado
}

fn main() {
    // Correção para valores de String
    let palavras2: Vec<String> = vec!["Yan".to_string(), "sophia".to_string(), "Isa".to_string()];

    // Usando to_uppercase corretamente
    let mut uppercase: Vec<String> = Vec::new();

    palavras2.iter().for_each(|palavra| {
        uppercase.push(palavra.to_uppercase()); // Não precisa de & esse caso
    });

    println!("{:?}", uppercase); // Imprime as palavras em maiúsculas

    println!("-----------------");

    let function = |nomes: &mut Vec<String>| {
        for nome in nomes.iter_mut() {
            *nome = nome.to_uppercase(); // Converte cada nome para maiúscula
        }
    };

    // Chamando a função com palavras2
    let resultado = deixa_grande(function, palavras2);

    println!("{:?}", resultado); // Exibe o vetor modificado
}
